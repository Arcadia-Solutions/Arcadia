use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::{UserClassLockStatus, UserPermission};

#[api_path(
    put,
    operation_id = "Lock user class",
    tag = "User",
    path = "/api/users/{id}/lock-class",
    security(("http" = ["Bearer"])),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "Successfully locked/unlocked user class"),
        (status = 403, description = "Insufficient privileges"),
        (status = 404, description = "User not found"),
    )
)]
pub async fn exec(
    user_id: Path<i32>,
    form: Json<UserClassLockStatus>,
    current_user: Authdata,
    arc: Data<Arcadia>,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.ensure_not_demo_mode()?;

    arc.pool
        .require_permission(current_user.sub, &UserPermission::LockUserClass, req.path())
        .await?;

    arc.pool
        .lock_user_class(*user_id, form.class_locked)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
