use crate::{
    Arcadia, middlewares::auth_middleware::Authdata,
    services::auth_service::check_two_factor_authentication_code,
};
use actix_web::{
    HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::{models::user::LoginResponse, redis::RedisPoolInterface};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct EnableTwoFactorAuthentication {
    /// secret returned by the creation endpoint
    pub secret: String,
    /// current code of the TOTP app, proving it was set up with the secret
    pub code: String,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct EnabledTwoFactorAuthentication {
    /// single use codes replacing the TOTP app when it is lost, only shown once
    pub recovery_codes: Vec<String>,
    /// tokens keeping the current session open, as every other session is closed
    pub tokens: LoginResponse,
}

#[utoipa::path(
    put,
    operation_id = "Enable two factor authentication",
    tag = "User",
    path = "/api/users/two-factor-authentication",
    security(("http" = ["Bearer"])),
    request_body = EnableTwoFactorAuthentication,
    responses(
        (status = 200, description = "Two factor authentication is enabled", body = EnabledTwoFactorAuthentication),
        (status = 400, description = "Invalid code or two factor authentication already enabled"),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    form: Json<EnableTwoFactorAuthentication>,
    current_user: Authdata,
    arc: Data<Arcadia<R>>,
) -> Result<HttpResponse> {
    arc.ensure_not_demo_mode()?;

    let step = check_two_factor_authentication_code(&form.secret, &form.code)?;

    let recovery_codes = arc
        .pool
        .enable_user_two_factor_authentication(current_user.sub, &form.secret, step)
        .await?;

    // the sessions opened without the second factor are closed
    arc.auth
        .token_invalidations
        .invalidate(&[current_user.sub])
        .await?;

    // the user keeps browsing with tokens issued after the invalidation instead of having to
    // log in again
    let tokens = arc
        .auth
        .generate_login_tokens(
            current_user.sub,
            &arc.api.jwt_secret,
            true,
            Utc::now() + Duration::seconds(1),
        )
        .await?;

    Ok(HttpResponse::Ok().json(EnabledTwoFactorAuthentication {
        recovery_codes,
        tokens,
    }))
}
