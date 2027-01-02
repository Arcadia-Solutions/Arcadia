use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::{HttpRequest, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    torrent_stats::{TorrentStatsQuery, TorrentStatsResponse},
    user::UserPermission,
};

use crate::middlewares::auth_middleware::Authdata;

/// Only returns the deleted torrents and the title groups per release year when no grouping is
/// selected
#[api_path(
    get,
    operation_id = "Get torrent stats",
    tag = "Stats",
    path = "/api/stats/torrents",
    params(TorrentStatsQuery),
    security(("http" = ["Bearer"])),
)]
pub async fn exec(
    query: Query<TorrentStatsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<TorrentStatsResponse>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ViewStatsDetails, req.path())
        .await?;

    let response = arc.pool.get_torrent_stats(&query).await?;

    Ok(Reply(response))
}
