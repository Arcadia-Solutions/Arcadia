use crate::Arcadia;
use actix_web::{
    HttpResponse,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::{
        common::PaginatedResults,
        title_group_rating::{TitleGroupRatingHierarchy, TitleGroupRatingSearchQuery},
    },
    validation::Validate,
};

#[utoipa::path(
    get,
    operation_id = "Search title group ratings",
    tag = "Search",
    path = "/api/search/title-group-ratings/title-group",
    params (TitleGroupRatingSearchQuery),
    description = "The ratings of a title group. The comment search is case insensitive",
    responses(
        (status = 200, description = "Successfully searched the title group ratings", body=PaginatedResults<TitleGroupRatingHierarchy>),
    )
)]
pub async fn exec(
    query: Query<TitleGroupRatingSearchQuery>,
    arc: Data<Arcadia>,
) -> Result<HttpResponse> {
    query.validate()?;

    let results = arc.pool.search_title_group_ratings(&query).await?;

    Ok(HttpResponse::Ok().json(results))
}
