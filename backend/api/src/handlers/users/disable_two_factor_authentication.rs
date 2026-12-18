use crate::{
    Arcadia,
    middlewares::auth_middleware::Authdata,
    services::auth_service::{verify_password, verify_two_factor_authentication_code},
};
use actix_web::{
    HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::{Error, Result};
use arcadia_storage::{models::user::TwoFactorAuthenticationCode, redis::RedisPoolInterface};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct DisableTwoFactorAuthentication {
    pub password: String,
    pub two_factor_authentication: TwoFactorAuthenticationCode,
}

#[utoipa::path(
    delete,
    operation_id = "Disable two factor authentication",
    tag = "User",
    path = "/api/users/two-factor-authentication",
    security(("http" = ["Bearer"])),
    request_body = DisableTwoFactorAuthentication,
    responses(
        (status = 200, description = "Two factor authentication is disabled"),
        (status = 400, description = "Wrong password, invalid code, two factor authentication not enabled or required"),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    form: Json<DisableTwoFactorAuthentication>,
    current_user: Authdata,
    arc: Data<Arcadia<R>>,
) -> Result<HttpResponse> {
    arc.ensure_not_demo_mode()?;
    if arc.settings.lock().two_factor_authentication_required {
        return Err(Error::TwoFactorAuthenticationRequired);
    }

    let user = arc.pool.find_user_with_id(current_user.sub).await?;
    verify_password(&form.password, &user.password_hash)?;

    let secret = arc
        .pool
        .find_user_two_factor_authentication_secret(current_user.sub)
        .await?
        .ok_or(Error::TwoFactorAuthenticationNotEnabled)?;

    verify_two_factor_authentication_code(
        &arc.pool,
        current_user.sub,
        &secret,
        &form.two_factor_authentication,
    )
    .await?;

    arc.pool
        .disable_user_two_factor_authentication(current_user.sub)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
