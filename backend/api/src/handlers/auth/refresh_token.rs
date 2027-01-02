use crate::{Arcadia, extractors::Json, reply::Reply};
use actix_web::web;
use arcadia_common::error::{Error, Result};
use arcadia_macros::api_path;
use arcadia_storage::models::user::{Claims, LoginResponse, RefreshToken, TokenType};
use chrono::prelude::Utc;
use jsonwebtoken::{DecodingKey, Validation, decode};

#[api_path(
    post,
    operation_id = "Refresh token",
    tag = "Auth",
    path = "/api/auth/refresh-token"
)]
pub async fn exec(
    arc: web::Data<Arcadia>,
    form: Json<RefreshToken>,
) -> Result<Reply<LoginResponse>> {
    let old_refresh_token = decode::<Claims>(
        &form.refresh_token,
        &DecodingKey::from_secret(arc.api.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| Error::InvalidOrExpiredRefreshToken)?;
    if old_refresh_token.claims.typ != TokenType::Refresh {
        return Err(Error::InvalidOrExpiredRefreshToken);
    }

    // each refresh token is redeemed once, a replayed or invalidated one is refused
    let Some(jti) = &old_refresh_token.claims.jti else {
        return Err(Error::InvalidOrExpiredRefreshToken);
    };
    if !arc.pool.redeem_refresh_token(jti).await? {
        return Err(Error::InvalidOrExpiredRefreshToken);
    }

    let user = arc
        .pool
        .find_user_with_id(old_refresh_token.claims.sub)
        .await?;
    if user.banned {
        return Err(Error::AccountBanned);
    }

    let tokens = arc
        .auth
        .generate_login_tokens(
            old_refresh_token.claims.sub,
            &arc.api.jwt_secret,
            old_refresh_token.claims.remember_me,
            Utc::now(),
        )
        .await?;

    Ok(Reply(tokens))
}
