use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{common::PaginatedResults, title_group_tag::TitleGroupTagLite};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct SearchTitleGroupTagsLiteQuery {
    pub name: String,
    pub page: u32,
    pub page_size: u32,
}

#[api_path(
    get,
    operation_id = "Search title group tags lite",
    tag = "Search",
    path = "/api/search/title-group-tags/lite",
    params(SearchTitleGroupTagsLiteQuery),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<SearchTitleGroupTagsLiteQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<PaginatedResults<TitleGroupTagLite>>> {
    let results = arc
        .pool
        .search_title_group_tags_lite(&query.name, query.page, query.page_size)
        .await?;

    Ok(Reply(results))
}
