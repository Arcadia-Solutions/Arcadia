use crate::{Arcadia, reply::Reply, services::top_service::parse_top_query};
use actix_web::{HttpRequest, web::Data};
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
pub async fn exec(req: HttpRequest, arc: Data<Arcadia>) -> Result<Reply<Vec<TopArtist>>> {
    let query: TopQuery = parse_top_query(&req)?;

    let most_snatched = arc
        .top_artists_cache
        .find_or_rebuild(
            &query,
            arc.api.top_cache_seconds,
            arc.pool
                .find_most_snatched_artists(&TopFilter::from(&query)),
        )
        .await?;

    Ok(Reply(arc.pool.find_top_artists(&most_snatched).await?))
}
