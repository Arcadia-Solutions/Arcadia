use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::series::SeriesLite;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, ToSchema, IntoParams)]
pub struct SearchSeriesLiteQuery {
    pub name: String,
}

#[api_path(
    get,
    operation_id = "Search series lite",
    tag = "Search",
    path = "/api/search/series/lite",
    params(SearchSeriesLiteQuery),
    description = "Case insensitive"
)]
pub async fn exec(
    query: Query<SearchSeriesLiteQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<Vec<SeriesLite>>> {
    let series = arc.pool.search_series_lite(&query.name, 7).await?;

    Ok(Reply(series))
}
