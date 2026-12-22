use crate::common::{
    TestUser, authenticated_request, call_and_read_body_json, call_and_read_body_json_with_status,
    create_test_app_and_login, create_test_app_with_config, login_as,
};
use actix_http::Request;
use actix_web::http::{Method, StatusCode};
use actix_web::test;
use arcadia_api::config::{Config, SmtpConfig};
use arcadia_storage::{
    connection_pool::ConnectionPool,
    models::{common::PaginatedResults, user_application::UserApplicationHierarchy},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;

#[sqlx::test(fixtures("with_test_users"))]
async fn test_user_applications_require_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    for (method, body) in [
        (Method::GET, None),
        (
            Method::PUT,
            Some(json!({ "user_application_id": 1, "status": "accepted" })),
        ),
    ] {
        let request =
            authenticated_request(method.clone(), "/api/user-applications", &user.token, body);
        let response = test::call_service(&service, request).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{method}");
    }
}

/// `/api/auth/apply` is anonymous, the address of the applicant is read from a header.
fn application_request(body: Value) -> Request {
    test::TestRequest::post()
        .uri("/api/auth/apply")
        .insert_header(("X-Forwarded-For", "203.0.113.7"))
        .set_json(body)
        .to_request()
}

#[sqlx::test]
async fn test_applying_stores_a_pending_application(pool: PgPool) {
    let mut config = Config::load();
    config.api.reverse_proxy_client_ip_header_name = Some("X-Forwarded-For".to_owned());
    let service =
        create_test_app_with_config(Arc::new(ConnectionPool::with_pg_pool(pool.clone())), config)
            .await;

    let incomplete = json!({ "body": "no email", "referral": "a friend" });
    let response = test::call_service(&service, application_request(incomplete)).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    for (body, email, expected_error) in [
        (
            "",
            "applicant@testdomain.com",
            "the application must not be empty",
        ),
        (
            " \n\t",
            "applicant@testdomain.com",
            "the application must not be empty",
        ),
        ("hello", "", "invalid email address"),
        ("hello", "not an email", "invalid email address"),
    ] {
        let invalid = json!({ "body": body, "email": email, "referral": "" });
        let response = test::call_service(&service, application_request(invalid)).await;
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "{body:?} {email:?}"
        );
        let response: Value = test::read_body_json(response).await;
        assert_eq!(response["error"], expected_error, "{body:?} {email:?}");
    }

    // the applicant can not decide on their own application
    let application = json!({
        "body": "J'aime les <b>vinyles</b>\nand 日本語",
        "email": "applicant@testdomain.com",
        "referral": "a friend",
        "status": "accepted",
        "staff_note": "great candidate",
    });
    let created: Value = call_and_read_body_json_with_status(
        &service,
        application_request(application),
        StatusCode::CREATED,
    )
    .await;

    let stored: Vec<(i64, String, String, String, String, String, String)> = sqlx::query_as(
        "SELECT id, body, email, referral, HOST(applied_from_ip), staff_note, status::TEXT
         FROM user_applications",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        stored,
        [(
            created["id"].as_i64().unwrap(),
            "J'aime les <b>vinyles</b>\nand 日本語".to_owned(),
            "applicant@testdomain.com".to_owned(),
            "a friend".to_owned(),
            "203.0.113.7".to_owned(),
            String::new(),
            "pending".to_owned(),
        )]
    );
    assert_eq!(created["status"], "pending");
}

/// Applications 1 to 5, whose ids do not follow the order they were sent in: 3, 1, 5, 2, 4 from the
/// most recent one. The basic user is given the permissions to manage them.
async fn insert_applications(pool: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO user_applications (id, created_at, body, referral, email, applied_from_ip, status)
         VALUES
            (1, '2025-01-04', 'body 1', 'referral 1', 'one@testdomain.com', '10.0.0.1', 'pending'),
            (2, '2025-01-02', 'body 2', 'referral 2', 'two@testdomain.com', '10.0.0.2', 'accepted'),
            (3, '2025-01-05', 'body 3', 'referral 3', 'three@testdomain.com', '10.0.0.3', 'pending'),
            (4, '2025-01-01', 'body 4', 'referral 4', 'four@testdomain.com', '10.0.0.4', 'pending'),
            (5, '2025-01-03', 'body 5', 'referral 5', 'five@testdomain.com', '10.0.0.5', 'accepted');
         UPDATE users
         SET permissions = '{get_user_application,update_user_application}', invitations = 1
         WHERE id = 100;",
    )
    .execute(pool)
    .await
    .unwrap();
}

async fn application_statuses(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT status::TEXT FROM user_applications ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_listing_applications(pool: PgPool) {
    insert_applications(&pool).await;
    // the applicant 2 registered with one of their invitations, the applicant 5 did not use
    // theirs yet
    sqlx::query(
        "INSERT INTO invitations (expires_at, invitation_key, message, sender_id, receiver_email, user_application_id, receiver_id)
         VALUES
            (NOW(), 'lost', '', 100, 'two@testdomain.com', 2, NULL),
            (NOW(), 'used', '', 100, 'two@testdomain.com', 2, 101),
            (NOW(), 'sent again', '', 100, 'two@testdomain.com', 2, NULL),
            (NOW(), 'unused', '', 100, 'five@testdomain.com', 5, NULL),
            (NOW(), 'also unused', '', 100, 'five@testdomain.com', 5, NULL)",
    )
    .execute(&pool)
    .await
    .unwrap();
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;
    let list = |query: &str| {
        let uri = format!("/api/user-applications{query}");
        authenticated_request(Method::GET, &uri, &user.token, None)
    };

    for (query, expected_ids, expected_total) in [
        ("", vec![3, 1, 5, 2, 4], 5),
        ("?status=pending", vec![3, 1, 4], 3),
        ("?status=accepted", vec![5, 2], 2),
        ("?status=rejected", vec![], 0),
        ("?page_size=2", vec![3, 1], 5),
        ("?page_size=2&page=3", vec![4], 5),
        ("?page_size=2&page=4", vec![], 5),
        ("?status=pending&page_size=2&page=2", vec![4], 3),
    ] {
        let applications: PaginatedResults<UserApplicationHierarchy> =
            call_and_read_body_json(&service, list(query)).await;
        let ids: Vec<i64> = applications.results.iter().map(|a| a.id).collect();
        assert_eq!(ids, expected_ids, "{query}");
        assert_eq!(applications.total_items, expected_total, "{query}");
    }

    let applications: Value = call_and_read_body_json(&service, list("?status=accepted")).await;
    assert!(applications["results"][0]["user"].is_null());
    let registered = &applications["results"][1];
    assert_eq!(registered["user"]["id"], 101);
    assert_eq!(registered["user"]["username"], "user_edit_art");
    assert_eq!(registered["body"], "body 2");
    assert_eq!(registered["email"], "two@testdomain.com");
    assert_eq!(registered["referral"], "referral 2");

    for query in [
        "?status=unknown",
        "?page=0",
        "?page=-1",
        "?page_size=-1",
        "?page_size=0",
    ] {
        let response = test::call_service(&service, list(query)).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{query}");
    }
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_updating_the_status_of_an_application(pool: PgPool) {
    insert_applications(&pool).await;
    let (service, user) = create_test_app_and_login(
        Arc::new(ConnectionPool::with_pg_pool(pool.clone())),
        TestUser::Standard,
    )
    .await;
    let update = |id: i64, status: &str| {
        let body = json!({ "user_application_id": id, "status": status });
        authenticated_request(
            Method::PUT,
            "/api/user-applications",
            &user.token,
            Some(body),
        )
    };

    // a decision can be changed
    for status in ["rejected", "accepted", "pending", "rejected"] {
        let updated: Value = call_and_read_body_json(&service, update(3, status)).await;
        assert_eq!(updated["id"], 3);
        assert_eq!(updated["status"], status);
        assert_eq!(updated["body"], "body 3");
        assert_eq!(
            application_statuses(&pool).await,
            ["pending", "accepted", status, "pending", "accepted"]
        );
    }

    let response = test::call_service(&service, update(3, "unknown")).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let response = test::call_service(&service, update(99, "accepted")).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"], "user application not found");
    assert_eq!(
        application_statuses(&pool).await,
        ["pending", "accepted", "rejected", "pending", "accepted"]
    );
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_inviting_an_applicant_accepts_their_application(pool: PgPool) {
    insert_applications(&pool).await;
    // the invitation is not emailed, even when the local configuration holds an smtp server
    let mut config = Config::load();
    config.smtp = SmtpConfig::default();
    let service =
        create_test_app_with_config(Arc::new(ConnectionPool::with_pg_pool(pool.clone())), config)
            .await;
    let user = login_as(&service, TestUser::Standard).await;

    let invitation = json!({
        "message": "welcome",
        "receiver_email": "three@testdomain.com",
        "user_application_id": 3,
    });
    let request = authenticated_request(
        Method::POST,
        "/api/invitations",
        &user.token,
        Some(invitation),
    );
    let created: Value =
        call_and_read_body_json_with_status(&service, request, StatusCode::CREATED).await;

    assert_eq!(created["user_application_id"], 3);
    assert_eq!(
        application_statuses(&pool).await,
        ["pending", "accepted", "accepted", "pending", "accepted"]
    );
}
