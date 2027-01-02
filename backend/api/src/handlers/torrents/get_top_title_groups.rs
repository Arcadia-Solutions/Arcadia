use crate::{Arcadia, extractors::QsQuery, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::top::{TopFilter, TopQuery, TopTitleGroup};

/// The title groups whose torrents were snatched the most in the period, cached when they are not
/// filtered by tags
#[api_path(
    get,
    operation_id = "Get top title groups",
    tag = "Torrent",
    path = "/api/torrents/top",
    params(TopQuery)
)]
pub async fn exec(
    query: QsQuery<TopQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<Vec<TopTitleGroup>>> {
    let most_snatched = arc
        .top_title_groups_cache
        .find_or_rebuild(
            &query,
            arc.api.top_cache_seconds,
            arc.pool
                .find_most_snatched_title_groups(&TopFilter::from(&*query)),
        )
        .await?;

    Ok(Reply(arc.pool.find_top_title_groups(&most_snatched).await?))
}
