use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    common::PaginatedResults,
    forum::{ForumSearchQuery, ForumSearchResult},
};

#[api_path(
    get,
    operation_id = "Search forum",
    tag = "Search",
    path = "/api/search/forum",
    params(ForumSearchQuery),
    description = "Case insensitive"
)]
pub async fn exec(
    query: Query<ForumSearchQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<PaginatedResults<ForumSearchResult>>> {
    let results = arc.pool.search_forum_threads(&query, user.sub).await?;

    Ok(Reply(results))
}
