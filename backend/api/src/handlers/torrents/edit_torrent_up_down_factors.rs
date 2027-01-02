use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_macros::api_path;
use arcadia_shared::tracker::models::torrent::APIUpdateTorrentFactors;
use reqwest::Method;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use arcadia_common::error::Result;
use arcadia_storage::models::user::UserPermission;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct EditTorrentUpDownFactors {
    pub torrent_id: i32,
    pub upload_factor: i16,
    pub download_factor: i16,
}

#[api_path(
    put,
    operation_id = "Edit torrent factors",
    tag = "Torrent",
    path = "/api/torrents/up-down-factors",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Torrent upload/download factors updated"),
    )
)]
pub async fn exec(
    form: Json<EditTorrentUpDownFactors>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(
            user.sub,
            &UserPermission::EditTorrentUpDownFactors,
            req.path(),
        )
        .await?;

    arc.pool
        .update_torrent_up_down_factors(form.torrent_id, form.upload_factor, form.download_factor)
        .await?;

    arc.home_page_cache.latest_uploads.invalidate();

    // Notify tracker to update its in-memory state
    let payload = APIUpdateTorrentFactors {
        upload_factor: form.upload_factor,
        download_factor: form.download_factor,
    };

    arc.pool
        .notify_tracker(
            Method::PUT,
            &["torrents", &form.torrent_id.to_string(), "up-down-factors"],
            Some(&payload),
            "update torrent factors",
        )
        .await;

    Ok(HttpResponse::Ok().finish())
}
