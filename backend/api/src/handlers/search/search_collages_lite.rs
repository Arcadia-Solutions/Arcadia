use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::collage::{CollageLite, SearchCollagesLiteQuery};

#[api_path(
    get,
    operation_id = "Search collages lite",
    tag = "Search",
    path = "/api/search/collages/lite",
    params(SearchCollagesLiteQuery),
    description = "Case insensitive"
)]
pub async fn exec(
    query: Query<SearchCollagesLiteQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<Vec<CollageLite>>> {
    let collages = arc.pool.search_collages_lite(&query).await?;

    Ok(Reply(collages))
}
