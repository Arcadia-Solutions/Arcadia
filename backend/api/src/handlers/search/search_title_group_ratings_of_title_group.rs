use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{
        common::PaginatedResults,
        title_group_rating::{TitleGroupRatingHierarchy, TitleGroupRatingSearchQuery},
    },
    validation::Validate,
};

#[api_path(
    get,
    operation_id = "Search title group ratings",
    tag = "Search",
    path = "/api/search/title-group-ratings/title-group",
    params(TitleGroupRatingSearchQuery),
    description = "The ratings of a title group. The comment search is case insensitive"
)]
pub async fn exec(
    query: Query<TitleGroupRatingSearchQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<PaginatedResults<TitleGroupRatingHierarchy>>> {
    query.validate()?;

    let results = arc.pool.search_title_group_ratings(&query).await?;

    Ok(Reply(results))
}
