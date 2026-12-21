use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpResponse,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_storage::models::common::PaginatedResults;
use arcadia_storage::models::subscription::ForumThreadSubscription;
use arcadia_storage::models::subscription::SearchSubscriptionsQuery;

#[utoipa::path(
    get,
    operation_id = "Get forum thread posts subscriptions",
    tag = "Subscription",
    path = "/api/subscriptions/forum-thread-posts",
    params(SearchSubscriptionsQuery),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully retrieved forum thread posts subscriptions", body = PaginatedResults<ForumThreadSubscription>),
    )
)]
pub async fn exec(
    query: Query<SearchSubscriptionsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    let results = arc
        .pool
        .find_subscription_forum_thread_posts(user.sub, &query)
        .await?;

    Ok(HttpResponse::Ok().json(results))
}
