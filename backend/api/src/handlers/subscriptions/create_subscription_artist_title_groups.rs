use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct AddSubscriptionArtistTitleGroupsQuery {
    pub artist_id: i64,
}

#[api_path(
    post,
    operation_id = "Create artist title groups subscription",
    tag = "Subscription",
    path = "/api/subscriptions/artist-title-groups",
    params (AddSubscriptionArtistTitleGroupsQuery),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Successfully subscribed to the item"),
    )
)]
pub async fn exec(
    query: Query<AddSubscriptionArtistTitleGroupsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .create_subscription_artist_title_groups(query.artist_id, user.sub)
        .await?;

    Ok(HttpResponse::Created().finish())
}
