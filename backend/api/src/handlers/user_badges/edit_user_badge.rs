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
        user_badge::{EditedUserBadge, UserBadge},
    },
    validation::Validate,
};

#[api_path(
    put,
    operation_id = "Edit user badge",
    tag = "User Badge",
    path = "/api/user-badges",
    security(("http" = ["Bearer"])),
)]
pub async fn exec(
    edited: Json<EditedUserBadge>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<UserBadge>> {
    edited.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::EditUserBadge, req.path())
        .await?;

    arc.validate_image_urls([&edited.image_url])?;

    let updated = arc.pool.update_user_badge(&edited).await?;
    Ok(Reply(updated))
}
