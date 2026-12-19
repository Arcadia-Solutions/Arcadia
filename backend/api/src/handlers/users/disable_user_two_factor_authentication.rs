use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Path},
};
use arcadia_common::error::{Error, Result};
use arcadia_storage::{models::user::UserPermission, redis::RedisPoolInterface};

#[utoipa::path(
    delete,
    operation_id = "Disable user two factor authentication",
    tag = "User",
    path = "/api/users/{id}/two-factor-authentication",
    security(("http" = ["Bearer"])),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "Two factor authentication of the user is disabled, for when they lost their TOTP app and recovery codes"),
        (status = 400, description = "Two factor authentication not enabled, or the user is the current one"),
        (status = 403, description = "Insufficient privileges"),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    user_id: Path<i32>,
    current_user: Authdata,
    arc: Data<Arcadia<R>>,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.ensure_not_demo_mode()?;

    arc.pool
        .require_permission(
            current_user.sub,
            &UserPermission::DisableUserTwoFactorAuthentication,
            req.path(),
        )
        .await?;

    if *user_id == current_user.sub {
        return Err(Error::CannotDisableOwnTwoFactorAuthenticationAsStaff);
    }

    arc.pool
        .disable_user_two_factor_authentication(*user_id)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
