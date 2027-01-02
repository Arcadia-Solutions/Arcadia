use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct AddSubscriptionTitleGroupCommentsQuery {
    pub title_group_id: i32,
}

#[api_path(
    post,
    operation_id = "Create title group comments subscription",
    tag = "Subscription",
    path = "/api/subscriptions/title-group-comments",
    params (AddSubscriptionTitleGroupCommentsQuery),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Successfully subscribed to the item"),
    )
)]
pub async fn exec(
    query: Query<AddSubscriptionTitleGroupCommentsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .create_subscription_title_group_comments(query.title_group_id, user.sub)
        .await?;

    Ok(HttpResponse::Created().finish())
}
