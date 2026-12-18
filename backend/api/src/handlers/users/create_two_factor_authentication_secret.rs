use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::{Error, Result};
use arcadia_storage::redis::RedisPoolInterface;
use serde::{Deserialize, Serialize};
use totp_rs::{Builder, Secret};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct TwoFactorAuthenticationSecret {
    /// base32 secret, for the TOTP apps that cannot scan the QR code
    pub secret: String,
    /// otpauth URL of the secret, shown as a QR code for the TOTP apps to scan
    pub otpauth_url: String,
}

#[utoipa::path(
    post,
    operation_id = "Create two factor authentication secret",
    tag = "User",
    path = "/api/users/two-factor-authentication",
    security(("http" = ["Bearer"])),
    responses(
        (status = 200, description = "A new secret, only saved once confirmed with a code of the TOTP app", body = TwoFactorAuthenticationSecret),
        (status = 400, description = "Two factor authentication is already enabled"),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    current_user: Authdata,
    arc: Data<Arcadia<R>>,
) -> Result<HttpResponse> {
    arc.ensure_not_demo_mode()?;

    if arc
        .pool
        .find_user_two_factor_authentication_secret(current_user.sub)
        .await?
        .is_some()
    {
        return Err(Error::TwoFactorAuthenticationAlreadyEnabled);
    }

    let user = arc.pool.find_user_with_id(current_user.sub).await?;
    let secret = Secret::generate();

    #[expect(
        clippy::expect_used,
        reason = "the secret is generated with a valid length, usernames cannot contain ':' and it is removed from the issuer"
    )]
    let otpauth_url = Builder::new()
        .with_secret(secret.clone())
        .with_account_name(user.username)
        .with_issuer(Some(arc.tracker.name.replace(':', "")))
        .build()
        .and_then(|totp| totp.to_url())
        .expect("valid TOTP parameters");

    Ok(HttpResponse::Ok().json(TwoFactorAuthenticationSecret {
        secret: secret.to_base32(),
        otpauth_url,
    }))
}
