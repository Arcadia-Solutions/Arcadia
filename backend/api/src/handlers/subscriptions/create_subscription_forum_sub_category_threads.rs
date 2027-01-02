use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::forum::ForumItemId;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct AddSubscriptionForumSubCategoryThreadsQuery {
    pub forum_sub_category_id: i32,
}

#[api_path(
    post,
    operation_id = "Create forum sub-category threads subscription",
    tag = "Subscription",
    path = "/api/subscriptions/forum-sub-category-threads",
    params (AddSubscriptionForumSubCategoryThreadsQuery),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Successfully subscribed to the item"),
    )
)]
pub async fn exec(
    query: Query<AddSubscriptionForumSubCategoryThreadsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .ensure_forum_item_visible(
            user.sub,
            ForumItemId::SubCategory(query.forum_sub_category_id),
        )
        .await?;

    arc.pool
        .create_subscription_forum_sub_category_threads(query.forum_sub_category_id, user.sub)
        .await?;

    Ok(HttpResponse::Created().finish())
}
