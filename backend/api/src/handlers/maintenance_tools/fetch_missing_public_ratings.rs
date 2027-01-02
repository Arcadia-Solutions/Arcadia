use crate::{
    Arcadia,
    middlewares::auth_middleware::Authdata,
    reply::Reply,
    services::public_rating_service::{create_public_ratings_to_fetch, spawn_public_ratings_fetch},
};
use actix_web::{HttpRequest, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserPermission;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct FetchMissingPublicRatingsResponse {
    /// the (external link, provider) rows created or reassigned to another provider, the provider
    /// never having been asked about the link
    pub created_ratings_amount: u64,
}

/// Creates the missing ratings of every title group's external links, they are fetched in the
/// background
#[api_path(
    post,
    operation_id = "Fetch missing public ratings",
    tag = "Maintenance Tools",
    path = "/api/maintenance-tools/fetch-missing-public-ratings",
    security(
        ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<FetchMissingPublicRatingsResponse>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::UseMaintenanceTools, req.path())
        .await?;

    let external_links = arc.pool.find_all_title_groups_external_links().await?;
    let created_ratings_amount = create_public_ratings_to_fetch(&arc, &external_links).await?;
    spawn_public_ratings_fetch(arc.clone(), None);

    Ok(Reply(FetchMissingPublicRatingsResponse {
        created_ratings_amount,
    }))
}
