use crate::common::{
    TestUser, auth_header, authenticated_request, config_with_emails_enabled, create_test_app,
    create_test_app_with_config, login_as, pool_with_fake_tracker, read_body_json_data,
};
use actix_http::Request;
use actix_web::{
    http::{Method, StatusCode},
    test::{TestRequest, call_service},
};
use arcadia_common::error::Error;
use arcadia_storage::{connection_pool::ConnectionPool, models::user::EditedUser};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;
use tokio::time::{Duration, sleep, timeout};

fn register_request() -> Request {
    TestRequest::post()
        .peer_addr("10.10.4.88:6881".parse().unwrap())
        .uri("/api/auth/register")
        .set_json(json!({
            "username": "newcomer",
            "password": "TestPassword123",
            "password_verify": "TestPassword123",
            "email": "newcomer@testdomain.com",
        }))
        .to_request()
}

fn login_request() -> Request {
    TestRequest::post()
        .uri("/api/auth/login")
        .set_json(json!({
            "username": "newcomer",
            "password": "TestPassword123",
            "remember_me": false,
        }))
        .to_request()
}

fn confirm_request(token: &str) -> Request {
    TestRequest::post()
        .uri("/api/auth/confirm-email")
        .set_json(json!({ "token": token }))
        .to_request()
}

/// A token can only be created once the ones of the undelivered emails are revoked.
async fn create_token(pool: &ConnectionPool, user_id: i32) -> String {
    timeout(Duration::from_secs(5), async {
        loop {
            match pool.create_email_confirmation_token(user_id).await {
                Ok(email_confirmation) => return email_confirmation.token,
                Err(_) => sleep(Duration::from_millis(10)).await,
            }
        }
    })
    .await
    .expect("the undelivered token should have been revoked")
}

#[sqlx::test]
async fn test_new_user_logs_in_once_their_email_is_confirmed(pool: PgPool) {
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let service = create_test_app_with_config(pool.clone(), config_with_emails_enabled()).await;

    let response = call_service(&service, register_request()).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let registered: Value = read_body_json_data(response).await;
    assert_eq!(registered["email_confirmation_required"], true);
    let user_id = registered["id"].as_i64().unwrap() as i32;

    let response = call_service(&service, login_request()).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(tracker.take_requests(), []);

    // the link only works once
    let token = create_token(&pool, user_id).await;
    for status in [StatusCode::OK, StatusCode::BAD_REQUEST] {
        let response = call_service(&service, confirm_request(&token)).await;
        assert_eq!(response.status(), status);
    }
    let requests = tracker.take_requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].body["id"], user_id);

    // only the first login informs the tracker
    for tracker_requests in [1, 0] {
        let response = call_service(&service, login_request()).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(tracker.take_requests().len(), tracker_requests);
    }
}

#[sqlx::test]
async fn test_email_confirmation_is_not_required_without_emails(pool: PgPool) {
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let service = create_test_app(pool).await;

    let response = call_service(&service, register_request()).await;
    let registered: Value = read_body_json_data(response).await;
    assert_eq!(registered["email_confirmation_required"], false);
    assert_eq!(tracker.take_requests().len(), 1);

    let response = call_service(&service, login_request()).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(tracker.take_requests().len(), 1);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_user_who_already_logged_in_confirms_their_email(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app_with_config(pool.clone(), config_with_emails_enabled()).await;
    let user = login_as(&service, TestUser::Standard).await;
    let link_request = || {
        let uri = "/api/users/email-confirmation";
        authenticated_request(Method::POST, uri, &user.token, None)
    };
    let me_request = || {
        TestRequest::get()
            .uri("/api/users/me")
            .insert_header(auth_header(&user.token))
            .to_request()
    };

    // the email can not be delivered, which allows another attempt right away
    for _ in 0..2 {
        let response = call_service(&service, link_request()).await;
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }
    let token = create_token(&pool, 100).await;
    let response = call_service(&service, link_request()).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let profile: Value = read_body_json_data(call_service(&service, me_request()).await).await;
    assert_eq!(profile["user"]["email_confirmed"], false);
    let response = call_service(&service, confirm_request(&token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let profile: Value = read_body_json_data(call_service(&service, me_request()).await).await;
    assert_eq!(profile["user"]["email_confirmed"], true);

    let response = call_service(&service, link_request()).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test(fixtures("with_email_confirmation_tokens"))]
async fn test_expired_and_replaced_email_confirmation_links_are_refused(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);
    let new_token = pool.create_email_confirmation_token(401).await.unwrap();

    for token in ["expired_token", "previous_token"] {
        assert!(matches!(
            pool.confirm_email(token).await,
            Err(Error::InvalidOrExpiredEmailConfirmationToken)
        ));
    }
    pool.confirm_email(&new_token.token).await.unwrap();
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_changing_the_email_requires_a_new_confirmation(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);
    let edited_user = EditedUser {
        avatar: None,
        email: "new_email@testdomain.com".into(),
        description: String::new(),
        current_password: None,
    };
    let token = create_token(&pool, 100).await;
    pool.confirm_email(&token).await.unwrap();

    for (email_changed, email_confirmed) in [(false, true), (true, false)] {
        pool.update_user(100, &edited_user, email_changed)
            .await
            .unwrap();
        let user = pool.find_user_with_id(100).await.unwrap();
        assert_eq!(user.email_confirmed, email_confirmed);
    }

    // a link sent to the previous email does not confirm the new one
    let token = create_token(&pool, 100).await;
    pool.update_user(100, &edited_user, true).await.unwrap();
    assert!(pool.confirm_email(&token).await.is_err());

    // changing the email does not allow sending more than one link per hour
    assert!(matches!(
        pool.create_email_confirmation_token(100).await,
        Err(Error::EmailConfirmationLinkNotAvailable)
    ));
}
