use arcadia_shared::tracker::models::user::UserDeletionReason;
use arcadia_storage::{
    connection_pool::ConnectionPool,
    services::{
        token_invalidation_service::TokenInvalidations, tracker_service::delete_users_from_tracker,
    },
};
use std::sync::Arc;

pub async fn ban_inactive_users(
    pool: Arc<ConnectionPool>,
    token_invalidations: Arc<TokenInvalidations>,
) -> Result<u64, Box<dyn std::error::Error>> {
    let settings = pool.get_arcadia_settings().await?;

    let Some(inactive_days) = settings.inactive_user_ban_after_days else {
        log::debug!("Inactive user ban is disabled, skipping");
        return Ok(0);
    };

    let banned_user_ids = pool.ban_inactive_users(inactive_days).await?;
    // the banned users must not keep using the tokens they were issued
    token_invalidations.invalidate(&banned_user_ids).await?;
    // one request per user, so a slow tracker must not delay the invalidation of the tokens
    delete_users_from_tracker(&pool, &banned_user_ids, UserDeletionReason::Banned).await;
    log::info!("Banned {} inactive users", banned_user_ids.len());
    Ok(banned_user_ids.len() as u64)
}
