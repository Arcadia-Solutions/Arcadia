use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct AddSubscriptionForumThreadPostsQuery {
    pub thread_id: i64,
}

#[api_path(
    post,
    operation_id = "Create forum thread posts subscription",
    tag = "Subscription",
    path = "/api/subscriptions/forum-thread-posts",
    params (AddSubscriptionForumThreadPostsQuery),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Successfully subscribed to the item"),
    )
)]
pub async fn exec(
    query: Query<AddSubscriptionForumThreadPostsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .ensure_forum_thread_visible(user.sub, query.thread_id)
        .await?;

    arc.pool
        .create_subscription_forum_thread_posts(query.thread_id, user.sub)
        .await?;

    Ok(HttpResponse::Created().finish())
}
