use crate::{
    connection_pool::ConnectionPool,
    models::{
        arcadia_settings::DisplayableUserStats,
        bonus_points_log::BonusPointsLogAction,
        common::PaginatedResults,
        ip_check::{IpCheck, UserRegistrationIp},
        user::{
            EditedUser, EditedUserClass, HideableUserList, PublicUser, SearchUsersQuery, UserClass,
            UserCreatedUserClass, UserCreatedUserWarning, UserLite, UserParanoiaSettings,
            UserPermission, UserPermissionMatchMode, UserSearchFilter, UserSearchResult,
            UserSettings, UserSettingsResponse, UserWarning, UserWithStats,
        },
    },
};
use arcadia_common::error::{Error, Result};
use arcadia_shared::tracker::models::user::{APIInsertUser, APIUpdateUserMaxSnatchesPerDay};
use reqwest::Method;
use sqlx::{PgConnection, types::ipnetwork::IpNetwork};

struct UnbannedUser {
    id: i32,
    passkey: String,
    max_snatches_per_day: Option<i32>,
}

impl ConnectionPool {
    pub async fn username_to_id(&self, username: &str) -> Result<i32> {
        sqlx::query_scalar!("SELECT id FROM users WHERE username = $1", username)
            .fetch_optional(&self.pool)
            .await?
            .ok_or_else(|| Error::UserNotFound(username.to_string()))
    }

    pub async fn find_user_profile(&self, id: &i32) -> Result<PublicUser> {
        sqlx::query_as!(
            PublicUser,
            r#"
                SELECT
                    id,
                    username,
                    email AS "email?",
                    avatar,
                    created_at AS "created_at?",
                    description,
                    uploaded AS "uploaded?",
                    downloaded AS "downloaded?",
                    real_uploaded AS "real_uploaded?",
                    real_downloaded AS "real_downloaded?",
                    last_seen AS "last_seen?",
                    class_name,
                    class_locked,
                    title_groups AS "title_groups?",
                    edition_groups AS "edition_groups?",
                    torrents AS "torrents?",
                    forum_posts AS "forum_posts?",
                    forum_threads AS "forum_threads?",
                    title_group_comments AS "title_group_comments?",
                    title_group_ratings AS "title_group_ratings?",
                    request_comments AS "request_comments?",
                    artist_comments AS "artist_comments?",
                    seeding AS "seeding?",
                    leeching AS "leeching?",
                    snatched AS "snatched?",
                    seeding_size AS "seeding_size?",
                    requests_filled AS "requests_filled?",
                    collages_started AS "collages_started?",
                    requests_voted AS "requests_voted?",
                    average_seeding_time AS "average_seeding_time?",
                    invited AS "invited?",
                    invitations AS "invitations?",
                    bonus_points AS "bonus_points?",
                    warned,
                    banned,
                    custom_title,
                    paranoia_hidden_stats AS "paranoia_hidden_stats: Vec<DisplayableUserStats>",
                    paranoia_hidden_lists AS "paranoia_hidden_lists: Vec<HideableUserList>"
                FROM users
                WHERE id = $1
            "#,
            *id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|error| match error {
            sqlx::Error::RowNotFound => Error::UserWithIdNotFound(*id),
            error => Error::GenericDatabaseError(error),
        })
    }

    // this keeps track of when the user made a request for the last time
    // as well as increments the streak if needed
    pub async fn update_last_seen_and_streak(&self, id: i32) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE users
            SET
                highest_streak = GREATEST(
                    highest_streak,
                    CASE
                        WHEN last_seen::date = CURRENT_DATE - INTERVAL '1 day' THEN current_streak + 1
                        WHEN last_seen::date < CURRENT_DATE - INTERVAL '1 day' THEN 1
                        ELSE current_streak
                    END
                ),
                current_streak = CASE
                    WHEN last_seen::date = CURRENT_DATE - INTERVAL '1 day' THEN current_streak + 1
                    WHEN last_seen::date < CURRENT_DATE - INTERVAL '1 day' THEN 1
                    ELSE current_streak
                END,
                last_seen = NOW()
            WHERE id = $1
            "#,
            id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// The email is only written when `email_changed`, so that the form of another change can not
    /// restore an email that was changed in the meantime. A new email has to be confirmed again, the
    /// date of the last link is kept so that changing the email does not allow sending more of them.
    pub async fn update_user(
        &self,
        user_id: i32,
        edited_user: &EditedUser,
        email_changed: bool,
    ) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        // the link of a new email is revoked when another email is submitted, which lets the user
        // cancel the change by submitting the current one
        sqlx::query!(
            r#"
                UPDATE users
                SET avatar = $2,
                    description = $3,
                    email = CASE WHEN $5 THEN $4 ELSE email END,
                    email_confirmed = email_confirmed AND NOT $5,
                    email_confirmation_token_hash =
                        CASE WHEN NOT $5 AND COALESCE(email_confirmation_new_email, $4) = $4
                        THEN email_confirmation_token_hash END
                WHERE id = $1
            "#,
            user_id,
            edited_user.avatar,
            edited_user.description,
            edited_user.email,
            email_changed
        )
        .execute(&mut *tx)
        .await?;

        // a password reset link may have been sent to the previous email
        if email_changed {
            sqlx::query!(
                "DELETE FROM password_reset_tokens WHERE user_id = $1",
                user_id
            )
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        Ok(())
    }

    pub async fn get_user_settings(&self, user_id: i32) -> Result<UserSettingsResponse> {
        let user_settings = sqlx::query!(
            r#"
                SELECT
                    css_sheet_name,
                    irc_site_embed_enabled,
                    show_upload_method,
                    show_slug_icons,
                    paranoia_hidden_stats AS "paranoia_hidden_stats: Vec<DisplayableUserStats>",
                    paranoia_hidden_lists AS "paranoia_hidden_lists: Vec<HideableUserList>",
                    uploaded_torrents.anonymous AS "anonymous_uploaded_torrents!",
                    uploaded_torrents.non_anonymous AS "non_anonymous_uploaded_torrents!"
                FROM users
                LEFT JOIN LATERAL (
                    SELECT
                        COUNT(*) FILTER (WHERE uploaded_as_anonymous) AS anonymous,
                        COUNT(*) FILTER (WHERE NOT uploaded_as_anonymous) AS non_anonymous
                    FROM torrents
                    WHERE created_by_id = users.id
                ) AS uploaded_torrents ON TRUE
                WHERE users.id = $1
            "#,
            user_id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::UserWithIdNotFound(user_id))?;

        Ok(UserSettingsResponse {
            settings: UserSettings {
                css_sheet_name: user_settings.css_sheet_name,
                irc_site_embed_enabled: user_settings.irc_site_embed_enabled,
                show_upload_method: user_settings.show_upload_method,
                show_slug_icons: user_settings.show_slug_icons,
                paranoia_hidden_stats: user_settings.paranoia_hidden_stats,
                paranoia_hidden_lists: user_settings.paranoia_hidden_lists,
            },
            anonymous_uploaded_torrents: user_settings.anonymous_uploaded_torrents,
            non_anonymous_uploaded_torrents: user_settings.non_anonymous_uploaded_torrents,
        })
    }

    pub async fn update_user_settings(&self, user_id: i32, settings: &UserSettings) -> Result<()> {
        let _ = sqlx::query!(
            r#"
                UPDATE users
                SET
                    css_sheet_name = $2,
                    irc_site_embed_enabled = $3,
                    show_upload_method = $4,
                    show_slug_icons = $5,
                    paranoia_hidden_stats = $6,
                    paranoia_hidden_lists = $7
                WHERE id = $1
            "#,
            user_id,
            settings.css_sheet_name,
            settings.irc_site_embed_enabled,
            settings.show_upload_method,
            settings.show_slug_icons,
            &settings.paranoia_hidden_stats as &[DisplayableUserStats],
            &settings.paranoia_hidden_lists as &[HideableUserList]
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Marks every torrent uploaded by the user as anonymous or as not anonymous.
    pub async fn update_all_uploaded_torrents_anonymity(
        &self,
        user_id: i32,
        uploaded_as_anonymous: bool,
    ) -> Result<()> {
        let _ = sqlx::query!(
            r#"
                UPDATE torrents
                SET uploaded_as_anonymous = $2
                WHERE created_by_id = $1 AND uploaded_as_anonymous != $2
            "#,
            user_id,
            uploaded_as_anonymous
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Returns the paranoia settings of a user, to know what may be shown about them.
    pub async fn find_user_paranoia_settings(&self, user_id: i32) -> Result<UserParanoiaSettings> {
        sqlx::query_as!(
            UserParanoiaSettings,
            r#"
                SELECT
                    paranoia_hidden_stats AS "paranoia_hidden_stats: Vec<DisplayableUserStats>",
                    paranoia_hidden_lists AS "paranoia_hidden_lists: Vec<HideableUserList>"
                FROM users
                WHERE id = $1
            "#,
            user_id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::UserWithIdNotFound(user_id))
    }

    pub async fn update_user_custom_title(
        &self,
        user_id: i32,
        custom_title: Option<&str>,
    ) -> Result<()> {
        sqlx::query!(
            r#"
                UPDATE users
                SET custom_title = $2
                WHERE id = $1
            "#,
            user_id,
            custom_title
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn update_user_registration_ip_check(
        &self,
        user_id: i32,
        registration_ip_check: &IpCheck,
    ) -> Result<()> {
        let result = &registration_ip_check.result;
        sqlx::query!(
            r#"
                UPDATE users
                SET registration_ip_check_provider = $2,
                    registration_ip_country_code = $3,
                    registration_ip_country = $4,
                    registration_ip_region = $5,
                    registration_ip_city = $6,
                    registration_ip_latitude = $7,
                    registration_ip_longitude = $8,
                    registration_ip_asn = $9,
                    registration_ip_organization = $10,
                    registration_ip_is_vpn = $11,
                    registration_ip_is_proxy = $12,
                    registration_ip_is_tor = $13,
                    registration_ip_is_hosting = $14
                WHERE id = $1
            "#,
            user_id,
            registration_ip_check.provider,
            result.country_code,
            result.country,
            result.region,
            result.city,
            result.latitude,
            result.longitude,
            result.asn,
            result.organization,
            result.is_vpn,
            result.is_proxy,
            result.is_tor,
            result.is_hosting
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn find_user_registration_ip(&self, user_id: i32) -> Result<UserRegistrationIp> {
        sqlx::query_as!(
            UserRegistrationIp,
            r#"
                SELECT registered_from_ip,
                       registration_ip_check_provider AS provider,
                       registration_ip_country_code AS country_code,
                       registration_ip_country AS country,
                       registration_ip_region AS region,
                       registration_ip_city AS city,
                       registration_ip_latitude AS latitude,
                       registration_ip_longitude AS longitude,
                       registration_ip_asn AS asn,
                       registration_ip_organization AS organization,
                       registration_ip_is_vpn AS is_vpn,
                       registration_ip_is_proxy AS is_proxy,
                       registration_ip_is_tor AS is_tor,
                       registration_ip_is_hosting AS is_hosting
                FROM users
                WHERE id = $1
            "#,
            user_id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::UserWithIdNotFound(user_id))
    }

    pub async fn find_users_without_registration_ip_check(&self) -> Result<Vec<(i32, IpNetwork)>> {
        let users = sqlx::query!(
            r#"
                SELECT id, registered_from_ip
                FROM users
                WHERE registration_ip_check_provider IS NULL
                ORDER BY id
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(users
            .into_iter()
            .map(|user| (user.id, user.registered_from_ip))
            .collect())
    }

    pub async fn create_user_warning(
        &self,
        current_user_id: i32,
        user_warning: &UserCreatedUserWarning,
    ) -> Result<UserWarning> {
        let mut tx = self.pool.begin().await?;

        let _ = sqlx::query!(
            r#"
                UPDATE users
                SET warned = true,
                banned = CASE
                    WHEN $2 IS TRUE THEN TRUE
                    ELSE banned
                END
                WHERE id = $1
            "#,
            user_warning.user_id,
            user_warning.ban
        )
        .execute(&mut *tx)
        .await?;

        let user_warning = sqlx::query_as!(
            UserWarning,
            r#"
                INSERT INTO user_warnings (user_id, expires_at, reason, created_by_id, ban)
                VALUES ($1, $2, $3, $4, $5)
                RETURNING id, user_id, created_at, expires_at, reason, created_by_id, ban, removed_at, removed_by_id
            "#,
            user_warning.user_id,
            user_warning.expires_at,
            user_warning.reason,
            current_user_id,
            user_warning.ban
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(Error::CouldNotCreateGift)?;

        tx.commit().await?;

        Ok(user_warning)
    }

    pub async fn find_user_warnings(&self, user_id: i32) -> Result<Vec<UserWarning>> {
        sqlx::query_as!(
            UserWarning,
            r#"
                SELECT id, user_id, created_at, expires_at, reason, created_by_id, ban, removed_at, removed_by_id FROM user_warnings
                WHERE user_id = $1
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from)
    }

    /// Sets `warned = false` and `banned = false` (if the warning had `ban = true`)
    /// for users whose all active (non-expired) warnings have expired.
    /// Keeps the warning rows in the database for history.
    pub async fn clear_expired_warnings(&self) -> Result<u64> {
        let mut tx = self.pool.begin().await?;

        // Unban users whose ban-warnings have all expired
        let unbanned_users = sqlx::query_as!(
            UnbannedUser,
            r#"
            UPDATE users
            SET banned = false
            WHERE banned = true
            AND id IN (
                SELECT user_id FROM user_warnings
                WHERE ban = true AND removed_at IS NULL
                GROUP BY user_id
                HAVING COUNT(*) FILTER (WHERE expires_at IS NULL OR expires_at > NOW()) = 0
            )
            RETURNING id, passkey, max_snatches_per_day
            "#,
        )
        .fetch_all(&mut *tx)
        .await?;

        // Set warned = false for users who have no active (non-expired) warnings
        let result = sqlx::query!(
            r#"
            UPDATE users
            SET warned = false
            WHERE warned = true
            AND id NOT IN (
                SELECT DISTINCT user_id FROM user_warnings
                WHERE removed_at IS NULL
                AND (expires_at IS NULL OR expires_at > NOW())
            )
            "#,
        )
        .execute(&mut *tx)
        .await?;

        let cleared_count = result.rows_affected();

        tx.commit().await?;

        self.notify_tracker_users_unbanned(&unbanned_users).await;

        Ok(cleared_count)
    }

    /// Marks all active warnings for a user as removed by setting `removed_at`
    /// and `removed_by_id`, and clears the `warned` and `banned` flags on the
    /// user. Warning rows are kept.
    pub async fn remove_user_warnings(&self, user_id: i32, current_user_id: i32) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        sqlx::query!(
            r#"
                UPDATE user_warnings
                SET removed_at = NOW(), removed_by_id = $2
                WHERE user_id = $1
                AND removed_at IS NULL
            "#,
            user_id,
            current_user_id
        )
        .execute(&mut *tx)
        .await?;

        let unbanned_user = sqlx::query_as!(
            UnbannedUser,
            r#"
                UPDATE users
                SET warned = false, banned = false
                WHERE id = $1
                RETURNING id, passkey, max_snatches_per_day
            "#,
            user_id
        )
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        // tracker upsert is idempotent, so notifying a user that was only warned is harmless
        self.notify_tracker_users_unbanned(&[unbanned_user]).await;

        Ok(())
    }

    /// Makes the tracker accept the announces of the user, or updates the passkey it accepts.
    pub async fn upsert_tracker_user(
        &self,
        user_id: i32,
        passkey: &str,
        max_snatches_per_day: Option<i32>,
    ) {
        #[expect(
            clippy::expect_used,
            reason = "passkeys are generated with 32 characters"
        )]
        let payload = APIInsertUser {
            id: user_id as u32,
            passkey: passkey.parse().expect("invalid passkey format"),
            max_snatches_per_day: max_snatches_per_day.map(|x| x as u32),
        };

        self.notify_tracker(
            Method::PUT,
            &["users"],
            Some(&payload),
            &format!("upsert user {user_id}"),
        )
        .await;
    }

    /// Banned users are not known by the tracker, so unbanned ones must be inserted again for their
    /// announces to be accepted.
    async fn notify_tracker_users_unbanned(&self, users: &[UnbannedUser]) {
        for user in users {
            self.upsert_tracker_user(user.id, &user.passkey, user.max_snatches_per_day)
                .await;
        }
    }

    pub async fn is_user_banned(&self, user_id: i32) -> Result<bool> {
        let result = sqlx::query_scalar!("SELECT banned FROM users WHERE id = $1", user_id)
            .fetch_optional(&self.pool)
            .await?;

        let Some(banned) = result else {
            return Ok(true);
        };

        Ok(banned)
    }

    pub async fn is_user_warned(&self, user_id: i32) -> Result<bool> {
        let result = sqlx::query_scalar!("SELECT warned FROM users WHERE id = $1", user_id)
            .fetch_optional(&self.pool)
            .await?;

        let Some(warned) = result else {
            return Ok(false);
        };

        Ok(warned)
    }

    pub async fn create_user_class(&self, user_class: &UserCreatedUserClass) -> Result<UserClass> {
        sqlx::query_as!(
            UserClass,
            r#"
                INSERT INTO user_classes (
                    name,
                    new_permissions,
                    automatic_promotion,
                    automatic_demotion,
                    promotion_allowed_while_warned,
                    previous_user_class,
                    required_account_age_in_days,
                    required_ratio,
                    required_torrent_uploads,
                    required_torrent_uploads_in_unique_title_groups,
                    required_uploaded,
                    required_torrent_snatched,
                    required_downloaded,
                    required_forum_posts,
                    required_forum_posts_in_unique_threads,
                    required_title_group_comments,
                    required_seeding_size,
                    max_snatches_per_day,
                    promotion_cost_bonus_points,
                    required_average_seeding_time_in_hours
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20)
                RETURNING
                    name,
                    new_permissions as "new_permissions: Vec<UserPermission>",
                    max_snatches_per_day,
                    automatic_promotion,
                    automatic_demotion,
                    promotion_allowed_while_warned,
                    previous_user_class,
                    required_account_age_in_days,
                    required_ratio,
                    required_torrent_uploads,
                    required_torrent_uploads_in_unique_title_groups,
                    required_uploaded,
                    required_torrent_snatched,
                    required_downloaded,
                    required_forum_posts,
                    required_forum_posts_in_unique_threads,
                    required_title_group_comments,
                    required_seeding_size,
                    required_average_seeding_time_in_hours,
                    promotion_cost_bonus_points
            "#,
            user_class.name,
            &user_class.new_permissions as &[UserPermission],
            user_class.automatic_promotion,
            user_class.automatic_demotion,
            user_class.promotion_allowed_while_warned,
            user_class.previous_user_class,
            user_class.required_account_age_in_days,
            user_class.required_ratio,
            user_class.required_torrent_uploads,
            user_class.required_torrent_uploads_in_unique_title_groups,
            user_class.required_uploaded,
            user_class.required_torrent_snatched,
            user_class.required_downloaded,
            user_class.required_forum_posts,
            user_class.required_forum_posts_in_unique_threads,
            user_class.required_title_group_comments,
            user_class.required_seeding_size,
            user_class.max_snatches_per_day,
            user_class.promotion_cost_bonus_points,
            user_class.required_average_seeding_time_in_hours
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            if let sqlx::Error::Database(ref db_err) = e
                && db_err.code() == Some(std::borrow::Cow::Borrowed("23505"))
            {
                return Error::UserClassAlreadyExists;
            }
            Error::CouldNotCreateUserClass(e)
        })
    }

    pub async fn get_user_class_by_name(&self, name: &str) -> Result<UserClass> {
        sqlx::query_as!(
            UserClass,
            r#"
                SELECT
                    name,
                    new_permissions as "new_permissions: Vec<UserPermission>",
                    max_snatches_per_day,
                    automatic_promotion,
                    automatic_demotion,
                    promotion_allowed_while_warned,
                    previous_user_class,
                    required_account_age_in_days,
                    required_ratio,
                    required_torrent_uploads,
                    required_torrent_uploads_in_unique_title_groups,
                    required_uploaded,
                    required_torrent_snatched,
                    required_downloaded,
                    required_forum_posts,
                    required_forum_posts_in_unique_threads,
                    required_title_group_comments,
                    required_seeding_size,
                    required_average_seeding_time_in_hours,
                    promotion_cost_bonus_points
                FROM user_classes
                WHERE name = $1
            "#,
            name
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| Error::UserClassNotFound(name.to_string()))
    }

    pub async fn get_all_user_classes(&self) -> Result<Vec<UserClass>> {
        sqlx::query_as!(
            UserClass,
            r#"
                WITH RECURSIVE class_chain AS (
                    SELECT name, 0 as position
                    FROM user_classes
                    WHERE previous_user_class IS NULL
                      AND name IN (
                          SELECT previous_user_class FROM user_classes
                          WHERE previous_user_class IS NOT NULL
                      )
                    UNION ALL
                    SELECT uc.name, cc.position + 1
                    FROM user_classes uc
                    JOIN class_chain cc ON uc.previous_user_class = cc.name
                )
                SELECT
                    uc.name,
                    uc.new_permissions as "new_permissions: Vec<UserPermission>",
                    uc.max_snatches_per_day,
                    uc.automatic_promotion,
                    uc.automatic_demotion,
                    uc.promotion_allowed_while_warned,
                    uc.previous_user_class,
                    uc.required_account_age_in_days,
                    uc.required_ratio,
                    uc.required_torrent_uploads,
                    uc.required_torrent_uploads_in_unique_title_groups,
                    uc.required_uploaded,
                    uc.required_torrent_snatched,
                    uc.required_downloaded,
                    uc.required_forum_posts,
                    uc.required_forum_posts_in_unique_threads,
                    uc.required_title_group_comments,
                    uc.required_seeding_size,
                    uc.required_average_seeding_time_in_hours,
                    uc.promotion_cost_bonus_points
                FROM user_classes uc
                LEFT JOIN class_chain cc ON uc.name = cc.name
                ORDER BY cc.position IS NULL, cc.position, uc.name
            "#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from)
    }

    pub async fn update_user_class(
        &self,
        old_name: &str,
        edited_class: &EditedUserClass,
    ) -> Result<UserClass> {
        // First fetch old class to get old permissions for propagation
        let old_class = self.get_user_class_by_name(old_name).await?;

        // The validation of the form only refuses a class directly promoted from itself, going
        // through other classes can only be detected with the ones of the database
        let is_promoted_from_itself = sqlx::query_scalar!(
            r#"
                WITH RECURSIVE previous_classes AS (
                    SELECT name, previous_user_class FROM user_classes WHERE name = $1
                    UNION
                    SELECT uc.name, uc.previous_user_class
                    FROM user_classes uc
                    JOIN previous_classes pc ON uc.name = pc.previous_user_class
                )
                SELECT EXISTS(SELECT 1 FROM previous_classes WHERE name = $2) AS "exists!"
            "#,
            edited_class.previous_user_class,
            old_name
        )
        .fetch_one(&self.pool)
        .await?;
        if is_promoted_from_itself {
            return Err(Error::UserClassPromotedFromItself);
        }

        // Update the class definition
        let updated_class = sqlx::query_as!(
            UserClass,
            r#"
                -- done in the same statement, as the classes promoted from this one reference its name
                WITH renamed_previous_user_class AS (
                    UPDATE user_classes
                    SET previous_user_class = $2
                    WHERE previous_user_class = $1 AND name <> $1 AND $1 <> $2
                )
                UPDATE user_classes
                SET
                    name = $2,
                    new_permissions = $3,
                    automatic_promotion = $4,
                    automatic_demotion = $5,
                    promotion_allowed_while_warned = $6,
                    previous_user_class = $7,
                    required_account_age_in_days = $8,
                    required_ratio = $9,
                    required_torrent_uploads = $10,
                    required_torrent_uploads_in_unique_title_groups = $11,
                    required_uploaded = $12,
                    required_torrent_snatched = $13,
                    required_downloaded = $14,
                    required_forum_posts = $15,
                    required_forum_posts_in_unique_threads = $16,
                    required_title_group_comments = $17,
                    required_seeding_size = $18,
                    max_snatches_per_day = $19,
                    promotion_cost_bonus_points = $20,
                    required_average_seeding_time_in_hours = $21
                WHERE name = $1
                RETURNING
                    name,
                    new_permissions as "new_permissions: Vec<UserPermission>",
                    automatic_promotion,
                    automatic_demotion,
                    promotion_allowed_while_warned,
                    previous_user_class,
                    required_account_age_in_days,
                    required_ratio,
                    required_torrent_uploads,
                    required_torrent_uploads_in_unique_title_groups,
                    required_uploaded,
                    required_torrent_snatched,
                    required_downloaded,
                    required_forum_posts,
                    required_forum_posts_in_unique_threads,
                    required_title_group_comments,
                    required_seeding_size,
                    required_average_seeding_time_in_hours,
                    max_snatches_per_day,
                    promotion_cost_bonus_points
            "#,
            old_name,
            edited_class.name,
            &edited_class.new_permissions as &[UserPermission],
            edited_class.automatic_promotion,
            edited_class.automatic_demotion,
            edited_class.promotion_allowed_while_warned,
            edited_class.previous_user_class,
            edited_class.required_account_age_in_days,
            edited_class.required_ratio,
            edited_class.required_torrent_uploads,
            edited_class.required_torrent_uploads_in_unique_title_groups,
            edited_class.required_uploaded,
            edited_class.required_torrent_snatched,
            edited_class.required_downloaded,
            edited_class.required_forum_posts,
            edited_class.required_forum_posts_in_unique_threads,
            edited_class.required_title_group_comments,
            edited_class.required_seeding_size,
            edited_class.max_snatches_per_day,
            edited_class.promotion_cost_bonus_points,
            edited_class.required_average_seeding_time_in_hours
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            if let sqlx::Error::RowNotFound = e {
                Error::UserClassNotFound(old_name.to_string())
            } else if let sqlx::Error::Database(ref db_err) = e {
                if db_err.code() == Some(std::borrow::Cow::Borrowed("23505")) {
                    return Error::UserClassAlreadyExists;
                }
                Error::CouldNotUpdateUserClass(e)
            } else {
                Error::CouldNotUpdateUserClass(e)
            }
        })?;

        // Propagate changes to all users with this class (only if something changed)
        self.propagate_user_class_changes(
            &edited_class.name,
            &old_class.new_permissions,
            &edited_class.new_permissions,
            old_class.max_snatches_per_day,
            edited_class.max_snatches_per_day,
        )
        .await?;

        Ok(updated_class)
    }

    /// Propagates user class changes to all users with the given class.
    /// Permissions diff is applied to users in the edited class AND every class
    /// transitively above it in the promotion chain (descendants via
    /// `previous_user_class`), so higher classes inherit added permissions and
    /// drop removed ones. max_snatches_per_day stays scoped to the edited class
    /// since each class owns its own limit. Tracker is notified for the direct
    /// class users when max_snatches_per_day changed.
    async fn propagate_user_class_changes(
        &self,
        class_name: &str,
        old_permissions: &[UserPermission],
        new_permissions: &[UserPermission],
        old_max_snatches_per_day: Option<i32>,
        new_max_snatches_per_day: Option<i32>,
    ) -> Result<()> {
        let permissions_changed = old_permissions != new_permissions;
        let max_snatches_changed = old_max_snatches_per_day != new_max_snatches_per_day;

        // Skip if nothing changed
        if !permissions_changed && !max_snatches_changed {
            return Ok(());
        }

        if permissions_changed {
            // Formula: new_permissions = (current - old_class) + new_class
            // Applied to users in the edited class and every descendant class
            // (classes whose previous_user_class chain leads back here).
            sqlx::query!(
                r#"
                    WITH RECURSIVE descendants AS (
                        SELECT name FROM user_classes WHERE name = $1
                        -- without ALL, it also ends if the classes form a cycle
                        UNION
                        SELECT uc.name
                        FROM user_classes uc
                        JOIN descendants d ON uc.previous_user_class = d.name
                    )
                    UPDATE users
                    SET permissions = (
                        SELECT COALESCE(array_agg(p), ARRAY[]::user_permissions_enum[])
                        FROM (
                            SELECT unnest(permissions) AS p
                            EXCEPT
                            SELECT unnest($2::user_permissions_enum[])
                            UNION
                            SELECT unnest($3::user_permissions_enum[])
                        ) AS combined
                    )
                    WHERE class_name IN (SELECT name FROM descendants)
                "#,
                class_name,
                old_permissions as &[UserPermission],
                new_permissions as &[UserPermission],
            )
            .execute(&self.pool)
            .await?;
        }

        // Only notify tracker if max_snatches_per_day changed
        if !max_snatches_changed {
            return Ok(());
        }

        let affected_user_ids = sqlx::query_scalar!(
            r#"
                UPDATE users
                SET max_snatches_per_day = $2
                WHERE class_name = $1
                RETURNING id
            "#,
            class_name,
            new_max_snatches_per_day,
        )
        .fetch_all(&self.pool)
        .await?;

        self.notify_tracker_of_snatch_limit(&affected_user_ids, new_max_snatches_per_day)
            .await;

        Ok(())
    }

    async fn notify_tracker_of_snatch_limit(
        &self,
        user_ids: &[i32],
        max_snatches_per_day: Option<i32>,
    ) {
        for &user_id in user_ids {
            let payload = APIUpdateUserMaxSnatchesPerDay {
                id: user_id as u32,
                max_snatches_per_day: max_snatches_per_day.map(|x| x as u32),
            };

            self.notify_tracker(
                Method::PUT,
                &["users", &user_id.to_string(), "max-snatches-per-day"],
                Some(&payload),
                &format!("update user {user_id} snatch limit"),
            )
            .await;
        }
    }

    pub async fn delete_user_class(&self, name: &str, target_class_name: &str) -> Result<()> {
        let deleted_class = self.get_user_class_by_name(name).await?;
        let target_class = self.get_user_class_by_name(target_class_name).await?;

        // same rules as `change_user_class`: permissions only change on a 1-hop promotion or demotion
        let mut added_permissions = Vec::new();
        let mut removed_permissions = Vec::new();
        if target_class.previous_user_class.as_deref() == Some(name) {
            added_permissions = target_class.new_permissions;
        } else if deleted_class.previous_user_class.as_deref() == Some(target_class_name) {
            removed_permissions = deleted_class.new_permissions;
        }

        let mut transaction = self.pool.begin().await?;

        // Migrate all users from the deleted class to the target class
        let moved_users = sqlx::query!(
            r#"
                WITH moved_users AS (
                    SELECT id, max_snatches_per_day FROM users WHERE class_name = $1 FOR UPDATE
                )
                UPDATE users
                SET class_name = $2,
                    max_snatches_per_day = $3,
                    permissions = (
                        SELECT COALESCE(array_agg(p), ARRAY[]::user_permissions_enum[])
                        FROM (
                            SELECT unnest(users.permissions) AS p
                            EXCEPT
                            SELECT unnest($4::user_permissions_enum[])
                            UNION
                            SELECT unnest($5::user_permissions_enum[])
                        ) AS combined
                    )
                FROM moved_users
                WHERE users.id = moved_users.id
                RETURNING
                    users.id,
                    moved_users.max_snatches_per_day IS DISTINCT FROM $3 AS "limit_changed!"
            "#,
            name,
            target_class_name,
            target_class.max_snatches_per_day,
            &removed_permissions as &[UserPermission],
            &added_permissions as &[UserPermission],
        )
        .fetch_all(&mut *transaction)
        .await?;

        // The classes promoted from the deleted class are now promoted from its previous class,
        // so that the forum items restricted to a class below it stay visible to them
        sqlx::query!(
            r#"
                UPDATE user_classes
                SET previous_user_class = (SELECT previous_user_class FROM user_classes WHERE name = $1)
                WHERE previous_user_class = $1
            "#,
            name
        )
        .execute(&mut *transaction)
        .await?;

        // The forum items restricted to the deleted class become restricted to the target class
        sqlx::query!(
            r#"
                UPDATE forum_categories
                SET minimum_user_class_name = $2
                WHERE minimum_user_class_name = $1
            "#,
            name,
            target_class_name
        )
        .execute(&mut *transaction)
        .await?;
        sqlx::query!(
            r#"
                UPDATE forum_sub_categories
                SET minimum_user_class_name = $2
                WHERE minimum_user_class_name = $1
            "#,
            name,
            target_class_name
        )
        .execute(&mut *transaction)
        .await?;

        // Delete the user class
        let result = sqlx::query!(r#"DELETE FROM user_classes WHERE name = $1"#, name)
            .execute(&mut *transaction)
            .await
            .map_err(|error| match &error {
                sqlx::Error::Database(database_error)
                    if database_error.constraint()
                        == Some("arcadia_settings_user_class_name_on_signup_fkey") =>
                {
                    Error::UserClassGivenOnSignup
                }
                _ => Error::CouldNotDeleteUserClass(error),
            })?;

        if result.rows_affected() == 0 {
            return Err(Error::UserClassNotFound(name.to_string()));
        }

        transaction.commit().await?;

        let users_with_new_limit: Vec<i32> = moved_users
            .iter()
            .filter(|user| user.limit_changed)
            .map(|user| user.id)
            .collect();
        self.notify_tracker_of_snatch_limit(
            &users_with_new_limit,
            target_class.max_snatches_per_day,
        )
        .await;

        Ok(())
    }

    pub async fn update_user_permissions(
        &self,
        user_id: i32,
        permissions: &[UserPermission],
    ) -> Result<()> {
        sqlx::query!(
            r#"
                UPDATE users
                SET permissions = $2
                WHERE id = $1
            "#,
            user_id,
            permissions as &[UserPermission]
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn lock_user_class(&self, user_id: i32, locked: bool) -> Result<()> {
        sqlx::query!(
            r#"
                UPDATE users
                SET class_locked = $2
                WHERE id = $1
            "#,
            user_id,
            locked
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Changes the user's class and updates their permissions accordingly.
    /// Set `notify_tracker` to false in tests to skip the HTTP call to the tracker.
    pub async fn change_user_class(
        &self,
        user_id: i32,
        new_class_name: &str,
        notify_tracker: bool,
    ) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        let new_limit = Self::change_user_class_tx(&mut tx, user_id, new_class_name).await?;
        tx.commit().await?;

        if notify_tracker && let Some(max_snatches_per_day) = new_limit {
            self.notify_tracker_of_snatch_limit(&[user_id], max_snatches_per_day)
                .await;
        }

        Ok(())
    }

    /// Returns the `max_snatches_per_day` of the new class, to send to the tracker once the
    /// transaction is committed, or `None` if the user already had this class.
    async fn change_user_class_tx(
        tx: &mut PgConnection,
        user_id: i32,
        new_class_name: &str,
    ) -> Result<Option<Option<i32>>> {
        let user = sqlx::query!(
            r#"
                SELECT class_name, permissions as "permissions: Vec<UserPermission>"
                FROM users
                WHERE id = $1
            "#,
            user_id
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(Error::UserWithIdNotFound(user_id))?;

        let old_class_name = user.class_name.as_str();
        if old_class_name == new_class_name {
            return Ok(None);
        }

        let classes = sqlx::query!(
            r#"
                SELECT name, previous_user_class, max_snatches_per_day,
                       new_permissions as "new_permissions: Vec<UserPermission>"
                FROM user_classes
                WHERE name = ANY($1)
            "#,
            &[old_class_name, new_class_name] as &[&str]
        )
        .fetch_all(&mut *tx)
        .await?;
        let find_class = |name: &str| {
            classes
                .iter()
                .find(|c| c.name == name)
                .ok_or_else(|| Error::UserClassNotFound(name.to_string()))
        };
        let old_class = find_class(old_class_name)?;
        let new_class = find_class(new_class_name)?;

        // Permissions only change on a 1-hop promotion or demotion
        let mut permissions = user.permissions;
        if new_class.previous_user_class.as_deref() == Some(old_class_name) {
            permissions.extend(new_class.new_permissions.iter().cloned());
        } else if old_class.previous_user_class.as_deref() == Some(new_class_name) {
            permissions.retain(|permission| !old_class.new_permissions.contains(permission));
        }
        // Also drops duplicates the user already had
        let mut updated_permissions = Vec::new();
        for permission in permissions {
            if !updated_permissions.contains(&permission) {
                updated_permissions.push(permission);
            }
        }

        // Update user's class and permissions
        sqlx::query!(
            r#"
                UPDATE users
                SET class_name = $2, permissions = $3, max_snatches_per_day = $4
                WHERE id = $1
            "#,
            user_id,
            new_class_name,
            &updated_permissions as &[UserPermission],
            new_class.max_snatches_per_day
        )
        .execute(&mut *tx)
        .await?;

        Ok(Some(new_class.max_snatches_per_day))
    }

    pub async fn find_users_lite(&self, username: &String) -> Result<Vec<UserLite>> {
        let found_users = sqlx::query_as!(
            UserLite,
            r#"
            SELECT id, username, warned, banned
            FROM users
            WHERE LOWER(username) LIKE LOWER('%' || $1 || '%')
            LIMIT 5
            "#,
            username
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::CouldNotSearchForUsers)?;

        Ok(found_users)
    }

    pub async fn find_user_lite(&self, user_id: i32) -> Result<UserLite> {
        sqlx::query_as!(
            UserLite,
            r#"SELECT id, username, warned, banned FROM users WHERE id = $1"#,
            user_id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::UserWithIdNotFound(user_id))
    }

    pub async fn get_user_torrent_clients(
        &self,
        user_id: i32,
    ) -> Result<Vec<crate::models::peer::TorrentClient>> {
        let clients = sqlx::query_as!(
            crate::models::peer::TorrentClient,
            r#"
            SELECT
                ip,
                port,
                MIN(created_at)::timestamptz AS "first_seen_at!",
                MAX(updated_at)::timestamptz AS "last_seen_at!",
                SUM(uploaded)::bigint AS "real_uploaded!",
                SUM(downloaded)::bigint AS "real_downloaded!",
                agent
            FROM peers
            WHERE user_id = $1
            GROUP BY agent, ip, port
            ORDER BY agent, ip, port
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(clients)
    }

    pub async fn search_users(
        &self,
        query: &SearchUsersQuery,
    ) -> Result<PaginatedResults<UserSearchResult>> {
        let limit = query.page_size as i64;
        let offset = (query.page - 1) as i64 * query.page_size as i64;
        let order_by = query.order_by.to_string();
        let is_asc = matches!(
            query.order_by_direction,
            crate::models::common::OrderByDirection::Asc
        );
        let filter = &query.filter;
        let searched_permissions = filter.permissions.as_deref().unwrap_or_default();
        let match_all_permissions =
            matches!(filter.permissions_match, Some(UserPermissionMatchMode::All));

        let results = sqlx::query_as!(
            UserSearchResult,
            r#"
            WITH RECURSIVE class_chain AS (
                SELECT name, 0 AS position
                FROM user_classes
                WHERE previous_user_class IS NULL
                  AND name IN (
                      SELECT previous_user_class FROM user_classes
                      WHERE previous_user_class IS NOT NULL
                  )
                UNION ALL
                SELECT uc.name, cc.position + 1
                FROM user_classes uc
                JOIN class_chain cc ON uc.previous_user_class = cc.name
            )
            SELECT id, username, avatar, class_name,
                   created_at AS "created_at?", last_seen AS "last_seen?",
                   uploaded AS "uploaded?", downloaded AS "downloaded?",
                   torrents AS "torrents?", title_groups AS "title_groups?",
                   title_group_comments AS "title_group_comments?",
                   forum_posts AS "forum_posts?", forum_threads AS "forum_threads?",
                   bonus_points AS "bonus_points?", seeding AS "seeding?", warned, banned,
                   paranoia_hidden_stats AS "paranoia_hidden_stats: Vec<DisplayableUserStats>",
                   (SELECT COUNT(*) FROM title_group_applied_tags WHERE created_by_id = users.id)
                       AS "title_group_tags_applied!"
            FROM users
            LEFT JOIN class_chain ON class_chain.name = users.class_name
            WHERE ($1::TEXT IS NULL OR LOWER(username) LIKE LOWER('%' || $1 || '%'))
              AND ($6::TIMESTAMPTZ IS NULL OR created_at >= $6)
              AND ($7::TIMESTAMPTZ IS NULL OR created_at <= $7)
              AND (COALESCE(cardinality($8::user_permissions_enum[]), 0) = 0
                   OR ($9 AND permissions @> $8)
                   OR (NOT $9 AND permissions && $8))
              AND NOT ($10 AND banned)
            ORDER BY
                CASE WHEN $2 = 'username' AND $3 THEN username END ASC,
                CASE WHEN $2 = 'username' AND NOT $3 THEN username END DESC,
                CASE WHEN $2 = 'created_at' AND $3 THEN created_at END ASC,
                CASE WHEN $2 = 'created_at' AND NOT $3 THEN created_at END DESC,
                CASE WHEN $2 = 'last_seen' AND $3 THEN last_seen END ASC,
                CASE WHEN $2 = 'last_seen' AND NOT $3 THEN last_seen END DESC,
                CASE WHEN $2 = 'uploaded' AND $3 THEN uploaded END ASC,
                CASE WHEN $2 = 'uploaded' AND NOT $3 THEN uploaded END DESC,
                CASE WHEN $2 = 'downloaded' AND $3 THEN downloaded END ASC,
                CASE WHEN $2 = 'downloaded' AND NOT $3 THEN downloaded END DESC,
                CASE WHEN $2 = 'torrents' AND $3 THEN torrents END ASC,
                CASE WHEN $2 = 'torrents' AND NOT $3 THEN torrents END DESC,
                CASE WHEN $2 = 'title_groups' AND $3 THEN title_groups END ASC,
                CASE WHEN $2 = 'title_groups' AND NOT $3 THEN title_groups END DESC,
                CASE WHEN $2 = 'title_group_comments' AND $3 THEN title_group_comments END ASC,
                CASE WHEN $2 = 'title_group_comments' AND NOT $3 THEN title_group_comments END DESC,
                CASE WHEN $2 = 'forum_posts' AND $3 THEN forum_posts END ASC,
                CASE WHEN $2 = 'forum_posts' AND NOT $3 THEN forum_posts END DESC,
                CASE WHEN $2 = 'forum_threads' AND $3 THEN forum_threads END ASC,
                CASE WHEN $2 = 'forum_threads' AND NOT $3 THEN forum_threads END DESC,
                CASE WHEN $2 = 'bonus_points' AND $3 THEN bonus_points END ASC,
                CASE WHEN $2 = 'bonus_points' AND NOT $3 THEN bonus_points END DESC,
                CASE WHEN $2 = 'seeding' AND $3 THEN seeding END ASC,
                CASE WHEN $2 = 'seeding' AND NOT $3 THEN seeding END DESC,
                CASE WHEN $2 = 'title_group_tags_applied' AND $3 THEN (SELECT COUNT(*) FROM title_group_applied_tags WHERE created_by_id = users.id) END ASC,
                CASE WHEN $2 = 'title_group_tags_applied' AND NOT $3 THEN (SELECT COUNT(*) FROM title_group_applied_tags WHERE created_by_id = users.id) END DESC,
                CASE WHEN $2 = 'class' AND $3 THEN class_chain.position END ASC,
                CASE WHEN $2 = 'class' AND NOT $3 THEN class_chain.position END DESC,
                CASE WHEN $2 = 'class' AND $3 THEN class_name END ASC,
                CASE WHEN $2 = 'class' AND NOT $3 THEN class_name END DESC
            LIMIT $4 OFFSET $5
            "#,
            filter.username,
            order_by,
            is_asc,
            limit,
            offset,
            filter.registered_after,
            filter.registered_before,
            searched_permissions as &[UserPermission],
            match_all_permissions,
            filter.hide_banned
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::CouldNotSearchForUsers)?;

        let total_items = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) as "count!"
            FROM users
            WHERE ($1::TEXT IS NULL OR LOWER(username) LIKE LOWER('%' || $1 || '%'))
              AND ($2::TIMESTAMPTZ IS NULL OR created_at >= $2)
              AND ($3::TIMESTAMPTZ IS NULL OR created_at <= $3)
              AND (COALESCE(cardinality($4::user_permissions_enum[]), 0) = 0
                   OR ($5 AND permissions @> $4)
                   OR (NOT $5 AND permissions && $4))
              AND NOT ($6 AND banned)
            "#,
            filter.username,
            filter.registered_after,
            filter.registered_before,
            searched_permissions as &[UserPermission],
            match_all_permissions,
            filter.hide_banned
        )
        .fetch_one(&self.pool)
        .await
        .map_err(Error::CouldNotSearchForUsers)?;

        Ok(PaginatedResults {
            results,
            page: query.page,
            page_size: query.page_size,
            total_items,
        })
    }

    /// Returns the ids of every user matching the filter, ignoring pagination. Used by the
    /// actions applied to all the matching users at once, so the system user (ID 1) is left out.
    pub async fn find_users_matching_filter(&self, filter: &UserSearchFilter) -> Result<Vec<i32>> {
        let searched_permissions = filter.permissions.as_deref().unwrap_or_default();
        let match_all_permissions =
            matches!(filter.permissions_match, Some(UserPermissionMatchMode::All));

        let user_ids = sqlx::query_scalar!(
            r#"
            SELECT id
            FROM users
            WHERE ($1::TEXT IS NULL OR LOWER(username) LIKE LOWER('%' || $1 || '%'))
              AND ($2::TIMESTAMPTZ IS NULL OR created_at >= $2)
              AND ($3::TIMESTAMPTZ IS NULL OR created_at <= $3)
              AND (COALESCE(cardinality($4::user_permissions_enum[]), 0) = 0
                   OR ($5 AND permissions @> $4)
                   OR (NOT $5 AND permissions && $4))
              AND NOT ($6 AND banned)
              AND id <> 1
            "#,
            filter.username,
            filter.registered_after,
            filter.registered_before,
            searched_permissions as &[UserPermission],
            match_all_permissions,
            filter.hide_banned
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::CouldNotSearchForUsers)?;

        Ok(user_ids)
    }

    pub async fn get_user_stats(&self, user_id: i32) -> Result<UserWithStats> {
        sqlx::query_as!(
            UserWithStats,
            r#"
            SELECT
                u.id,
                u.class_name,
                u.class_locked,
                u.warned,
                u.bonus_points,
                u.created_at,
                u.uploaded,
                u.downloaded,
                u.snatched,
                u.forum_posts,
                u.seeding_size,
                u.average_seeding_time,
                COALESCE(
                    (SELECT COUNT(*)
                     FROM torrents t
                     WHERE t.created_by_id = u.id),
                    0
                )::int as "torrent_uploads!",
                COALESCE(
                    (SELECT COUNT(DISTINCT eg.title_group_id)
                     FROM torrents t
                     INNER JOIN edition_groups eg ON t.edition_group_id = eg.id
                     WHERE t.created_by_id = u.id),
                    0
                )::int as "torrent_uploads_in_unique_title_groups!",
                COALESCE(
                    (SELECT COUNT(*)
                     FROM title_group_comments tgc
                     WHERE tgc.created_by_id = u.id),
                    0
                )::int as "title_group_comments!",
                COALESCE(
                    (SELECT COUNT(DISTINCT fp.forum_thread_id)
                     FROM forum_posts fp
                     WHERE fp.created_by_id = u.id),
                    0
                )::int as "forum_posts_in_unique_threads!"
            FROM users u
            WHERE u.id = $1
            "#,
            user_id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::UserWithIdNotFound(user_id))
    }

    /// Get the users that can still change class (not banned, not class locked and belonging to
    /// one of the given classes), along with the statistics needed to evaluate the requirements.
    /// The pagination is done with a keyset on the user id, `last_user_id` being exclusive.
    pub async fn get_users_with_stats(
        &self,
        limit: i64,
        last_user_id: i32,
        class_names: &[String],
    ) -> Result<Vec<UserWithStats>> {
        sqlx::query_as!(
            UserWithStats,
            r#"
            SELECT
                u.id,
                u.class_name,
                u.class_locked,
                u.warned,
                u.bonus_points,
                u.created_at,
                u.uploaded,
                u.downloaded,
                u.snatched,
                u.forum_posts,
                u.seeding_size,
                u.average_seeding_time,
                -- maintained by the repository on upload and recomputed by the maintenance task
                u.torrents as "torrent_uploads!",
                COALESCE(
                    (SELECT COUNT(DISTINCT eg.title_group_id)
                     FROM torrents t
                     INNER JOIN edition_groups eg ON t.edition_group_id = eg.id
                     WHERE t.created_by_id = u.id),
                    0
                )::int as "torrent_uploads_in_unique_title_groups!",
                -- maintained by the repository on comment creation and deletion
                u.title_group_comments,
                COALESCE(
                    (SELECT COUNT(DISTINCT fp.forum_thread_id)
                     FROM forum_posts fp
                     WHERE fp.created_by_id = u.id),
                    0
                )::int as "forum_posts_in_unique_threads!"
            FROM users u
            WHERE u.banned = false
              AND u.class_locked = false
              AND u.class_name = ANY($3::varchar[])
              AND u.id > $2
            ORDER BY u.id
            LIMIT $1
            "#,
            limit,
            last_user_id,
            class_names
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from)
    }

    /// Get the next class in the hierarchy for a user (the class that has previous_user_class = current class)
    pub async fn get_next_user_class(&self, current_class_name: &str) -> Result<Option<UserClass>> {
        sqlx::query_as!(
            UserClass,
            r#"
            SELECT
                name,
                new_permissions as "new_permissions: Vec<UserPermission>",
                max_snatches_per_day,
                automatic_promotion,
                automatic_demotion,
                promotion_allowed_while_warned,
                previous_user_class,
                required_account_age_in_days,
                required_ratio,
                required_torrent_uploads,
                required_torrent_uploads_in_unique_title_groups,
                required_uploaded,
                required_torrent_snatched,
                required_downloaded,
                required_forum_posts,
                required_forum_posts_in_unique_threads,
                required_title_group_comments,
                required_seeding_size,
                required_average_seeding_time_in_hours,
                promotion_cost_bonus_points
            FROM user_classes
            WHERE previous_user_class = $1
            "#,
            current_class_name
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from)
    }

    /// Bans users who haven't been active for the given number of days.
    /// Skips users who are already banned or have the ImmuneActivityPruning permission.
    /// Creates a warning entry for each banned user.
    /// Returns the ids of the banned users, which the caller must delete from the tracker.
    pub async fn ban_inactive_users(&self, inactive_days: i32) -> Result<Vec<i32>> {
        let mut tx = self.pool.begin().await?;

        let banned_user_ids = sqlx::query_scalar!(
            r#"
            UPDATE users
            SET banned = true, warned = true
            WHERE last_seen < NOW() - make_interval(days => $1)
              AND banned = false
              AND NOT ('immune_activity_pruning' = ANY(permissions))
            RETURNING id
            "#,
            inactive_days
        )
        .fetch_all(&mut *tx)
        .await?;

        if !banned_user_ids.is_empty() {
            sqlx::query!(
                r#"
                INSERT INTO user_warnings (user_id, created_by_id, reason, expires_at, ban)
                SELECT unnest($1::int[]), 1, $2, NULL, true
                "#,
                &banned_user_ids,
                &format!("Inactivity: {} days", inactive_days)
            )
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        Ok(banned_user_ids)
    }

    /// Deduct bonus points from a user and promote them to the next class
    pub async fn purchase_promotion(
        &self,
        user_id: i32,
        new_class_name: &str,
        bonus_points_cost: i64,
    ) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        Self::decrement_bonus_points_and_freeleech_tokens(&mut tx, user_id, bonus_points_cost, 0)
            .await?;

        // The debit locks the user, this also locks the class so that an edit of its permissions
        // can not miss them. An edit in progress is not waited for, as it may need this user.
        sqlx::query_scalar!(
            r#"
                SELECT c.name
                FROM users u
                JOIN user_classes c ON c.previous_user_class = u.class_name
                WHERE u.id = $1 AND c.name = $2
                  AND NOT u.class_locked
                  AND (NOT u.warned OR c.promotion_allowed_while_warned)
                FOR SHARE OF c SKIP LOCKED
            "#,
            user_id,
            new_class_name
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| {
            Error::PromotionNotAvailable("This promotion is no longer available".to_string())
        })?;

        Self::log_bonus_points_change_tx(
            &mut tx,
            user_id,
            BonusPointsLogAction::ShopPurchasePromotion,
            -bonus_points_cost,
            Some(new_class_name),
            None,
        )
        .await?;

        let new_limit = Self::change_user_class_tx(&mut tx, user_id, new_class_name).await?;

        tx.commit().await?;

        if let Some(max_snatches_per_day) = new_limit {
            self.notify_tracker_of_snatch_limit(&[user_id], max_snatches_per_day)
                .await;
        }

        Ok(())
    }
}
