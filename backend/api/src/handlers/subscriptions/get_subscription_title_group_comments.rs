use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::common::PaginatedResults;
use arcadia_storage::models::subscription::SearchSubscriptionsQuery;
use arcadia_storage::models::subscription::TitleGroupSubscription;

#[api_path(
    get,
    operation_id = "Get title group comments subscriptions",
    tag = "Subscription",
    path = "/api/subscriptions/title-group-comments",
    params(SearchSubscriptionsQuery),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<SearchSubscriptionsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<PaginatedResults<TitleGroupSubscription>>> {
    let results = arc
        .pool
        .find_subscription_title_group_comments(user.sub, &query)
        .await?;

    Ok(Reply(results))
}
