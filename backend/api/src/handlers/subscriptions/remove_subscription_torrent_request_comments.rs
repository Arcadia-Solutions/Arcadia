use crate::{
    Arcadia,
    handlers::subscriptions::create_subscription_torrent_request_comments::AddSubscriptionTorrentRequestCommentsQuery,
    middlewares::auth_middleware::Authdata,
};
use actix_web::{
    HttpResponse,
    web::{Data, Query},
};
use arcadia_common::error::Result;

pub type RemoveSubscriptionTorrentRequestCommentsQuery = AddSubscriptionTorrentRequestCommentsQuery;

#[utoipa::path(
    delete,
    operation_id = "Remove torrent request comments subscription",
    tag = "Subscription",
    path = "/api/subscriptions/torrent-request-comments",
    params (RemoveSubscriptionTorrentRequestCommentsQuery),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully unsubscribed to the item"),
    )
)]
pub async fn exec(
    query: Query<RemoveSubscriptionTorrentRequestCommentsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .delete_subscription_torrent_request_comments(query.torrent_request_id, user.sub)
        .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({"result": "success"})))
}
