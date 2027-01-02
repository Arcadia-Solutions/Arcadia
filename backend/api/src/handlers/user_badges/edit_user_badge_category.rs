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
        user_badge::{EditedUserBadgeCategory, UserBadgeCategory},
    },
    validation::Validate,
};

#[api_path(
    put,
    operation_id = "Edit user badge category",
    tag = "User Badge Category",
    path = "/api/user-badge-categories",
    security(("http" = ["Bearer"])),
)]
pub async fn exec(
    edited: Json<EditedUserBadgeCategory>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<UserBadgeCategory>> {
    edited.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::EditUserBadgeCategory, req.path())
        .await?;

    let updated = arc.pool.update_user_badge_category(&edited).await?;
    Ok(Reply(updated))
}
