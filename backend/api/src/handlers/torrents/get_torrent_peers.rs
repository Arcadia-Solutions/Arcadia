use actix_web::{
    HttpRequest,
    web::{Data, Query},
};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{peer::PublicPeer, user::UserPermission};

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct GetTorrentPeersQuery {
    torrent_id: i32,
}

#[api_path(
    get,
    operation_id = "Get torrent peers",
    tag = "Torrent",
    path = "/api/torrents/peers",
    params(GetTorrentPeersQuery)
)]
pub async fn exec(
    query: Query<GetTorrentPeersQuery>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<Reply<Vec<PublicPeer>>> {
    arc.pool
        .require_permission(
            user.sub,
            &UserPermission::ViewTorrentPeersAndActivities,
            req.path(),
        )
        .await?;

    let peers = arc
        .pool
        .get_torrent_peers(query.torrent_id, user.sub)
        .await?;

    Ok(Reply(peers))
}
