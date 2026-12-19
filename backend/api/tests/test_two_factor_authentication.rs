use crate::{common, mocks};

use actix_web::{
    http::StatusCode,
    test::{TestRequest, call_service},
};
use arcadia_api::handlers::users::{
    create_two_factor_authentication_secret::TwoFactorAuthenticationSecret,
    enable_two_factor_authentication::EnabledTwoFactorAuthentication,
};
use arcadia_common::error::Error;
use arcadia_storage::{connection_pool::ConnectionPool, models::user::TwoFactorAuthenticationCode};
use common::{Profile, TestUser, auth_header, create_test_app_and_login, read_body_json_data};
use mocks::mock_redis::MockRedisPool;
use sqlx::PgPool;
use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use totp_rs::{Builder, Secret};

/// Code the TOTP app shows `steps_ahead` steps of 30 seconds from now.
fn code(secret: &str, steps_ahead: u64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time is after the epoch")
        .as_secs();
    Builder::new()
        .with_secret(Secret::try_from_base32(secret).expect("valid secret"))
        .build()
        .expect("valid totp")
        .generate(now + steps_ahead * 30)
        .to_string()
}

fn two_factor_authentication(code: &str, is_recovery_code: bool) -> TwoFactorAuthenticationCode {
    TwoFactorAuthenticationCode {
        code: code.into(),
        is_recovery_code,
    }
}

fn login_request(code: Option<TwoFactorAuthenticationCode>) -> actix_http::Request {
    let mut login = TestUser::Standard.get_login_payload();
    login.two_factor_authentication = code;
    TestRequest::post()
        .uri("/api/auth/login")
        .set_json(login)
        .to_request()
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_two_factor_authentication(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) =
        create_test_app_and_login(pool, MockRedisPool::default(), TestUser::Standard).await;

    let req = TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/two-factor-authentication")
        .to_request();
    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let TwoFactorAuthenticationSecret {
        secret,
        otpauth_url,
    } = read_body_json_data(resp).await;
    assert!(otpauth_url.starts_with("otpauth://totp/"));

    let enable_request = |code: String| {
        TestRequest::put()
            .insert_header(auth_header(&user.token))
            .uri("/api/users/two-factor-authentication")
            .set_json(serde_json::json!({ "secret": secret, "code": code }))
            .to_request()
    };
    let resp = call_service(&service, enable_request("abcdef".into())).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let enabling_code = code(&secret, 0);
    let resp = call_service(&service, enable_request(enabling_code.clone())).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let EnabledTwoFactorAuthentication {
        recovery_codes,
        tokens,
    } = read_body_json_data(resp).await;
    assert_eq!(recovery_codes.len(), 10);

    let me_request = |token: &str| {
        TestRequest::get()
            .insert_header(auth_header(token))
            .uri("/api/users/me")
            .to_request()
    };
    // the other sessions are closed, the current one continues with the returned tokens
    let resp = call_service(&service, me_request(&user.token)).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    let profile: Profile =
        read_body_json_data(call_service(&service, me_request(&tokens.token)).await).await;
    assert!(profile.user.two_factor_authentication_enabled);

    let resp = call_service(&service, login_request(None)).await;
    assert_eq!(resp.status(), StatusCode::PRECONDITION_REQUIRED);

    // the code that enabled two factor authentication cannot be replayed
    let resp = call_service(
        &service,
        login_request(Some(two_factor_authentication(&enabling_code, false))),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let resp = call_service(
        &service,
        login_request(Some(two_factor_authentication(&code(&secret, 1), false))),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);

    // a recovery code is only accepted as such, and only once
    let resp = call_service(
        &service,
        login_request(Some(two_factor_authentication(&recovery_codes[0], false))),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let resp = call_service(
        &service,
        login_request(Some(two_factor_authentication(&recovery_codes[0], true))),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let resp = call_service(
        &service,
        login_request(Some(two_factor_authentication(&recovery_codes[0], true))),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let disable_request = |password: &str| {
        TestRequest::delete()
            .insert_header(auth_header(&tokens.token))
            .uri("/api/users/two-factor-authentication")
            .set_json(serde_json::json!({
                "password": password,
                "two_factor_authentication": two_factor_authentication(&recovery_codes[1], true),
            }))
            .to_request()
    };
    let resp = call_service(&service, disable_request("wrong_password")).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let resp = call_service(&service, disable_request("test_password")).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let resp = call_service(&service, login_request(None)).await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_staff_disables_two_factor_authentication(pool: PgPool) {
    let connection_pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let secret = Secret::generate().to_base32();
    connection_pool
        .enable_user_two_factor_authentication(100, &secret, 0)
        .await
        .expect("two factor authentication enabled");
    let (service, staff) = create_test_app_and_login(
        connection_pool,
        MockRedisPool::default(),
        TestUser::DisableUserTwoFactorAuthentication,
    )
    .await;

    let disable_request = |user_id: i32| {
        TestRequest::delete()
            .insert_header(auth_header(&staff.token))
            .uri(&format!("/api/users/{user_id}/two-factor-authentication"))
            .to_request()
    };
    let resp = call_service(&service, disable_request(176)).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let resp = call_service(&service, disable_request(100)).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let resp = call_service(&service, login_request(None)).await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("with_test_users", "with_two_factor_authentication_required"))]
async fn test_cannot_disable_required_two_factor_authentication(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) =
        create_test_app_and_login(pool, MockRedisPool::default(), TestUser::Standard).await;

    let req = TestRequest::delete()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/two-factor-authentication")
        .set_json(serde_json::json!({
            "password": "test_password",
            "two_factor_authentication": two_factor_authentication("000000", false),
        }))
        .to_request();
    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let body: serde_json::Value = actix_web::test::read_body_json(resp).await;
    assert!(
        body.to_string()
            .contains(&Error::TwoFactorAuthenticationRequired.to_string())
    );
}
