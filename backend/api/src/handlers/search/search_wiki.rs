use crate::Arcadia;
use actix_web::{
    HttpResponse,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_storage::models::{
    common::PaginatedResults,
    wiki::{SearchWikiQuery, WikiSearchResult},
};

#[utoipa::path(
    get,
    operation_id = "Search wiki articles",
    tag = "Search",
    path = "/api/search/wiki",
    params(SearchWikiQuery),
    description = "Case insensitive wiki article search. Can search title only or title and body.",
    responses(
        (status = 200, description = "Successfully got the wiki articles", body = PaginatedResults<WikiSearchResult>),
    )
)]
pub async fn exec(query: Query<SearchWikiQuery>, arc: Data<Arcadia>) -> Result<HttpResponse> {
    let articles = arc.pool.search_wiki_articles(&query).await?;
    Ok(HttpResponse::Ok().json(articles))
}
