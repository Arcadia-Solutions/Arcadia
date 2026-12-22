use crate::connection_pool::ConnectionPool;
use arcadia_common::error::{Error, Result};
use sqlx::PgConnection;

impl ConnectionPool {
    /// Moves the hit and runs through their lifecycle: a user who stopped seeding too early gets a
    /// pending one, which is cancelled if they seed again and confirmed otherwise. A confirmed one
    /// is permanent. Nothing changes while the hit and runs are disabled.
    ///
    /// Returns the amount of hit and runs that were cancelled, confirmed or created.
    pub async fn update_hit_and_runs(&self) -> Result<u64> {
        let settings = self.get_arcadia_settings().await?;
        let Some(seed_time_requirement_hours) = settings.seed_time_requirement_hours else {
            return Ok(0);
        };

        let mut transaction = self.pool.begin().await?;

        let cancelled = sqlx::query!(
            r#"
            DELETE FROM hit_and_runs har
            USING torrent_activities ta, torrents t, users u
            WHERE har.confirmed_at IS NULL
              AND ta.user_id = har.user_id AND ta.torrent_id = har.torrent_id
              AND t.id = har.torrent_id
              AND u.id = har.user_id
              AND (
                  ta.total_seed_time >= $1::BIGINT * 3600
                  OR ta.last_seen_seeding_at > har.created_at
                  OR t.deleted_at IS NOT NULL
                  OR u.banned
              )
            "#,
            i64::from(seed_time_requirement_hours)
        )
        .execute(&mut *transaction)
        .await?
        .rows_affected();

        // marked as unread again, so the user is also notified of the confirmation
        let confirmed = sqlx::query!(
            r#"
            UPDATE hit_and_runs
            SET confirmed_at = NOW(), read_status = FALSE
            WHERE confirmed_at IS NULL
              AND created_at <= NOW() - make_interval(hours => $1)
            "#,
            settings.hit_and_run_confirmation_after_hours
        )
        .execute(&mut *transaction)
        .await?
        .rows_affected();

        // the uploaders never complete the download of their own torrents
        let created = sqlx::query!(
            r#"
            INSERT INTO hit_and_runs (user_id, torrent_id)
            SELECT ta.user_id, ta.torrent_id
            FROM torrent_activities ta
            JOIN torrents t ON t.id = ta.torrent_id AND t.deleted_at IS NULL
            JOIN users u ON u.id = ta.user_id AND NOT u.banned
            WHERE (ta.completed_at IS NOT NULL OR t.created_by_id = ta.user_id)
              AND ta.total_seed_time < $1::BIGINT * 3600
              AND COALESCE(ta.last_seen_seeding_at, ta.completed_at) <= NOW() - make_interval(hours => $2)
              AND NOT EXISTS (
                  SELECT 1 FROM peers p
                  WHERE p.torrent_id = ta.torrent_id AND p.user_id = ta.user_id
                    AND p.seeder AND p.active
              )
            ON CONFLICT (user_id, torrent_id) DO NOTHING
            "#,
            i64::from(seed_time_requirement_hours),
            settings.hit_and_run_notification_after_hours
        )
        .execute(&mut *transaction)
        .await?
        .rows_affected();

        if let (Some(threshold), Some(message)) = (
            settings.hit_and_run_warning_threshold,
            &settings.hit_and_run_warning_message,
        ) {
            Self::warn_users_for_hit_and_runs(
                &mut transaction,
                threshold,
                settings.hit_and_run_warning_duration_days,
                message,
            )
            .await?;
        }

        transaction.commit().await?;

        Ok(cancelled + confirmed + created)
    }

    /// Warns the users with at least `threshold` confirmed hit and runs they were not warned for
    /// yet, and sends them `message`.
    async fn warn_users_for_hit_and_runs(
        connection: &mut PgConnection,
        threshold: i32,
        warning_duration_days: i32,
        message: &str,
    ) -> Result<()> {
        let warned_user_ids = sqlx::query_scalar!(
            r#"
            WITH marked AS (
                UPDATE hit_and_runs
                SET warned_at = NOW()
                WHERE confirmed_at IS NOT NULL
                  AND warned_at IS NULL
                  AND user_id IN (
                      SELECT har.user_id
                      FROM hit_and_runs har
                      JOIN torrents t ON t.id = har.torrent_id AND t.deleted_at IS NULL
                      JOIN users u ON u.id = har.user_id AND NOT u.banned
                      WHERE har.confirmed_at IS NOT NULL AND har.warned_at IS NULL
                      GROUP BY har.user_id
                      HAVING COUNT(*) >= $1::INT
                  )
                RETURNING user_id
            )
            SELECT DISTINCT user_id AS "user_id!" FROM marked
            "#,
            threshold
        )
        .fetch_all(&mut *connection)
        .await?;

        if warned_user_ids.is_empty() {
            return Ok(());
        }

        sqlx::query!(
            "UPDATE users SET warned = TRUE WHERE id = ANY($1)",
            &warned_user_ids
        )
        .execute(&mut *connection)
        .await?;

        sqlx::query!(
            r#"
            INSERT INTO user_warnings (user_id, created_by_id, reason, expires_at, ban)
            SELECT unnest($1::int[]), 1, 'Too many hit and runs', NOW() + make_interval(days => $2), FALSE
            "#,
            &warned_user_ids,
            warning_duration_days
        )
        .execute(&mut *connection)
        .await?;

        Self::send_batch_messages_tx(
            connection,
            1,
            &warned_user_ids,
            "You have been warned for your hit and runs",
            message,
            true,
        )
        .await
    }

    /// The amount of confirmed hit and runs of the user, `None` when the hit and runs are disabled.
    pub async fn count_hit_and_runs(&self, user_id: i32) -> Result<Option<i64>> {
        Ok(sqlx::query_scalar!(
            r#"
            SELECT (
                SELECT COUNT(*)
                FROM hit_and_runs har
                JOIN torrents t ON t.id = har.torrent_id AND t.deleted_at IS NULL
                WHERE har.user_id = $1 AND har.confirmed_at IS NOT NULL
            ) AS "count!"
            FROM arcadia_settings
            WHERE seed_time_requirement_hours IS NOT NULL
            "#,
            user_id
        )
        .fetch_optional(&self.pool)
        .await?)
    }

    pub async fn mark_hit_and_run_as_read(&self, user_id: i32, torrent_id: i32) -> Result<()> {
        sqlx::query!(
            "UPDATE hit_and_runs SET read_status = TRUE WHERE user_id = $1 AND torrent_id = $2",
            user_id,
            torrent_id
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotMarkNotificationAsRead)?;

        Ok(())
    }
}
