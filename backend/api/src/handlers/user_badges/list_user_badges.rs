use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{user::UserPermission, user_badge::UserBadgeListItem};

/// The secret badges are hidden from the viewers lacking the `view_invisible_user_badges` permission
#[api_path(
    get,
    operation_id = "List user badges",
    tag = "User Badge",
    path = "/api/user-badges",
    security(("http" = ["Bearer"])),
)]
pub async fn exec(arc: Data<Arcadia>, user: Authdata) -> Result<Reply<Vec<UserBadgeListItem>>> {
    let viewer_can_see_secret = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::ViewInvisibleUserBadges)
        .await?;

    let badges = arc.pool.find_all_user_badges(viewer_can_see_secret).await?;
    Ok(Reply(badges))
}
