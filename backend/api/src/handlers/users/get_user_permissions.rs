use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserPermission;

#[api_path(
    get,
    operation_id = "Get user permissions",
    tag = "User",
    path = "/api/users/{id}/permissions",
    security(("http" = ["Bearer"])),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 403, description = "Insufficient privileges"),
        (status = 404, description = "User not found"),
    )
)]
pub async fn exec(
    user_id: Path<i32>,
    current_user: Authdata,
    arc: Data<Arcadia>,
    req: HttpRequest,
) -> Result<Reply<Vec<UserPermission>>> {
    arc.pool
        .require_permission(
            current_user.sub,
            &UserPermission::SetAndViewUserPermissions,
            req.path(),
        )
        .await?;

    let target_user = arc.pool.find_user_with_id(*user_id).await?;

    Ok(Reply(target_user.permissions))
}
