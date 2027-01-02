use actix_web::{HttpRequest, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{title_group_public_rating::PublicRating, user::UserPermission};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

use crate::{
    Arcadia,
    extractors::Json,
    middlewares::auth_middleware::Authdata,
    reply::Reply,
    services::public_rating_service::{PublicRatingFetchFailure, refetch_public_ratings},
};

#[derive(Deserialize, ToSchema)]
pub struct RefetchTitleGroupPublicRatingsRequest {
    pub title_group_id: i32,
    /// the links of the title group, or of its master group, to refetch the ratings of, the others are ignored
    pub external_links: Vec<String>,
}

#[derive(Serialize, ToSchema)]
pub struct RefetchTitleGroupPublicRatingsResponse {
    /// every rating of the title group, including the ones refetched successfully
    #[schema(value_type = Vec<PublicRating>)]
    pub public_ratings: Value,
    /// the links whose provider failed, their stored rating, if any, is kept
    pub failures: Vec<PublicRatingFetchFailure>,
}

/// Asks the providers for the ratings, and returns the title group's ratings and the failures of the
/// providers
#[api_path(
    post,
    operation_id = "Refetch title group public ratings",
    tag = "Title Group",
    path = "/api/title-groups/public-ratings/refetch",
    security(
      ("http" = ["Bearer"])
    ),
    request_body = RefetchTitleGroupPublicRatingsRequest,
)]
pub async fn exec(
    form: Json<RefetchTitleGroupPublicRatingsRequest>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<RefetchTitleGroupPublicRatingsResponse>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::UseMaintenanceTools, req.path())
        .await?;

    let title_group = arc.pool.find_title_group(form.title_group_id).await?;

    let title_group_links = title_group.all_external_links();
    let external_links: Vec<String> = form
        .external_links
        .iter()
        .filter(|link| title_group_links.contains(link))
        .cloned()
        .collect();
    let failures = refetch_public_ratings(&arc, &external_links).await?;

    let title_group = arc.pool.find_title_group(title_group.id).await?;
    Ok(Reply(RefetchTitleGroupPublicRatingsResponse {
        public_ratings: title_group.public_ratings,
        failures,
    }))
}
