use crate::{Arcadia, services::auth_service::verify_two_factor_authentication_code};
use actix_web::{HttpResponse, web};
use arcadia_common::error::{Error, Result};
use arcadia_storage::{
    models::user::{Login, LoginResponse},
    redis::RedisPoolInterface,
};
use chrono::prelude::Utc;

#[utoipa::path(
    post,
    operation_id = "Login",
    tag = "Auth",
    path = "/api/auth/login",
    responses(
        (status = 200, description = "Successfully logged in", body=LoginResponse),
        (status = 428, description = "The user enabled two factor authentication and no code was sent"),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    arc: web::Data<Arcadia<R>>,
    user_login: web::Json<Login>,
) -> Result<HttpResponse> {
    // taken before the checks, so a 2FA change invalidating the sessions while they run also
    // invalidates this one
    let issued_at = Utc::now();
    let user = arc.pool.find_user_with_password(&user_login).await?;

    if user.banned {
        log::info!("Banned user tried to log in: {}", user_login.username);
        return Err(Error::AccountBanned);
    }

    if let Some(secret) = arc
        .pool
        .find_user_two_factor_authentication_secret(user.id)
        .await?
    {
        let code = user_login
            .two_factor_authentication
            .as_ref()
            .ok_or(Error::TwoFactorAuthenticationCodeRequired)?;
        verify_two_factor_authentication_code(&arc.pool, user.id, &secret, code).await?;
    }

    let tokens = arc
        .auth
        .generate_login_tokens(
            user.id,
            &arc.api.jwt_secret,
            user_login.remember_me,
            issued_at,
        )
        .await?;

    Ok(HttpResponse::Ok().json(tokens))
}
