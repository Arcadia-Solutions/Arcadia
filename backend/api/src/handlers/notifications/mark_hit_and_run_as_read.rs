use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpResponse,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;

#[api_path(
    post,
    operation_id = "Mark hit and run notification as read",
    tag = "Notification",
    path = "/api/notifications/hit-and-runs/{torrent_id}/read",
    params(("torrent_id" = i32, Path, description = "Torrent id")),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "The hit and run notification for this torrent was marked as read"),
    )
)]
pub async fn exec(
    torrent_id: Path<i32>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .mark_hit_and_run_as_read(user.sub, torrent_id.into_inner())
        .await?;

    Ok(HttpResponse::Ok().finish())
}
