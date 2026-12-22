use crate::connection_pool::ConnectionPool;
use arcadia_common::error::Result;
use chrono::{Duration, Utc};
use parking_lot::RwLock;
use std::{
    collections::HashMap,
    sync::{Arc, LazyLock},
};

pub static AUTH_TOKEN_SHORT_DURATION: LazyLock<Duration> = LazyLock::new(|| Duration::hours(1));
pub static AUTH_TOKEN_LONG_DURATION: LazyLock<Duration> = LazyLock::new(|| Duration::days(1));
/// Each refresh issues a new refresh token, so this bounds the inactivity of a session rather than
/// its total duration.
pub static REFRESH_TOKEN_SHORT_DURATION: LazyLock<Duration> = LazyLock::new(|| Duration::hours(3));
pub static REFRESH_TOKEN_LONG_DURATION: LazyLock<Duration> = LazyLock::new(|| Duration::days(90));

/// The token invalidations are saved in the database, and the recent ones are kept in memory so
/// that checking the authentication token of a request does not query the database. An
/// authentication token never outlives [`AUTH_TOKEN_LONG_DURATION`], so the older invalidations
/// can not reject any of them anymore. The refresh tokens are checked against the database when
/// they are redeemed.
pub struct TokenInvalidations {
    pool: Arc<ConnectionPool>,
    /// user id -> timestamp of the latest invalidation of their tokens
    invalidation_timestamps: RwLock<HashMap<i32, i64>>,
}

impl TokenInvalidations {
    pub async fn load(pool: Arc<ConnectionPool>) -> Result<Self> {
        let invalidation_timestamps = pool
            .find_token_invalidations_since(Utc::now() - *AUTH_TOKEN_LONG_DURATION)
            .await?
            .into_iter()
            .map(|(user_id, invalidated_at)| (user_id, invalidated_at.timestamp()))
            .collect();
        Ok(Self {
            pool,
            invalidation_timestamps: RwLock::new(invalidation_timestamps),
        })
    }

    /// Invalidates every token issued to the users so far. The users do not need to exist: the
    /// invalidation then only applies until the next restart.
    pub async fn invalidate(&self, user_ids: &[i32]) -> Result<()> {
        let now = Utc::now();
        self.pool.invalidate_users_tokens(user_ids, now).await?;

        let oldest_relevant_timestamp = (now - *AUTH_TOKEN_LONG_DURATION).timestamp();
        let mut invalidation_timestamps = self.invalidation_timestamps.write();
        invalidation_timestamps.retain(|_, timestamp| *timestamp > oldest_relevant_timestamp);
        // a concurrent invalidation may have saved a later timestamp already
        for user_id in user_ids {
            invalidation_timestamps
                .entry(*user_id)
                .and_modify(|timestamp| *timestamp = (*timestamp).max(now.timestamp()))
                .or_insert(now.timestamp());
        }
        Ok(())
    }

    /// Whether an authentication token issued to the user at `issued_at` (a timestamp) was
    /// invalidated.
    pub fn is_invalidated(&self, user_id: i32, issued_at: i64) -> bool {
        // a token that is issued after the invalidation date is valid as it's a fresh one
        // whereas old tokens should be treated as invalid
        self.invalidation_timestamps
            .read()
            .get(&user_id)
            .is_some_and(|invalidated_at| issued_at <= *invalidated_at)
    }
}
