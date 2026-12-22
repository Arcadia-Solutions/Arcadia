use crate::common;
use actix_web::http::Method;
use common::{authenticated_request, create_test_app, login_as};

use actix_web::http::StatusCode;
use actix_web::test;
use arcadia_storage::connection_pool::ConnectionPool;
use arcadia_storage::models::user_badge::{
    UserBadgeCategory, UserBadgeManualAward, UserCreatedUserBadgeCategory,
};
use common::{TestUser, auth_header, create_test_app_and_login};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;

#[sqlx::test(fixtures("with_test_users"))]
async fn test_create_category_requires_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let body = UserCreatedUserBadgeCategory {
        name: "achievements".into(),
    };

    let req = test::TestRequest::post()
        .uri("/api/user-badge-categories")
        .insert_header(auth_header(&user.token))
        .set_json(&body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_staff_can_create_category(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::CreateUserBadge).await;

    let body = UserCreatedUserBadgeCategory {
        name: "achievements".into(),
    };

    let req = test::TestRequest::post()
        .uri("/api/user-badge-categories")
        .insert_header(auth_header(&staff.token))
        .set_json(&body)
        .to_request();

    let category: UserBadgeCategory =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;

    assert_eq!(category.name, "achievements");
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_badges"))]
async fn test_list_badges_redacts_secret_for_non_privileged_viewer(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/user-badges")
        .insert_header(auth_header(&user.token))
        .to_request();

    let badges: Vec<Value> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    let visible = badges.iter().find(|b| b["id"] == 600).unwrap();
    assert_eq!(visible["name"], "visible_manual");

    let secret = badges.iter().find(|b| b["id"] == 601).unwrap();
    assert!(secret.get("name").is_none());
    assert_eq!(secret["is_secret"], true);
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_badges"))]
async fn test_list_badges_full_for_privileged_viewer(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, viewer) =
        create_test_app_and_login(pool, TestUser::ViewInvisibleUserBadges).await;

    let req = test::TestRequest::get()
        .uri("/api/user-badges")
        .insert_header(auth_header(&viewer.token))
        .to_request();

    let badges: Vec<Value> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    let secret = badges.iter().find(|b| b["id"] == 601).unwrap();
    assert_eq!(secret["name"], "secret_manual");
    assert_eq!(secret["is_secret"], true);
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_badges"))]
async fn test_user_profile_includes_secret_earned_badges(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/users?id=100")
        .insert_header(auth_header(&user.token))
        .to_request();

    let profile: Value =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    let earned = profile["earned_badges"].as_array().unwrap();
    let secret = earned.iter().find(|e| e["badge_id"] == 601).unwrap();
    assert_eq!(secret["badge_name"], "secret_manual");
    assert_eq!(secret["badge_is_secret"], true);

    let req = authenticated_request(
        Method::GET,
        "/api/user-badges/earned?user_id=100",
        &user.token,
        None,
    );
    let earned: Value =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;
    assert_eq!(earned["user"]["username"], "user_basic");
    let secret = earned["earned_badges"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["badge_id"] == 601)
        .unwrap();
    assert_eq!(secret["badge_name"], "secret_manual");

    let req = authenticated_request(
        Method::GET,
        "/api/user-badges/earned?user_id=999999",
        &user.token,
        None,
    );
    let response = test::call_service(&service, req).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_badges"))]
async fn test_award_badge_requires_award_user_badge_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::CreateUserBadge).await;

    let award = UserBadgeManualAward {
        user_id: 101,
        badge_id: 600,
        note: None,
    };
    let req = test::TestRequest::post()
        .uri("/api/user-badges/award")
        .insert_header(auth_header(&staff.token))
        .set_json(&award)
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_badges"))]
async fn test_award_badge_conflict_on_duplicate(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::AwardUserBadge).await;

    let award = UserBadgeManualAward {
        user_id: 101,
        badge_id: 600,
        note: Some("nice work".into()),
    };

    let req = test::TestRequest::post()
        .uri("/api/user-badges/award")
        .insert_header(auth_header(&staff.token))
        .set_json(&award)
        .to_request();
    let earned: Value =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;
    assert_eq!(earned["badge_id"], 600);

    let req2 = test::TestRequest::post()
        .uri("/api/user-badges/award")
        .insert_header(auth_header(&staff.token))
        .set_json(&award)
        .to_request();
    let resp2 = test::call_service(&service, req2).await;
    assert_eq!(resp2.status(), StatusCode::CONFLICT);
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_badges"))]
async fn test_revoke_requires_revoke_user_badge_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::AwardUserBadge).await;

    let req = test::TestRequest::delete()
        .uri("/api/user-badges/award/1")
        .insert_header(auth_header(&staff.token))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_badges"))]
async fn test_revoke_with_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::RevokeUserBadge).await;

    // Earned badge id 1 is the secret manual award seeded by the fixture (user 100, badge 601).
    let req = test::TestRequest::delete()
        .uri("/api/user-badges/award/1")
        .insert_header(auth_header(&staff.token))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
}

fn user_badge(category_id: i32) -> Value {
    serde_json::json!({
        "name": "new_badge",
        "description": "new badge",
        "image_url": "https://example.com/new.png",
        "category_id": category_id,
        "badge_type": "manual",
        "is_secret": false,
        "revoke_when_criteria_unmet": false,
    })
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_user_badge_management_requires_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let mut edited_badge = user_badge(1);
    edited_badge["id"] = serde_json::json!(1);
    for (method, uri, body) in [
        (Method::POST, "/api/user-badges", Some(user_badge(1))),
        (Method::PUT, "/api/user-badges", Some(edited_badge)),
        (Method::DELETE, "/api/user-badges/1", None),
        (
            Method::PUT,
            "/api/user-badges/reorder",
            Some(serde_json::json!({ "badges": [] })),
        ),
        (
            Method::PUT,
            "/api/user-badge-categories",
            Some(serde_json::json!({ "id": 1, "name": "category" })),
        ),
        (Method::DELETE, "/api/user-badge-categories/1", None),
    ] {
        let request = authenticated_request(method.clone(), uri, &user.token, body);
        let response = test::call_service(&service, request).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{method} {uri}");
    }
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_badges"))]
async fn test_user_badges_can_be_created_and_deleted_with_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(pool).await;
    let creator = login_as(&service, TestUser::CreateUserBadge).await;
    let deleter = login_as(&service, TestUser::DeleteUserBadge).await;

    let request = authenticated_request(
        Method::POST,
        "/api/user-badges",
        &creator.token,
        Some(user_badge(500)),
    );
    let response = test::call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let created: Value = test::read_body_json(response).await;
    let badge_uri = format!("/api/user-badges/{}", created["data"]["id"]);

    // creating a badge does not allow deleting one
    let request = authenticated_request(Method::DELETE, &badge_uri, &creator.token, None);
    let response = test::call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = authenticated_request(Method::DELETE, &badge_uri, &deleter.token, None);
    let response = test::call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_badges"))]
async fn test_reorder_user_badges(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(pool).await;
    let editor = login_as(&service, TestUser::EditUserBadge).await;

    let request = authenticated_request(
        Method::PUT,
        "/api/user-badges/reorder",
        &editor.token,
        Some(
            serde_json::json!({ "badges": [{ "id": 600, "sort_order": 1 }, { "id": 601, "sort_order": 0 }] }),
        ),
    );
    let response = test::call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let request = authenticated_request(Method::GET, "/api/user-badges", &editor.token, None);
    let badges: Vec<Value> =
        common::call_and_read_body_json_with_status(&service, request, StatusCode::OK).await;
    let ids: Vec<&Value> = badges.iter().map(|badge| &badge["id"]).collect();
    assert_eq!(ids, [601, 600]);

    // an unknown badge rolls back the whole reorder
    let request = authenticated_request(
        Method::PUT,
        "/api/user-badges/reorder",
        &editor.token,
        Some(
            serde_json::json!({ "badges": [{ "id": 600, "sort_order": 0 }, { "id": 999, "sort_order": 1 }] }),
        ),
    );
    let response = test::call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let request = authenticated_request(
        Method::PUT,
        "/api/user-badges/reorder",
        &editor.token,
        Some(
            serde_json::json!({ "badges": [{ "id": 600, "sort_order": 0 }, { "id": 600, "sort_order": 1 }] }),
        ),
    );
    let response = test::call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    // neither rejected reorder changed anything
    let request = authenticated_request(Method::GET, "/api/user-badges", &editor.token, None);
    let badges: Vec<Value> =
        common::call_and_read_body_json_with_status(&service, request, StatusCode::OK).await;
    let ids: Vec<&Value> = badges.iter().map(|badge| &badge["id"]).collect();
    assert_eq!(ids, [601, 600]);
}

#[sqlx::test(fixtures("with_test_users", "with_test_many_earned_user_badges"))]
async fn test_profile_only_includes_the_most_recent_earned_badges(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let request = authenticated_request(Method::GET, "/api/users?id=100", &user.token, None);
    let profile: Value =
        common::call_and_read_body_json_with_status(&service, request, StatusCode::OK).await;
    let earned = profile["earned_badges"].as_array().unwrap();
    assert_eq!(earned.len(), 8);
    assert_eq!(earned[0]["badge_id"], 709);

    let request = authenticated_request(
        Method::GET,
        "/api/user-badges/earned?user_id=100",
        &user.token,
        None,
    );
    let earned: Value =
        common::call_and_read_body_json_with_status(&service, request, StatusCode::OK).await;
    assert_eq!(earned["earned_badges"].as_array().unwrap().len(), 10);
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_badges"))]
async fn test_editing_and_deleting_user_badge_categories(pool: PgPool) {
    // the category 500 comes from the fixture and holds badges
    sqlx::raw_sql(
        "INSERT INTO user_badge_categories (id, name, created_by_id) VALUES (501, 'empty', 100);
         UPDATE users SET permissions = '{edit_user_badge_category,delete_user_badge_category}'
         WHERE id = 100;",
    )
    .execute(&pool)
    .await
    .unwrap();
    let (service, user) = create_test_app_and_login(
        Arc::new(ConnectionPool::with_pg_pool(pool.clone())),
        TestUser::Standard,
    )
    .await;

    for (method, uri, body, expected_status) in [
        (
            Method::PUT,
            "/api/user-badge-categories",
            Some(json!({ "id": 501, "name": "renamed" })),
            StatusCode::OK,
        ),
        (
            Method::PUT,
            "/api/user-badge-categories",
            Some(json!({ "id": 999, "name": "missing" })),
            StatusCode::NOT_FOUND,
        ),
    ] {
        let request = authenticated_request(method, uri, &user.token, body);
        let response = test::call_service(&service, request).await;
        assert_eq!(response.status(), expected_status);
    }
    assert_eq!(
        user_badge_categories(&pool).await,
        [(500, "achievements".into()), (501, "renamed".into())]
    );

    for (id, expected_status) in [
        (500, StatusCode::BAD_REQUEST),
        (999, StatusCode::NOT_FOUND),
        (501, StatusCode::OK),
    ] {
        let uri = format!("/api/user-badge-categories/{id}");
        let request = authenticated_request(Method::DELETE, &uri, &user.token, None);
        let response = test::call_service(&service, request).await;
        assert_eq!(response.status(), expected_status, "{id}");
    }
    assert_eq!(
        user_badge_categories(&pool).await,
        [(500, "achievements".into())]
    );
}

async fn user_badge_categories(pool: &PgPool) -> Vec<(i32, String)> {
    sqlx::query_as("SELECT id, name FROM user_badge_categories ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}
