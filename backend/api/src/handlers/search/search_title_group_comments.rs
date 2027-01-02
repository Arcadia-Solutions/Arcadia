use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    common::PaginatedResults,
    title_group_comment::{TitleGroupCommentSearchQuery, TitleGroupCommentSearchResult},
};

#[api_path(
    get,
    operation_id = "Search title group comments",
    tag = "Search",
    path = "/api/search/title-group-comments",
    params(TitleGroupCommentSearchQuery),
    description = "Case insensitive"
)]
pub async fn exec(
    query: Query<TitleGroupCommentSearchQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<PaginatedResults<TitleGroupCommentSearchResult>>> {
    let results = arc.pool.search_title_group_comments(&query).await?;

    Ok(Reply(results))
}
