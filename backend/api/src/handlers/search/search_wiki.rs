use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    common::PaginatedResults,
    wiki::{SearchWikiQuery, WikiSearchResult},
};

#[api_path(
    get,
    operation_id = "Search wiki articles",
    tag = "Search",
    path = "/api/search/wiki",
    params(SearchWikiQuery),
    description = "Case insensitive wiki article search. Can search title only or title and body."
)]
pub async fn exec(
    query: Query<SearchWikiQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<PaginatedResults<WikiSearchResult>>> {
    let articles = arc.pool.search_wiki_articles(&query).await?;
    Ok(Reply(articles))
}
