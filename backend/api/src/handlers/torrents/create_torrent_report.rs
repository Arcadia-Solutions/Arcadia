use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::torrent_report::{TorrentReport, UserCreatedTorrentReport};

#[api_path(
    post,
    operation_id = "Create torrent report",
    tag = "Torrent",
    path = "/api/torrents/reports",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    form: Json<UserCreatedTorrentReport>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<TorrentReport>> {
    let report = arc.pool.report_torrent(&form, user.sub).await?;

    arc.home_page_cache.latest_uploads.invalidate();

    Ok(Reply(report))
}
