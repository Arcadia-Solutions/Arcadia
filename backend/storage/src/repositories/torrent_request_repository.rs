use crate::{
    connection_pool::ConnectionPool,
    models::{
        arcadia_settings::TorrentRequestVoteCurrency,
        artist::AffiliatedArtistLite,
        bonus_points_log::BonusPointsLogAction,
        common::{PaginatedResults, build_from_json_columns},
        edition_group::BookFormat,
        subscription::SearchSubscriptionsQuery,
        torrent::Features,
        torrent_request::{
            EditedTorrentRequest, TorrentRequest, TorrentRequestDeletionKind, TorrentRequestMedia,
            TorrentRequestMediaColumns, TorrentRequestWithTitleGroupLite,
            UserCreatedTorrentRequest, clear_torrent_request_attributes_of_other_media_kinds,
        },
    },
    validation::edition_group::require_book_format,
};
use arcadia_common::error::{Error, Result};
use arcadia_shared::utils::format_title_group_name;
use chrono::{Duration, Utc};
use serde_json::Value;
use sqlx::{PgConnection, query_as, types::Json};
use std::collections::HashMap;

impl ConnectionPool {
    pub async fn fetch_title_group_name_for_torrent_request(
        tx: &mut PgConnection,
        torrent_request_id: i64,
    ) -> Result<String> {
        let row = sqlx::query!(
            r#"
            SELECT
                tg.name AS "name!",
                s.name AS "series_name?"
            FROM torrent_requests tr
            JOIN title_groups tg ON tg.id = tr.title_group_id
            LEFT JOIN series s ON s.id = tg.series_id
            WHERE tr.id = $1
            "#,
            torrent_request_id
        )
        .fetch_one(&mut *tx)
        .await?;

        Ok(format_title_group_name(
            row.series_name.as_deref(),
            &row.name,
        ))
    }

    pub async fn create_torrent_request(
        &self,
        torrent_request: &mut UserCreatedTorrentRequest,
        user_id: i32,
        vote_currencies: &[TorrentRequestVoteCurrency],
    ) -> Result<TorrentRequest> {
        let mut transaction = self.pool.begin().await?;
        let content_type =
            Self::find_title_group_content_type(&mut *transaction, torrent_request.title_group_id)
                .await?;
        require_book_format(&content_type, torrent_request.book_format)?;
        let mut book_format = torrent_request.book_format;
        let mut media = torrent_request.media.clone();
        let mut features = torrent_request.features.clone();
        clear_torrent_request_attributes_of_other_media_kinds(
            &content_type,
            &mut book_format,
            &mut media,
            &mut features,
        );

        //TODO: make those requests transactional
        let created_torrent_request_id =
            sqlx::query_scalar!(
                r#"
            INSERT INTO torrent_requests
            (title_group_id, created_by_id, edition_name,
            release_group, description, languages, container, audio_codec,
            audio_channels, video_codec, features, subtitle_languages, video_resolution,
            audio_bitrate_sampling, source, book_format, video_resolution_other_x, video_resolution_other_y,
            minimum_log_score)
            VALUES ($1, $2, $3, $4, $5, $6::language_enum[], $7, $8::audio_codec_enum[], $9::audio_channels_enum[],
            $10::video_codec_enum[], $11::features_enum[], $12::language_enum[], $13::video_resolution_enum[],
            $14::audio_bitrate_sampling_enum[], $15::source_enum[], $16, $17, $18, $19)
            RETURNING id
                "#,
                torrent_request.title_group_id,
                user_id,
                torrent_request.edition_name,
                torrent_request.release_group,
                torrent_request.description,
                media.languages as _,
                torrent_request.container.as_slice(),
                media.audio_codec as _,
                media.audio_channels as _,
                media.video_codec as _,
                features as _,
                media.subtitle_languages as _,
                media.video_resolution as _,
                media.audio_bitrate_sampling as _,
                torrent_request.source as _,
                book_format as _,
                media.video_resolution_other_x,
                media.video_resolution_other_y,
                media.minimum_log_score
            )
                .fetch_one(&mut *transaction)
                .await
                .map_err(Error::CouldNotCreateTorrentRequest)?;
        transaction.commit().await?;

        torrent_request.initial_vote.torrent_request_id = created_torrent_request_id;

        let _ = self
            .create_torrent_request_vote(&torrent_request.initial_vote, user_id, vote_currencies)
            .await?;

        self.create_subscription_torrent_request_comments(created_torrent_request_id, user_id)
            .await?;

        self.find_torrent_request(created_torrent_request_id).await
    }

    /// returns true if the filler is the uploader of the torrent (which then receives the full bounty)
    /// returns false if the filler is not the uploader of the torrent (which then receives half of the bounty)
    pub async fn fill_torrent_request(
        &self,
        torrent_id: i32,
        torrent_request_id: i64,
        current_user_id: i32,
    ) -> Result<bool> {
        const REQUEST_FILL_UPLOADER_ONLY_GRACE_PERIOD_HOURS: i64 = 1;

        let torrent_upload_info = sqlx::query!(
            r#"
            SELECT
                created_by_id,
                created_at
            FROM torrents
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            torrent_id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::TorrentNotFound)?;

        let mut tx = self.pool.begin().await?;

        // Locking the request makes the checks below reliable: a concurrent fill has to wait for
        // this one to commit and then sees it filled, and new votes can not change the bounty
        let locked_torrent_request = sqlx::query!(
            r#"
            SELECT filled_at
            FROM torrent_requests
            WHERE id = $1
            FOR UPDATE
            "#,
            torrent_request_id
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(Error::TorrentRequestNotFound)?;

        if locked_torrent_request.filled_at.is_some() {
            return Err(Error::TorrentRequestAlreadyFilled);
        }

        // an empty criterion on the request accepts any value
        let does_torrent_match_request = sqlx::query_scalar!(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM torrents t
                JOIN edition_groups eg ON t.edition_group_id = eg.id
                JOIN torrent_requests r ON eg.title_group_id = r.title_group_id
                WHERE t.id = $1
                  AND r.id = $2
                  AND (COALESCE(r.edition_name, '') = '' OR LOWER(r.edition_name) = LOWER(eg.name))
                  AND (r.book_format IS NULL OR r.book_format = eg.book_format)
                  AND (COALESCE(r.release_group, '') = '' OR LOWER(r.release_group) = LOWER(t.release_group))
                  AND (CARDINALITY(r.source) = 0 OR eg.source = ANY(r.source))
                  AND (CARDINALITY(r.container) = 0 OR LOWER(t.container) = ANY(SELECT LOWER(c) FROM UNNEST(r.container) c))
                  AND (CARDINALITY(r.audio_codec) = 0 OR t.audio_codec = ANY(r.audio_codec))
                  AND (CARDINALITY(r.audio_channels) = 0 OR t.audio_channels = ANY(r.audio_channels))
                  AND (CARDINALITY(r.audio_bitrate_sampling) = 0 OR t.audio_bitrate_sampling = ANY(r.audio_bitrate_sampling))
                  AND (CARDINALITY(r.video_codec) = 0 OR t.video_codec = ANY(r.video_codec))
                  AND (CARDINALITY(r.video_resolution) = 0 OR t.video_resolution = ANY(r.video_resolution))
                  AND (r.video_resolution_other_x IS NULL OR r.video_resolution_other_x = t.video_resolution_other_x)
                  AND (r.video_resolution_other_y IS NULL OR r.video_resolution_other_y = t.video_resolution_other_y)
                  AND (CARDINALITY(r.languages) = 0 OR r.languages && t.languages)
                  AND (CARDINALITY(r.subtitle_languages) = 0 OR r.subtitle_languages && t.subtitle_languages)
                  AND (CARDINALITY(r.features) = 0 OR r.features && t.features)
                  AND (r.minimum_log_score IS NULL OR t.log_score >= r.minimum_log_score)
            )
            "#,
            torrent_id,
            torrent_request_id
        )
        .fetch_one(&mut *tx)
        .await?;

        if does_torrent_match_request != Some(true) {
            return Err(Error::TorrentNotMatchingRequest);
        }

        let grace_period_ends_at = torrent_upload_info.created_at
            + Duration::hours(REQUEST_FILL_UPLOADER_ONLY_GRACE_PERIOD_HOURS);

        if current_user_id != torrent_upload_info.created_by_id && Utc::now() < grace_period_ends_at
        {
            return Err(Error::TorrentRequestFillUploaderOnlyWithinFirstHour);
        }

        Self::transfer_fill_bounty_tx(
            &mut tx,
            torrent_request_id,
            torrent_upload_info.created_by_id,
            current_user_id,
            false,
        )
        .await?;

        sqlx::query!(
            r#"
            UPDATE torrent_requests tr
            SET
                filled_by_torrent_id = $1,
                filled_by_user_id = $2,
                filled_at = NOW()
            WHERE
                tr.id = $3
                "#,
            torrent_id,
            current_user_id,
            torrent_request_id
        )
        .execute(&mut *tx)
        .await?;

        // Get the request creator and all distinct voters to notify them
        let recipients: Vec<i32> = sqlx::query_scalar!(
            r#"
            SELECT DISTINCT user_id AS "user_id!"
            FROM (
                SELECT created_by_id AS user_id FROM torrent_requests WHERE id = $1
                UNION
                SELECT created_by_id AS user_id FROM torrent_request_votes WHERE torrent_request_id = $1
            ) AS recipients
            "#,
            torrent_request_id
        )
        .fetch_all(&mut *tx)
        .await?;

        // Send notification messages to all recipients from user id 1
        let message_content = format!(
            "Your [url=/torrent-request/{}]torrent request[/url] has been filled!

            You can see the torrent that filled it [url=/torrent/{}]here[/url]",
            torrent_request_id, torrent_id
        );

        Self::send_batch_messages_tx(
            &mut tx,
            1,
            &recipients,
            "Your torrent request has been filled",
            &message_content,
            true,
        )
        .await?;

        tx.commit().await?;

        Ok(torrent_upload_info.created_by_id == current_user_id)
    }

    /// Pays the request's bounty to the uploader of the filling torrent and to the filler (the full
    /// bounty when they are the same user, half of it each otherwise) and counts the fill for the
    /// filler. With `take_back`, undoes all of that instead, letting the balances go negative.
    /// Returns the ids of the users whose balance changed.
    async fn transfer_fill_bounty_tx(
        tx: &mut PgConnection,
        torrent_request_id: i64,
        torrent_uploader_id: i32,
        filler_id: i32,
        take_back: bool,
    ) -> Result<Vec<i32>> {
        let bounty_summary = sqlx::query!(
            r#"
            SELECT
                COALESCE(SUM(bounty_upload), 0)::BIGINT AS "total_upload!",
                COALESCE(SUM(bounty_bonus_points), 0)::BIGINT AS "total_bonus_points!"
            FROM torrent_request_votes
            WHERE torrent_request_id = $1
            "#,
            torrent_request_id
        )
        .fetch_one(&mut *tx)
        .await?;

        let receiver_ids = if torrent_uploader_id == filler_id {
            vec![filler_id]
        } else {
            vec![torrent_uploader_id, filler_id]
        };
        let receiver_count = receiver_ids.len() as i64;
        let direction = if take_back { -1 } else { 1 };
        let upload_share = direction * bounty_summary.total_upload / receiver_count;
        let bonus_points_share = direction * bounty_summary.total_bonus_points / receiver_count;

        sqlx::query!(
            r#"
            UPDATE users
            SET
                uploaded = uploaded + $3,
                bonus_points = bonus_points + $4,
                requests_filled = requests_filled + CASE WHEN id = $2 THEN $5::BIGINT ELSE 0 END
            WHERE id IN ($1, $2)
            "#,
            torrent_uploader_id,
            filler_id,
            upload_share,
            bonus_points_share,
            direction
        )
        .execute(&mut *tx)
        .await?;

        if bonus_points_share != 0 {
            let title_group_name =
                Self::fetch_title_group_name_for_torrent_request(tx, torrent_request_id).await?;
            let log_action = if take_back {
                BonusPointsLogAction::TorrentRequestUnfillClawback
            } else {
                BonusPointsLogAction::TorrentRequestFillReward
            };
            for &receiver_id in &receiver_ids {
                Self::log_bonus_points_change_tx(
                    tx,
                    receiver_id,
                    log_action,
                    bonus_points_share,
                    Some(&title_group_name),
                    Some(torrent_request_id),
                )
                .await?;
            }
        }

        Ok(receiver_ids)
    }

    /// Undoes the fill of a torrent request: takes the bounty back, records the unfill and
    /// notifies the uploader of the filling torrent and the filler. The request can then be
    /// filled again.
    pub async fn unfill_torrent_request(
        &self,
        torrent_request_id: i64,
        current_user_id: i32,
        reason: &str,
    ) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        // Locking the request makes concurrent fills, unfills and votes wait for this one
        let locked_torrent_request = sqlx::query!(
            r#"
            SELECT
                tr.filled_by_user_id,
                tr.filled_by_torrent_id,
                tr.filled_at,
                t.created_by_id AS "torrent_uploader_id?"
            FROM torrent_requests tr
            LEFT JOIN torrents t ON t.id = tr.filled_by_torrent_id
            WHERE tr.id = $1
            FOR UPDATE OF tr
            "#,
            torrent_request_id
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(Error::TorrentRequestNotFound)?;

        let (Some(filler_id), Some(torrent_id), Some(filled_at), Some(torrent_uploader_id)) = (
            locked_torrent_request.filled_by_user_id,
            locked_torrent_request.filled_by_torrent_id,
            locked_torrent_request.filled_at,
            locked_torrent_request.torrent_uploader_id,
        ) else {
            return Err(Error::TorrentRequestNotFilled);
        };

        let mut recipient_ids = Self::transfer_fill_bounty_tx(
            &mut tx,
            torrent_request_id,
            torrent_uploader_id,
            filler_id,
            true,
        )
        .await?;
        recipient_ids.retain(|&recipient_id| recipient_id != current_user_id);

        sqlx::query!(
            r#"
            INSERT INTO torrent_request_unfills
                (torrent_request_id, unfilled_by_id, reason, filled_by_user_id, filled_by_torrent_id, filled_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
            torrent_request_id,
            current_user_id,
            reason,
            filler_id,
            torrent_id,
            filled_at
        )
        .execute(&mut *tx)
        .await?;

        sqlx::query!(
            r#"
            UPDATE torrent_requests
            SET filled_by_user_id = NULL, filled_by_torrent_id = NULL, filled_at = NULL
            WHERE id = $1
            "#,
            torrent_request_id
        )
        .execute(&mut *tx)
        .await?;

        let message_content = format!(
            "The fill of [url=/torrent-request/{torrent_request_id}]this torrent request[/url] with [url=/torrent/{torrent_id}]this torrent[/url] has been undone, and the bounty you received from it has been taken back.

            Reason: {reason}"
        );

        Self::send_batch_messages_tx(
            &mut tx,
            1,
            &recipient_ids,
            "A torrent request you filled has been unfilled",
            &message_content,
            true,
        )
        .await?;

        tx.commit().await?;

        Ok(())
    }

    /// Deletes the torrent request (as well as its votes and comments), optionally refunding
    /// the bounty to the voters, and notifies every voter except the user doing the deletion.
    pub async fn delete_torrent_request(
        &self,
        torrent_request_id: i64,
        current_user_id: i32,
        deletion_kind: TorrentRequestDeletionKind<'_>,
    ) -> Result<()> {
        let (refund_bounty, deletion_message) = match deletion_kind {
            TorrentRequestDeletionKind::Author => (false, None),
            TorrentRequestDeletionKind::WithPermission {
                refund_bounty,
                message,
            } => (refund_bounty, message),
        };

        let mut tx = self.pool.begin().await?;

        // Locking the request makes the checks below reliable: a concurrent vote creation has to
        // lock the same row (foreign key), and so does a concurrent fill or deletion
        let locked_torrent_request = sqlx::query!(
            r#"
            SELECT filled_at
            FROM torrent_requests
            WHERE id = $1
            FOR UPDATE
            "#,
            torrent_request_id
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(Error::TorrentRequestNotFound)?;

        if locked_torrent_request.filled_at.is_some() {
            return Err(Error::TorrentRequestAlreadyFilled);
        }

        if matches!(deletion_kind, TorrentRequestDeletionKind::Author) {
            let has_votes_from_other_users = sqlx::query_scalar!(
                r#"
                SELECT EXISTS (
                    SELECT 1
                    FROM torrent_request_votes
                    WHERE torrent_request_id = $1 AND created_by_id != $2
                ) AS "has_votes_from_other_users!"
                "#,
                torrent_request_id,
                current_user_id
            )
            .fetch_one(&mut *tx)
            .await?;

            if has_votes_from_other_users {
                return Err(Error::TorrentRequestHasVotesFromOtherUsers);
            }
        }

        let title_group_name =
            Self::fetch_title_group_name_for_torrent_request(&mut tx, torrent_request_id).await?;

        #[derive(Debug)]
        struct VoterBounty {
            created_by_id: i32,
            bounty_bonus_points: i64,
        }

        let voters = query_as!(
            VoterBounty,
            r#"
            SELECT
                created_by_id AS "created_by_id!",
                SUM(bounty_bonus_points)::BIGINT AS "bounty_bonus_points!"
            FROM torrent_request_votes
            WHERE torrent_request_id = $1
            GROUP BY created_by_id
            "#,
            torrent_request_id
        )
        .fetch_all(&mut *tx)
        .await?;

        // The votes don't exist anymore, so the voters lose the associated counter,
        // and get their bounty back when the deletion refunds it
        sqlx::query!(
            r#"
            UPDATE users u
            SET
                requests_voted = GREATEST(u.requests_voted - 1, 0),
                uploaded = u.uploaded + CASE WHEN $2 THEN v.bounty_upload ELSE 0 END,
                bonus_points = u.bonus_points + CASE WHEN $2 THEN v.bounty_bonus_points ELSE 0 END
            FROM (
                SELECT
                    created_by_id,
                    SUM(bounty_upload) AS bounty_upload,
                    SUM(bounty_bonus_points) AS bounty_bonus_points
                FROM torrent_request_votes
                WHERE torrent_request_id = $1
                GROUP BY created_by_id
            ) v
            WHERE u.id = v.created_by_id
            "#,
            torrent_request_id,
            refund_bounty
        )
        .execute(&mut *tx)
        .await?;

        if refund_bounty {
            for voter in &voters {
                if voter.bounty_bonus_points > 0 {
                    Self::log_bonus_points_change_tx(
                        &mut tx,
                        voter.created_by_id,
                        BonusPointsLogAction::TorrentRequestVoteRefund,
                        voter.bounty_bonus_points,
                        Some(&title_group_name),
                        Some(torrent_request_id),
                    )
                    .await?;
                }
            }
        }

        // the comments are deleted along with the request, so their authors lose the associated counter
        sqlx::query!(
            r#"
            UPDATE users u
            SET request_comments = GREATEST(u.request_comments - c.comments_amount, 0)
            FROM (
                SELECT created_by_id, COUNT(*)::INTEGER AS comments_amount
                FROM torrent_request_comments
                WHERE torrent_request_id = $1
                GROUP BY created_by_id
            ) c
            WHERE u.id = c.created_by_id
            "#,
            torrent_request_id
        )
        .execute(&mut *tx)
        .await?;

        let created_by_id = sqlx::query_scalar!(
            r#"
            DELETE FROM torrent_requests
            WHERE id = $1
            RETURNING created_by_id
            "#,
            torrent_request_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(|error| Error::ErrorWhileDeletingTorrentRequest(error.to_string()))?;

        let mut recipients: Vec<i32> = voters.iter().map(|voter| voter.created_by_id).collect();
        if !recipients.contains(&created_by_id) {
            recipients.push(created_by_id);
        }
        recipients.retain(|recipient_id| *recipient_id != current_user_id);

        if !recipients.is_empty() {
            let bounty_information = if refund_bounty {
                "Your bounty has been refunded."
            } else {
                "Your bounty has not been refunded."
            };
            let deletor_message = match deletion_message
                .map(str::trim)
                .filter(|message| !message.is_empty())
            {
                Some(message) => format!(
                    "\n\nMessage from the person who handled the deletion: {}",
                    message
                ),
                None => String::new(),
            };
            let message_content = format!(
                "The torrent request for [b]{}[/b] you voted on has been deleted.\n\n{}{}",
                title_group_name, bounty_information, deletor_message
            );

            Self::send_batch_messages_tx(
                &mut tx,
                1,
                &recipients,
                "A torrent request you voted on has been deleted",
                &message_content,
                true,
            )
            .await?;
        }

        tx.commit().await?;

        Ok(())
    }

    pub async fn find_torrent_request(&self, torrent_request_id: i64) -> Result<TorrentRequest> {
        let torrent_request = sqlx::query_as!(
            TorrentRequest,
            r#"
            SELECT
                id, title_group_id, edition_name, book_format AS "book_format: _", release_group,
                created_at, updated_at, created_by_id, description,
                container, features AS "features!: _",
                (SELECT to_jsonb(m) FROM torrent_request_media_columns m WHERE m.id = torrent_requests.id)
                    AS "media!: TorrentRequestMedia",
                source AS "source!: _",
                filled_by_user_id, filled_by_torrent_id, filled_at
            FROM torrent_requests
            WHERE id = $1
            "#,
            torrent_request_id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::TorrentRequestNotFound)?;

        Ok(torrent_request)
    }
    /// With `subscription`, only the requests whose comments the user subscribed to are returned,
    /// ordered by the subscription query instead of `query`
    pub async fn search_torrent_requests(
        &self,
        query: &crate::models::torrent_request::SearchTorrentRequestsQuery,
        subscription: Option<(i32, &SearchSubscriptionsQuery)>,
    ) -> Result<PaginatedResults<TorrentRequestWithTitleGroupLite>> {
        let page = query.page.unwrap_or(1);
        let page_size = query.page_size.unwrap_or(50);
        let offset = (page - 1).max(0) * page_size;
        let (subscribed_user_id, order_by, order_by_direction) = match subscription {
            Some((user_id, subscription_query)) => (
                Some(user_id),
                subscription_query.order_by_column.to_string(),
                subscription_query.order_by_direction.to_string(),
            ),
            None => (
                None,
                query.order_by.to_string(),
                query.order_by_direction.to_string(),
            ),
        };
        let include_filled = query.include_filled;

        // Get total count
        let total_items = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*)::BIGINT AS "count!"
            FROM torrent_requests tr
            JOIN title_groups tg ON tr.title_group_id = tg.id
            WHERE ($1::TEXT IS NULL OR tg.name ILIKE '%' || $1 || '%' OR EXISTS (SELECT 1 FROM unnest(tg.name_aliases) alias WHERE alias ILIKE '%' || $1 || '%'))
              AND ($2 OR tr.filled_at IS NULL)
              AND ($3::INT IS NULL OR EXISTS (
                  SELECT 1 FROM subscriptions_torrent_request_comments strc
                  WHERE strc.torrent_request_id = tr.id AND strc.user_id = $3
              ))
            "#,
            query.title_group_name,
            include_filled,
            subscribed_user_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(Error::CouldNotSearchForTorrentRequests)?;

        // First, fetch the main torrent request data
        #[derive(Debug)]
        struct TorrentRequestRow {
            // torrent_request fields
            tr_id: i64,
            tr_title_group_id: i32,
            tr_created_at: chrono::DateTime<chrono::Utc>,
            tr_updated_at: chrono::DateTime<chrono::Utc>,
            tr_created_by_id: i32,
            tr_filled_by_user_id: Option<i32>,
            tr_filled_by_torrent_id: Option<i32>,
            tr_filled_at: Option<chrono::DateTime<chrono::Utc>>,
            tr_edition_name: Option<String>,
            tr_book_format: Option<BookFormat>,
            tr_source: Vec<crate::models::edition_group::Source>,
            tr_release_group: Option<String>,
            tr_description: Option<String>,
            tr_container: Vec<String>,
            tr_features: Vec<Features>,
            tr_media: TorrentRequestMedia,
            // created_by user fields
            created_by_id: i32,
            created_by_username: String,
            created_by_warned: bool,
            created_by_banned: bool,
            // filled_by user fields
            filled_by_id: Option<i32>,
            filled_by_username: Option<String>,
            filled_by_warned: Option<bool>,
            filled_by_banned: Option<bool>,
            // title_group fields
            tg_id: i32,
            tg_name: String,
            tg_content_type: crate::models::title_group::ContentType,
            tg_original_release_date: Option<chrono::NaiveDate>,
            tg_original_release_date_only_year_known: bool,
            tg_covers: Vec<String>,
            tg_platform: Option<crate::models::title_group::Platform>,
            // bounty fields
            bounty_upload: i64,
            bounty_bonus_points: i64,
            // votes
            user_votes_amount: i64,
            // series
            series_id: Option<i64>,
            series_name: Option<String>,
            subscribed_at: Option<chrono::DateTime<chrono::Utc>>,
        }

        let rows = sqlx::query_as!(
            TorrentRequestRow,
            r#"
            SELECT
                tr.id AS tr_id,
                tr.title_group_id AS tr_title_group_id,
                tr.created_at AS tr_created_at,
                tr.updated_at AS tr_updated_at,
                tr.created_by_id AS tr_created_by_id,
                tr.filled_by_user_id AS tr_filled_by_user_id,
                tr.filled_by_torrent_id AS tr_filled_by_torrent_id,
                tr.filled_at AS tr_filled_at,
                tr.edition_name AS tr_edition_name,
                tr.book_format AS "tr_book_format: _",
                tr.source AS "tr_source!: _",
                tr.release_group AS tr_release_group,
                tr.description AS tr_description,
                tr.container AS "tr_container!",
                tr.features AS "tr_features!: _",
                (SELECT to_jsonb(m) FROM torrent_request_media_columns m WHERE m.id = tr.id) AS "tr_media!: TorrentRequestMedia",
                u.id AS "created_by_id!",
                u.username AS "created_by_username!",
                u.warned AS "created_by_warned!",
                u.banned AS "created_by_banned!",
                filled_by_user.id AS "filled_by_id?",
                filled_by_user.username AS "filled_by_username?",
                filled_by_user.warned AS "filled_by_warned?",
                filled_by_user.banned AS "filled_by_banned?",
                tg.id AS tg_id,
                tg.name AS tg_name,
                tg.content_type AS "tg_content_type!: _",
                tg.original_release_date AS tg_original_release_date,
                tg.original_release_date_only_year_known AS tg_original_release_date_only_year_known,
                tg.covers AS "tg_covers!",
                tg.platform AS "tg_platform: _",
                COALESCE(
                    (SELECT SUM(trv.bounty_upload)::BIGINT
                     FROM torrent_request_votes trv
                     WHERE trv.torrent_request_id = tr.id),
                    0::BIGINT
                ) AS "bounty_upload!",
                COALESCE(
                    (SELECT SUM(trv.bounty_bonus_points)::BIGINT
                     FROM torrent_request_votes trv
                     WHERE trv.torrent_request_id = tr.id),
                    0::BIGINT
                ) AS "bounty_bonus_points!",
                COALESCE(
                    (SELECT COUNT(DISTINCT trv2.created_by_id)::BIGINT
                     FROM torrent_request_votes trv2
                     WHERE trv2.torrent_request_id = tr.id),
                    0::BIGINT
                ) AS "user_votes_amount!",
                s.id AS "series_id?",
                s.name AS "series_name?",
                strc.created_at AS "subscribed_at?"
            FROM torrent_requests tr
            JOIN title_groups tg ON tr.title_group_id = tg.id
            JOIN users u ON u.id = tr.created_by_id
            LEFT JOIN users filled_by_user ON filled_by_user.id = tr.filled_by_user_id
            LEFT JOIN series s ON s.id = tg.series_id
            LEFT JOIN subscriptions_torrent_request_comments strc ON strc.torrent_request_id = tr.id AND strc.user_id = $7
            WHERE ($1::TEXT IS NULL OR tg.name ILIKE '%' || $1 || '%' OR EXISTS (SELECT 1 FROM unnest(tg.name_aliases) alias WHERE alias ILIKE '%' || $1 || '%'))
              AND ($4 OR tr.filled_at IS NULL)
              AND ($7::INT IS NULL OR strc.id IS NOT NULL)
            ORDER BY
                CASE WHEN $5 = 'name' AND $6 = 'asc' THEN tg.name END ASC,
                CASE WHEN $5 = 'name' AND $6 = 'desc' THEN tg.name END DESC,
                CASE WHEN $5 = 'subscribed_at' AND $6 = 'asc' THEN strc.created_at END ASC,
                CASE WHEN $5 = 'subscribed_at' AND $6 = 'desc' THEN strc.created_at END DESC,
                CASE WHEN $5 = 'upload' AND $6 = 'asc' THEN (SELECT COALESCE(SUM(trv.bounty_upload), 0) FROM torrent_request_votes trv WHERE trv.torrent_request_id = tr.id) END ASC,
                CASE WHEN $5 = 'upload' AND $6 = 'desc' THEN (SELECT COALESCE(SUM(trv.bounty_upload), 0) FROM torrent_request_votes trv WHERE trv.torrent_request_id = tr.id) END DESC,
                CASE WHEN $5 = 'bonus_points' AND $6 = 'asc' THEN (SELECT COALESCE(SUM(trv.bounty_bonus_points), 0) FROM torrent_request_votes trv WHERE trv.torrent_request_id = tr.id) END ASC,
                CASE WHEN $5 = 'bonus_points' AND $6 = 'desc' THEN (SELECT COALESCE(SUM(trv.bounty_bonus_points), 0) FROM torrent_request_votes trv WHERE trv.torrent_request_id = tr.id) END DESC,
                CASE WHEN $5 = 'voters' AND $6 = 'asc' THEN (SELECT COALESCE(COUNT(DISTINCT trv.created_by_id), 0) FROM torrent_request_votes trv WHERE trv.torrent_request_id = tr.id) END ASC,
                CASE WHEN $5 = 'voters' AND $6 = 'desc' THEN (SELECT COALESCE(COUNT(DISTINCT trv.created_by_id), 0) FROM torrent_request_votes trv WHERE trv.torrent_request_id = tr.id) END DESC,
                CASE WHEN $5 = 'created_at' AND $6 = 'asc' THEN tr.created_at END ASC,
                CASE WHEN $5 = 'created_at' AND $6 = 'desc' THEN tr.created_at END DESC,
                CASE WHEN $5 = 'requested_by' AND $6 = 'asc' THEN u.username END ASC,
                CASE WHEN $5 = 'requested_by' AND $6 = 'desc' THEN u.username END DESC,
                CASE WHEN $5 = 'filled_at' AND $6 = 'asc' THEN tr.filled_at END ASC NULLS LAST,
                CASE WHEN $5 = 'filled_at' AND $6 = 'desc' THEN tr.filled_at END DESC NULLS LAST,
                CASE WHEN $5 = 'filled_by' AND $6 = 'asc' THEN filled_by_user.username END ASC NULLS LAST,
                CASE WHEN $5 = 'filled_by' AND $6 = 'desc' THEN filled_by_user.username END DESC NULLS LAST,
                tr.id DESC
            LIMIT $2 OFFSET $3
            "#,
            query.title_group_name,
            page_size,
            offset,
            include_filled,
            order_by,
            order_by_direction,
            subscribed_user_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::CouldNotSearchForTorrentRequests)?;

        // Get title group IDs for affiliated artists query
        let title_group_ids: Vec<i32> = rows.iter().map(|r| r.tg_id).collect();

        // Fetch affiliated artists (similar to torrent search pattern)
        let affiliated_artists = if title_group_ids.is_empty() {
            vec![]
        } else {
            sqlx::query!(
                r#"
                SELECT
                    aa.title_group_id,
                    a.id as artist_id,
                    a.name as artist_name
                FROM affiliated_artists aa
                JOIN artists a ON a.id = aa.artist_id
                WHERE aa.title_group_id = ANY($1)
                "#,
                &title_group_ids
            )
            .fetch_all(&self.pool)
            .await?
        };

        // Group artists by title_group_id
        let mut grouped_artists: HashMap<i32, Vec<AffiliatedArtistLite>> = HashMap::new();
        for row in affiliated_artists {
            grouped_artists
                .entry(row.title_group_id)
                .or_default()
                .push(AffiliatedArtistLite {
                    artist_id: row.artist_id,
                    name: row.artist_name,
                });
        }

        let results = rows
            .into_iter()
            .map(|row| {
                let series = match (row.series_id, row.series_name.clone()) {
                    (Some(id), Some(name)) => Some(crate::models::series::SeriesLite { id, name }),
                    _ => None,
                };

                TorrentRequestWithTitleGroupLite {
                    torrent_request: crate::models::torrent_request::TorrentRequestHierarchyLite {
                        torrent_request: TorrentRequest {
                            id: row.tr_id,
                            title_group_id: row.tr_title_group_id,
                            created_at: row.tr_created_at,
                            updated_at: row.tr_updated_at,
                            created_by_id: row.tr_created_by_id,
                            filled_by_user_id: row.tr_filled_by_user_id,
                            filled_by_torrent_id: row.tr_filled_by_torrent_id,
                            filled_at: row.tr_filled_at,
                            edition_name: row.tr_edition_name,
                            book_format: row.tr_book_format,
                            source: row.tr_source,
                            release_group: row.tr_release_group,
                            description: row.tr_description,
                            container: row.tr_container,
                            features: row.tr_features,
                            media: row.tr_media,
                        },
                        created_by: crate::models::user::UserLite {
                            id: row.created_by_id,
                            username: row.created_by_username,
                            warned: row.created_by_warned,
                            banned: row.created_by_banned,
                        },
                        filled_by: row.filled_by_id.map(|id| crate::models::user::UserLite {
                            id,
                            username: row.filled_by_username.clone().unwrap_or_default(),
                            warned: row.filled_by_warned.unwrap_or(false),
                            banned: row.filled_by_banned.unwrap_or(false),
                        }),
                        bounty: crate::models::torrent_request::TorrentRequestBounty {
                            bonus_points: row.bounty_bonus_points,
                            upload: row.bounty_upload,
                        },
                        user_votes_amount: row.user_votes_amount as i32,
                    },
                    title_group: crate::models::title_group::TitleGroupLite {
                        id: row.tg_id,
                        name: row.tg_name,
                        content_type: row.tg_content_type,
                        original_release_date: row.tg_original_release_date,
                        original_release_date_only_year_known: row
                            .tg_original_release_date_only_year_known,
                        covers: row.tg_covers,
                        edition_groups: vec![],
                        platform: row.tg_platform,
                        series: series.clone(),
                    },
                    affiliated_artists: grouped_artists
                        .get(&row.tg_id)
                        .cloned()
                        .unwrap_or_default(),
                    series,
                    subscribed_at: row.subscribed_at,
                }
            })
            .collect();

        Ok(PaginatedResults {
            results,
            page: page as u32,
            page_size: page_size as u32,
            total_items,
        })
    }

    /// The unfills of the request are only included when `include_unfills` is set
    pub async fn find_torrent_request_hierarchy(
        &self,
        torrent_request_id: i64,
        current_user_id: i32,
        include_unfills: bool,
    ) -> Result<Value> {
        let result = sqlx::query!(
            r#"
        SELECT json_build_object(
                    'torrent_request', (to_jsonb(tr) - ARRAY[
                        'languages', 'subtitle_languages', 'video_codec', 'video_resolution', 'video_resolution_other_x',
                        'video_resolution_other_y', 'audio_codec', 'audio_channels', 'audio_bitrate_sampling',
                        'minimum_log_score'
                    ]) || jsonb_build_object('media', (SELECT to_jsonb(m) FROM torrent_request_media_columns m WHERE m.id = tr.id)),
                    'title_group', tg,
                    'affiliated_artists', COALESCE((
                        SELECT json_agg(
                            json_build_object(
                                'id', aa.id,
                                'title_group_id', aa.title_group_id,
                                'artist_id', aa.artist_id,
                                'roles', aa.roles,
                                'nickname', aa.nickname,
                                'created_at', aa.created_at,
                                'created_by_id', aa.created_by_id,
                                'artist', json_build_object(
                                    'id', a.id,
                                    'name', a.name,
                                    'created_at', a.created_at,
                                    'created_by_id', a.created_by_id,
                                    'description', a.description,
                                    'pictures', a.pictures,
                                    'title_groups_amount', a.title_groups_amount,
                                    'edition_groups_amount', a.edition_groups_amount,
                                    'torrents_amount', a.torrents_amount,
                                    'seeders_amount', a.seeders_amount,
                                    'leechers_amount', a.leechers_amount,
                                    'snatches_amount', a.snatches_amount
                                )
                            )
                        )
                        FROM affiliated_artists aa
                        JOIN artists a ON a.id = aa.artist_id
                        WHERE aa.title_group_id = tg.id
                    ), '[]'::json),
                    'series', COALESCE((
                        SELECT json_build_object('id', s.id, 'name', s.name)
                        FROM series s
                        WHERE s.id = tg.series_id
                    ), '{}'::json),
                    'votes', COALESCE((
                        SELECT json_agg(
                            json_build_object(
                                'id', trv3.id,
                                'torrent_request_id', trv3.torrent_request_id,
                                'created_at', trv3.created_at,
                                'created_by_id', trv3.created_by_id,
                                'created_by', json_build_object(
                                    'id', u.id,
                                    'username', u.username,
                                    'warned', u.warned,
                                    'banned', u.banned
                                ),
                                'bounty_upload', trv3.bounty_upload,
                                'bounty_bonus_points', trv3.bounty_bonus_points
                            )
                            ORDER BY trv3.created_at DESC
                        )
                        FROM torrent_request_votes trv3
                        JOIN users u ON u.id = trv3.created_by_id
                        WHERE trv3.torrent_request_id = tr.id
                    ), '[]'::json),
                    'comments', COALESCE((
                        SELECT json_agg(
                            json_build_object(
                                'id', trc.id,
                                'torrent_request_id', trc.torrent_request_id,
                                'created_by_id', trc.created_by_id,
                                'created_by', json_build_object(
                                    'id', u2.id,
                                    'username', u2.username,
                                    'class_name', u2.class_name,
                                    'custom_title', u2.custom_title,
                                    'warned', u2.warned,
                                    'banned', u2.banned,
                                    'avatar', u2.avatar
                                ),
                                'content', trc.content,
                                'created_at', trc.created_at,
                                'updated_at', trc.updated_at
                            )
                            ORDER BY trc.created_at ASC
                        )
                        FROM torrent_request_comments trc
                        JOIN users u2 ON u2.id = trc.created_by_id
                        WHERE trc.torrent_request_id = tr.id
                    ), '[]'::json),
                    'filled_by_user', (
                        SELECT json_build_object(
                            'id', u3.id,
                            'username', u3.username,
                            'warned', u3.warned,
                            'banned', u3.banned
                        )
                        FROM users u3
                        WHERE u3.id = tr.filled_by_user_id
                    ),
                    'is_subscribed_to_comments', EXISTS(
                        SELECT 1
                        FROM subscriptions_torrent_request_comments strc
                        WHERE strc.torrent_request_id = tr.id
                        AND strc.user_id = $2
                    ),
                    'unfills', COALESCE((
                        SELECT json_agg(
                            json_build_object(
                                'id', tru.id,
                                'unfilled_by', json_build_object(
                                    'id', unfiller.id,
                                    'username', unfiller.username,
                                    'warned', unfiller.warned,
                                    'banned', unfiller.banned
                                ),
                                'unfilled_at', tru.unfilled_at,
                                'reason', tru.reason,
                                'filled_by_user', json_build_object(
                                    'id', filler.id,
                                    'username', filler.username,
                                    'warned', filler.warned,
                                    'banned', filler.banned
                                ),
                                'filled_by_torrent_id', tru.filled_by_torrent_id,
                                'filled_at', tru.filled_at
                            )
                            ORDER BY tru.unfilled_at DESC
                        )
                        FROM torrent_request_unfills tru
                        JOIN users unfiller ON unfiller.id = tru.unfilled_by_id
                        JOIN users filler ON filler.id = tru.filled_by_user_id
                        WHERE tru.torrent_request_id = tr.id
                        AND $3
                    ), '[]'::json)
                ) as "data!"
                FROM torrent_requests tr
                JOIN title_groups tg ON tr.title_group_id = tg.id
                WHERE tr.id = $1
        "#,
            torrent_request_id,
            current_user_id,
            include_unfills
        )
        .fetch_one(&self.pool)
        .await
        .map_err(Error::CouldNotFindTheTorrentRequest)?;

        let mut data = result.data;
        if let Some(media) = data.pointer_mut("/torrent_request/media") {
            build_from_json_columns::<TorrentRequestMediaColumns, TorrentRequestMedia>(media)?;
        }
        Ok(data)
    }

    pub async fn update_torrent_request(
        &self,
        edited_torrent_request: &EditedTorrentRequest,
        torrent_request_id: i64,
    ) -> Result<TorrentRequest> {
        let mut transaction = self.pool.begin().await?;
        let content_type = Self::find_title_group_content_type(
            &mut *transaction,
            edited_torrent_request.title_group_id,
        )
        .await?;
        require_book_format(&content_type, edited_torrent_request.book_format)?;
        let mut book_format = edited_torrent_request.book_format;
        let mut media = edited_torrent_request.media.clone();
        let mut features = edited_torrent_request.features.clone();
        clear_torrent_request_attributes_of_other_media_kinds(
            &content_type,
            &mut book_format,
            &mut media,
            &mut features,
        );

        sqlx::query!(
            r#"
            UPDATE torrent_requests
            SET
                title_group_id = $2,
                edition_name = $3,
                release_group = $4,
                description = $5,
                languages = $6,
                container = $7,
                audio_codec = $8,
                audio_channels = $9,
                video_codec = $10,
                features = $11,
                subtitle_languages = $12,
                video_resolution = $13,
                audio_bitrate_sampling = $14,
                source = $15,
                book_format = $16,
                video_resolution_other_x = $17,
                video_resolution_other_y = $18,
                minimum_log_score = $19,
                updated_at = NOW()
            WHERE id = $1
            -- the bounty was voted for this title group, so it can not be redirected to another one
            AND (
                title_group_id = $2
                OR (
                    filled_at IS NULL
                    AND NOT EXISTS (
                        SELECT 1 FROM torrent_request_votes
                        WHERE torrent_request_id = $1 AND created_by_id != torrent_requests.created_by_id
                    )
                )
            )
            RETURNING id
            "#,
            torrent_request_id,
            edited_torrent_request.title_group_id,
            edited_torrent_request.edition_name,
            edited_torrent_request.release_group,
            edited_torrent_request.description,
            media.languages as _,
            &edited_torrent_request.container,
            media.audio_codec as _,
            media.audio_channels as _,
            media.video_codec as _,
            features as _,
            media.subtitle_languages as _,
            media.video_resolution as _,
            media.audio_bitrate_sampling as _,
            edited_torrent_request.source as _,
            book_format as _,
            media.video_resolution_other_x,
            media.video_resolution_other_y,
            media.minimum_log_score,
        )
        .fetch_optional(&mut *transaction)
        .await
        .map_err(|e| Error::ErrorWhileUpdatingTorrentRequest(e.to_string()))?
        .ok_or(Error::TorrentRequestTitleGroupLocked)?;
        transaction.commit().await?;

        self.find_torrent_request(torrent_request_id).await
    }

    /// Clears the attributes of the torrent requests of a title group that don't exist for its
    /// content type anymore
    pub(crate) async fn clear_torrent_request_attributes_of_other_content_types(
        connection: &mut PgConnection,
        title_group_id: i32,
    ) -> Result<()> {
        let torrent_requests = sqlx::query!(
            r#"
            SELECT
                tr.id,
                to_jsonb(m) AS "media_columns!: Json<TorrentRequestMediaColumns>",
                tr.features AS "features: Vec<Features>"
            FROM torrent_requests tr
            JOIN torrent_request_media_columns m ON m.id = tr.id
            WHERE tr.title_group_id = $1
            "#,
            title_group_id
        )
        .fetch_all(&mut *connection)
        .await?;

        for torrent_request in torrent_requests {
            let TorrentRequestMediaColumns {
                content_type,
                mut book_format,
                attributes: mut media,
            } = torrent_request.media_columns.0;
            let mut features = torrent_request.features;
            clear_torrent_request_attributes_of_other_media_kinds(
                &content_type,
                &mut book_format,
                &mut media,
                &mut features,
            );
            sqlx::query!(
                r#"
                UPDATE torrent_requests
                SET
                    book_format = $2,
                    languages = $3,
                    subtitle_languages = $4,
                    video_codec = $5,
                    video_resolution = $6,
                    video_resolution_other_x = $7,
                    video_resolution_other_y = $8,
                    audio_codec = $9,
                    audio_channels = $10,
                    audio_bitrate_sampling = $11,
                    features = $12,
                    minimum_log_score = $13
                WHERE id = $1
                "#,
                torrent_request.id,
                book_format as _,
                media.languages as _,
                media.subtitle_languages as _,
                media.video_codec as _,
                media.video_resolution as _,
                media.video_resolution_other_x,
                media.video_resolution_other_y,
                media.audio_codec as _,
                media.audio_channels as _,
                media.audio_bitrate_sampling as _,
                features as _,
                media.minimum_log_score
            )
            .execute(&mut *connection)
            .await?;
        }

        Ok(())
    }
}
