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
        user_badge::{UserBadgeCategory, UserCreatedUserBadgeCategory},
    },
    validation::Validate,
};

#[api_path(
    post,
    operation_id = "Create user badge category",
    tag = "User Badge Category",
    path = "/api/user-badge-categories",
    security(("http" = ["Bearer"])),
)]
pub async fn exec(
    category: Json<UserCreatedUserBadgeCategory>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<UserBadgeCategory, 201>> {
    category.validate()?;

    arc.pool
        .require_permission(
            user.sub,
            &UserPermission::CreateUserBadgeCategory,
            req.path(),
        )
        .await?;

    let created = arc
        .pool
        .create_user_badge_category(&category, user.sub)
        .await?;
    Ok(Reply(created))
}
