use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::series::{SearchSeriesQuery, SeriesSearchResponse};

#[api_path(
    get,
    operation_id = "Search series",
    tag = "Search",
    path = "/api/search/series",
    params(SearchSeriesQuery),
    description = "Case insensitive"
)]
pub async fn exec(
    query: Query<SearchSeriesQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<SeriesSearchResponse>> {
    let series = arc.pool.search_series(&query).await?;

    Ok(Reply(series))
}
