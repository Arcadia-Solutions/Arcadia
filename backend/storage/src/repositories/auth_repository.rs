use crate::{
    connection_pool::ConnectionPool,
    models::{
        arcadia_settings::ArcadiaSettings,
        common::PaginatedResults,
        invitation::Invitation,
        unauthorized_access::{SearchUnauthorizedAccessQuery, UnauthorizedAccess},
        user::{
            APIKey, APIKeyScope, CreatedAPIKey, Login, Register, User, UserCreatedAPIKey,
            UserLiteAvatar, UserPermission, UserSearchFilter,
        },
    },
};
use arcadia_common::error::{Error, Result};
use arcadia_shared::tracker::models::user::APIInsertUser;
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use chrono::{DateTime, Duration, Utc};
use rand::{
    distr::{Alphanumeric, SampleString},
    rng,
};
use reqwest::Method;
use sha2::{Digest, Sha256};
use sqlx::types::ipnetwork::IpNetwork;
use std::sync::LazyLock;

pub const MAXIMUM_API_KEYS_PER_USER: i64 = 15;

const API_KEY_LENGTH: usize = 40;

const TWO_FACTOR_AUTHENTICATION_RECOVERY_CODES_AMOUNT: usize = 10;
const TWO_FACTOR_AUTHENTICATION_RECOVERY_CODE_LENGTH: usize = 16;

/// API keys, password reset tokens and recovery codes are never stored as is, only their sha256 hash is.
fn hash_secret(secret: &str) -> [u8; 32] {
    Sha256::digest(secret.as_bytes()).into()
}

/// Verified against when the username of a login does not exist, so that answering takes as long
/// as for an existing user and the response time does not reveal which usernames exist.
#[expect(
    clippy::unwrap_used,
    reason = "hashing only fails on invalid argon2 params, the defaults are valid"
)]
static DUMMY_PASSWORD_HASH: LazyLock<String> = LazyLock::new(|| {
    Argon2::default()
        .hash_password(b"dummy password")
        .unwrap()
        .to_string()
});

pub static PASSWORD_RESET_TOKEN_DURATION: LazyLock<Duration> = LazyLock::new(|| Duration::days(1));
pub const REQUESTED_PASSWORD_RESET_TOKEN_HOURS: i32 = 1;

const PASSWORD_RESET_TOKEN_LENGTH: usize = 50;

impl ConnectionPool {
    pub async fn does_username_exist(&self, username: &str) -> Result<bool> {
        let result = sqlx::query!(
            "SELECT EXISTS(SELECT 1 FROM users WHERE LOWER(username) = LOWER($1))",
            username
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(result.exists.unwrap_or(false))
    }

    pub async fn create_user(
        &self,
        user: &Register,
        from_ip: IpNetwork,
        password_hash: &str,
        invitation: &Option<Invitation>,
        arcadia_settings: &ArcadiaSettings,
    ) -> Result<User> {
        let passkey = self.generate_unused_passkey().await?;

        // Check username availability first
        if self.does_username_exist(&user.username).await? {
            return Err(Error::UsernameAlreadyExists);
        }

        let mut tx = self.pool.begin().await?;

        let registered_user = sqlx::query_as!(
            User,
            r#"
                INSERT INTO users (username, email, password_hash, registered_from_ip, passkey, class_name, css_sheet_name, permissions, max_snatches_per_day, uploaded, downloaded, bonus_points, freeleech_tokens)
                SELECT $1, $2, $3, $4, $5, $6, $7, uc.new_permissions, uc.max_snatches_per_day, $8, $9, $10, $11
                FROM user_classes uc
                WHERE uc.name = $6::VARCHAR(30)
                RETURNING id, username, avatar, email, password_hash, registered_from_ip, created_at,
                          description, uploaded, real_uploaded, downloaded, real_downloaded, last_seen,
                          class_name, class_locked, permissions as "permissions: Vec<UserPermission>",
                          title_groups, edition_groups, torrents, forum_posts, forum_threads,
                          title_group_comments, title_group_ratings, request_comments, artist_comments, seeding, leeching,
                          snatched, seeding_size, requests_filled, collages_started, requests_voted,
                          average_seeding_time, invited, invitations, bonus_points, freeleech_tokens,
                          warned, banned, passkey, css_sheet_name, current_streak,
                          highest_streak, custom_title, max_snatches_per_day,
                          irc_password, irc_site_embed_enabled, show_upload_method, show_slug_icons,
                          two_factor_authentication_secret IS NOT NULL AS "two_factor_authentication_enabled!"
            "#,
            &user.username,
            &user.email,
            password_hash,
            from_ip,
            passkey,
            arcadia_settings.user_class_name_on_signup,
            arcadia_settings.default_css_sheet_name,
            arcadia_settings.default_user_uploaded_on_registration,
            arcadia_settings.default_user_downloaded_on_registration,
            arcadia_settings.default_user_bonus_points_on_registration,
            arcadia_settings.default_user_freeleech_tokens_on_registration
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(Error::CouldNotCreateUser)?;

        if let Some(inv) = invitation {
            // the invitation is only consumed when it is still unused, so that two
            // registrations racing on the same key can not both claim it
            let consumed = sqlx::query!(
                r#"
                UPDATE invitations SET receiver_id = $1 WHERE id = $2 AND receiver_id IS NULL;
                "#,
                registered_user.id,
                inv.id
            )
            .execute(&mut *tx)
            .await?;

            if consumed.rows_affected() != 1 {
                // dropping the transaction rolls the created user back
                return Err(Error::InvitationKeyAlreadyUsed);
            }

            sqlx::query!(
                r#"
                UPDATE users SET invited = invited + 1 WHERE id = $1;
                "#,
                inv.sender_id
            )
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        Ok(registered_user)
    }

    pub async fn find_user_with_password(&self, login: &Login) -> Result<User> {
        let user = sqlx::query_as!(
            User,
            r#"
                SELECT id, username, avatar, email, password_hash, registered_from_ip, created_at,
                       description, uploaded, real_uploaded, downloaded, real_downloaded, last_seen,
                       class_name, class_locked, permissions as "permissions: Vec<UserPermission>",
                       title_groups, edition_groups, torrents, forum_posts, forum_threads,
                       title_group_comments, title_group_ratings, request_comments, artist_comments, seeding, leeching,
                       snatched, seeding_size, requests_filled, collages_started, requests_voted,
                       average_seeding_time, invited, invitations, bonus_points, freeleech_tokens,
                       warned, banned, passkey, css_sheet_name, current_streak,
                       highest_streak, custom_title, max_snatches_per_day, irc_password, irc_site_embed_enabled, show_upload_method, show_slug_icons,
                       two_factor_authentication_secret IS NOT NULL AS "two_factor_authentication_enabled!"
                FROM users
                WHERE username = $1
            "#,
            login.username
        )
        .fetch_optional(&self.pool)
        .await?;

        let password_hash = user
            .as_ref()
            .map_or(DUMMY_PASSWORD_HASH.as_str(), |user| &user.password_hash);
        Argon2::default()
            .verify_password(login.password.as_bytes(), password_hash)
            .map_err(|_| Error::WrongUsernameOrPassword)?;

        user.ok_or(Error::WrongUsernameOrPassword)
    }

    /// Finds the user owning the given API key and the scopes granted to that key, while
    /// marking the key as used.
    ///
    /// Marking the key only happens once a minute, as every request authenticated with an API
    /// key goes through here: writing on each of them would make the requests of a single key
    /// serialize on the row lock of that key.
    pub async fn find_user_id_and_scopes_with_api_key(
        &self,
        api_key: &str,
    ) -> Result<(i32, Vec<APIKeyScope>)> {
        let value_hash = hash_secret(api_key);

        let api_key = sqlx::query!(
            r#"
            WITH usable_api_key AS (
                SELECT api_keys.id, api_keys.user_id, api_keys.scopes, api_keys.last_used_at
                FROM api_keys
                JOIN users ON users.id = api_keys.user_id
                WHERE api_keys.value_hash = $1 AND users.banned = FALSE
            ), mark_as_used AS (
                UPDATE api_keys SET last_used_at = NOW()
                WHERE id = (
                    SELECT id FROM usable_api_key
                    WHERE last_used_at IS NULL OR last_used_at < NOW() - INTERVAL '1 minute'
                )
            )
            SELECT user_id as "user_id!", scopes as "scopes!: Vec<APIKeyScope>"
            FROM usable_api_key
            "#,
            &value_hash[..]
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::InvalidAPIKeyOrBanned)?;

        Ok((api_key.user_id, api_key.scopes))
    }

    pub async fn find_api_keys(&self, current_user_id: i32) -> Result<Vec<APIKey>> {
        let api_keys = sqlx::query_as!(
            APIKey,
            r#"
            SELECT id, created_at, last_used_at, name, last_four,
                   scopes as "scopes: Vec<APIKeyScope>"
            FROM api_keys
            WHERE user_id = $1
            ORDER BY created_at DESC
            "#,
            current_user_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(api_keys)
    }

    pub async fn delete_api_key(&self, api_key_id: i64, current_user_id: i32) -> Result<()> {
        let deleted_api_keys = sqlx::query!(
            r#"DELETE FROM api_keys WHERE id = $1 AND user_id = $2"#,
            api_key_id,
            current_user_id
        )
        .execute(&self.pool)
        .await?
        .rows_affected();

        if deleted_api_keys == 0 {
            return Err(Error::APIKeyNotFound);
        }

        Ok(())
    }

    pub async fn find_user_with_id(&self, id: i32) -> Result<User> {
        sqlx::query_as!(
            User,
            r#"
                SELECT id, username, avatar, email, password_hash, registered_from_ip, created_at,
                       description, uploaded, real_uploaded, downloaded, real_downloaded, last_seen,
                       class_name, class_locked, permissions as "permissions: Vec<UserPermission>",
                       title_groups, edition_groups, torrents, forum_posts, forum_threads,
                       title_group_comments, title_group_ratings, request_comments, artist_comments, seeding, leeching,
                       snatched, seeding_size, requests_filled, collages_started, requests_voted,
                       average_seeding_time, invited, invitations, bonus_points, freeleech_tokens,
                       warned, banned, passkey, css_sheet_name, current_streak,
                       highest_streak, custom_title, max_snatches_per_day, irc_password, irc_site_embed_enabled, show_upload_method, show_slug_icons,
                       two_factor_authentication_secret IS NOT NULL AS "two_factor_authentication_enabled!"
                FROM users
                WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::WrongUsernameOrPassword)
    }

    pub async fn create_api_key(
        &self,
        created_api_key: &UserCreatedAPIKey,
        current_user_id: i32,
    ) -> Result<CreatedAPIKey> {
        let value: String = Alphanumeric.sample_string(&mut rng(), API_KEY_LENGTH);
        let value_hash = hash_secret(&value);

        // the insertion only happens while the user is below the maximum, so no row is
        // returned once they reached it
        let api_key = sqlx::query_as!(
            APIKey,
            r#"
            INSERT INTO api_keys (name, value_hash, last_four, scopes, user_id)
            SELECT $1::VARCHAR, $2::BYTEA, $3::VARCHAR, $4::api_key_scope_enum[], $5::INT
            WHERE (SELECT COUNT(*) FROM api_keys WHERE user_id = $5) < $6
            RETURNING id, created_at, last_used_at, name, last_four,
                      scopes as "scopes: Vec<APIKeyScope>"
            "#,
            created_api_key.name,
            &value_hash[..],
            &value[value.len() - 4..],
            &created_api_key.scopes as &[APIKeyScope],
            current_user_id,
            MAXIMUM_API_KEYS_PER_USER
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::CouldNotCreateAPIKey)?
        .ok_or(Error::TooManyAPIKeys(MAXIMUM_API_KEYS_PER_USER))?;

        Ok(CreatedAPIKey { api_key, value })
    }

    pub async fn user_has_permission(
        &self,
        user_id: i32,
        permission: &UserPermission,
    ) -> Result<bool> {
        let result = sqlx::query_scalar!(
            r#"
            SELECT EXISTS(
                SELECT 1 FROM users WHERE id = $1 AND $2 = ANY(permissions)
            ) as "exists!"
            "#,
            user_id,
            permission as &UserPermission
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(result)
    }

    pub async fn require_permission(
        &self,
        user_id: i32,
        permission: &UserPermission,
        path: &str,
    ) -> Result<()> {
        let has_permission = self.user_has_permission(user_id, permission).await?;

        if !has_permission {
            // Log unauthorized access
            let _ = sqlx::query!(
                r#"
                INSERT INTO unauthorized_accesses (user_id, missing_permission, path)
                VALUES ($1, $2, $3)
                "#,
                user_id,
                permission as &UserPermission,
                path
            )
            .execute(&self.pool)
            .await;

            return Err(Error::from(permission.clone()));
        }

        Ok(())
    }

    /// Filtering on permissions reveals which permissions a user has, so it is only allowed for
    /// staff members that may also set and view them.
    pub async fn require_user_search_filter_permission(
        &self,
        user_id: i32,
        filter: &UserSearchFilter,
        path: &str,
    ) -> Result<()> {
        if filter
            .permissions
            .as_ref()
            .is_some_and(|permissions| !permissions.is_empty())
        {
            self.require_permission(user_id, &UserPermission::SetAndViewUserPermissions, path)
                .await?;
        }

        Ok(())
    }

    pub async fn find_unauthorized_accesses(
        &self,
        query: SearchUnauthorizedAccessQuery,
    ) -> Result<PaginatedResults<UnauthorizedAccess>> {
        let total_items: i64 = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) AS "count!"
            FROM unauthorized_accesses
            WHERE ($1::INT IS NULL OR user_id = $1)
              AND created_at >= $2
              AND created_at <= $3
              AND ($4::user_permissions_enum IS NULL OR missing_permission = $4)
            "#,
            query.user_id,
            query.from_date,
            query.to_date,
            query.permission.clone() as Option<UserPermission>
        )
        .fetch_one(&self.pool)
        .await?;

        let rows = sqlx::query!(
            r#"
            SELECT
                ua.id,
                ua.created_at,
                u.id as user_id,
                u.username,
                u.class_name,
                u.banned,
                u.avatar,
                u.warned,
                u.custom_title,
                ua.missing_permission as "missing_permission: UserPermission",
                ua.path
            FROM unauthorized_accesses ua
            JOIN users u ON ua.user_id = u.id
            WHERE ($1::INT IS NULL OR ua.user_id = $1)
              AND ua.created_at >= $2
              AND ua.created_at <= $3
              AND ($4::user_permissions_enum IS NULL OR ua.missing_permission = $4)
            ORDER BY
              CASE WHEN $5 = 'missing_permission' AND $6 = 'asc' THEN ua.missing_permission END ASC,
              CASE WHEN $5 = 'missing_permission' AND $6 = 'desc' THEN ua.missing_permission END DESC,
              CASE WHEN $5 = 'created_at' AND $6 = 'asc' THEN ua.created_at END ASC,
              CASE WHEN $5 = 'created_at' AND $6 = 'desc' THEN ua.created_at END DESC,
              CASE WHEN $5 = 'username' AND $6 = 'asc' THEN u.username END ASC,
              CASE WHEN $5 = 'username' AND $6 = 'desc' THEN u.username END DESC,
              CASE WHEN $5 = 'path' AND $6 = 'asc' THEN ua.path END ASC,
              CASE WHEN $5 = 'path' AND $6 = 'desc' THEN ua.path END DESC,
              ua.created_at DESC
            OFFSET ($7 - 1) * LEAST($8, 100)
            LIMIT LEAST($8, 100)
            "#,
            query.user_id,
            query.from_date,
            query.to_date,
            query.permission as Option<UserPermission>,
            query.sort_by_column.to_string(),
            query.sort_by_direction.to_string(),
            query.page as i32,
            query.page_size as i32
        )
        .fetch_all(&self.pool)
        .await?;

        let results = rows
            .into_iter()
            .map(|row| UnauthorizedAccess {
                id: row.id,
                created_at: row.created_at,
                user: UserLiteAvatar {
                    id: row.user_id,
                    username: row.username,
                    class_name: row.class_name,
                    banned: row.banned,
                    avatar: row.avatar,
                    warned: row.warned,
                    custom_title: row.custom_title,
                },
                missing_permission: row.missing_permission,
                path: row.path,
            })
            .collect();

        Ok(PaginatedResults {
            results,
            total_items,
            page: query.page as u32,
            page_size: query.page_size.min(100) as u32,
        })
    }

    pub async fn update_user_password_hash(&self, user_id: i32, password_hash: &str) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE users SET password_hash = $2 WHERE id = $1
            "#,
            user_id,
            password_hash
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn find_user_two_factor_authentication_secret(
        &self,
        user_id: i32,
    ) -> Result<Option<String>> {
        let secret = sqlx::query_scalar!(
            r#"
            SELECT two_factor_authentication_secret FROM users WHERE id = $1
            "#,
            user_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(secret)
    }

    /// Enables two factor authentication with the given secret and returns new recovery codes.
    /// `last_used_step` is the step of the code that confirmed the secret, so it cannot be
    /// replayed to log in.
    pub async fn enable_user_two_factor_authentication(
        &self,
        user_id: i32,
        secret: &str,
        last_used_step: i64,
    ) -> Result<Vec<String>> {
        let recovery_codes: Vec<String> = (0..TWO_FACTOR_AUTHENTICATION_RECOVERY_CODES_AMOUNT)
            .map(|_| {
                Alphanumeric
                    .sample_string(&mut rng(), TWO_FACTOR_AUTHENTICATION_RECOVERY_CODE_LENGTH)
            })
            .collect();
        let recovery_code_hashes: Vec<Vec<u8>> = recovery_codes
            .iter()
            .map(|code| hash_secret(code).to_vec())
            .collect();

        let result = sqlx::query!(
            r#"
            UPDATE users
            SET two_factor_authentication_secret = $2,
                two_factor_authentication_last_used_step = $3,
                two_factor_authentication_recovery_code_hashes = $4
            WHERE id = $1 AND two_factor_authentication_secret IS NULL
            "#,
            user_id,
            secret,
            last_used_step,
            &recovery_code_hashes
        )
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(Error::TwoFactorAuthenticationAlreadyEnabled);
        }

        Ok(recovery_codes)
    }

    pub async fn disable_user_two_factor_authentication(&self, user_id: i32) -> Result<()> {
        let result = sqlx::query!(
            r#"
            UPDATE users
            SET two_factor_authentication_secret = NULL,
                two_factor_authentication_last_used_step = NULL,
                two_factor_authentication_recovery_code_hashes = '{}'
            WHERE id = $1 AND two_factor_authentication_secret IS NOT NULL
            "#,
            user_id
        )
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(Error::TwoFactorAuthenticationNotEnabled);
        }

        Ok(())
    }

    /// Consumes a recovery code. Returns `false` when the user has no such code left.
    pub async fn use_two_factor_authentication_recovery_code(
        &self,
        user_id: i32,
        recovery_code: &str,
    ) -> Result<bool> {
        let recovery_code_hash = hash_secret(recovery_code);
        let result = sqlx::query!(
            r#"
            UPDATE users
            SET two_factor_authentication_recovery_code_hashes =
                array_remove(two_factor_authentication_recovery_code_hashes, $2)
            WHERE id = $1 AND $2 = ANY(two_factor_authentication_recovery_code_hashes)
            "#,
            user_id,
            &recovery_code_hash[..]
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() == 1)
    }

    /// Marks the TOTP step of a code as used. Returns `false` when a code of this step or of a
    /// later one was already accepted, so each code only works once, or when the secret the code
    /// was checked against was replaced in the meantime.
    pub async fn use_two_factor_authentication_step(
        &self,
        user_id: i32,
        secret: &str,
        step: i64,
    ) -> Result<bool> {
        let result = sqlx::query!(
            r#"
            UPDATE users
            SET two_factor_authentication_last_used_step = $3
            WHERE id = $1
              AND two_factor_authentication_secret = $2
              AND (two_factor_authentication_last_used_step IS NULL
                   OR two_factor_authentication_last_used_step < $3)
            "#,
            user_id,
            secret,
            step
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() == 1)
    }

    /// Creates a single use token allowing an unauthenticated user to set a new password,
    /// and returns it along with the moment it expires. A user only ever has one valid token,
    /// so creating a new one revokes the previous one.
    pub async fn create_password_reset_token(
        &self,
        user_id: i32,
    ) -> Result<(String, DateTime<Utc>)> {
        let token = Alphanumeric.sample_string(&mut rng(), PASSWORD_RESET_TOKEN_LENGTH);
        let expires_at = Utc::now() + *PASSWORD_RESET_TOKEN_DURATION;

        sqlx::query!(
            r#"
            INSERT INTO password_reset_tokens (value_hash, user_id, expires_at)
            VALUES ($1, $2, $3)
            ON CONFLICT (user_id) DO UPDATE
            SET value_hash = EXCLUDED.value_hash, expires_at = EXCLUDED.expires_at, created_at = NOW()
            "#,
            &hash_secret(&token)[..],
            user_id,
            expires_at
        )
        .execute(&self.pool)
        .await?;

        Ok((token, expires_at))
    }

    /// Creates a password reset token for the user with this email, who asked for it themselves.
    /// Returns `None` when there is no such active user, or when they still have a valid token, so
    /// that other people can neither revoke it nor flood the user with emails.
    pub async fn create_requested_password_reset_token(
        &self,
        email: &str,
    ) -> Result<Option<String>> {
        let token = Alphanumeric.sample_string(&mut rng(), PASSWORD_RESET_TOKEN_LENGTH);

        // The system user and the default email of the administrator are left out, the site does
        // not own domain.com. The lock keeps the email from being changed until the token is
        // created, as changing it revokes the token.
        let result = sqlx::query!(
            r#"
            INSERT INTO password_reset_tokens (value_hash, user_id, expires_at)
            SELECT $1, id, NOW() + make_interval(hours => $3)
            FROM users
            WHERE email = $2 AND NOT banned AND id <> 1 AND email <> 'admin@domain.com'
            FOR KEY SHARE
            ON CONFLICT (user_id) DO UPDATE
            SET value_hash = EXCLUDED.value_hash, expires_at = EXCLUDED.expires_at, created_at = NOW()
            WHERE password_reset_tokens.expires_at <= NOW()
            "#,
            &hash_secret(&token)[..],
            email,
            REQUESTED_PASSWORD_RESET_TOKEN_HOURS
        )
        .execute(&self.pool)
        .await?;

        Ok((result.rows_affected() == 1).then_some(token))
    }

    /// A staff member may have replaced this token while the email was being sent.
    pub async fn revoke_undelivered_password_reset_token(&self, token: &str) -> Result<()> {
        sqlx::query!(
            "DELETE FROM password_reset_tokens WHERE value_hash = $1",
            &hash_secret(token)[..]
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Revokes the password reset token of the user, if they have one. Called when they change their
    /// password, so that a link that has been superseded by it can not be used anymore.
    pub async fn revoke_password_reset_token(&self, user_id: i32) -> Result<()> {
        sqlx::query!(
            r#"
            DELETE FROM password_reset_tokens WHERE user_id = $1
            "#,
            user_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Returns the id of the user the password reset token belongs to, without consuming it.
    pub async fn find_password_reset_token_user(&self, token: &str) -> Result<i32> {
        sqlx::query_scalar!(
            r#"
            SELECT user_id FROM password_reset_tokens WHERE value_hash = $1 AND expires_at > NOW()
            "#,
            &hash_secret(token)[..]
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::InvalidOrExpiredPasswordResetToken)
    }

    /// Changes the password of the user and consumes the token they got from
    /// [`Self::find_password_reset_token_user`], unless it was revoked or replaced since.
    pub async fn reset_user_password(
        &self,
        user_id: i32,
        token: &str,
        password_hash: &str,
    ) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        // locks the user before the token, like a change of their email does
        sqlx::query!(
            r#"
            UPDATE users SET password_hash = $2 WHERE id = $1
            "#,
            user_id,
            password_hash
        )
        .execute(&mut *tx)
        .await?;

        let result = sqlx::query!(
            r#"
            DELETE FROM password_reset_tokens
            WHERE value_hash = $1 AND user_id = $2 AND expires_at > NOW()
            "#,
            &hash_secret(token)[..],
            user_id
        )
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() == 0 {
            return Err(Error::InvalidOrExpiredPasswordResetToken);
        }

        tx.commit().await?;

        Ok(())
    }

    pub async fn set_irc_password(&self, user_id: i32, password: &str) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE users SET irc_password = $2 WHERE id = $1
            "#,
            user_id,
            password
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn generate_unused_passkey(&self) -> Result<String> {
        loop {
            let passkey = Alphanumeric.sample_string(&mut rng(), 32);
            let taken = sqlx::query_scalar!(
                "SELECT EXISTS(SELECT 1 FROM users WHERE passkey = $1)",
                passkey
            )
            .fetch_one(&self.pool)
            .await?;
            if taken != Some(true) {
                return Ok(passkey);
            }
        }
    }

    /// Replaces the user's passkey with a new one and informs the tracker,
    /// which stops accepting announces made with the previous passkey.
    /// Banned users are refused so they can not get back on the tracker.
    pub async fn reset_passkey(&self, user_id: i32) -> Result<String> {
        let passkey = self.generate_unused_passkey().await?;

        let max_snatches_per_day = sqlx::query_scalar!(
            r#"
            UPDATE users SET passkey = $2 WHERE id = $1 AND banned = false
            RETURNING max_snatches_per_day
            "#,
            user_id,
            passkey
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::AccountBanned)?;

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
            &format!("reset passkey of user {user_id}"),
        )
        .await;

        Ok(passkey)
    }

    pub async fn find_user_by_username(&self, username: &str) -> Result<User> {
        sqlx::query_as!(
            User,
            r#"
                SELECT id, username, avatar, email, password_hash, registered_from_ip, created_at,
                       description, uploaded, real_uploaded, downloaded, real_downloaded, last_seen,
                       class_name, class_locked, permissions as "permissions: Vec<UserPermission>",
                       title_groups, edition_groups, torrents, forum_posts, forum_threads,
                       title_group_comments, title_group_ratings, request_comments, artist_comments, seeding, leeching,
                       snatched, seeding_size, requests_filled, collages_started, requests_voted,
                       average_seeding_time, invited, invitations, bonus_points, freeleech_tokens,
                       warned, banned, passkey, css_sheet_name, current_streak,
                       highest_streak, custom_title, max_snatches_per_day, irc_password, irc_site_embed_enabled, show_upload_method, show_slug_icons,
                       two_factor_authentication_secret IS NOT NULL AS "two_factor_authentication_enabled!"
                FROM users
                WHERE username = $1
            "#,
            username
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| Error::UserNotFound(username.to_string()))
    }

    pub async fn create_refresh_token(
        &self,
        jti: &str,
        user_id: i32,
        issued_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Result<()> {
        sqlx::query!(
            "INSERT INTO refresh_tokens (jti_hash, user_id, issued_at, expires_at)
             VALUES ($1, $2, $3, $4)",
            &hash_secret(jti),
            user_id,
            issued_at,
            expires_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Consumes the refresh token, returns false if it was already redeemed, expired, issued
    /// before the user's tokens were invalidated or never issued.
    pub async fn redeem_refresh_token(&self, jti: &str) -> Result<bool> {
        let result = sqlx::query!(
            "DELETE FROM refresh_tokens
             USING users
             WHERE refresh_tokens.jti_hash = $1
               AND users.id = refresh_tokens.user_id
               AND refresh_tokens.expires_at > NOW()
               AND (users.tokens_invalidated_at IS NULL
                    OR refresh_tokens.issued_at > users.tokens_invalidated_at)",
            &hash_secret(jti)
        )
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected() == 1)
    }

    pub async fn delete_expired_refresh_tokens(&self) -> Result<u64> {
        let result = sqlx::query!("DELETE FROM refresh_tokens WHERE expires_at <= NOW()")
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected())
    }

    pub async fn invalidate_users_tokens(
        &self,
        user_ids: &[i32],
        invalidated_at: DateTime<Utc>,
    ) -> Result<()> {
        sqlx::query!(
            "UPDATE users SET tokens_invalidated_at = GREATEST(tokens_invalidated_at, $2)
             WHERE id = ANY($1)",
            user_ids,
            invalidated_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Returns the id and the token invalidation date of the users whose tokens were invalidated
    /// after `since`.
    pub async fn find_token_invalidations_since(
        &self,
        since: DateTime<Utc>,
    ) -> Result<Vec<(i32, DateTime<Utc>)>> {
        let rows = sqlx::query!(
            r#"SELECT id, tokens_invalidated_at AS "tokens_invalidated_at!"
               FROM users WHERE tokens_invalidated_at > $1"#,
            since
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| (row.id, row.tokens_invalidated_at))
            .collect())
    }
}
