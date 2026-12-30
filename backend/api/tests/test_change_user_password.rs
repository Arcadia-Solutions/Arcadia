use crate::common;

use actix_web::{
    http::StatusCode,
    test::{TestRequest, call_service, read_body},
};
use arcadia_api::config::{Config, SmtpConfig};
use arcadia_common::error::Error;
use arcadia_storage::{
    connection_pool::ConnectionPool,
    models::user::{EditedUser, GeneratedPasswordResetToken, Login, LoginResponse},
    repositories::auth_repository::PasswordResetTokenRecipient,
};
use common::{
    TestUser, auth_header, create_test_app_and_login, create_test_app_with_config, login_as,
    read_body_json_data,
};
use sqlx::PgPool;
use std::sync::Arc;
use tokio::time::{Duration, timeout};

const NEW_PASSWORD: &str = "BrandNewPassword123";

fn login_request(username: &str, password: &str) -> actix_http::Request {
    TestRequest::post()
        .uri("/api/auth/login")
        .set_json(Login {
            username: username.into(),
            password: password.into(),
            remember_me: true,
            two_factor_authentication: None,
        })
        .to_request()
}

fn me_request(token: &str) -> actix_http::Request {
    TestRequest::get()
        .insert_header(auth_header(token))
        .uri("/api/users/me")
        .to_request()
}

fn config_with_emails_enabled() -> Config {
    let mut config = Config::load();
    config.smtp = SmtpConfig {
        host: Some("127.0.0.1".into()),
        port: Some(1),
        username: Some("username".into()),
        password: Some("password".into()),
        from_email: Some("noreply@testdomain.com".into()),
        from_name: Some("Arcadia".into()),
    };
    config
}

async fn grant_edit_user_permission(pool: &PgPool) {
    sqlx::query(
        "UPDATE users SET permissions = array_append(permissions, 'edit_user') WHERE id = 153",
    )
    .execute(pool)
    .await
    .unwrap();
}

fn edit_user_request(uri: &str, token: &str, email: &str) -> actix_http::Request {
    TestRequest::put()
        .uri(uri)
        .insert_header(auth_header(token))
        .set_json(EditedUser {
            avatar: None,
            email: email.into(),
            description: "edited".into(),
            current_password: Some("test_password".into()),
        })
        .to_request()
}

fn password_reset_request(email: &str) -> actix_http::Request {
    TestRequest::post()
        .uri("/api/auth/request-password-reset")
        .set_json(serde_json::json!({ "email": email }))
        .to_request()
}

async fn create_staff_token(pool: &ConnectionPool) -> String {
    pool.create_password_reset_token(PasswordResetTokenRecipient::GeneratedByStaff { user_id: 100 })
        .await
        .unwrap()
        .expect("the staff can always generate a token")
        .0
}

async fn request_token(pool: &ConnectionPool, email: &str) -> Option<String> {
    pool.create_password_reset_token(PasswordResetTokenRecipient::RequestedByEmail { email })
        .await
        .unwrap()
        .map(|(token, _)| token)
}

fn token_of(reset_url: &str) -> String {
    reset_url
        .split_once("token=")
        .expect("the reset url contains a token")
        .1
        .to_string()
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_self_change_password_success(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = TestRequest::put()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/password")
        .set_json(serde_json::json!({
            "current_password": "test_password",
            "new_password": NEW_PASSWORD,
            "new_password_verify": NEW_PASSWORD,
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let new_tokens = read_body_json_data::<LoginResponse, _>(resp).await;

    let resp = call_service(&service, login_request("user_basic", NEW_PASSWORD)).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let resp = call_service(&service, login_request("user_basic", "test_password")).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // the sessions opened with the old password are closed
    let resp = call_service(&service, me_request(&user.token)).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    // but the user does not have to log in again
    let resp = call_service(&service, me_request(&new_tokens.token)).await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_self_change_password_revokes_the_reset_token(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, admin) =
        create_test_app_and_login(pool, TestUser::GenerateResetPasswordToken).await;

    let req = TestRequest::post()
        .insert_header(auth_header(&admin.token))
        .uri("/api/users/100/password-reset-token")
        .to_request();

    let resp = call_service(&service, req).await;
    let generated = read_body_json_data::<GeneratedPasswordResetToken, _>(resp).await;
    let token = token_of(&generated.reset_url);

    let user = login_as(&service, TestUser::Standard).await;
    let req = TestRequest::put()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/password")
        .set_json(serde_json::json!({
            "current_password": "test_password",
            "new_password": NEW_PASSWORD,
            "new_password_verify": NEW_PASSWORD,
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    // the link handed out before the password change is not usable anymore
    let req = TestRequest::post()
        .uri("/api/auth/reset-password")
        .set_json(serde_json::json!({
            "token": token,
            "new_password": "AnotherNewPassword123",
            "new_password_verify": "AnotherNewPassword123",
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_self_change_password_wrong_current_password(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = TestRequest::put()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/password")
        .set_json(serde_json::json!({
            "current_password": "wrong_password",
            "new_password": NEW_PASSWORD,
            "new_password_verify": NEW_PASSWORD,
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let resp = call_service(&service, login_request("user_basic", "test_password")).await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_self_change_password_mismatched_verification(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = TestRequest::put()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/password")
        .set_json(serde_json::json!({
            "current_password": "test_password",
            "new_password": NEW_PASSWORD,
            "new_password_verify": "DifferentPassword123",
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_create_password_reset_token_without_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/118/password-reset-token")
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_create_password_reset_token_for_unknown_user(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) =
        create_test_app_and_login(pool, TestUser::GenerateResetPasswordToken).await;

    let req = TestRequest::post()
        .insert_header(auth_header(&staff.token))
        .uri("/api/users/999999/password-reset-token")
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_reset_password_with_generated_token(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, admin) =
        create_test_app_and_login(pool, TestUser::GenerateResetPasswordToken).await;

    let req = TestRequest::post()
        .insert_header(auth_header(&admin.token))
        .uri("/api/users/100/password-reset-token")
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let generated = read_body_json_data::<GeneratedPasswordResetToken, _>(resp).await;
    let token = token_of(&generated.reset_url);

    let reset_request = || {
        TestRequest::post()
            .uri("/api/auth/reset-password")
            .set_json(serde_json::json!({
                "token": token,
                "new_password": NEW_PASSWORD,
                "new_password_verify": NEW_PASSWORD,
            }))
            .to_request()
    };

    // the reset page is reachable without being authenticated
    let resp = call_service(&service, reset_request()).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let resp = call_service(&service, login_request("user_basic", NEW_PASSWORD)).await;
    assert_eq!(resp.status(), StatusCode::OK);

    // the token can only be used once
    let resp = call_service(&service, reset_request()).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_reset_password_with_invalid_token(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, _) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = TestRequest::post()
        .uri("/api/auth/reset-password")
        .set_json(serde_json::json!({
            "token": "definitely_not_a_valid_token",
            "new_password": NEW_PASSWORD,
            "new_password_verify": NEW_PASSWORD,
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let resp = call_service(&service, login_request("user_basic", "test_password")).await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_reset_password_with_weak_password_keeps_the_token_usable(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, admin) =
        create_test_app_and_login(pool, TestUser::GenerateResetPasswordToken).await;

    let req = TestRequest::post()
        .insert_header(auth_header(&admin.token))
        .uri("/api/users/100/password-reset-token")
        .to_request();

    let resp = call_service(&service, req).await;
    let generated = read_body_json_data::<GeneratedPasswordResetToken, _>(resp).await;
    let token = token_of(&generated.reset_url);

    let req = TestRequest::post()
        .uri("/api/auth/reset-password")
        .set_json(serde_json::json!({
            "token": token,
            "new_password": "weak",
            "new_password_verify": "weak",
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let req = TestRequest::post()
        .uri("/api/auth/reset-password")
        .set_json(serde_json::json!({
            "token": token,
            "new_password": NEW_PASSWORD,
            "new_password_verify": NEW_PASSWORD,
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_changing_email_requires_current_password(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    for (current_password, expected_status) in [
        (None, StatusCode::BAD_REQUEST),
        (Some("wrong_password"), StatusCode::BAD_REQUEST),
        (Some("test_password"), StatusCode::OK),
    ] {
        let req = TestRequest::put()
            .uri("/api/users")
            .insert_header(auth_header(&user.token))
            .set_json(EditedUser {
                avatar: None,
                email: "new_email@testdomain.com".into(),
                description: String::new(),
                current_password: current_password.map(Into::into),
            })
            .to_request();
        assert_eq!(call_service(&service, req).await.status(), expected_status);
    }
}

#[sqlx::test(fixtures("with_test_users", "with_test_banned_user"))]
async fn test_password_reset_request_does_not_reveal_the_accounts(pool: PgPool) {
    let service = create_test_app_with_config(
        Arc::new(ConnectionPool::with_pg_pool(pool)),
        config_with_emails_enabled(),
    )
    .await;

    for email in [
        "test_user@testdomain.com",
        "test_email@testdomain.com", // banned
        "unknown@testdomain.com",
        "TEST_user@testdomain.com", // different case
    ] {
        let resp = call_service(&service, password_reset_request(email)).await;
        assert_eq!(resp.status(), StatusCode::OK, "{email}");
        assert!(read_body(resp).await.is_empty(), "{email}");
    }
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_failed_password_reset_email_allows_retry(pool: PgPool) {
    let smtp = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut config = config_with_emails_enabled();
    config.smtp.port = Some(smtp.local_addr().unwrap().port());
    let connection_pool = Arc::new(ConnectionPool::with_pg_pool(pool.clone()));
    let service = create_test_app_with_config(Arc::clone(&connection_pool), config).await;
    let email = "test_user@testdomain.com";
    let resp = call_service(&service, password_reset_request(email)).await;
    assert_eq!(resp.status(), StatusCode::OK);

    // The background job has inserted the token once it connects. Hold the connection
    // open until we have seen the token, then fail the SMTP handshake.
    let (socket, _) = timeout(Duration::from_secs(5), smtp.accept())
        .await
        .unwrap()
        .unwrap();
    let has_token = || {
        sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM password_reset_tokens WHERE user_id = 100)",
        )
        .fetch_one(&pool)
    };
    assert!(has_token().await.unwrap());
    drop(socket);
    timeout(Duration::from_secs(5), async {
        while has_token().await.unwrap() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the undelivered token should have been revoked");
    assert!(request_token(&connection_pool, email).await.is_some());
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_password_reset_request_requires_emails(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let mut demo_config = config_with_emails_enabled();
    demo_config.api.demo_mode = true;
    let mut config_without_smtp = Config::load();
    config_without_smtp.smtp = SmtpConfig::default();

    for (config, status) in [
        (config_with_emails_enabled(), StatusCode::OK),
        (demo_config, StatusCode::FORBIDDEN),
        (config_without_smtp, StatusCode::INTERNAL_SERVER_ERROR),
    ] {
        let service = create_test_app_with_config(Arc::clone(&pool), config).await;

        let resp = call_service(&service, password_reset_request("unknown@testdomain.com")).await;
        assert_eq!(resp.status(), status);
    }
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_concurrent_password_reset_requests_create_a_single_token(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);
    let request = || request_token(&pool, "test_user@testdomain.com");

    let (first, second) = futures::join!(request(), request());

    assert!(first.is_some() != second.is_some());
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_password_reset_request_only_replaces_an_expired_token(pool: PgPool) {
    let connection_pool = ConnectionPool::with_pg_pool(pool.clone());
    let request = || request_token(&connection_pool, "test_user@testdomain.com");
    let staff_token = create_staff_token(&connection_pool).await;

    assert!(request().await.is_none());
    assert_eq!(
        connection_pool
            .find_password_reset_token_user(&staff_token)
            .await
            .unwrap(),
        100
    );

    sqlx::query("UPDATE password_reset_tokens SET expires_at = NOW()")
        .execute(&pool)
        .await
        .unwrap();
    let token = request().await.unwrap();
    assert_eq!(
        connection_pool
            .find_password_reset_token_user(&token)
            .await
            .unwrap(),
        100
    );
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_failed_password_reset_email_keeps_a_newer_staff_token(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);
    let token = request_token(&pool, "test_user@testdomain.com")
        .await
        .unwrap();
    let staff_token = create_staff_token(&pool).await;

    pool.revoke_undelivered_password_reset_token(&token)
        .await
        .unwrap();
    assert_eq!(
        pool.find_password_reset_token_user(&staff_token)
            .await
            .unwrap(),
        100
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_banned_user"))]
async fn test_password_reset_request_ignores_ineligible_addresses(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);

    for email in [
        "none@domain.com",
        "admin@domain.com",
        "test_email@testdomain.com", // banned
        "unknown@testdomain.com",
        "TEST_user@testdomain.com", // different case
    ] {
        assert!(request_token(&pool, email).await.is_none(), "{email}");
    }
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_changing_the_email_revokes_the_reset_token(pool: PgPool) {
    grant_edit_user_permission(&pool).await;
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;
    let staff = login_as(&service, TestUser::GenerateResetPasswordToken).await;

    for (uri, token, current_email, new_email) in [
        (
            "/api/users",
            &user.token,
            "test_user@testdomain.com",
            "changed_by_user@testdomain.com",
        ),
        (
            "/api/users/100/profile",
            &staff.token,
            "changed_by_user@testdomain.com",
            "changed_by_staff@testdomain.com",
        ),
    ] {
        let reset_token = create_staff_token(&pool).await;

        for (email, token_kept) in [(current_email, true), (new_email, false)] {
            let resp = call_service(&service, edit_user_request(uri, token, email)).await;
            assert_eq!(resp.status(), StatusCode::OK);
            assert_eq!(
                pool.find_password_reset_token_user(&reset_token)
                    .await
                    .is_ok(),
                token_kept,
                "{uri} {email}"
            );
        }
    }
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_editing_a_profile_keeps_an_email_changed_in_the_meantime(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);
    let mut form = EditedUser {
        avatar: None,
        email: "new_email@testdomain.com".into(),
        description: "edited".into(),
        current_password: None,
    };
    pool.update_user(100, &form, true).await.unwrap();

    // a form that was checked before the email was changed
    form.email = "test_user@testdomain.com".into();
    pool.update_user(100, &form, false).await.unwrap();

    let user = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(user.email, "new_email@testdomain.com");
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_staff_changing_an_email_requires_the_reset_permission(pool: PgPool) {
    sqlx::query("UPDATE users SET permissions = '{edit_user}' WHERE id = 153")
        .execute(&pool)
        .await
        .unwrap();
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) =
        create_test_app_and_login(pool, TestUser::GenerateResetPasswordToken).await;

    for (email, status) in [
        ("test_user@testdomain.com", StatusCode::OK),
        ("new_email@testdomain.com", StatusCode::FORBIDDEN),
    ] {
        let req = edit_user_request("/api/users/100/profile", &staff.token, email);
        assert_eq!(call_service(&service, req).await.status(), status);
    }
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_reset_password_with_a_token_replaced_in_the_meantime(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);
    let replaced_token = create_staff_token(&pool).await;
    let token = create_staff_token(&pool).await;

    assert!(matches!(
        pool.update_user_password_hash(100, "new_hash", Some(&replaced_token))
            .await,
        Err(Error::InvalidOrExpiredPasswordResetToken)
    ));

    let user = pool.find_user_with_id(100).await.unwrap();
    assert_ne!(user.password_hash, "new_hash");
    assert_eq!(
        pool.find_password_reset_token_user(&token).await.unwrap(),
        100
    );
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_same_password_reset_link_used_twice_at_the_same_time(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);
    let token = create_staff_token(&pool).await;

    // both requests find the token before any of them consumes it
    for _ in 0..2 {
        assert_eq!(
            pool.find_password_reset_token_user(&token).await.unwrap(),
            100
        );
    }
    let (first, second) = futures::join!(
        pool.update_user_password_hash(100, "first_hash", Some(&token)),
        pool.update_user_password_hash(100, "second_hash", Some(&token)),
    );

    assert_ne!(first.is_ok(), second.is_ok());
    let user = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(
        user.password_hash,
        if first.is_ok() {
            "first_hash"
        } else {
            "second_hash"
        }
    );
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_reset_password_after_the_password_was_changed(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);
    let token = create_staff_token(&pool).await;

    pool.update_user_password_hash(100, "changed_hash", None)
        .await
        .unwrap();
    assert!(matches!(
        pool.update_user_password_hash(100, "reset_hash", Some(&token))
            .await,
        Err(Error::InvalidOrExpiredPasswordResetToken)
    ));

    let user = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(user.password_hash, "changed_hash");
}
