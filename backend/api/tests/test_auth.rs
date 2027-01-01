use actix_http::Request;
use actix_web::{
    Error,
    dev::{Service, ServiceResponse},
    http::{StatusCode, header::HeaderValue},
    test::{TestRequest, call_service, read_body},
};
use arcadia_api::config::Config;
use arcadia_storage::models::user::{Claims, LoginResponse, TokenType};
use arcadia_storage::{connection_pool::ConnectionPool, models::user::RefreshToken};
use chrono::{TimeDelta, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::sync::Arc;

use crate::common::TestUser;
use crate::common::{
    Profile, auth_header, call_and_read_body_json, create_test_app, create_test_app_and_login,
    create_test_app_with_config, read_body_json_data,
};

#[derive(PartialEq, Debug, Serialize)]
struct RegisterRequest<'a> {
    username: &'a str,
    password: &'a str,
    password_verify: &'a str,
    email: &'a str,
}

#[derive(PartialEq, Debug, Deserialize)]
struct RegisterResponse {
    id: i32,
    username: String,
    email: String,
}

#[sqlx::test]
async fn test_open_registration(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(pool.clone()).await;

    let req = TestRequest::post()
        .peer_addr("10.10.4.88:6881".parse().unwrap())
        .uri("/api/auth/register")
        .set_json(RegisterRequest {
            username: "test_user",
            password: "TestPassword123",
            password_verify: "TestPassword123",
            email: "test_email@testdomain.com",
        })
        .to_request();

    let resp = call_service(&service, req).await;

    assert_eq!(resp.status(), StatusCode::CREATED);
    assert_eq!(
        resp.headers().get("Content-Type"),
        Some(&HeaderValue::from_static("application/json"))
    );

    let user = read_body_json_data::<RegisterResponse, _>(resp).await;

    assert_eq!(user.username, "test_user");
    assert_eq!(user.email, "test_email@testdomain.com");
    // TODO: strip unnecessary /32 host postfix
    assert_eq!(
        pool.find_user_with_id(user.id)
            .await
            .unwrap()
            .registered_from_ip
            .to_string(),
        "10.10.4.88/32"
    );
}

#[sqlx::test]
async fn test_registration_ip_only_trusts_the_configured_proxy_header(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    let register = |username: &'static str, email: &'static str| {
        TestRequest::post()
            .peer_addr("10.10.4.88:6881".parse().unwrap())
            .insert_header(("Forwarded", "for=198.51.100.9"))
            .append_header(("X-Forwarded-For", "198.51.100.9"))
            .append_header(("X-Forwarded-For", "198.51.100.9, 10.10.4.90"))
            .uri("/api/auth/register")
            .set_json(RegisterRequest {
                username,
                password: "TestPassword123",
                password_verify: "TestPassword123",
                email,
            })
            .to_request()
    };

    // no reverse proxy configured, the forwarding headers are ignored
    let service = create_test_app(pool.clone()).await;
    let resp = call_service(&service, register("direct_user", "direct@testdomain.com")).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let user = read_body_json_data::<RegisterResponse, _>(resp).await;
    assert_eq!(
        pool.find_user_with_id(user.id)
            .await
            .unwrap()
            .registered_from_ip
            .to_string(),
        "10.10.4.88/32"
    );

    // behind a reverse proxy, the address it appended last is used
    let mut config = Config::load();
    config.api.reverse_proxy_client_ip_header_name = Some("X-Forwarded-For".to_string());
    let service = create_test_app_with_config(pool.clone(), config).await;
    let resp = call_service(&service, register("proxied_user", "proxied@testdomain.com")).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let user = read_body_json_data::<RegisterResponse, _>(resp).await;
    assert_eq!(
        pool.find_user_with_id(user.id)
            .await
            .unwrap()
            .registered_from_ip
            .to_string(),
        "10.10.4.90/32"
    );
}

#[sqlx::test]
async fn test_duplicate_username_registration(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(pool).await;

    // Register first user
    let req = TestRequest::post()
        .peer_addr("10.10.4.88:6881".parse().unwrap())
        .uri("/api/auth/register")
        .set_json(RegisterRequest {
            username: "duplicate_user",
            password: "TestPassword123",
            password_verify: "TestPassword123",
            email: "test_email@testdomain.com",
        })
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    // Try to register second user with same username, differing only by its case
    let req = TestRequest::post()
        .peer_addr("10.10.4.89:6881".parse().unwrap())
        .uri("/api/auth/register")
        .set_json(RegisterRequest {
            username: "Duplicate_User",
            password: "DifferentPassword456",
            password_verify: "DifferentPassword456",
            email: "different_email@testdomain.com",
        })
        .to_request();

    let resp = call_service(&service, req).await;

    // Verify appropriate error response
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // Check error message in response body
    let body = read_body(resp).await;
    let error: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(error["error"], "username already exists");
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_invite"))]
async fn test_closed_registration_failures(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(pool).await;

    // No key specified.  Should fail.
    let req = TestRequest::post()
        .peer_addr("10.10.4.88:6881".parse().unwrap())
        .uri("/api/auth/register")
        .set_json(RegisterRequest {
            username: "test_user",
            password: "TestPassword123",
            password_verify: "TestPassword123",
            email: "test_email@testdomain.com",
        })
        .to_request();

    let resp = call_service(&service, req).await;

    // No invitation key provided when closed registration - returns BAD_REQUEST
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        resp.headers().get("Content-Type"),
        Some(&HeaderValue::from_static("application/json"))
    );

    // Invalid key specified.  Should fail.
    let req = TestRequest::post()
        .peer_addr("10.10.4.88:6881".parse().unwrap())
        .uri("/api/auth/register?invitation_key=invalid")
        .set_json(RegisterRequest {
            username: "test_user",
            password: "TestPassword123",
            password_verify: "TestPassword123",
            email: "test_email@testdomain.com",
        })
        .to_request();

    let resp = call_service(&service, req).await;

    // Invalid invitation key - returns BAD_REQUEST
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        resp.headers().get("Content-Type"),
        Some(&HeaderValue::from_static("application/json"))
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_invite"))]
async fn test_closed_registration_success(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(pool.clone()).await;

    let req = TestRequest::post()
        .peer_addr("10.10.4.88:6881".parse().unwrap())
        .uri("/api/auth/register?invitation_key=valid_key")
        .set_json(RegisterRequest {
            username: "test_user2",
            password: "TestPassword456",
            password_verify: "TestPassword456",
            email: "newuser@testdomain.com",
        })
        .to_request();

    let resp = call_service(&service, req).await;

    assert_eq!(resp.status(), StatusCode::CREATED);
    assert_eq!(
        resp.headers().get("Content-Type"),
        Some(&HeaderValue::from_static("application/json"))
    );

    let user = read_body_json_data::<RegisterResponse, _>(resp).await;

    assert_eq!(user.username, "test_user2");
    assert_eq!(user.email, "newuser@testdomain.com");
    // TODO: strip unnecessary /32 host postfix
    assert_eq!(
        pool.find_user_with_id(user.id)
            .await
            .unwrap()
            .registered_from_ip
            .to_string(),
        "10.10.4.88/32"
    );

    // Try again with same key.  Should fail.
    let req = TestRequest::post()
        .peer_addr("10.10.4.88:6881".parse().unwrap())
        .uri("/api/auth/register?invitation_key=valid_key")
        .set_json(RegisterRequest {
            username: "test_user3",
            password: "TestPassword789",
            password_verify: "TestPassword789",
            email: "newuser2@testdomain.com",
        })
        .to_request();

    let resp = call_service(&service, req).await;

    // Invitation key already used - returns BAD_REQUEST
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test(fixtures("with_test_users", "with_expired_test_user_invite"))]
async fn test_closed_registration_expired_failure(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(pool).await;

    let req = TestRequest::post()
        .peer_addr("10.10.4.88:6881".parse().unwrap())
        .uri("/api/auth/register?invitation_key=valid_key")
        .set_json(RegisterRequest {
            username: "test_user2",
            password: "test_password2",
            password_verify: "test_password2",
            email: "newuser@testdomain.com",
        })
        .to_request();

    let resp = call_service(&service, req).await;

    // Expired invitation key - returns BAD_REQUEST
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        resp.headers().get("Content-Type"),
        Some(&HeaderValue::from_static("application/json"))
    );
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_authorized_endpoint_after_login(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/me")
        .to_request();

    #[derive(PartialEq, Deserialize)]
    struct User {
        username: String,
        password_hash: Option<String>,
    }
    #[derive(PartialEq, Deserialize)]
    struct MeResponse {
        user: User,
    }

    let user = call_and_read_body_json::<MeResponse, _>(&service, req).await;
    assert_eq!(user.user.password_hash, None);

    assert_eq!(user.user.username, "user_basic");
}

#[sqlx::test(fixtures("with_test_banned_user"))]
async fn test_login_with_banned_user(pool: PgPool) {
    let service = create_test_app(Arc::new(ConnectionPool::with_pg_pool(pool))).await;

    // Login first
    let req = TestRequest::post()
        .uri("/api/auth/login")
        .set_json(serde_json::json!({
            "username": "test_user",
            "password": "test_password",
            "remember_me": true,
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn test_login_answers_the_same_for_unknown_username_and_wrong_password(pool: PgPool) {
    let service = create_test_app(Arc::new(ConnectionPool::with_pg_pool(pool))).await;

    for username in ["admin", "unknown_user"] {
        let req = TestRequest::post()
            .uri("/api/auth/login")
            .set_json(serde_json::json!({
                "username": username,
                "password": "wrong_password",
                "remember_me": false,
            }))
            .to_request();

        let resp = call_service(&service, req).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }
}

#[sqlx::test]
async fn test_login_with_schema_admin(pool: PgPool) {
    let service = create_test_app(Arc::new(ConnectionPool::with_pg_pool(pool))).await;

    let req = TestRequest::post()
        .uri("/api/auth/login")
        .set_json(serde_json::json!({
            "username": "admin",
            "password": "arcadia",
            "remember_me": false,
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_refresh_with_invalidated_token(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = TestRequest::post()
        .uri("/api/auth/logout")
        .insert_header(auth_header(&user.token))
        .to_request();
    assert_eq!(call_service(&service, req).await.status(), StatusCode::OK);

    let req = TestRequest::post()
        .uri("/api/auth/refresh-token")
        .set_json(RefreshToken {
            refresh_token: user.refresh_token.clone(),
        })
        .to_request();
    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_banned_user_token_invalidation(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    // Login with regular user
    let service = create_test_app(Arc::clone(&pool)).await;

    let req = TestRequest::post()
        .uri("/api/auth/login")
        .set_json(serde_json::json!({
            "username": "user_basic",
            "password": "test_password",
            "remember_me": true,
        }))
        .to_request();

    let regular_user =
        call_and_read_body_json::<arcadia_storage::models::user::LoginResponse, _>(&service, req)
            .await;

    // Verify regular user can access authenticated endpoints
    let req = TestRequest::get()
        .uri("/api/users/me")
        .insert_header(auth_header(&regular_user.token))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let profile = read_body_json_data::<Profile, _>(resp).await;
    let regular_user_id = profile.user.id;

    // Login with admin user who has ban permissions
    let req = TestRequest::post()
        .uri("/api/auth/login")
        .set_json(serde_json::json!({
            "username": "user_warn_ban",
            "password": "test_password",
            "remember_me": true,
        }))
        .to_request();

    let admin_user =
        call_and_read_body_json::<arcadia_storage::models::user::LoginResponse, _>(&service, req)
            .await;

    // Ban the regular user via the warn endpoint
    let req = TestRequest::post()
        .uri("/api/users/warn")
        .insert_header(auth_header(&admin_user.token))
        .set_json(serde_json::json!({
            "user_id": regular_user_id,
            "reason": "Test ban",
            "ban": true,
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    // Try to make a request with the banned user's token - should fail
    let req = TestRequest::get()
        .uri("/api/users/me")
        .insert_header(auth_header(&regular_user.token))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("with_test_user_classes"))]
async fn test_registration_assigns_class_permissions(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    // Set the default class to test_class which has upload_torrent and download_torrent permissions
    let mut settings = pool.get_arcadia_settings().await.unwrap();
    settings.user_class_name_on_signup = "test_class".to_string();
    pool.update_arcadia_settings(&settings).await.unwrap();

    let service = create_test_app(pool.clone()).await;

    let req = TestRequest::post()
        .peer_addr("10.10.4.88:6881".parse().unwrap())
        .uri("/api/auth/register")
        .set_json(RegisterRequest {
            username: "test_user_perms",
            password: "TestPassword123",
            password_verify: "TestPassword123",
            email: "test_perms@testdomain.com",
        })
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    // Get the user ID from the registration response
    let registered_user = read_body_json_data::<RegisterResponse, _>(resp).await;

    // Verify the user was created with the class permissions
    let user = pool.find_user_with_id(registered_user.id).await.unwrap();

    assert_eq!(user.permissions.len(), 2);
    assert!(
        user.permissions
            .contains(&arcadia_storage::models::user::UserPermission::UploadTorrent)
    );
    assert!(
        user.permissions
            .contains(&arcadia_storage::models::user::UserPermission::DownloadTorrent)
    );
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_registration_sends_automated_message_when_configured(pool: PgPool) {
    let sender_id = 1; // user from fixture
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    // Configure automated signup message
    let mut settings = pool.get_arcadia_settings().await.unwrap();
    settings.automated_message_on_signup = Some("Welcome to the site!".to_string());
    settings.automated_message_on_signup_sender_id = Some(sender_id);
    settings.automated_message_on_signup_locked = Some(true);
    settings.automated_message_on_signup_conversation_name = Some("Welcome".to_string());
    pool.update_arcadia_settings(&settings).await.unwrap();

    let service = create_test_app(pool.clone()).await;

    let req = TestRequest::post()
        .peer_addr("10.10.4.88:6881".parse().unwrap())
        .uri("/api/auth/register")
        .set_json(RegisterRequest {
            username: "new_user_msg",
            password: "TestPassword123",
            password_verify: "TestPassword123",
            email: "newuser_msg@testdomain.com",
        })
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let user = read_body_json_data::<RegisterResponse, _>(resp).await;
    assert_eq!(user.username, "new_user_msg");

    // Verify conversation was created using repository function
    let search_query = arcadia_storage::models::conversation::ConversationSearchQuery {
        search_term: None,
        search_titles_only: false,
        page: 1,
        page_size: 50,
        user_id: None,
        order_by_column:
            arcadia_storage::models::conversation::ConversationSearchOrderByColumn::LastMessage,
        order_by_direction: arcadia_storage::models::common::OrderByDirection::Desc,
        all_conversations: false,
    };
    let conversations = pool
        .search_conversations(user.id, &search_query, false)
        .await
        .unwrap();

    assert_eq!(conversations.results.len(), 1);
    let conversation = &conversations.results[0];

    assert_eq!(conversation.subject, "Welcome");
    assert!(conversation.locked);
    assert_eq!(conversation.sender_id, sender_id);

    // Verify message content using find_conversation
    let conversation_id = conversation.conversation_id;
    let conversation_details = pool
        .find_conversation(conversation_id, user.id, false)
        .await
        .unwrap();

    let messages = conversation_details["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(
        messages[0]["content"].as_str().unwrap(),
        "Welcome to the site!"
    );
}

#[sqlx::test]
async fn test_registration_no_automated_message_when_not_configured(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    let mut settings = pool.get_arcadia_settings().await.unwrap();
    settings.automated_message_on_signup = None;
    settings.automated_message_on_signup_sender_id = None;
    settings.automated_message_on_signup_locked = None;
    settings.automated_message_on_signup_conversation_name = None;
    pool.update_arcadia_settings(&settings).await.unwrap();

    let service = create_test_app(pool.clone()).await;

    let req = TestRequest::post()
        .peer_addr("10.10.4.88:6881".parse().unwrap())
        .uri("/api/auth/register")
        .set_json(RegisterRequest {
            username: "new_user_no_msg",
            password: "TestPassword123",
            password_verify: "TestPassword123",
            email: "newuser_nomsg@testdomain.com",
        })
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    // Get the user ID from the registration response
    let user = read_body_json_data::<RegisterResponse, _>(resp).await;

    // Verify no conversation was created for the new user
    let search_query = arcadia_storage::models::conversation::ConversationSearchQuery {
        search_term: None,
        search_titles_only: false,
        page: 1,
        page_size: 50,
        user_id: None,
        order_by_column:
            arcadia_storage::models::conversation::ConversationSearchOrderByColumn::LastMessage,
        order_by_direction: arcadia_storage::models::common::OrderByDirection::Desc,
        all_conversations: false,
    };
    let conversations = pool
        .search_conversations(user.id, &search_query, false)
        .await
        .unwrap();

    assert_eq!(conversations.results.len(), 0);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_registration_automated_message_replaces_username_placeholder(pool: PgPool) {
    let sender_id = 1;
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    let mut settings = pool.get_arcadia_settings().await.unwrap();
    settings.automated_message_on_signup =
        Some("Welcome to the site, {username}! Glad to have you.".to_string());
    settings.automated_message_on_signup_sender_id = Some(sender_id);
    settings.automated_message_on_signup_locked = Some(false);
    settings.automated_message_on_signup_conversation_name = Some("Welcome".to_string());
    pool.update_arcadia_settings(&settings).await.unwrap();

    let service = create_test_app(pool.clone()).await;

    let req = TestRequest::post()
        .peer_addr("10.10.4.88:6881".parse().unwrap())
        .uri("/api/auth/register")
        .set_json(RegisterRequest {
            username: "ph_user",
            password: "TestPassword123",
            password_verify: "TestPassword123",
            email: "ph_user@testdomain.com",
        })
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let user = read_body_json_data::<RegisterResponse, _>(resp).await;

    let search_query = arcadia_storage::models::conversation::ConversationSearchQuery {
        search_term: None,
        search_titles_only: false,
        page: 1,
        page_size: 50,
        user_id: None,
        order_by_column:
            arcadia_storage::models::conversation::ConversationSearchOrderByColumn::LastMessage,
        order_by_direction: arcadia_storage::models::common::OrderByDirection::Desc,
        all_conversations: false,
    };
    let conversations = pool
        .search_conversations(user.id, &search_query, false)
        .await
        .unwrap();

    assert_eq!(conversations.results.len(), 1);
    let conversation_id = conversations.results[0].conversation_id;
    let conversation_details = pool
        .find_conversation(conversation_id, user.id, false)
        .await
        .unwrap();
    let messages = conversation_details["messages"].as_array().unwrap();
    let expected = format!(
        "Welcome to the site, [url=https://site.com/user/{}]ph_user[/url]! Glad to have you.",
        user.id
    );
    assert_eq!(messages[0]["content"].as_str().unwrap(), expected);
}

#[sqlx::test]
async fn test_registration_applies_default_values_from_settings(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    let mut settings = pool.get_arcadia_settings().await.unwrap();
    settings.default_user_uploaded_on_registration = 1_000_000;
    settings.default_user_downloaded_on_registration = 500_000;
    settings.default_user_bonus_points_on_registration = 250;
    settings.default_user_freeleech_tokens_on_registration = 5;
    pool.update_arcadia_settings(&settings).await.unwrap();

    let service = create_test_app(pool.clone()).await;

    let req = TestRequest::post()
        .peer_addr("10.10.4.88:6881".parse().unwrap())
        .uri("/api/auth/register")
        .set_json(RegisterRequest {
            username: "test_defaults",
            password: "TestPassword123",
            password_verify: "TestPassword123",
            email: "test_defaults@testdomain.com",
        })
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let registered_user = read_body_json_data::<RegisterResponse, _>(resp).await;
    let user = pool.find_user_with_id(registered_user.id).await.unwrap();

    assert_eq!(user.uploaded, 1_000_000);
    assert_eq!(user.downloaded, 500_000);
    assert_eq!(user.bonus_points, 250);
    assert_eq!(user.freeleech_tokens, 5);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_refresh_token_can_only_be_redeemed_once(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;

    let refresh_request = || {
        TestRequest::post()
            .uri("/api/auth/refresh-token")
            .set_json(RefreshToken {
                refresh_token: user.refresh_token.clone(),
            })
            .to_request()
    };
    let resp = call_service(&service, refresh_request()).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let resp = call_service(&service, refresh_request()).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_access_and_refresh_tokens_are_not_interchangeable(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;

    let req = TestRequest::get()
        .uri("/api/users/me")
        .insert_header(auth_header(&user.refresh_token))
        .to_request();
    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let req = TestRequest::post()
        .uri("/api/auth/refresh-token")
        .set_json(RefreshToken {
            refresh_token: user.token.clone(),
        })
        .to_request();
    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_expired_token_is_rejected(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(pool).await;

    let config = Config::load();
    let issued_at = Utc::now() - TimeDelta::hours(2);
    let claims = Claims {
        sub: 100,
        exp: (issued_at + TimeDelta::hours(1)).timestamp(),
        iat: issued_at.timestamp(),
        typ: TokenType::Access,
        jti: None,
        remember_me: true,
    };
    let expired_token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.api.jwt_secret.as_bytes()),
    )
    .unwrap();

    let request = TestRequest::get()
        .uri("/api/users/me")
        .insert_header(auth_header(&expired_token))
        .to_request();
    let response = call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(read_body(response).await, "jwt token expired");
}

async fn refresh_status<S>(service: &S, refresh_token: &str) -> StatusCode
where
    S: Service<Request, Response = ServiceResponse, Error = Error>,
{
    let req = TestRequest::post()
        .uri("/api/auth/refresh-token")
        .set_json(RefreshToken {
            refresh_token: refresh_token.to_string(),
        })
        .to_request();
    call_service(service, req).await.status()
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_password_change_replaces_the_refresh_token(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = TestRequest::put()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/password")
        .set_json(serde_json::json!({
            "current_password": "test_password",
            "new_password": "BrandNewPassword123",
            "new_password_verify": "BrandNewPassword123",
        }))
        .to_request();
    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let new_tokens = read_body_json_data::<LoginResponse, _>(resp).await;

    assert_eq!(
        refresh_status(&service, &user.refresh_token).await,
        StatusCode::UNAUTHORIZED
    );
    // issued after the invalidation, even though it happened in the same second
    assert_eq!(
        refresh_status(&service, &new_tokens.refresh_token).await,
        StatusCode::OK
    );
}

fn assert_refresh_token_lasts(tokens: &LoginResponse, duration: TimeDelta) {
    let claims = decode::<Claims>(
        &tokens.refresh_token,
        &DecodingKey::from_secret(Config::load().api.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .unwrap()
    .claims;
    assert_eq!(claims.exp - claims.iat, duration.num_seconds());
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_session_keeps_its_duration_when_its_tokens_are_replaced(pool: PgPool) {
    let service = create_test_app(Arc::new(ConnectionPool::with_pg_pool(pool))).await;

    for (remember_me, duration, username) in [
        (false, TimeDelta::hours(3), "user_basic"),
        (true, TimeDelta::days(90), "user_edit_tor"),
    ] {
        let req = TestRequest::post()
            .uri("/api/auth/login")
            .set_json(serde_json::json!({
                "username": username,
                "password": "test_password",
                "remember_me": remember_me,
            }))
            .to_request();
        let tokens = call_and_read_body_json::<LoginResponse, _>(&service, req).await;
        assert_refresh_token_lasts(&tokens, duration);

        let req = TestRequest::post()
            .uri("/api/auth/refresh-token")
            .set_json(RefreshToken {
                refresh_token: tokens.refresh_token,
            })
            .to_request();
        let tokens = call_and_read_body_json::<LoginResponse, _>(&service, req).await;
        assert_refresh_token_lasts(&tokens, duration);

        let req = TestRequest::put()
            .insert_header(auth_header(&tokens.token))
            .uri("/api/users/password")
            .set_json(serde_json::json!({
                "current_password": "test_password",
                "new_password": "BrandNewPassword123",
                "new_password_verify": "BrandNewPassword123",
            }))
            .to_request();
        let tokens = call_and_read_body_json::<LoginResponse, _>(&service, req).await;
        assert_refresh_token_lasts(&tokens, duration);
    }
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_refresh_token_survives_a_restart(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (_, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;

    let restarted_service = create_test_app(pool).await;
    assert_eq!(
        refresh_status(&restarted_service, &user.refresh_token).await,
        StatusCode::OK
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_refresh_tokens"))]
async fn test_expired_refresh_token_is_rejected(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(pool).await;

    // the token itself is still valid, only its row is expired
    let config = Config::load();
    let claims = Claims {
        sub: 100,
        exp: (Utc::now() + TimeDelta::days(1)).timestamp(),
        iat: Utc::now().timestamp(),
        typ: TokenType::Refresh,
        jti: Some("expired_jti".to_string()),
        remember_me: true,
    };
    let refresh_token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.api.jwt_secret.as_bytes()),
    )
    .unwrap();

    assert_eq!(
        refresh_status(&service, &refresh_token).await,
        StatusCode::UNAUTHORIZED
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_refresh_tokens"))]
async fn test_delete_expired_refresh_tokens(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);

    assert_eq!(pool.delete_expired_refresh_tokens().await.unwrap(), 1);
    assert_eq!(pool.delete_expired_refresh_tokens().await.unwrap(), 0);
    assert!(pool.redeem_refresh_token("valid_jti").await.unwrap());
}

#[sqlx::test(fixtures("with_test_users", "with_test_two_factor_authentication"))]
async fn test_every_failed_login_sends_a_message(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(Arc::clone(&pool)).await;
    let user_id = pool.username_to_id("user_basic").await.unwrap();

    let search_query = arcadia_storage::models::conversation::ConversationSearchQuery {
        search_term: None,
        search_titles_only: false,
        page: 1,
        page_size: 50,
        user_id: None,
        order_by_column:
            arcadia_storage::models::conversation::ConversationSearchOrderByColumn::CreatedAt,
        order_by_direction: arcadia_storage::models::common::OrderByDirection::Asc,
        all_conversations: false,
    };

    for password in [
        "wrong_password",
        "wrong_password",
        "test_password",
        "test_password",
    ] {
        let req = TestRequest::post()
            .uri("/api/auth/login")
            .peer_addr("203.0.113.7:1234".parse().unwrap())
            .set_json(serde_json::json!({
                "username": "user_basic",
                "password": password,
                "remember_me": false,
                "two_factor_authentication": { "code": "abcdef", "is_recovery_code": false },
            }))
            .to_request();
        assert_eq!(
            call_service(&service, req).await.status(),
            StatusCode::BAD_REQUEST
        );
        // the messages are sent in the background
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    }

    let conversations = pool
        .search_conversations(user_id, &search_query, false)
        .await
        .unwrap()
        .results;
    assert_eq!(conversations.len(), 4);

    for (conversation, expected) in conversations.iter().zip([
        "with a wrong password",
        "with a wrong password",
        "with the correct password",
        "with the correct password",
    ]) {
        let conversation = pool
            .find_conversation(conversation.conversation_id, user_id, false)
            .await
            .unwrap();
        let content = conversation["messages"][0]["content"].as_str().unwrap();
        assert!(content.contains(expected), "{content}");
        assert!(content.contains("203.0.113.7"), "{content}");
    }
}
