use arcadia_common::error::{Error, Result};
use arcadia_storage::{
    connection_pool::ConnectionPool,
    models::user::{Claims, LoginResponse, TokenType},
    services::token_invalidation_service::{
        AUTH_TOKEN_LONG_DURATION, AUTH_TOKEN_SHORT_DURATION, REFRESH_TOKEN_LONG_DURATION,
        REFRESH_TOKEN_SHORT_DURATION, TokenInvalidations,
    },
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as BASE64_URL};
use chrono::{DateTime, Utc};
use jsonwebtoken::{EncodingKey, Header, encode};
use rand::RngExt as _;
use std::sync::Arc;

pub struct Auth {
    pool: Arc<ConnectionPool>,
    pub token_invalidations: Arc<TokenInvalidations>,
}

impl Auth {
    pub fn new(pool: Arc<ConnectionPool>, token_invalidations: Arc<TokenInvalidations>) -> Self {
        Self {
            pool,
            token_invalidations,
        }
    }

    /// Issues an authentication token for the user, along with a refresh token. Without
    /// `remember_me` both are short lived, which ends the session after a few hours of inactivity.
    ///
    /// `issued_at` is the moment the tokens are issued at. A token issued after an invalidation
    /// stays valid (see [`TokenInvalidations::is_invalidated`]), so a caller invalidating the
    /// user's sessions and keeping them logged in must issue the new tokens strictly after the
    /// invalidation. The authentication tokens are compared to it in seconds, the refresh tokens
    /// at the precision of the database.
    pub async fn generate_login_tokens(
        &self,
        user_id: i32,
        jwt_secret: &str,
        remember_me: bool,
        issued_at: DateTime<Utc>,
    ) -> Result<LoginResponse> {
        let encoding_key = EncodingKey::from_secret(jwt_secret.as_bytes());
        let (authentication_token_duration, refresh_token_duration) = if remember_me {
            (*AUTH_TOKEN_LONG_DURATION, *REFRESH_TOKEN_LONG_DURATION)
        } else {
            (*AUTH_TOKEN_SHORT_DURATION, *REFRESH_TOKEN_SHORT_DURATION)
        };

        let encode_token = |expiration_date: DateTime<Utc>, typ: TokenType, jti: Option<String>| {
            encode(
                &Header::default(),
                &Claims {
                    sub: user_id,
                    exp: expiration_date.timestamp(),
                    iat: issued_at.timestamp(),
                    typ,
                    jti,
                    remember_me,
                },
                &encoding_key,
            )
            .map_err(Error::JwtError)
        };

        let token = encode_token(
            issued_at + authentication_token_duration,
            TokenType::Access,
            None,
        )?;

        let raw_bytes: [u8; 32] = rand::rng().random();
        let jti = BASE64_URL.encode(raw_bytes);
        let expires_at = issued_at + refresh_token_duration;
        self.pool
            .create_refresh_token(&jti, user_id, issued_at, expires_at)
            .await?;
        let refresh_token = encode_token(expires_at, TokenType::Refresh, Some(jti))?;

        Ok(LoginResponse {
            token,
            refresh_token,
        })
    }
}
