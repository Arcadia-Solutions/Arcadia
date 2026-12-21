use actix_web::{HttpRequest, HttpResponse, http::header::AUTHORIZATION, web};
use arcadia_storage::redis::RedisPoolInterface;
use serde::Serialize;

use crate::Arcadia;

use super::OAuthErrorResponse;

#[derive(Debug, Serialize)]
pub struct UserinfoResponse {
    pub sub: String,
    pub preferred_username: String,
    pub email: String,
}

/// Claims of the user the access token was issued to.
pub async fn exec<R: RedisPoolInterface + 'static>(
    request: HttpRequest,
    arc: web::Data<Arcadia<R>>,
) -> HttpResponse {
    // the bearer here is an opaque OAuth token, not an Arcadia JWT: it is looked up
    // in memory instead of going through the authentication middleware
    let invalid_token =
        || HttpResponse::Unauthorized().json(OAuthErrorResponse::new("invalid_token"));
    let Some(token) = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|header| header.to_str().ok())
        .and_then(|header| header.strip_prefix("Bearer "))
    else {
        return invalid_token();
    };
    let Some(user_id) = arc.oauth_access_tokens.find(token.trim()) else {
        return invalid_token();
    };
    // the only client is trusted with every claim, whatever scope it asked for
    match arc.pool.find_user_with_id(user_id).await {
        Ok(user) if !user.banned => HttpResponse::Ok().json(UserinfoResponse {
            sub: user.id.to_string(),
            preferred_username: user.username,
            email: user.email,
        }),
        _ => invalid_token(),
    }
}
