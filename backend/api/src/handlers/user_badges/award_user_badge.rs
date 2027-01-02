use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    user::UserPermission,
    user_badge::{UserBadgeManualAward, UserEarnedBadge},
};

#[api_path(
    post,
    operation_id = "Award user badge",
    tag = "User Badge",
    path = "/api/user-badges/award",
    security(("http" = ["Bearer"])),
)]
pub async fn exec(
    award: Json<UserBadgeManualAward>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<UserEarnedBadge, 201>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::AwardUserBadge, req.path())
        .await?;

    let earned = arc
        .pool
        .award_user_badge(
            award.user_id,
            award.badge_id,
            Some(user.sub),
            award.note.as_deref(),
        )
        .await?;

    Ok(Reply(earned))
}
