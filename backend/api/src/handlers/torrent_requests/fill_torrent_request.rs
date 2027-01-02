use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::torrent_request::TorrentRequestFill;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TorrentRequestFillResponse {
    pub filler_is_uploader: bool,
}

#[api_path(
    post,
    operation_id = "Fill torrent request",
    tag = "Torrent Request",
    path = "/api/torrent-requests/fill",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    torrent_request_fill: Json<TorrentRequestFill>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<TorrentRequestFillResponse>> {
    let filler_is_uploader = arc
        .pool
        .fill_torrent_request(
            torrent_request_fill.torrent_id,
            torrent_request_fill.torrent_request_id,
            user.sub,
        )
        .await?;

    Ok(Reply(TorrentRequestFillResponse { filler_is_uploader }))
}
