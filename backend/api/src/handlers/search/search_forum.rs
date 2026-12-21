use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpResponse,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_storage::models::{
    common::PaginatedResults,
    forum::{ForumSearchQuery, ForumSearchResult},
};

#[utoipa::path(
    get,
    operation_id = "Search forum",
    tag = "Search",
    path = "/api/search/forum",
    params (ForumSearchQuery),
    description = "Case insensitive",
    responses(
        (status = 200, description = "Successfully got the series and some data about them", body=PaginatedResults<ForumSearchResult>),
    )
)]
pub async fn exec(
    query: Query<ForumSearchQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    let results = arc.pool.search_forum_threads(&query, user.sub).await?;

    Ok(HttpResponse::Ok().json(results))
}
