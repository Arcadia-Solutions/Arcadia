use crate::{Arcadia, extractors::QsQuery, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::top::{TopArtist, TopFilter, TopQuery};

/// The artists whose title groups were snatched the most in the period, cached when they are not
/// filtered by tags
#[api_path(
    get,
    operation_id = "Get top artists",
    tag = "Artist",
    path = "/api/artists/top",
    params(TopQuery)
)]
pub async fn exec(query: QsQuery<TopQuery>, arc: Data<Arcadia>) -> Result<Reply<Vec<TopArtist>>> {
    let most_snatched = arc
        .top_artists_cache
        .find_or_rebuild(
            &query,
            arc.api.top_cache_seconds,
            arc.pool
                .find_most_snatched_artists(&TopFilter::from(&*query)),
        )
        .await?;

    Ok(Reply(arc.pool.find_top_artists(&most_snatched).await?))
}
