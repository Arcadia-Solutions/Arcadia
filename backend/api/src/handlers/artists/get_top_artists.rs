use crate::{Arcadia, services::top_service::parse_top_query};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_storage::models::top::{TopArtist, TopFilter, TopQuery};

#[utoipa::path(
    get,
    operation_id = "Get top artists",
    tag = "Artist",
    path = "/api/artists/top",
    params(TopQuery),
    responses(
        (status = 200, description = "The artists whose title groups were snatched the most in the period, cached when they are not filtered by tags", body=Vec<TopArtist>),
    )
)]
pub async fn exec(req: HttpRequest, arc: Data<Arcadia>) -> Result<HttpResponse> {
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

    Ok(HttpResponse::Ok().json(arc.pool.find_top_artists(&most_snatched).await?))
}
