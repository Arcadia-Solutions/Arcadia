use crate::common::{
    TestUser, authenticated_request, config_with_emails_enabled, create_test_app,
    create_test_app_with_config, login_as, read_body_json_data,
};
use actix_http::Request;
use actix_web::{
    http::{Method, StatusCode},
    test::{TestRequest, call_service},
};
use arcadia_common::error::Error;
use arcadia_storage::{
    connection_pool::ConnectionPool, models::user::EditedUser,
    repositories::auth_repository::PasswordResetTokenRecipient,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;
use tokio::{
    net::TcpListener,
    time::{Duration, sleep, timeout},
};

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

/// Waits until an email is being sent, and closes the connection so that it can not be delivered.
async fn refuse_email(smtp: &TcpListener) {
    timeout(Duration::from_secs(5), smtp.accept())
        .await
        .expect("an email should have been sent")
        .unwrap();
}

/// A token can only be created once the ones of the undelivered emails are revoked.
async fn create_token(pool: &ConnectionPool, user_id: i32) -> String {
    timeout(Duration::from_secs(5), async {
        loop {
            match pool.create_email_confirmation_token(user_id, None).await {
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
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let smtp = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut config = config_with_emails_enabled();
    config.smtp.port = Some(smtp.local_addr().unwrap().port());
    let service = create_test_app_with_config(pool.clone(), config).await;

    let (response, ()) = tokio::join!(
        call_service(&service, register_request()),
        refuse_email(&smtp)
    );
    assert_eq!(response.status(), StatusCode::CREATED);
    let registered: Value = read_body_json_data(response).await;
    assert_eq!(registered["email_confirmation_required"], true);
    let user_id = registered["id"].as_i64().unwrap() as i32;

    let response = call_service(&service, login_request()).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    refuse_email(&smtp).await;

    // the link only works once
    let token = create_token(&pool, user_id).await;
    for status in [StatusCode::OK, StatusCode::BAD_REQUEST] {
        let response = call_service(&service, confirm_request(&token)).await;
        assert_eq!(response.status(), status);
    }

    let response = call_service(&service, login_request()).await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test]
async fn test_email_confirmation_is_not_required_without_emails(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(pool).await;

    let response = call_service(&service, register_request()).await;
    let registered: Value = read_body_json_data(response).await;
    assert_eq!(registered["email_confirmation_required"], false);

    let response = call_service(&service, login_request()).await;
    assert_eq!(response.status(), StatusCode::OK);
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
    let me_request = || authenticated_request(Method::GET, "/api/users/me", &user.token, None);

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
    let new_token = pool
        .create_email_confirmation_token(401, None)
        .await
        .unwrap();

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
        pool.create_email_confirmation_token(100, None).await,
        Err(Error::EmailConfirmationLinkNotAvailable)
    ));
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_new_email_only_applies_once_confirmed(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);
    let new_email = "new_email@testdomain.com";
    let token = create_token(&pool, 100).await;
    pool.confirm_email(&token).await.unwrap();

    let confirmation = pool
        .create_email_confirmation_token(100, Some(new_email))
        .await
        .unwrap();
    assert_eq!(confirmation.email, new_email);
    let user = pool.find_user_with_id(100).await.unwrap();
    assert_ne!(user.email, new_email);
    assert!(user.email_confirmed);

    let (password_reset_token, _) = pool
        .create_password_reset_token(PasswordResetTokenRecipient::RequestedByEmail {
            email: &user.email,
        })
        .await
        .unwrap()
        .unwrap();
    pool.confirm_email(&confirmation.token).await.unwrap();
    let user = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(user.email, new_email);
    assert!(user.email_confirmed);

    // the password reset link sent to the previous email does not work anymore
    assert!(
        pool.find_password_reset_token_user(&password_reset_token)
            .await
            .is_err()
    );
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_already_used_email_can_not_be_confirmed(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(pool.clone()).await;
    let previous_email = pool.find_user_with_id(100).await.unwrap().email;
    let used_email = pool.find_user_with_id(101).await.unwrap().email;

    let confirmation = pool
        .create_email_confirmation_token(100, Some(&used_email))
        .await
        .unwrap();
    let response = call_service(&service, confirm_request(&confirmation.token)).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let user = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(user.email, previous_email);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_saving_the_current_email_only_cancels_the_change_to_a_new_one(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);

    for (user_id, requested_email, saved_email, link_still_works) in [
        (100, None, None, true),
        // requesting a new email also saves the rest of the profile
        (
            101,
            Some("new_email@testdomain.com"),
            Some("new_email@testdomain.com"),
            true,
        ),
        (102, Some("mistyped_email@testdomain.com"), None, false),
    ] {
        let user = pool.find_user_with_id(user_id).await.unwrap();
        let confirmation = pool
            .create_email_confirmation_token(user_id, requested_email)
            .await
            .unwrap();
        let edited_user = EditedUser {
            avatar: None,
            email: saved_email.map_or(user.email, String::from),
            description: String::new(),
            current_password: None,
        };
        pool.update_user(user_id, &edited_user, false)
            .await
            .unwrap();

        let result = pool.confirm_email(&confirmation.token).await;
        if link_still_works {
            result.unwrap();
        } else {
            assert!(matches!(
                result,
                Err(Error::InvalidOrExpiredEmailConfirmationToken)
            ));
        }
    }

    // cancelling the change does not allow sending more than one link per hour
    assert!(matches!(
        pool.create_email_confirmation_token(102, Some("other_email@testdomain.com"))
            .await,
        Err(Error::EmailChangeNotAvailable)
    ));
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_profile_is_not_edited_when_the_new_email_can_not_be_reached(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app_with_config(pool.clone(), config_with_emails_enabled()).await;
    let user = login_as(&service, TestUser::Standard).await;
    let previous_user = pool.find_user_with_id(100).await.unwrap();

    let body = json!({
        "email": "new_email@testdomain.com",
        "description": "new description",
        "current_password": "test_password",
    });
    let request = authenticated_request(Method::PUT, "/api/users", &user.token, Some(body));
    let response = call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);

    let user = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(user.email, previous_user.email);
    assert_eq!(user.description, previous_user.description);
}

#[sqlx::test(fixtures("with_email_confirmation_tokens"))]
async fn test_changing_the_password_only_revokes_the_link_of_a_new_email(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);
    pool.update_user_password_hash(401, "changed_hash", None)
        .await
        .unwrap();
    pool.confirm_email("previous_token").await.unwrap();

    let confirmation = pool
        .create_email_confirmation_token(401, Some("new_email@testdomain.com"))
        .await
        .unwrap();
    pool.update_user_password_hash(401, "changed_again_hash", None)
        .await
        .unwrap();
    assert!(pool.confirm_email(&confirmation.token).await.is_err());
}
