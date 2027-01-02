use actix_web::web::Data;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use arcadia_common::error::Result;
use arcadia_macros::api_path;

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct GetTorrentTitleGroupQuery {
    torrent_id: i32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TorrentTitleGroupId {
    pub title_group_id: i32,
}

#[api_path(
    get,
    operation_id = "Get torrent title group id",
    tag = "Torrent",
    path = "/api/torrents/title-group-id",
    params(GetTorrentTitleGroupQuery)
)]
pub async fn exec(
    query: Query<GetTorrentTitleGroupQuery>,
    arc: Data<Arcadia>,
    _user: Authdata,
) -> Result<Reply<TorrentTitleGroupId>> {
    let title_group_id = arc
        .pool
        .get_torrent_title_group_id(query.torrent_id)
        .await?;

    Ok(Reply(TorrentTitleGroupId { title_group_id }))
}
