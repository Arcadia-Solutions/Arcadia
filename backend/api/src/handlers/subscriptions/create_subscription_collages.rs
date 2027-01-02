use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use serde::Deserialize;
use utoipa::IntoParams;
#[derive(Debug, Deserialize, IntoParams)]
pub struct AddSubscriptionCollagesQuery {
    pub collage_id: i64,
}
#[api_path(
    post,
    operation_id = "Create collage subscription",
    tag = "Subscription",
    path = "/api/subscriptions/collages",
    params(AddSubscriptionCollagesQuery),
    security(
        ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Successfully subscribed to the item"),
    )
)]
pub async fn exec(
    query: Query<AddSubscriptionCollagesQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .create_subscription_collages(query.collage_id, user.sub)
        .await?;
    Ok(HttpResponse::Created().finish())
}
