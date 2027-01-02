use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::notification::Notifications;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct GetNotificationsQuery {
    pub include_read: bool,
}

#[api_path(
    get,
    operation_id = "Get notifications",
    tag = "Notification",
    path = "/api/notifications",
    params (GetNotificationsQuery),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<GetNotificationsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<Notifications>> {
    let notifications = arc
        .pool
        .find_all_notifications(user.sub, query.include_read)
        .await?;

    Ok(Reply(notifications))
}
