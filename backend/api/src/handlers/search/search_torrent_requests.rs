use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::common::PaginatedResults;
use arcadia_storage::models::torrent_request::{
    SearchTorrentRequestsQuery, TorrentRequestWithTitleGroupLite,
};

#[api_path(
    get,
    operation_id = "Search torrent requests",
    tag = "Search",
    path = "/api/search/torrent-requests",
    params(SearchTorrentRequestsQuery)
)]
pub async fn exec(
    arc: Data<Arcadia>,
    query: Query<SearchTorrentRequestsQuery>,
) -> Result<Reply<PaginatedResults<TorrentRequestWithTitleGroupLite>>> {
    let results = arc.pool.search_torrent_requests(&query, None).await?;
    Ok(Reply(results))
}
