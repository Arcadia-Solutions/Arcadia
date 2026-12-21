use crate::Arcadia;
use arcadia_common::error::Result;
use arcadia_storage::redis::RedisPoolInterface;
use reqwest::Method;

/// The demo database is reset to the fixtures every day at midnight UTC.
pub const DEMO_RESET_SCHEDULE: &str = "0 0 0 * * *";

/// The fixtures the demo database is reset to, only embedded when `api.demo_mode` is enabled at
/// build time (see build.rs).
#[cfg(demo_mode)]
pub const DEMO_FIXTURES: Option<&str> = Some(include_str!(
    "../../../storage/migrations/fixtures/fixtures.sql"
));
#[cfg(not(demo_mode))]
pub const DEMO_FIXTURES: Option<&str> = None;

/// Resets the database to the `fixtures`, along with what keeps a copy of its data. Returns the
/// number of users whose tokens were invalidated.
pub async fn reset_demo<R: RedisPoolInterface>(
    arc: &Arcadia<R>,
    fixtures: &'static str,
) -> Result<u64> {
    let highest_user_id = arc.pool.reset_database_to_fixtures(fixtures).await?;

    // Right after the reset, so the tracker stops flushing its updates of the previous database
    // into this one as soon as possible
    arc.pool
        .notify_tracker(
            Method::POST,
            &["reload"],
            None::<&()>,
            "reload the users and torrents",
        )
        .await;

    // The cached settings can differ from the fixtures' (e.g. the default css sheet was renamed)
    *arc.settings.lock() = arc.pool.get_arcadia_settings().await?;

    // The fixture users must not be reachable with the tokens issued before the reset
    let previous_user_ids: Vec<i32> = (1..=highest_user_id).collect();
    arc.auth
        .token_invalidations
        .invalidate(&previous_user_ids)
        .await?;

    Ok(highest_user_id as u64)
}
