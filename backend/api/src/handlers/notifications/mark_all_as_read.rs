use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpResponse,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_storage::{models::notification::NotificationKind, redis::RedisPoolInterface};

#[utoipa::path(
    post,
    operation_id = "Mark all notifications as read",
    tag = "Notification",
    path = "/api/notifications/{kind}/read-all",
    params(("kind" = NotificationKind, Path, description = "Kind of notifications to mark as read")),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "All the notifications of this kind were marked as read"),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    kind: Path<NotificationKind>,
    arc: Data<Arcadia<R>>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .mark_all_notifications_as_read(user.sub, kind.into_inner())
        .await?;

    Ok(HttpResponse::Ok().finish())
}
