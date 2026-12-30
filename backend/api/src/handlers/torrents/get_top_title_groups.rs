use crate::{Arcadia, services::top_service::parse_top_query};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_storage::models::top::{TopFilter, TopQuery, TopTitleGroup};

#[utoipa::path(
    get,
    operation_id = "Get top title groups",
    tag = "Torrent",
    path = "/api/torrents/top",
    params(TopQuery),
    responses(
        (status = 200, description = "The title groups whose torrents were snatched the most in the period, cached when they are not filtered by tags", body=Vec<TopTitleGroup>),
    )
)]
pub async fn exec(req: HttpRequest, arc: Data<Arcadia>) -> Result<HttpResponse> {
    let query: TopQuery = parse_top_query(&req)?;

    let most_snatched = arc
        .top_title_groups_cache
        .find_or_rebuild(
            &query,
            arc.api.top_cache_seconds,
            arc.pool
                .find_most_snatched_title_groups(&TopFilter::from(&query)),
        )
        .await?;

    Ok(HttpResponse::Ok().json(arc.pool.find_top_title_groups(&most_snatched).await?))
}
