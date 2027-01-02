use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct AddSubscriptionTorrentRequestCommentsQuery {
    pub torrent_request_id: i64,
}

#[api_path(
    post,
    operation_id = "Create torrent request comments subscription",
    tag = "Subscription",
    path = "/api/subscriptions/torrent-request-comments",
    params (AddSubscriptionTorrentRequestCommentsQuery),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Successfully subscribed to the item"),
    )
)]
pub async fn exec(
    query: Query<AddSubscriptionTorrentRequestCommentsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .create_subscription_torrent_request_comments(query.torrent_request_id, user.sub)
        .await?;

    Ok(HttpResponse::Created().finish())
}
