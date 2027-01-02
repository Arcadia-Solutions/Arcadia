use crate::{
    Arcadia, extractors::Query,
    handlers::subscriptions::create_subscription_title_group_comments::AddSubscriptionTitleGroupCommentsQuery,
    middlewares::auth_middleware::Authdata,
};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;

pub type RemoveSubscriptionTitleGroupCommentsQuery = AddSubscriptionTitleGroupCommentsQuery;

#[api_path(
    delete,
    operation_id = "Remove title group comments subscription",
    tag = "Subscription",
    path = "/api/subscriptions/title-group-comments",
    params (RemoveSubscriptionTitleGroupCommentsQuery),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully unsubscribed to the item"),
    )
)]
pub async fn exec(
    query: Query<RemoveSubscriptionTitleGroupCommentsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .delete_subscription_title_group_comments(query.title_group_id, user.sub)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
