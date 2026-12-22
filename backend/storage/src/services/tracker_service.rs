use crate::connection_pool::ConnectionPool;
use arcadia_shared::tracker::models::user::{APIDeleteUser, UserDeletionReason};
use reqwest::Method;

/// Makes the tracker refuse the announces of the users from now on, until they are inserted again.
pub async fn delete_users_from_tracker(
    pool: &ConnectionPool,
    user_ids: &[i32],
    reason: UserDeletionReason,
) {
    for user_id in user_ids {
        pool.notify_tracker(
            Method::DELETE,
            &["users", &user_id.to_string()],
            Some(&APIDeleteUser { reason }),
            &format!("delete user {user_id} ({reason:?})"),
        )
        .await;
    }
}
