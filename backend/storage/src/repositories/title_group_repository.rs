use crate::{
    connection_pool::ConnectionPool,
    models::{
        artist::{AffiliatedArtistHierarchy, Artist, ArtistRole},
        common::build_from_json_columns,
        edition_group::{
            BookFormat, EditionGroup, EditionGroupDetails, EditionGroupDetailsColumns,
            EditionGroupHierarchy, Source,
        },
        entity::{AffiliatedEntityHierarchy, Entity, EntityRole},
        series::SeriesLite,
        title_group::{
            ContentType, EditedTitleGroup, MasterGroupEntry, Platform, SimilarTitleGroupLite,
            SimilarTitleGroupsLink, TitleGroup, TitleGroupAndAssociatedData, TitleGroupCategory,
            TitleGroupHierarchyLite, UserCreatedTitleGroup,
        },
        title_group_comment::TitleGroupCommentHierarchy,
        title_group_tag::UserCreatedTitleGroupTag,
        torrent::{
            Extras, Features, Language, LogChecksum, LogDeduction, PeerStatus, TorrentHierarchy,
            TorrentMedia,
        },
        torrent_report::TorrentReport,
        torrent_request::{
            TorrentRequest, TorrentRequestBounty, TorrentRequestHierarchyLite, TorrentRequestMedia,
        },
        user::{UserLite, UserLiteAvatar, UserPermission},
    },
};
use arcadia_common::error::{Error, Result};
use chrono::{DateTime, Local, Utc};
use serde_json::Value;
use sqlx::{PgConnection, PgExecutor, types::Json};
use std::collections::HashMap;

impl ConnectionPool {
    pub async fn create_title_group(
        &self,
        title_group_form: &UserCreatedTitleGroup,
        user_id: i32,
    ) -> Result<TitleGroup> {
        let created_title_group_id: i32 = sqlx::query_scalar!(
            r#"
            INSERT INTO title_groups (
                master_group_id,
                name,
                name_aliases,
                created_by_id,
                description,
                original_language,
                country_from,
                covers,
                external_links,
                trailers,
                category,
                content_type,
                original_release_date,
                original_release_date_only_year_known,
                tagline,
                platform,
                screenshots,
                series_id
            )
            VALUES (
                $1, $2, $3, $4, $5, $6::language_enum,
                $7, $8, $9, $10, $11::title_group_category_enum,
                $12::content_type_enum, $13, $14, $15, $16, $17, $18
            )
            RETURNING id
            "#,
            title_group_form
                .master_group_id
                .filter(|_| title_group_form.content_type == ContentType::Software),
            &title_group_form.name,
            &title_group_form.name_aliases,
            user_id,
            &title_group_form.description,
            title_group_form.original_language.clone() as Option<Language>,
            title_group_form.country_from,
            &title_group_form.covers,
            &title_group_form.external_links,
            &title_group_form.trailers,
            title_group_form.category.clone() as Option<TitleGroupCategory>,
            title_group_form.content_type.clone() as ContentType,
            title_group_form.original_release_date,
            title_group_form.original_release_date_only_year_known,
            title_group_form.tagline,
            title_group_form.platform.clone() as Option<Platform>,
            &title_group_form.screenshots,
            title_group_form.series_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(Error::CouldNotCreateTitleGroup)?;

        // Increment user's title_groups counter
        sqlx::query!(
            r#"
            UPDATE users
            SET title_groups = title_groups + 1
            WHERE id = $1
            "#,
            user_id
        )
        .execute(&self.pool)
        .await?;

        // ensure tags exist
        let mut tag_ids = Vec::new();
        for tag_name in title_group_form.tags.iter() {
            let tag = Self::create_title_group_tag(
                self,
                &UserCreatedTitleGroupTag {
                    name: tag_name.clone(),
                },
                user_id,
            )
            .await?;
            tag_ids.push(tag.id);
        }

        // apply tags to title group
        for tag_id in tag_ids {
            Self::apply_tag_to_title_group(self, created_title_group_id, tag_id, user_id).await?;
        }

        let created_title_group = Self::find_title_group(self, created_title_group_id).await?;

        Ok(created_title_group)
    }

    pub async fn find_title_group_hierarchy(
        &self,
        title_group_id: i32,
        user_id: i32,
    ) -> Result<TitleGroupAndAssociatedData> {
        let title_group = self.find_title_group(title_group_id).await?;

        let (
            edition_group_rows,
            torrent_rows,
            report_rows,
            affiliated_artist_rows,
            affiliated_entity_rows,
            comment_rows,
            torrent_request_rows,
            series,
            subscriptions,
            master_group_entries,
            active_peer_rows,
            torrent_activity_rows,
        ) = tokio::try_join!(
            // Edition groups
            sqlx::query_as!(
                EditionGroup,
                r#"
                SELECT
                    id, title_group_id, name, release_date, release_date_only_year_known,
                    created_at, updated_at, created_by_id, description, distributor,
                    covers, external_links, source AS "source: Source",
                    (SELECT to_jsonb(c) FROM edition_group_details_columns c WHERE c.id = edition_groups.id)
                        AS "details!: EditionGroupDetails"
                FROM edition_groups
                WHERE title_group_id = $1
                ORDER BY release_date
                "#,
                title_group_id
            )
            .fetch_all(&self.pool),
            // Torrents with user info
            sqlx::query!(
                r#"
                SELECT
                    t.id, t.upload_factor, t.download_factor, t.seeders, t.leechers,
                    t.times_completed, t.grabbed, t.edition_group_id,
                    t.created_at, t.updated_at, t.created_by_id,
                    t.extras AS "extras: Vec<Extras>",
                    t.release_name, t.release_group, t.description,
                    t.file_amount_per_type, t.uploaded_as_anonymous, t.file_list,
                    t.mediainfo, t.logs, t.log_score, t.log_checksum AS "log_checksum: LogChecksum", t.log_deductions AS "log_deductions: Vec<LogDeduction>", t.trumpable, t.staff_checked,
                    t.container, t.size,
                    t.features AS "features: Vec<Features>",
                    (SELECT to_jsonb(m) FROM torrent_media_columns m WHERE m.id = t.id) AS "media!: TorrentMedia",
                    t.extra_text, t.bonus_points_snatch_cost, t.upload_method,
                    CASE WHEN t.seeders = 0
                         THEN (SELECT MAX(ta.last_seen_seeding_at)
                               FROM torrent_activities ta WHERE ta.torrent_id = t.id)
                    END AS "last_seeded_at?",
                    CASE WHEN t.seeders = 0
                         THEN (SELECT MAX(nrr.created_at)
                               FROM notifications_reseed_requests nrr
                               WHERE nrr.torrent_id = t.id AND nrr.requested_by_id = $2)
                    END AS "reseed_request_sent_at?",
                    u.id AS "user_id?", u.username AS "user_username?",
                    u.warned AS "user_warned?", u.banned AS "user_banned?"
                FROM torrents t
                LEFT JOIN users u ON u.id = t.created_by_id
                WHERE t.edition_group_id IN (SELECT id FROM edition_groups WHERE title_group_id = $1)
                  AND t.deleted_at IS NULL
                ORDER BY t.size DESC
                "#,
                title_group_id,
                user_id
            )
            .fetch_all(&self.pool),
            // Torrent reports
            sqlx::query_as!(
                TorrentReport,
                r#"
                SELECT tr.id, tr.reported_at, tr.reported_torrent_id, tr.description,
                    json_build_object('id', u.id, 'username', u.username, 'warned', u.warned, 'banned', u.banned) AS "reported_by!: Json<UserLite>"
                FROM torrent_reports tr
                JOIN users u ON u.id = tr.reported_by_id
                WHERE tr.reported_torrent_id IN (
                    SELECT t.id FROM torrents t
                    JOIN edition_groups eg ON eg.id = t.edition_group_id
                    WHERE eg.title_group_id = $1 AND t.deleted_at IS NULL
                )
                "#,
                title_group_id
            )
            .fetch_all(&self.pool),
            // Affiliated artists with artist data
            sqlx::query!(
                r#"
                SELECT
                    aa.id, aa.title_group_id, aa.artist_id,
                    aa.roles AS "roles: Vec<ArtistRole>",
                    aa.nickname, aa.created_at, aa.created_by_id,
                    a.id AS a_id, a.name AS a_name, a.aliases AS a_aliases,
                    a.created_at AS a_created_at,
                    a.created_by_id AS a_created_by_id, a.description AS a_description,
                    a.pictures AS a_pictures, a.external_links AS a_external_links,
                    a.title_groups_amount AS a_title_groups_amount,
                    a.edition_groups_amount AS a_edition_groups_amount,
                    a.torrents_amount AS a_torrents_amount,
                    a.seeders_amount AS a_seeders_amount,
                    a.leechers_amount AS a_leechers_amount,
                    a.snatches_amount AS a_snatches_amount,
                    a.total_size AS a_total_size
                FROM affiliated_artists aa
                JOIN artists a ON a.id = aa.artist_id
                WHERE aa.title_group_id = $1
                "#,
                title_group_id
            )
            .fetch_all(&self.pool),
            // Affiliated entities with entity data
            sqlx::query!(
                r#"
                SELECT
                    ae.id, ae.title_group_id, ae.entity_id, ae.created_by_id, ae.created_at,
                    ae.roles AS "roles: Vec<EntityRole>",
                    e.id AS e_id, e.name AS e_name, e.created_at AS e_created_at,
                    e.created_by_id AS e_created_by_id, e.description AS e_description,
                    e.pictures AS e_pictures
                FROM affiliated_entities ae
                JOIN entities e ON e.id = ae.entity_id
                WHERE ae.title_group_id = $1
                "#,
                title_group_id
            )
            .fetch_all(&self.pool),
            // Comments with user data
            sqlx::query!(
                r#"
                SELECT
                    c.id, c.content, c.created_at, c.updated_at, c.created_by_id,
                    c.title_group_id, c.locked, c.refers_to_torrent_id, c.answers_to_comment_id,
                    u.id AS "u_id!", u.username AS "u_username!", u.class_name AS "u_class_name!",
                    u.banned AS "u_banned!", u.avatar AS "u_avatar?", u.warned AS "u_warned!",
                    u.custom_title AS "u_custom_title?",
                    r.rating AS "author_rating?"
                FROM title_group_comments c
                JOIN users u ON u.id = c.created_by_id
                LEFT JOIN title_group_ratings r ON r.title_group_id = c.title_group_id AND r.user_id = c.created_by_id
                WHERE c.title_group_id = $1
                ORDER BY c.created_at
                "#,
                title_group_id
            )
            .fetch_all(&self.pool),
            // Torrent requests with bounty and user data
            sqlx::query!(
                r#"
                SELECT
                    tr.id, tr.title_group_id, tr.created_at, tr.updated_at, tr.created_by_id,
                    tr.filled_by_user_id, tr.filled_by_torrent_id, tr.filled_at,
                    tr.edition_name,
                    tr.book_format AS "book_format: BookFormat",
                    tr.source AS "source: Vec<Source>",
                    tr.release_group, tr.description,
                    tr.container,
                    tr.features AS "features: Vec<Features>",
                    (SELECT to_jsonb(m) FROM torrent_request_media_columns m WHERE m.id = tr.id)
                        AS "media!: TorrentRequestMedia",
                    u.id AS "u_id!", u.username AS "u_username!",
                    u.warned AS "u_warned!", u.banned AS "u_banned!",
                    fu.id AS "fu_id?", fu.username AS "fu_username?",
                    fu.warned AS "fu_warned?", fu.banned AS "fu_banned?",
                    COALESCE(SUM(trv.bounty_upload), 0)::BIGINT AS "total_upload_bounty!: i64",
                    COALESCE(SUM(trv.bounty_bonus_points), 0)::BIGINT AS "total_bonus_bounty!: i64",
                    COUNT(DISTINCT trv.created_by_id) AS "user_votes_amount!"
                FROM torrent_requests tr
                LEFT JOIN torrent_request_votes trv ON tr.id = trv.torrent_request_id
                JOIN users u ON u.id = tr.created_by_id
                LEFT JOIN users fu ON fu.id = tr.filled_by_user_id
                WHERE tr.title_group_id = $1
                GROUP BY tr.id, u.id, u.username, u.warned, u.banned,
                         fu.id, fu.username, fu.warned, fu.banned
                ORDER BY tr.id
                "#,
                title_group_id
            )
            .fetch_all(&self.pool),
            // Series
            async {
                match title_group.series_id {
                    Some(series_id) => sqlx::query_as!(
                        SeriesLite,
                        r#"SELECT id, name FROM series WHERE id = $1"#,
                        series_id
                    )
                    .fetch_optional(&self.pool)
                    .await,
                    None => Ok(None),
                }
            },
            // Subscriptions
            sqlx::query!(
                r#"
                SELECT
                    EXISTS(
                        SELECT 1 FROM subscriptions_title_group_torrents
                        WHERE title_group_id = $1 AND user_id = $2
                    ) AS "is_subscribed_to_torrents!",
                    EXISTS(
                        SELECT 1 FROM subscriptions_title_group_comments
                        WHERE title_group_id = $1 AND user_id = $2
                    ) AS "is_subscribed_to_comments!",
                    (
                        SELECT id FROM title_group_bookmarks
                        WHERE title_group_id = $1 AND user_id = $2
                        LIMIT 1
                    ) AS bookmark_id
                "#,
                title_group_id,
                user_id
            )
            .fetch_one(&self.pool),
            // Same master group entries
            async {
                match title_group.master_group_id {
                    Some(master_group_id) => sqlx::query_as!(
                        MasterGroupEntry,
                        r#"
                        SELECT
                            id, name,
                            content_type AS "content_type: ContentType",
                            platform AS "platform: Platform"
                        FROM title_groups
                        WHERE master_group_id = $1 AND id != $2
                        ORDER BY platform, id
                        "#,
                        master_group_id,
                        title_group_id
                    )
                    .fetch_all(&self.pool)
                    .await,
                    None => Ok(vec![]),
                }
            },
            // Active peers for the current user on this title group's torrents
            sqlx::query!(
                r#"
                SELECT p.torrent_id, p.seeder
                FROM peers p
                WHERE p.user_id = $2 AND p.active = true
                AND p.torrent_id IN (
                    SELECT t.id FROM torrents t
                    JOIN edition_groups eg ON eg.id = t.edition_group_id
                    WHERE eg.title_group_id = $1 AND t.deleted_at IS NULL
                )
                "#,
                title_group_id,
                user_id
            )
            .fetch_all(&self.pool),
            // Torrent activities for the current user on this title group's torrents
            sqlx::query!(
                r#"
                SELECT
                    ta.torrent_id,
                    ta.completed_at IS NOT NULL AS "completed!",
                    ta.grabbed_at IS NOT NULL AS "grabbed!"
                FROM torrent_activities ta
                WHERE ta.user_id = $2
                AND ta.torrent_id IN (
                    SELECT t.id FROM torrents t
                    JOIN edition_groups eg ON eg.id = t.edition_group_id
                    WHERE eg.title_group_id = $1 AND t.deleted_at IS NULL
                )
                "#,
                title_group_id,
                user_id
            )
            .fetch_all(&self.pool),
        )?;

        // Group reports by torrent_id
        let mut reports_by_torrent: HashMap<i32, Vec<TorrentReport>> =
            HashMap::with_capacity(report_rows.len());
        for report in report_rows {
            reports_by_torrent
                .entry(report.reported_torrent_id)
                .or_default()
                .push(report);
        }

        // Build peer status lookup from batch queries
        let mut active_peers_by_torrent: HashMap<i32, bool> =
            HashMap::with_capacity(active_peer_rows.len());
        for row in &active_peer_rows {
            let entry = active_peers_by_torrent.entry(row.torrent_id);
            // Prefer seeder=true if multiple peer entries exist
            entry
                .and_modify(|seeder| {
                    if row.seeder {
                        *seeder = true;
                    }
                })
                .or_insert(row.seeder);
        }

        let mut activities_by_torrent: HashMap<i32, (bool, bool)> =
            HashMap::with_capacity(torrent_activity_rows.len());
        for row in torrent_activity_rows {
            activities_by_torrent.insert(row.torrent_id, (row.completed, row.grabbed));
        }

        // Build TorrentHierarchy rows grouped by edition_group_id
        let mut torrents_by_edition_group: HashMap<i32, Vec<TorrentHierarchy>> =
            HashMap::with_capacity(torrent_rows.len());
        for row in torrent_rows {
            let is_anonymous = row.uploaded_as_anonymous;
            let is_own_upload = row.created_by_id == user_id;

            let (created_by_id, created_by) = if is_anonymous && !is_own_upload {
                (None, None)
            } else {
                (
                    Some(row.created_by_id),
                    row.user_id.map(|id| UserLite {
                        id,
                        username: row.user_username.unwrap_or_default(),
                        warned: row.user_warned.unwrap_or_default(),
                        banned: row.user_banned.unwrap_or_default(),
                    }),
                )
            };

            let torrent = TorrentHierarchy {
                id: row.id,
                upload_factor: row.upload_factor,
                download_factor: row.download_factor,
                seeders: row.seeders,
                leechers: row.leechers,
                last_seeded_at: row.last_seeded_at.map(|d| d.with_timezone(&Local)),
                reseed_request_sent_at: row.reseed_request_sent_at.map(|d| d.with_timezone(&Local)),
                times_completed: row.times_completed,
                grabbed: row.grabbed,
                edition_group_id: row.edition_group_id,
                created_at: row.created_at.with_timezone(&Local),
                updated_at: row.updated_at.with_timezone(&Local),
                created_by_id,
                created_by,
                extras: row.extras.unwrap_or_default(),
                release_name: Some(row.release_name),
                release_group: row.release_group,
                description: row.description,
                file_amount_per_type: row.file_amount_per_type.into(),
                uploaded_as_anonymous: row.uploaded_as_anonymous,
                file_list: row.file_list.into(),
                mediainfo: row.mediainfo,
                logs: row.logs,
                log_score: row.log_score,
                log_checksum: row.log_checksum,
                log_deductions: row.log_deductions,
                trumpable: row.trumpable,
                staff_checked: row.staff_checked,
                container: row.container,
                size: row.size,
                features: row.features,
                media: row.media,
                extra_text: row.extra_text,
                reports: reports_by_torrent.remove(&row.id).unwrap_or_default(),
                peer_status: if let Some(&is_seeder) = active_peers_by_torrent.get(&row.id) {
                    if is_seeder {
                        Some(PeerStatus::Seeding)
                    } else {
                        Some(PeerStatus::Leeching)
                    }
                } else if let Some(&(completed, grabbed)) = activities_by_torrent.get(&row.id) {
                    if completed {
                        Some(PeerStatus::Snatched)
                    } else if grabbed {
                        Some(PeerStatus::Grabbed)
                    } else {
                        None
                    }
                } else {
                    None
                },
                bonus_points_snatch_cost: row.bonus_points_snatch_cost,
                upload_method: row.upload_method,
            };

            torrents_by_edition_group
                .entry(row.edition_group_id)
                .or_default()
                .push(torrent);
        }

        // Build edition group hierarchy
        let edition_groups: Vec<EditionGroupHierarchy> = edition_group_rows
            .into_iter()
            .map(|eg| EditionGroupHierarchy {
                id: eg.id,
                title_group_id: eg.title_group_id,
                name: eg.name,
                release_date: eg.release_date,
                release_date_only_year_known: eg.release_date_only_year_known,
                created_at: eg.created_at,
                updated_at: eg.updated_at,
                created_by_id: eg.created_by_id,
                description: eg.description,
                distributor: eg.distributor,
                covers: eg.covers,
                external_links: eg.external_links,
                source: eg.source,
                details: eg.details,
                torrents: torrents_by_edition_group.remove(&eg.id).unwrap_or_default(),
            })
            .collect();

        // Build affiliated artists
        let affiliated_artists: Vec<AffiliatedArtistHierarchy> = affiliated_artist_rows
            .into_iter()
            .map(|row| AffiliatedArtistHierarchy {
                id: row.id,
                title_group_id: row.title_group_id,
                artist_id: row.artist_id,
                roles: row.roles,
                nickname: row.nickname,
                created_at: row.created_at,
                created_by_id: row.created_by_id,
                artist: Artist {
                    id: row.a_id,
                    name: row.a_name,
                    aliases: row.a_aliases,
                    created_at: row.a_created_at,
                    created_by_id: row.a_created_by_id,
                    description: row.a_description,
                    pictures: row.a_pictures,
                    external_links: row.a_external_links,
                    title_groups_amount: row.a_title_groups_amount,
                    edition_groups_amount: row.a_edition_groups_amount,
                    torrents_amount: row.a_torrents_amount,
                    seeders_amount: row.a_seeders_amount,
                    leechers_amount: row.a_leechers_amount,
                    snatches_amount: row.a_snatches_amount,
                    total_size: row.a_total_size,
                },
            })
            .collect();

        // Build affiliated entities
        let affiliated_entities: Vec<AffiliatedEntityHierarchy> = affiliated_entity_rows
            .into_iter()
            .map(|row| AffiliatedEntityHierarchy {
                id: row.id,
                title_group_id: row.title_group_id,
                entity_id: row.entity_id,
                created_by_id: row.created_by_id,
                created_at: row.created_at.with_timezone(&Local),
                roles: row.roles,
                entity: Entity {
                    id: row.e_id,
                    name: row.e_name,
                    created_at: row.e_created_at.with_timezone(&Local),
                    created_by_id: row.e_created_by_id,
                    description: row.e_description,
                    pictures: row.e_pictures,
                },
            })
            .collect();

        // Build comments
        let title_group_comments: Vec<TitleGroupCommentHierarchy> = comment_rows
            .into_iter()
            .map(|row| TitleGroupCommentHierarchy {
                id: row.id,
                content: row.content,
                created_at: row.created_at.with_timezone(&Local),
                updated_at: row.updated_at.with_timezone(&Local),
                created_by_id: row.created_by_id,
                title_group_id: row.title_group_id,
                locked: row.locked,
                refers_to_torrent_id: row.refers_to_torrent_id,
                answers_to_comment_id: row.answers_to_comment_id,
                created_by: UserLiteAvatar {
                    id: row.u_id,
                    username: row.u_username,
                    class_name: row.u_class_name,
                    banned: row.u_banned,
                    avatar: row.u_avatar,
                    warned: row.u_warned,
                    custom_title: row.u_custom_title,
                },
                author_rating: row.author_rating,
            })
            .collect();

        // Build torrent requests
        let torrent_requests: Vec<TorrentRequestHierarchyLite> = torrent_request_rows
            .into_iter()
            .map(|row| TorrentRequestHierarchyLite {
                torrent_request: TorrentRequest {
                    id: row.id,
                    title_group_id: row.title_group_id,
                    created_at: row.created_at,
                    updated_at: row.updated_at,
                    created_by_id: row.created_by_id,
                    filled_by_user_id: row.filled_by_user_id,
                    filled_by_torrent_id: row.filled_by_torrent_id,
                    filled_at: row.filled_at,
                    edition_name: row.edition_name,
                    book_format: row.book_format,
                    source: row.source,
                    release_group: row.release_group,
                    description: row.description,
                    container: row.container,
                    features: row.features,
                    media: row.media,
                },
                created_by: UserLite {
                    id: row.u_id,
                    username: row.u_username,
                    warned: row.u_warned,
                    banned: row.u_banned,
                },
                filled_by: row.fu_id.map(|id| UserLite {
                    id,
                    username: row.fu_username.unwrap_or_default(),
                    warned: row.fu_warned.unwrap_or_default(),
                    banned: row.fu_banned.unwrap_or_default(),
                }),
                user_votes_amount: row.user_votes_amount as i32,
                bounty: TorrentRequestBounty {
                    upload: row.total_upload_bounty,
                    bonus_points: row.total_bonus_bounty,
                },
            })
            .collect();

        let (related_threads, similar_title_groups, own_rating, collages, master_group) = tokio::try_join!(
            self.find_related_forum_threads_for_title_group(title_group_id, user_id),
            self.find_similar_title_groups(title_group_id),
            self.find_user_title_group_rating(user_id, title_group_id),
            self.find_title_group_collages(title_group_id, None),
            async {
                match title_group.master_group_id {
                    Some(master_group_id) => {
                        self.find_master_group(master_group_id).await.map(Some)
                    }
                    None => Ok(None),
                }
            },
        )?;

        Ok(TitleGroupAndAssociatedData {
            title_group,
            edition_groups,
            series,
            affiliated_artists,
            affiliated_entities,
            title_group_comments,
            torrent_requests,
            is_subscribed_to_torrents: subscriptions.is_subscribed_to_torrents,
            is_subscribed_to_comments: subscriptions.is_subscribed_to_comments,
            bookmark_id: subscriptions.bookmark_id,
            own_rating,
            master_group,
            in_same_master_group: master_group_entries,
            collages,
            related_threads,
            similar_title_groups,
        })
    }

    pub async fn find_similar_title_groups(
        &self,
        title_group_id: i32,
    ) -> Result<Vec<SimilarTitleGroupLite>> {
        let similar_title_groups = sqlx::query_as!(
            SimilarTitleGroupLite,
            r#"
            SELECT
                other.id,
                other.name,
                other.original_release_date,
                other.covers[1] AS cover,
                stg.note
            FROM similar_title_groups stg
            JOIN title_groups other ON other.id = CASE
                WHEN stg.group_1_id = $1 THEN stg.group_2_id
                ELSE stg.group_1_id
            END
            WHERE stg.group_1_id = $1 OR stg.group_2_id = $1
            ORDER BY other.name
            "#,
            title_group_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(similar_title_groups)
    }

    pub async fn link_similar_title_groups(
        &self,
        link: &SimilarTitleGroupsLink,
        current_user_id: i32,
    ) -> Result<()> {
        let (group_1_id, group_2_id) = if link.group_1 < link.group_2 {
            (link.group_1, link.group_2)
        } else {
            (link.group_2, link.group_1)
        };

        sqlx::query!(
            r#"
            INSERT INTO similar_title_groups (group_1_id, group_2_id, note, created_by_id)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT DO NOTHING
            "#,
            group_1_id,
            group_2_id,
            link.note,
            current_user_id,
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotLinkSimilarTitleGroups)?;

        Ok(())
    }

    pub async fn unlink_similar_title_groups(&self, link: &SimilarTitleGroupsLink) -> Result<()> {
        let (group_1_id, group_2_id) = if link.group_1 < link.group_2 {
            (link.group_1, link.group_2)
        } else {
            (link.group_2, link.group_1)
        };

        sqlx::query!(
            r#"
            DELETE FROM similar_title_groups
            WHERE group_1_id = $1 AND group_2_id = $2
            "#,
            group_1_id,
            group_2_id,
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotUnlinkSimilarTitleGroups)?;

        Ok(())
    }
    pub async fn find_title_group_info_lite(
        &self,
        title_group_id: Option<i32>,
        title_group_name: Option<&str>,
        title_group_content_type: &Option<ContentType>,
        limit: u32,
    ) -> Result<Value> {
        let title_groups = sqlx::query!(
            r#"
            WITH matching_series AS (
                -- Find series that match the search query
                SELECT id
                FROM series
                WHERE $2::TEXT IS NOT NULL AND name ILIKE '%' || $2 || '%'
            ),
            dynamic_limit AS (
                -- Use a higher limit (50) if any series match, otherwise use the provided limit
                SELECT CASE
                    WHEN EXISTS (SELECT 1 FROM matching_series) AND $2 != '' THEN 50
                    ELSE $4
                END AS result_limit
            )
            SELECT jsonb_agg(data)
                FROM (
                    SELECT jsonb_build_object(
                        'id', tg.id, 'content_type', tg.content_type, 'name', tg.name, 'platform', tg.platform, 'covers', tg.covers,
                        'original_release_date', tg.original_release_date,
                        'original_release_date_only_year_known', tg.original_release_date_only_year_known,
                        'edition_groups', COALESCE(
                            jsonb_agg(
                                jsonb_build_object(
                                    'id', eg.id,
                                    'name', eg.name,
                                    'release_date', eg.release_date,
                                    'release_date_only_year_known', eg.release_date_only_year_known,
                                    'distributor', eg.distributor,
                                    'source', eg.source,
                                    'details', (SELECT to_jsonb(c) FROM edition_group_details_columns c WHERE c.id = eg.id)
                                )
                            ) FILTER (WHERE eg.id IS NOT NULL),
                            '[]'::jsonb
                        ),
                        'series', CASE WHEN s.id IS NOT NULL THEN
                            jsonb_build_object('id', s.id, 'name', s.name)
                            ELSE NULL
                        END
                    ) as data
                    FROM title_groups tg
                    LEFT JOIN edition_groups eg ON eg.title_group_id = tg.id
                    LEFT JOIN series s ON s.id = tg.series_id
                    LEFT JOIN (
                        SELECT edition_group_id, MAX(created_at) as created_at
                        FROM torrents
                        GROUP BY edition_group_id
                    ) AS latest_torrent ON latest_torrent.edition_group_id = eg.id
                    WHERE ($1::INT IS NOT NULL AND tg.id = $1)
                        OR (
                            $2::TEXT IS NOT NULL
                            AND (
                                tg.name ILIKE '%' || $2 || '%'
                                OR EXISTS (SELECT 1 FROM unnest(tg.name_aliases) alias WHERE alias ILIKE '%' || $2 || '%')
                                OR (s.name IS NOT NULL AND s.name ILIKE '%' || $2 || '%')
                            )
                        )
                        AND ($3::content_type_enum IS NULL OR tg.content_type = $3::content_type_enum)
                    GROUP BY tg.id, s.id, s.name
                    ORDER BY MAX(latest_torrent.created_at) DESC NULLS LAST
                    LIMIT (SELECT result_limit FROM dynamic_limit)
                ) AS subquery;
            "#,
            title_group_id,
            title_group_name,
            title_group_content_type as &Option<ContentType>,
            limit as i32
        )
        .fetch_one(&self.pool)
        .await?;

        let mut title_groups = title_groups
            .jsonb_agg
            .unwrap_or_else(|| serde_json::Value::Array(vec![]));
        let edition_groups = title_groups
            .as_array_mut()
            .into_iter()
            .flatten()
            .filter_map(|title_group| title_group.get_mut("edition_groups")?.as_array_mut())
            .flatten();
        for details in edition_groups.filter_map(|edition_group| edition_group.get_mut("details")) {
            build_from_json_columns::<EditionGroupDetailsColumns, EditionGroupDetails>(details)?;
        }
        Ok(title_groups)
    }

    /// The creator of a title group can edit it, other users need the `EditTitleGroup` permission
    pub async fn require_title_groups_edit_rights(
        &self,
        user_id: i32,
        title_group_ids: &[i32],
        path: &str,
    ) -> Result<()> {
        let are_all_created_by_user = sqlx::query_scalar!(
            r#"
            SELECT NOT EXISTS(
                SELECT 1 FROM title_groups WHERE id = ANY($1) AND created_by_id <> $2
            ) AS "are_all_created_by_user!"
            "#,
            title_group_ids,
            user_id
        )
        .fetch_one(&self.pool)
        .await?;

        if !are_all_created_by_user {
            self.require_permission(user_id, &UserPermission::EditTitleGroup, path)
                .await?;
        }

        Ok(())
    }

    pub async fn find_title_group(&self, title_group_id: i32) -> Result<TitleGroup> {
        let title_group = sqlx::query_as!(
            TitleGroup,
            r#"
            SELECT
                id, master_group_id, name, name_aliases AS "name_aliases!: _",
                created_at, updated_at, created_by_id, description,
                platform AS "platform: _", original_language AS "original_language: _", original_release_date,
                original_release_date_only_year_known, tagline, country_from, covers AS "covers!: _",
                external_links AS "external_links!: _",
                COALESCE(
                    (SELECT mg.external_links FROM master_groups mg WHERE mg.id = title_groups.master_group_id),
                    '{}'
                ) AS "master_group_external_links!: _",
                trailers,
                category AS "category: _", content_type AS "content_type: _",
                screenshots AS "screenshots!: _", series_id,
                user_rating_average, user_rating_count,
                COALESCE(
                    ARRAY(
                        SELECT t.name
                        FROM title_group_applied_tags tat
                        JOIN title_group_tags t ON t.id = tat.tag_id
                        WHERE tat.title_group_id = title_groups.id
                    ),
                    ARRAY[]::text[]
                ) AS "tags!: _",
                COALESCE(
                    (
                        SELECT json_agg(json_build_object(
                            'external_link', r.external_link,
                            'rating', r.rating,
                            'votes', r.votes, 'collected_at', r.collected_at
                        ) ORDER BY r.external_link)
                        FROM public_ratings r
                        WHERE r.external_link = ANY(title_groups.external_links || (SELECT mg.external_links FROM master_groups mg WHERE mg.id = title_groups.master_group_id))
                          AND r.rating IS NOT NULL
                    ),
                    '[]'
                ) AS "public_ratings!: _"
            FROM title_groups
            WHERE id = $1
            "#,
            title_group_id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::TitleGroupNotFound)?;

        Ok(title_group)
    }

    pub async fn update_title_group(
        &self,
        edited_title_group: &EditedTitleGroup,
        title_group_id: i32,
    ) -> Result<TitleGroup> {
        let mut transaction = self.pool.begin().await?;

        let previous_content_type =
            Self::find_title_group_content_type(&mut *transaction, title_group_id).await?;
        let previous_master_group_ids =
            Self::lock_master_groups_of(&mut transaction, &[title_group_id]).await?;

        sqlx::query!(
            r#"
            UPDATE title_groups
            SET
                master_group_id = CASE WHEN $15::content_type_enum = 'software' THEN master_group_id END,
                name = $2,
                name_aliases = $3,
                description = $4,
                platform = $5,
                original_language = $6,
                original_release_date = $7,
                original_release_date_only_year_known = $8,
                tagline = $9,
                country_from = $10,
                covers = $11,
                external_links = $12,
                trailers = $13,
                category = $14,
                content_type = $15,
                screenshots = $16,
                updated_at = NOW()
            WHERE id = $1
            "#,
            title_group_id,
            edited_title_group.name,
            edited_title_group.name_aliases as _,
            edited_title_group.description,
            edited_title_group.platform as _,
            edited_title_group.original_language as _,
            edited_title_group.original_release_date,
            edited_title_group.original_release_date_only_year_known,
            edited_title_group.tagline,
            edited_title_group.country_from,
            edited_title_group.covers as _,
            edited_title_group.external_links as _,
            edited_title_group.trailers as _,
            edited_title_group.category as _,
            edited_title_group.content_type as _,
            edited_title_group.screenshots as _
        )
        .execute(&mut *transaction)
        .await
        .map_err(|e| Error::ErrorWhileUpdatingTitleGroup(e.to_string()))?;

        Self::delete_empty_master_groups(&mut transaction, &previous_master_group_ids).await?;

        if previous_content_type != edited_title_group.content_type {
            Self::clear_edition_group_attributes_of_other_content_types(
                &mut transaction,
                title_group_id,
            )
            .await?;
            let edition_group_ids = sqlx::query_scalar!(
                "SELECT id FROM edition_groups WHERE title_group_id = $1",
                title_group_id
            )
            .fetch_all(&mut *transaction)
            .await?;
            Self::clear_torrent_attributes_of_other_media_kinds(
                &mut transaction,
                &edition_group_ids,
            )
            .await?;
            Self::clear_torrent_request_attributes_of_other_content_types(
                &mut transaction,
                title_group_id,
            )
            .await?;
        }

        transaction.commit().await?;

        self.find_title_group(title_group_id).await
    }

    /// Locks the title group row until the end of the caller's transaction, so that writes
    /// depending on the content type can't interleave with a content type change
    pub(crate) async fn find_title_group_content_type(
        executor: impl PgExecutor<'_>,
        title_group_id: i32,
    ) -> Result<ContentType> {
        Ok(sqlx::query_scalar!(
            r#"SELECT content_type AS "content_type: ContentType" FROM title_groups WHERE id = $1 FOR NO KEY UPDATE"#,
            title_group_id
        )
        .fetch_one(executor)
        .await?)
    }

    pub async fn assign_title_group_to_series(
        &self,
        title_group_id: i32,
        series_id: i64,
    ) -> Result<()> {
        let _ = sqlx::query!(
            r#"
            UPDATE title_groups
            SET series_id = $2, updated_at = NOW()
            WHERE id = $1
            "#,
            title_group_id,
            series_id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| Error::ErrorWhileUpdatingTitleGroup(e.to_string()))?;

        Ok(())
    }

    pub async fn unassign_title_group_from_series(
        &self,
        title_group_id: i32,
        series_id: i64,
    ) -> Result<()> {
        let _ = sqlx::query!(
            r#"
            UPDATE title_groups
            SET series_id = NULL, updated_at = NOW()
            WHERE id = $1 AND series_id = $2
            "#,
            title_group_id,
            series_id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| Error::ErrorWhileUpdatingTitleGroup(e.to_string()))?;

        Ok(())
    }

    pub async fn does_title_group_with_link_exist(
        &self,
        external_link: &str,
    ) -> Result<Option<i32>> {
        let title_group_id: Option<i32> = sqlx::query_scalar!(
            r#"
            SELECT id
            FROM title_groups
            WHERE external_links @> ARRAY[$1::TEXT];
            "#,
            external_link
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| Error::ErrorSearchingForTitleGroup(e.to_string()))?;

        Ok(title_group_id)
    }

    /// A title group of a master group sharing one of the links.
    pub async fn find_title_group_sharing_links(
        &self,
        external_links: &[String],
    ) -> Result<Option<i32>> {
        Ok(sqlx::query_scalar!(
            r#"
            SELECT tg.id
            FROM master_groups mg
            JOIN title_groups tg ON tg.master_group_id = mg.id
            WHERE mg.external_links && $1
            ORDER BY tg.id
            LIMIT 1
            "#,
            external_links
        )
        .fetch_optional(&self.pool)
        .await?)
    }

    /// The title groups listing the link, or whose master group lists it.
    pub async fn find_title_groups_sharing_link(
        &self,
        external_link: &str,
    ) -> Result<Vec<MasterGroupEntry>> {
        let title_groups = sqlx::query_as!(
            MasterGroupEntry,
            r#"
            SELECT
                id, name,
                content_type AS "content_type: ContentType",
                platform AS "platform: Platform"
            FROM title_groups
            WHERE external_links @> ARRAY[$1::TEXT]
               OR master_group_id = ANY(
                   ARRAY(SELECT id FROM master_groups WHERE external_links @> ARRAY[$1::TEXT])
               )
            ORDER BY id
            "#,
            external_link
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(title_groups)
    }

    /// Refused when the title groups have different content types, or are in different master groups,
    /// as the source's one, and its links, would be deleted when it is alone in it
    pub async fn merge_title_groups(
        &self,
        source_title_group_id: i32,
        target_title_group_id: i32,
    ) -> Result<()> {
        let mut transaction = self.pool.begin().await?;

        // locked until the merge is done, so that a concurrent link or edit can't change what is checked
        let title_groups = sqlx::query!(
            r#"
            SELECT master_group_id, content_type AS "content_type: ContentType"
            FROM title_groups
            WHERE id = ANY($1)
            ORDER BY id
            FOR UPDATE
            "#,
            &[source_title_group_id, target_title_group_id]
        )
        .fetch_all(&mut *transaction)
        .await?;
        let [first, second] = title_groups.as_slice() else {
            return Err(Error::TitleGroupNotFound);
        };
        if first.content_type != second.content_type {
            return Err(Error::CannotMergeTitleGroupsWithDifferentContentTypes);
        }
        if let (Some(first_id), Some(second_id)) = (first.master_group_id, second.master_group_id)
            && first_id != second_id
        {
            return Err(Error::TitleGroupsInDifferentMasterGroups);
        }

        // Rows that conflict with the target stay on the source and are removed by
        // ON DELETE CASCADE when the source title group is deleted at the end.
        // Move edition_groups (no unique constraint on title_group_id)
        sqlx::query!(
            r#"
            UPDATE edition_groups
            SET title_group_id = $2
            WHERE title_group_id = $1
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move title_group_applied_tags (PK on title_group_id, tag_id)
        sqlx::query!(
            r#"
            UPDATE title_group_applied_tags source
            SET title_group_id = $2
            WHERE source.title_group_id = $1
              AND NOT EXISTS (
                  SELECT 1 FROM title_group_applied_tags target
                  WHERE target.title_group_id = $2 AND target.tag_id = source.tag_id
              )
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move affiliated_artists (UNIQUE on title_group_id, artist_id)
        sqlx::query!(
            r#"
            UPDATE affiliated_artists source
            SET title_group_id = $2
            WHERE source.title_group_id = $1
              AND NOT EXISTS (
                  SELECT 1 FROM affiliated_artists target
                  WHERE target.title_group_id = $2 AND target.artist_id = source.artist_id
              )
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move affiliated_entities (UNIQUE on title_group_id, entity_id)
        sqlx::query!(
            r#"
            UPDATE affiliated_entities source
            SET title_group_id = $2
            WHERE source.title_group_id = $1
              AND NOT EXISTS (
                  SELECT 1 FROM affiliated_entities target
                  WHERE target.title_group_id = $2 AND target.entity_id = source.entity_id
              )
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move title_group_comments
        sqlx::query!(
            r#"
            UPDATE title_group_comments
            SET title_group_id = $2
            WHERE title_group_id = $1
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // A user who rated both title groups keeps their most recently updated rating, the
        // other one is deleted and no longer counts in their amount of ratings
        sqlx::query!(
            r#"
            WITH deleted_ratings AS (
                DELETE FROM title_group_ratings rating
                USING title_group_ratings other_rating
                WHERE rating.user_id = other_rating.user_id
                  AND (
                      (rating.title_group_id = $1 AND other_rating.title_group_id = $2
                          AND other_rating.updated_at >= rating.updated_at)
                      OR (rating.title_group_id = $2 AND other_rating.title_group_id = $1
                          AND other_rating.updated_at > rating.updated_at)
                  )
                RETURNING rating.user_id
            )
            UPDATE users
            SET title_group_ratings = title_group_ratings - 1
            WHERE id IN (SELECT user_id FROM deleted_ratings)
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        sqlx::query!(
            r#"
            UPDATE title_group_ratings
            SET title_group_id = $2
            WHERE title_group_id = $1
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        Self::update_title_group_user_rating(&mut transaction, target_title_group_id).await?;

        // Move torrent_requests
        sqlx::query!(
            r#"
            UPDATE torrent_requests
            SET title_group_id = $2
            WHERE title_group_id = $1
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move title_group_bookmarks
        sqlx::query!(
            r#"
            UPDATE title_group_bookmarks source
            SET title_group_id = $2
            WHERE source.title_group_id = $1
              AND NOT EXISTS (
                  SELECT 1 FROM title_group_bookmarks target
                  WHERE target.title_group_id = $2 AND target.user_id = source.user_id
              )
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move subscriptions_title_group_torrents (UNIQUE on title_group_id, user_id)
        sqlx::query!(
            r#"
            UPDATE subscriptions_title_group_torrents source
            SET title_group_id = $2
            WHERE source.title_group_id = $1
              AND NOT EXISTS (
                  SELECT 1 FROM subscriptions_title_group_torrents target
                  WHERE target.title_group_id = $2 AND target.user_id = source.user_id
              )
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move subscriptions_title_group_comments (UNIQUE on title_group_id, user_id)
        sqlx::query!(
            r#"
            UPDATE subscriptions_title_group_comments source
            SET title_group_id = $2
            WHERE source.title_group_id = $1
              AND NOT EXISTS (
                  SELECT 1 FROM subscriptions_title_group_comments target
                  WHERE target.title_group_id = $2 AND target.user_id = source.user_id
              )
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move collage_entry (UNIQUE on collage_id, title_group_id, no ON DELETE CASCADE)
        sqlx::query!(
            r#"
            DELETE FROM collage_entry
            WHERE title_group_id = $1
              AND collage_id IN (
                  SELECT collage_id FROM collage_entry WHERE title_group_id = $2
              )
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        sqlx::query!(
            r#"
            UPDATE collage_entry
            SET title_group_id = $2
            WHERE title_group_id = $1
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move notifications_title_group_comments
        sqlx::query!(
            r#"
            UPDATE notifications_title_group_comments
            SET title_group_id = $2
            WHERE title_group_id = $1
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move notifications_artist_title_groups
        sqlx::query!(
            r#"
            UPDATE notifications_artist_title_groups
            SET title_group_id = $2
            WHERE title_group_id = $1
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move notifications_collages
        sqlx::query!(
            r#"
            UPDATE notifications_collages
            SET title_group_id = $2
            WHERE title_group_id = $1
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move site_highlights
        sqlx::query!(
            r#"
            UPDATE site_highlights
            SET title_group_id = $2
            WHERE title_group_id = $1
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move title_group_related_threads (PK on title_group_id, forum_thread_id)
        sqlx::query!(
            r#"
            UPDATE title_group_related_threads source
            SET title_group_id = $2
            WHERE source.title_group_id = $1
              AND NOT EXISTS (
                  SELECT 1 FROM title_group_related_threads target
                  WHERE target.title_group_id = $2 AND target.forum_thread_id = source.forum_thread_id
              )
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Move similar_title_groups (PK on group_1_id, group_2_id, the lowest id first), except the
        // link between the source and the target
        sqlx::query!(
            r#"
            UPDATE similar_title_groups source
            SET group_1_id = LEAST(source.group_1_id + source.group_2_id - $1, $2),
                group_2_id = GREATEST(source.group_1_id + source.group_2_id - $1, $2)
            WHERE $1 IN (source.group_1_id, source.group_2_id)
              AND $2 NOT IN (source.group_1_id, source.group_2_id)
              AND NOT EXISTS (
                  SELECT 1 FROM similar_title_groups target
                  WHERE target.group_1_id = LEAST(source.group_1_id + source.group_2_id - $1, $2)
                    AND target.group_2_id = GREATEST(source.group_1_id + source.group_2_id - $1, $2)
              )
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Locked before the target is given the master group, which takes a shared lock on it: concurrent
        // merges both holding the shared one would deadlock
        let source_master_group_ids =
            Self::lock_master_groups_of(&mut transaction, &[source_title_group_id]).await?;

        // Give the target the source's master group when it has none, and append the source's
        // covers, external_links and trailers to the target's, deduplicated while keeping
        // first-occurrence order so the target's main cover stays first
        sqlx::query!(
            r#"
            UPDATE title_groups t
            SET
                master_group_id = COALESCE(t.master_group_id, s.master_group_id),
                covers = ARRAY(
                    SELECT value FROM unnest(t.covers || s.covers) WITH ORDINALITY merged(value, position)
                    GROUP BY value ORDER BY MIN(position)
                ),
                external_links = ARRAY(
                    SELECT value FROM unnest(t.external_links || s.external_links) WITH ORDINALITY merged(value, position)
                    GROUP BY value ORDER BY MIN(position)
                ),
                trailers = ARRAY(
                    SELECT value FROM unnest(t.trailers || s.trailers) WITH ORDINALITY merged(value, position)
                    GROUP BY value ORDER BY MIN(position)
                )
            FROM title_groups s
            WHERE t.id = $2 AND s.id = $1
            "#,
            source_title_group_id,
            target_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        // Delete the now-empty source title group
        sqlx::query!(
            r#"
            DELETE FROM title_groups WHERE id = $1
            "#,
            source_title_group_id
        )
        .execute(&mut *transaction)
        .await?;

        Self::delete_empty_master_groups(&mut transaction, &source_master_group_ids).await?;

        let affiliated_artist_ids = sqlx::query_scalar!(
            "SELECT artist_id FROM affiliated_artists WHERE title_group_id = $1",
            target_title_group_id
        )
        .fetch_all(&mut *transaction)
        .await?;
        Self::recompute_artists_amounts(&mut transaction, &affiliated_artist_ids).await?;

        transaction.commit().await?;

        Ok(())
    }

    /// Refused while the title group has undeleted torrents, or unfilled torrent requests, as their
    /// bounties would be lost
    pub async fn delete_title_group(&self, title_group_id: i32) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        // Blocks new torrent requests until the title group is deleted
        sqlx::query!(
            "SELECT id FROM title_groups WHERE id = $1 FOR UPDATE",
            title_group_id
        )
        .fetch_optional(&mut *tx)
        .await?;

        // Check if there are any undeleted torrents linked to this title group
        let has_undeleted_torrents: bool = sqlx::query_scalar!(
            r#"
            SELECT EXISTS(
                SELECT 1
                FROM torrents t
                JOIN edition_groups eg ON eg.id = t.edition_group_id
                WHERE eg.title_group_id = $1 AND t.deleted_at IS NULL
            ) AS "exists!"
            "#,
            title_group_id
        )
        .fetch_one(&mut *tx)
        .await?;

        if has_undeleted_torrents {
            return Err(Error::TitleGroupHasUndeletedTorrents);
        }

        let has_unfilled_torrent_requests = sqlx::query_scalar!(
            r#"
            SELECT EXISTS(
                SELECT 1 FROM torrent_requests
                WHERE title_group_id = $1 AND filled_at IS NULL
            ) AS "exists!"
            "#,
            title_group_id
        )
        .fetch_one(&mut *tx)
        .await?;

        if has_unfilled_torrent_requests {
            return Err(Error::TitleGroupHasUnfilledTorrentRequests);
        }

        Self::delete_title_groups(&mut tx, &[title_group_id]).await?;
        tx.commit().await?;

        Ok(())
    }

    /// Title groups without any undeleted torrent nor torrent request, created in
    /// `[created_after, created_before)` when given. Their edition groups are left out.
    pub async fn find_empty_title_groups(
        &self,
        created_after: Option<DateTime<Utc>>,
        created_before: Option<DateTime<Utc>>,
    ) -> Result<Vec<TitleGroupHierarchyLite>> {
        let mut title_groups = sqlx::query_as!(
            TitleGroupHierarchyLite,
            r#"
            SELECT
                tg.id,
                tg.name,
                tg.covers,
                tg.category AS "category: _",
                tg.content_type AS "content_type: _",
                ARRAY(
                    SELECT t.name
                    FROM title_group_applied_tags tat
                    JOIN title_group_tags t ON t.id = tat.tag_id
                    WHERE tat.title_group_id = tg.id AND t.deleted_at IS NULL
                ) AS "tags!",
                tg.original_release_date,
                tg.original_release_date_only_year_known,
                tg.platform AS "platform: _",
                '[]'::jsonb AS "edition_groups!: _",
                '[]'::jsonb AS "affiliated_artists!: _",
                CASE
                    WHEN s.id IS NOT NULL THEN jsonb_build_object('id', s.id, 'name', s.name)
                END AS "series: _",
                tg.user_rating_average,
                tg.user_rating_count,
                COALESCE((
                    SELECT jsonb_agg(jsonb_build_object(
                        'external_link', r.external_link, 'rating', r.rating,
                        'votes', r.votes, 'collected_at', r.collected_at
                    ) ORDER BY r.external_link)
                    FROM public_ratings r
                    WHERE r.external_link = ANY(tg.external_links || (SELECT mg.external_links FROM master_groups mg WHERE mg.id = tg.master_group_id)) AND r.rating IS NOT NULL
                ), '[]') AS "public_ratings!: _"
            FROM title_groups tg
            LEFT JOIN series s ON s.id = tg.series_id
            WHERE ($1::TIMESTAMPTZ IS NULL OR tg.created_at >= $1)
              AND ($2::TIMESTAMPTZ IS NULL OR tg.created_at < $2)
              AND NOT EXISTS (
                  SELECT 1 FROM torrents t
                  JOIN edition_groups eg ON eg.id = t.edition_group_id
                  WHERE eg.title_group_id = tg.id AND t.deleted_at IS NULL
              )
              AND NOT EXISTS (
                  SELECT 1 FROM torrent_requests tr WHERE tr.title_group_id = tg.id
              )
            ORDER BY tg.created_at
            "#,
            created_after,
            created_before
        )
        .fetch_all(&self.pool)
        .await?;

        self.enrich_title_groups_with_affiliated_artists(&mut title_groups)
            .await?;

        Ok(title_groups)
    }

    /// Deletes the title groups without any undeleted torrent nor torrent request, and
    /// returns how many were deleted. The filters are combined:
    /// - `created_after`: only title groups created at or after this date, no lower bound if `None`
    /// - `created_before`: only title groups created strictly before this date, no upper bound if `None`
    /// - `title_group_ids`: only these title groups, all of them if `None`. Ids of title groups
    ///   that are not empty or outside of the date range are ignored, an empty slice deletes nothing
    pub async fn delete_empty_title_groups(
        &self,
        created_after: Option<DateTime<Utc>>,
        created_before: Option<DateTime<Utc>>,
        title_group_ids: Option<&[i32]>,
    ) -> Result<u64> {
        let mut tx = self.pool.begin().await?;

        let candidates =
            Self::empty_title_group_ids(&mut *tx, created_after, created_before, title_group_ids)
                .await?;

        // Locking the title groups blocks new edition groups and requests, locking their
        // edition groups blocks new torrents. Emptiness is then re-checked, as something may
        // have been added before the locks were acquired
        sqlx::query!(
            "SELECT id FROM title_groups WHERE id = ANY($1) FOR UPDATE",
            &candidates
        )
        .fetch_all(&mut *tx)
        .await?;
        sqlx::query!(
            "SELECT id FROM edition_groups WHERE title_group_id = ANY($1) FOR UPDATE",
            &candidates
        )
        .fetch_all(&mut *tx)
        .await?;
        let ids = Self::empty_title_group_ids(&mut *tx, None, None, Some(&candidates)).await?;

        Self::delete_title_groups(&mut tx, &ids).await?;
        tx.commit().await?;

        Ok(ids.len() as u64)
    }

    pub async fn count_empty_title_groups(
        &self,
        created_after: Option<DateTime<Utc>>,
        created_before: Option<DateTime<Utc>>,
    ) -> Result<u64> {
        let ids =
            Self::empty_title_group_ids(&self.pool, created_after, created_before, None).await?;
        Ok(ids.len() as u64)
    }

    /// Same conditions as `find_empty_title_groups`, restricted to `title_group_ids` when given
    async fn empty_title_group_ids(
        executor: impl PgExecutor<'_>,
        created_after: Option<DateTime<Utc>>,
        created_before: Option<DateTime<Utc>>,
        title_group_ids: Option<&[i32]>,
    ) -> Result<Vec<i32>> {
        Ok(sqlx::query_scalar!(
            r#"
            SELECT tg.id
            FROM title_groups tg
            WHERE ($1::TIMESTAMPTZ IS NULL OR tg.created_at >= $1)
              AND ($2::TIMESTAMPTZ IS NULL OR tg.created_at < $2)
              AND ($3::INT[] IS NULL OR tg.id = ANY($3))
              AND NOT EXISTS (
                  SELECT 1 FROM torrents t
                  JOIN edition_groups eg ON eg.id = t.edition_group_id
                  WHERE eg.title_group_id = tg.id AND t.deleted_at IS NULL
              )
              AND NOT EXISTS (
                  SELECT 1 FROM torrent_requests tr WHERE tr.title_group_id = tg.id
              )
            "#,
            created_after,
            created_before,
            title_group_ids as Option<&[i32]>
        )
        .fetch_all(executor)
        .await?)
    }

    /// Deletes the title groups and everything cascading from them, keeping the cached
    /// amounts of their artists and creators in sync. Their torrents must all be soft-deleted
    /// already, soft deletion having decremented the artists' torrents_amount
    async fn delete_title_groups(tx: &mut PgConnection, ids: &[i32]) -> Result<()> {
        if ids.is_empty() {
            return Ok(());
        }
        sqlx::query!(
            r#"
            UPDATE artists
            SET
                title_groups_amount = title_groups_amount - (
                    SELECT COUNT(*) FROM affiliated_artists aa
                    WHERE aa.artist_id = artists.id AND aa.title_group_id = ANY($1)
                ),
                edition_groups_amount = edition_groups_amount - (
                    SELECT COUNT(*) FROM edition_groups eg
                    JOIN affiliated_artists aa ON aa.title_group_id = eg.title_group_id
                    WHERE aa.artist_id = artists.id AND eg.title_group_id = ANY($1)
                )
            WHERE id IN (
                SELECT artist_id FROM affiliated_artists WHERE title_group_id = ANY($1)
            )
            "#,
            ids
        )
        .execute(&mut *tx)
        .await?;

        sqlx::query!(
            r#"
            UPDATE users
            SET
                title_groups = title_groups - (
                    SELECT COUNT(*) FROM title_groups tg
                    WHERE tg.created_by_id = users.id AND tg.id = ANY($1)
                ),
                edition_groups = edition_groups - (
                    SELECT COUNT(*) FROM edition_groups eg
                    WHERE eg.created_by_id = users.id AND eg.title_group_id = ANY($1)
                )
            WHERE id IN (
                SELECT created_by_id FROM title_groups WHERE id = ANY($1)
                UNION
                SELECT created_by_id FROM edition_groups WHERE title_group_id = ANY($1)
            )
            "#,
            ids
        )
        .execute(&mut *tx)
        .await?;

        sqlx::query!(
            r#"
            UPDATE users
            SET title_group_ratings = title_group_ratings - deleted.amount
            FROM (
                SELECT user_id, COUNT(*)::INT AS amount
                FROM title_group_ratings
                WHERE title_group_id = ANY($1)
                GROUP BY user_id
            ) deleted
            WHERE users.id = deleted.user_id
            "#,
            ids
        )
        .execute(&mut *tx)
        .await?;

        // collage_entry has no ON DELETE CASCADE
        sqlx::query!(
            "DELETE FROM collage_entry WHERE title_group_id = ANY($1)",
            ids
        )
        .execute(&mut *tx)
        .await?;

        let master_group_ids = Self::lock_master_groups_of(tx, ids).await?;
        sqlx::query!("DELETE FROM title_groups WHERE id = ANY($1)", ids)
            .execute(&mut *tx)
            .await?;
        Self::delete_empty_master_groups(tx, &master_group_ids).await?;

        Ok(())
    }
}
