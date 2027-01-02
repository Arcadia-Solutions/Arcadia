use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserPermission;

#[api_path(
    delete,
    operation_id = "Remove user warnings",
    tag = "User",
    path = "/api/users/{id}/warnings",
    security(("http" = ["Bearer"])),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "Successfully removed user warnings (and bans)"),
        (status = 403, description = "Insufficient privileges"),
        (status = 404, description = "User not found"),
    )
)]
pub async fn exec(
    user_id: Path<i32>,
    current_user: Authdata,
    arc: Data<Arcadia>,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(
            current_user.sub,
            &UserPermission::RemoveUserWarning,
            req.path(),
        )
        .await?;

    arc.pool
        .remove_user_warnings(*user_id, current_user.sub)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
