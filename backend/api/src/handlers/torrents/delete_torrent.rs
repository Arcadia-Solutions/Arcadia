use crate::services::home_cache_service::{HomeCacheSection, invalidate_home_cache};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use reqwest::Method;

use chrono::Local;

use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use arcadia_common::error::{Error, Result};
use arcadia_storage::{
    models::{torrent::TorrentToDelete, user::UserPermission},
    redis::RedisPoolInterface,
};

#[utoipa::path(
    delete,
    operation_id = "Delete torrent",
    tag = "Torrent",
    path = "/api/torrents",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Torrent deleted"),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    form: Json<TorrentToDelete>,
    arc: Data<Arcadia<R>>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    let has_permission = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::DeleteTorrent)
        .await?;

    if !has_permission {
        let torrent = arc.pool.find_torrent(form.id).await?;

        if torrent.created_by_id != user.sub {
            arc.pool
                .require_permission(user.sub, &UserPermission::DeleteTorrent, req.path())
                .await?;
        }

        let hours_since_upload = (Local::now() - torrent.created_at).num_hours();
        if hours_since_upload >= 24 {
            return Err(Error::TorrentDeletionWindowExpired);
        }
    }

    arc.pool.remove_torrent(&form, user.sub).await?;

    arc.pool
        .notify_tracker(
            Method::DELETE,
            &["torrents", &form.id.to_string()],
            None::<&()>,
            "mark torrent as deleted",
        )
        .await;
    // after notifying the tracker, so that a slow or unreachable redis can't delay the tracker
    // learning about the change, which affects announces
    invalidate_home_cache(&arc, &[HomeCacheSection::LatestUploads]).await;

    Ok(HttpResponse::Ok().finish())
}
