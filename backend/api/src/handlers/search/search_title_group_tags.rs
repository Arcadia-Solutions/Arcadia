use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    common::PaginatedResults,
    title_group_tag::{SearchTitleGroupTagsQuery, TitleGroupTagEnriched},
};

#[api_path(
    get,
    operation_id = "Search title group tags",
    tag = "Search",
    path = "/api/search/title-group-tags",
    params(SearchTitleGroupTagsQuery),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<SearchTitleGroupTagsQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<PaginatedResults<TitleGroupTagEnriched>>> {
    let results = arc.pool.search_title_group_tags(&query).await?;

    Ok(Reply(results))
}
