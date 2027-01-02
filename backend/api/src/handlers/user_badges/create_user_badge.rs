use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{
        user::UserPermission,
        user_badge::{UserBadge, UserCreatedUserBadge},
    },
    validation::Validate,
};

#[api_path(
    post,
    operation_id = "Create user badge",
    tag = "User Badge",
    path = "/api/user-badges",
    security(("http" = ["Bearer"])),
)]
pub async fn exec(
    badge: Json<UserCreatedUserBadge>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<UserBadge, 201>> {
    badge.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::CreateUserBadge, req.path())
        .await?;

    arc.validate_image_urls([&badge.image_url])?;

    let created = arc.pool.create_user_badge(&badge, user.sub).await?;
    Ok(Reply(created))
}
