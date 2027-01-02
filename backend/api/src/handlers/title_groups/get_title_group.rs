use actix_web::web::Data;
use arcadia_storage::{
    models::title_group::TitleGroupAndAssociatedData,
    repositories::notification_repository::MentionParent,
};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use arcadia_common::error::Result;
use arcadia_macros::api_path;

#[derive(Debug, Deserialize, IntoParams)]
pub struct GetTitleGroupQuery {
    pub id: i32,
}

#[api_path(
    get,
    operation_id = "Get title group",
    tag = "Title Group",
    path = "/api/title-groups",
    params(GetTitleGroupQuery),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    arc: Data<Arcadia>,
    query: Query<GetTitleGroupQuery>,
    user: Authdata,
) -> Result<Reply<TitleGroupAndAssociatedData>> {
    let title_group_data = arc
        .pool
        .find_title_group_hierarchy(query.id, user.sub)
        .await?;

    // Mark any notification tied to this title group as read for this user
    let _ = arc
        .pool
        .mark_notification_title_group_comment_as_read(query.id, user.sub)
        .await;
    let _ = arc
        .pool
        .mark_notification_title_group_torrent_as_read(query.id, user.sub)
        .await;
    let _ = arc
        .pool
        .mark_notification_artist_title_group_as_read(query.id, user.sub)
        .await;
    let _ = arc
        .pool
        .mark_notifications_mentions_as_read(MentionParent::TitleGroup(query.id), user.sub)
        .await;

    Ok(Reply(title_group_data))
}
