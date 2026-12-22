use crate::{
    Arcadia,
    middlewares::{
        api_key_scopes::{is_endpoint_allowed_for_scopes, requires_no_authentication},
        rate_limit::rate_limit_client_ip,
    },
};
use actix_web::{
    Error, FromRequest, HttpMessage as _, HttpRequest,
    dev::{Payload, ServiceRequest},
    error::{ErrorInternalServerError, ErrorUnauthorized},
    http::StatusCode,
    web::Data,
};
use actix_web_httpauth::extractors::bearer::BearerAuth;
use arcadia_storage::models::user::{Claims, TokenType};
use futures_util::future::{Ready, err, ok};
use jsonwebtoken::{DecodingKey, Validation, decode, errors::ErrorKind};

#[derive(Debug, Clone)]
pub struct Authdata {
    pub sub: i32,
    /// whether the session was opened with "remember me", always false with an API key
    pub remember_me: bool,
}

impl FromRequest for Authdata {
    type Error = Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        req.extensions()
            .get::<Authdata>()
            .cloned()
            .map(ok)
            .unwrap_or_else(|| err(ErrorUnauthorized("not authorized")))
    }
}

/// Routes requested in the background by the frontend, which do not mean the user is active
/// and therefore do not update their last seen date and streak.
const ROUTES_NOT_UPDATING_LAST_SEEN: &[&str] = &["/api/notifications/counts"];

/// Returns the path the router will match the request against, which is percent decoded.
/// [`ServiceRequest::path`] returns the raw path instead, so matching on it would let
/// `/api/users/api%2Dkeys` dodge the checks below while still reaching the
/// `/api/users/api-keys` handler.
pub fn routed_path(req: &ServiceRequest) -> &str {
    req.match_info().as_str()
}

pub async fn authenticate_user(
    req: ServiceRequest,
    bearer: Option<BearerAuth>,
) -> std::result::Result<ServiceRequest, (actix_web::Error, ServiceRequest)> {
    // These routes are explicitly not authenticated.
    if requires_no_authentication(req.method(), routed_path(&req)) {
        return Ok(req);
    }

    #[expect(clippy::expect_used, reason = "registered on the app at startup")]
    let arc = req
        .app_data::<Data<Arcadia>>()
        .expect("app data set")
        .clone();
    let rate_limit = arc.rate_limit_policy.as_deref().and_then(|policy| {
        rate_limit_client_ip(&req, arc.api.reverse_proxy_client_ip_header_name.as_deref())
            .map(|ip| (policy, ip))
    });

    if let Some(retry_after_seconds) =
        rate_limit.and_then(|(policy, ip)| policy.authentication_blocked(ip))
    {
        return Err((rate_limit_exceeded(retry_after_seconds), req));
    }

    // it is a request from a user
    let result = if let Some(bearer) = bearer {
        validate_bearer_auth(req, bearer).await
    } else if let Some(api_key) = req.headers().get("api-key") {
        match api_key.to_str().map(str::to_owned) {
            Ok(api_key) => validate_user_api_key(req, &api_key).await,
            Err(_) => Err((ErrorUnauthorized("malformed API key"), req)),
        }
    } else {
        return Err((
            ErrorUnauthorized("authentication error, missing jwt token or API key"),
            req,
        ));
    };

    // Expired tokens are left out: every open tab of a legitimate user sends one when its token
    // expires, which would otherwise lock the user's whole address out.
    result.map_err(|(error, req)| match rate_limit {
        Some((policy, ip))
            if error.as_response_error().status_code() == StatusCode::UNAUTHORIZED
                && error.to_string() != JWT_EXPIRED =>
        {
            match policy.record_failed_authentication(ip) {
                Some(retry_after_seconds) => (rate_limit_exceeded(retry_after_seconds), req),
                None => (error, req),
            }
        }
        _ => (error, req),
    })
}

const JWT_EXPIRED: &str = "jwt token expired";

fn rate_limit_exceeded(retry_after_seconds: u64) -> Error {
    arcadia_common::error::Error::RateLimitExceeded {
        retry_after_seconds,
    }
    .into()
}

fn validate_token(token: &str, arc: &Data<Arcadia>) -> Result<Authdata, Error> {
    let decoding_key = DecodingKey::from_secret(arc.api.jwt_secret.as_ref());
    let mut validation = Validation::default();
    // the in-memory invalidations are only kept for the longest lifetime of a token, a leeway
    // would let an invalidated token through after they are dropped
    validation.leeway = 0;

    let token_data =
        decode::<Claims>(token, &decoding_key, &validation).map_err(|err| match err.kind() {
            ErrorKind::ExpiredSignature => ErrorUnauthorized(JWT_EXPIRED),
            _ => ErrorUnauthorized("authentication error"),
        })?;

    if token_data.claims.typ != TokenType::Access {
        return Err(ErrorUnauthorized("authentication error"));
    }

    let user_id = token_data.claims.sub;

    if arc
        .auth
        .token_invalidations
        .is_invalidated(user_id, token_data.claims.iat)
    {
        return Err(ErrorUnauthorized("token invalidated"));
    }

    Ok(Authdata {
        sub: user_id,
        remember_me: token_data.claims.remember_me,
    })
}

async fn validate_bearer_auth(
    req: ServiceRequest,
    bearer: BearerAuth,
) -> std::result::Result<ServiceRequest, (actix_web::Error, ServiceRequest)> {
    #[expect(clippy::expect_used, reason = "registered on the app at startup")]
    let arc = req.app_data::<Data<Arcadia>>().expect("app data set");

    let authdata = match validate_token(bearer.token(), arc) {
        Ok(authdata) => authdata,
        Err(e) => return Err((e, req)),
    };

    if !ROUTES_NOT_UPDATING_LAST_SEEN.contains(&routed_path(&req)) {
        let _ = arc.pool.update_last_seen_and_streak(authdata.sub).await;
    }
    req.extensions_mut().insert(authdata);

    Ok(req)
}

async fn validate_user_api_key(
    req: ServiceRequest,
    api_key: &str,
) -> std::result::Result<ServiceRequest, (actix_web::Error, ServiceRequest)> {
    #[expect(clippy::expect_used, reason = "registered on the app at startup")]
    let arc = req.app_data::<Data<Arcadia>>().expect("app data set");

    let (user_id, scopes) = match arc.pool.find_user_id_and_scopes_with_api_key(api_key).await {
        Ok(user_id_and_scopes) => user_id_and_scopes,
        Err(e @ arcadia_common::error::Error::InvalidAPIKeyOrBanned) => {
            return Err((ErrorUnauthorized(e.to_string()), req));
        }
        Err(e) => return Err((ErrorInternalServerError(e), req)),
    };

    if !is_endpoint_allowed_for_scopes(req.method(), routed_path(&req), &scopes) {
        return Err((
            actix_web::error::ErrorForbidden(
                arcadia_common::error::Error::APIKeyScopeNotAllowed.to_string(),
            ),
            req,
        ));
    }

    req.extensions_mut().insert(Authdata {
        sub: user_id,
        remember_me: false,
    });

    Ok(req)
}
