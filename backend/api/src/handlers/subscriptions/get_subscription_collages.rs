use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::common::PaginatedResults;
use arcadia_storage::models::subscription::CollageSubscription;
use arcadia_storage::models::subscription::SearchSubscriptionsQuery;
#[api_path(
    get,
    operation_id = "Get collage subscriptions",
    tag = "Subscription",
    path = "/api/subscriptions/collages",
    params(SearchSubscriptionsQuery),
    security(
        ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<SearchSubscriptionsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<PaginatedResults<CollageSubscription>>> {
    let results = arc
        .pool
        .find_subscription_collages(user.sub, &query)
        .await?;
    Ok(Reply(results))
}
