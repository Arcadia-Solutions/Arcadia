use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::notification::NotificationCounts;

#[api_path(
    get,
    operation_id = "Get notification counts",
    tag = "Notification",
    path = "/api/notifications/counts",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(arc: Data<Arcadia>, user: Authdata) -> Result<Reply<NotificationCounts>> {
    let counts = arc.pool.find_notification_counts(user.sub).await?;

    Ok(Reply(counts))
}
