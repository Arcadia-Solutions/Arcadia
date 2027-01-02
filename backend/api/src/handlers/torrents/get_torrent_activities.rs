use actix_web::{
    HttpRequest,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    common::{OrderByDirection, PaginatedResults},
    torrent_activity::{TorrentActivityAndUser, TorrentActivityOfTorrentOrderByColumn},
    user::UserPermission,
};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};

#[derive(Debug, Deserialize, IntoParams)]
pub struct GetTorrentActivitiesOfTorrentQuery {
    torrent_id: i32,
    page: u32,
    page_size: u32,
    order_by_column: TorrentActivityOfTorrentOrderByColumn,
    order_by_direction: OrderByDirection,
}

/// The activities of every user on the torrent
#[api_path(
    get,
    operation_id = "Get torrent activities",
    tag = "Torrent",
    path = "/api/torrents/activities",
    params(GetTorrentActivitiesOfTorrentQuery),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<GetTorrentActivitiesOfTorrentQuery>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<Reply<PaginatedResults<TorrentActivityAndUser>>> {
    arc.pool
        .require_permission(
            user.sub,
            &UserPermission::ViewTorrentPeersAndActivities,
            req.path(),
        )
        .await?;

    let activities = arc
        .pool
        .get_torrent_activities_of_torrent(
            query.torrent_id,
            query.page,
            query.page_size,
            query.order_by_column,
            query.order_by_direction,
        )
        .await?;

    Ok(Reply(activities))
}
