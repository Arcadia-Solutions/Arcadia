use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{torrent_request::TorrentRequestAndAssociatedData, user::UserPermission},
    repositories::notification_repository::MentionParent,
};
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct GetTorrentRequestQuery {
    id: i64,
}

#[api_path(
    get,
    operation_id = "Get torrent request",
    tag = "Torrent Request",
    path = "/api/torrent-requests",
    params(GetTorrentRequestQuery),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully got the torrent request with associated data", body=TorrentRequestAndAssociatedData),
    )
)]
pub async fn exec(
    arc: Data<Arcadia>,
    query: Query<GetTorrentRequestQuery>,
    user: Authdata,
) -> Result<HttpResponse> {
    let can_see_unfills = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::ManageUnfilledRequests)
        .await?;
    let torrent_request = arc
        .pool
        .find_torrent_request_hierarchy(query.id, user.sub, can_see_unfills)
        .await?;

    // Mark any torrent request comment notifications as read for this user
    let _ = arc
        .pool
        .mark_notification_torrent_request_comment_as_read(query.id, user.sub)
        .await;
    let _ = arc
        .pool
        .mark_notifications_mentions_as_read(MentionParent::TorrentRequest(query.id), user.sub)
        .await;

    Ok(HttpResponse::Ok().json(torrent_request))
}
