use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    collage::{CollageSearchResult, SearchCollagesQuery},
    common::PaginatedResults,
};

#[api_path(
    get,
    operation_id = "Search collages",
    tag = "Search",
    path = "/api/search/collages",
    params(SearchCollagesQuery),
    description = "Case insensitive"
)]
pub async fn exec(
    query: Query<SearchCollagesQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<PaginatedResults<CollageSearchResult>>> {
    let collages = arc.pool.search_collages(&query).await?;

    Ok(Reply(collages))
}
