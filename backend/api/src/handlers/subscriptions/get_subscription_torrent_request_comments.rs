use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::common::PaginatedResults;
use arcadia_storage::models::subscription::SearchSubscriptionsQuery;
use arcadia_storage::models::torrent_request::TorrentRequestWithTitleGroupLite;

use arcadia_storage::models::torrent_request::{
    SearchTorrentRequestsQuery, TorrentRequestSearchOrderBy,
};

#[api_path(
    get,
    operation_id = "Get torrent request comments subscriptions",
    tag = "Subscription",
    path = "/api/subscriptions/torrent-request-comments",
    params(SearchSubscriptionsQuery),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<SearchSubscriptionsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<PaginatedResults<TorrentRequestWithTitleGroupLite>>> {
    let torrent_request_search = SearchTorrentRequestsQuery {
        title_group_name: None,
        tags: None,
        order_by: TorrentRequestSearchOrderBy::CreatedAt,
        order_by_direction: query.order_by_direction,
        include_filled: true,
        page: Some(query.page as i64),
        page_size: Some(query.page_size as i64),
    };

    let results = arc
        .pool
        .search_torrent_requests(&torrent_request_search, Some((user.sub, &query)))
        .await?;

    Ok(Reply(results))
}
