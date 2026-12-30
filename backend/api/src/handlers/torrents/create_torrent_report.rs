use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::models::torrent_report::{TorrentReport, UserCreatedTorrentReport};

#[utoipa::path(
    post,
    operation_id = "Create torrent report",
    tag = "Torrent",
    path = "/api/torrents/reports",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Torrent successfully reported", body=TorrentReport),
    )
)]
pub async fn exec(
    form: Json<UserCreatedTorrentReport>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    let report = arc.pool.report_torrent(&form, user.sub).await?;

    arc.home_page_cache.latest_uploads.invalidate();

    Ok(HttpResponse::Ok().json(report))
}
