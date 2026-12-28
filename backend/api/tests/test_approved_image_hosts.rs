use crate::common;

use crate::common::TestUser;
use actix_web::http::{Method, StatusCode};
use actix_web::test;
use arcadia_storage::connection_pool::ConnectionPool;
use arcadia_storage::models::artist::UserCreatedArtist;
use arcadia_storage::models::title_group::{
    TitleGroupCategory, UserCreatedTitleGroup, create_default_title_group,
};
use arcadia_storage::models::user::EditedUser;
use common::auth_header;
use common::create_test_app_and_login;
use serde_json::json;
use sqlx::PgPool;
use std::sync::Arc;

#[sqlx::test(fixtures("with_test_users", "with_approved_image_hosts"))]
async fn test_approved_image_host_allows_valid_urls(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    // Create artist with approved image host
    let req_body = vec![UserCreatedArtist {
        name: "Test Artist".into(),
        aliases: vec![],
        description: "A test artist".into(),
        pictures: vec!["https://i.imgur.com/test.jpg".into()],
        external_links: vec![],
    }];

    let req = test::TestRequest::post()
        .uri("/api/artists")
        .insert_header(auth_header(&user.token))
        .set_json(&req_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
}

#[sqlx::test(fixtures("with_test_users", "with_approved_image_hosts"))]
async fn test_approved_image_host_rejects_unapproved_urls(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    // Create artist with unapproved image host
    let req_body = vec![UserCreatedArtist {
        name: "Test Artist".into(),
        aliases: vec![],
        description: "A test artist".into(),
        pictures: vec!["https://evil.example.com/malware.jpg".into()],
        external_links: vec![],
    }];

    let req = test::TestRequest::post()
        .uri("/api/artists")
        .insert_header(auth_header(&user.token))
        .set_json(&req_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test(fixtures("with_test_users", "with_approved_image_hosts"))]
async fn test_user_avatar_rejects_unapproved_host(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req_body = EditedUser {
        avatar: Some("https://evil.example.com/avatar.jpg".into()),
        email: "test_user@testdomain.com".into(),
        description: "Updated description".into(),
        current_password: None,
    };

    let req = test::TestRequest::put()
        .uri("/api/users")
        .insert_header(auth_header(&user.token))
        .set_json(&req_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test(fixtures("with_test_users", "with_approved_image_hosts"))]
async fn test_user_avatar_allows_approved_host(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req_body = EditedUser {
        avatar: Some("https://i.imgur.com/avatar.jpg".into()),
        email: "test_user@testdomain.com".into(),
        description: "Updated description".into(),
        current_password: None,
    };

    let req = test::TestRequest::put()
        .uri("/api/users")
        .insert_header(auth_header(&user.token))
        .set_json(&req_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_empty_approved_image_hosts_allows_all_urls(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    // When approved_image_hosts is empty, all URLs should be allowed
    let req_body = vec![UserCreatedArtist {
        name: "Test Artist".into(),
        aliases: vec![],
        description: "A test artist".into(),
        pictures: vec!["https://any-random-host.com/image.jpg".into()],
        external_links: vec![],
    }];

    let req = test::TestRequest::post()
        .uri("/api/artists")
        .insert_header(auth_header(&user.token))
        .set_json(&req_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_title_group_rejects_non_http_trailer(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req_body = UserCreatedTitleGroup {
        name: "a book".into(),
        description: "a description".into(),
        category: Some(TitleGroupCategory::Book),
        trailers: vec!["javascript:alert(document.domain)".into()],
        ..create_default_title_group()
    };

    let req = test::TestRequest::post()
        .uri("/api/title-groups")
        .insert_header(auth_header(&user.token))
        .set_json(&req_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test(fixtures("with_test_users", "with_approved_image_hosts", "with_test_series"))]
async fn test_series_and_collages_reject_unapproved_hosts(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::EditSeries).await;

    let approved = "https://i.imgur.com/image.jpg";
    let unapproved = "https://evil.example.com/image.jpg";
    let series = |cover: &str, banner: &str| {
        json!({
            "id": 1, "name": "A series", "description": "A test series", "tags": [],
            "covers": [cover], "banners": [banner]
        })
    };
    let collage = |cover: &str| {
        json!({
            "id": 1, "name": "A new collage", "description": "A test collage", "tags": [],
            "category": "Personal", "cover": cover
        })
    };

    for (method, uri, body, expected_status) in [
        (
            Method::POST,
            "/api/series",
            series(unapproved, approved),
            StatusCode::BAD_REQUEST,
        ),
        (
            Method::PUT,
            "/api/series",
            series(approved, unapproved),
            StatusCode::BAD_REQUEST,
        ),
        (
            Method::PUT,
            "/api/series",
            series(approved, approved),
            StatusCode::OK,
        ),
        (
            Method::POST,
            "/api/collages",
            collage(unapproved),
            StatusCode::BAD_REQUEST,
        ),
        (
            Method::PUT,
            "/api/collages",
            collage(unapproved),
            StatusCode::BAD_REQUEST,
        ),
        (
            Method::POST,
            "/api/collages",
            collage(approved),
            StatusCode::CREATED,
        ),
    ] {
        let req = test::TestRequest::default()
            .method(method.clone())
            .uri(uri)
            .insert_header(auth_header(&user.token))
            .set_json(&body)
            .to_request();
        let resp = test::call_service(&service, req).await;
        assert_eq!(resp.status(), expected_status, "{method} {uri} {body}");
    }
}
