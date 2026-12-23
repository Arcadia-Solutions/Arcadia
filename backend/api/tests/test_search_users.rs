use crate::common;

use crate::common::TestUser;
use actix_web::http::StatusCode;
use actix_web::test;
use arcadia_storage::connection_pool::ConnectionPool;
use arcadia_storage::models::common::{OrderByDirection, PaginatedResults};
use arcadia_storage::models::user::{
    SearchUsersQuery, UserLite, UserPermission, UserPermissionMatchMode, UserSearchFilter,
    UserSearchOrderBy, UserSearchResult,
};
use common::auth_header;
use common::create_test_app_and_login;
use sqlx::PgPool;
use std::sync::Arc;

fn user_search_filter() -> UserSearchFilter {
    UserSearchFilter {
        username: None,
        registered_after: None,
        registered_before: None,
        permissions: None,
        permissions_match: None,
        hide_banned: false,
    }
}

fn search_users_query() -> SearchUsersQuery {
    SearchUsersQuery {
        filter: user_search_filter(),
        order_by: UserSearchOrderBy::Username,
        order_by_direction: OrderByDirection::Asc,
        page: 1,
        page_size: 20,
    }
}

fn search_users_request(token: &str, query: SearchUsersQuery) -> actix_http::Request {
    test::TestRequest::post()
        .uri("/api/search/users")
        .insert_header(auth_header(token))
        .set_json(query)
        .to_request()
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_for_search"))]
async fn test_search_users_lite_returns_results(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/search/users/lite?username=alice")
        .insert_header(auth_header(&user.token))
        .to_request();

    let response: Vec<UserLite> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    // Should find both alice_smith and alice_wonder
    assert_eq!(response.len(), 2);
    assert!(response.iter().any(|u| u.username == "alice_smith"));
    assert!(response.iter().any(|u| u.username == "alice_wonder"));
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_for_search"))]
async fn test_search_users_lite_case_insensitive(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/search/users/lite?username=ALICE")
        .insert_header(auth_header(&user.token))
        .to_request();

    let response: Vec<UserLite> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    // Should find both alice_smith and alice_wonder regardless of case
    assert_eq!(response.len(), 2);
    assert!(response.iter().any(|u| u.username == "alice_smith"));
    assert!(response.iter().any(|u| u.username == "alice_wonder"));
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_for_search"))]
async fn test_search_users_lite_partial_match(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/search/users/lite?username=brown")
        .insert_header(auth_header(&user.token))
        .to_request();

    let response: Vec<UserLite> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    // Should find charlie_brown
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].username, "charlie_brown");
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_for_search"))]
async fn test_search_users_lite_returns_user_lite_fields(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/search/users/lite?username=frank")
        .insert_header(auth_header(&user.token))
        .to_request();

    let response: Vec<UserLite> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(response.len(), 1);
    let frank = &response[0];
    assert_eq!(frank.username, "frank_miller");
    assert!(frank.warned);
    assert!(!frank.banned);
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_for_search"))]
async fn test_search_users_lite_returns_banned_user(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/search/users/lite?username=grace")
        .insert_header(auth_header(&user.token))
        .to_request();

    let response: Vec<UserLite> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(response.len(), 1);
    let grace = &response[0];
    assert_eq!(grace.username, "grace_hopper");
    assert!(!grace.warned);
    assert!(grace.banned);
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_for_search"))]
async fn test_search_users_lite_no_results(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/search/users/lite?username=nonexistent")
        .insert_header(auth_header(&user.token))
        .to_request();

    let response: Vec<UserLite> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(response.len(), 0);
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_for_search"))]
async fn test_search_users_without_permission_is_forbidden(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = search_users_request(
        &user.token,
        SearchUsersQuery {
            filter: UserSearchFilter {
                username: Some("alice".to_string()),
                ..user_search_filter()
            },
            ..search_users_query()
        },
    );

    let response = test::call_service(&service, req).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_for_search"))]
async fn test_search_users_with_permission_returns_results(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::SearchUsers).await;

    let req = search_users_request(
        &user.token,
        SearchUsersQuery {
            filter: UserSearchFilter {
                username: Some("alice".to_string()),
                ..user_search_filter()
            },
            ..search_users_query()
        },
    );

    let response: PaginatedResults<UserSearchResult> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(response.total_items, 2);
    assert_eq!(response.results.len(), 2);
    assert!(response.results.iter().any(|u| u.username == "alice_smith"));
    assert!(
        response
            .results
            .iter()
            .any(|u| u.username == "alice_wonder")
    );
}

// The pagination is in the body, out of reach of the middleware checking the query strings
#[sqlx::test(fixtures("with_test_users"))]
async fn test_search_users_pagination_is_validated_and_capped(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::SearchUsers).await;
    let search = |page: u32, page_size: u32| {
        test::TestRequest::post()
            .insert_header(auth_header(&user.token))
            .uri("/api/search/users")
            .set_json(SearchUsersQuery {
                page,
                page_size,
                ..search_users_query()
            })
            .to_request()
    };

    for (page, page_size) in [(0, 20), (1, 0)] {
        let response = test::call_service(&service, search(page, page_size)).await;
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "{page} {page_size}"
        );
    }

    for (page_size, expected_page_size) in [(1, 1), (100, 100), (9999, 100)] {
        let results: PaginatedResults<UserSearchResult> =
            common::call_and_read_body_json(&service, search(1, page_size)).await;
        assert_eq!(results.page_size, expected_page_size);
        let expected_length = results.total_items.min(expected_page_size.into());
        assert_eq!(results.results.len() as i64, expected_length);
    }
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_for_search"))]
async fn test_search_users_registration_date_range_filter(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::SearchUsers).await;

    // The test users are registered "now", so a range ending in the far future keeps them...
    let req = search_users_request(
        &user.token,
        SearchUsersQuery {
            filter: UserSearchFilter {
                username: Some("alice".to_string()),
                registered_before: Some("2999-01-01T00:00:00Z".parse().unwrap()),
                ..user_search_filter()
            },
            ..search_users_query()
        },
    );
    let response: PaginatedResults<UserSearchResult> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;
    assert_eq!(response.total_items, 2);

    // ...while requiring registration after the far future excludes everyone.
    let req = search_users_request(
        &user.token,
        SearchUsersQuery {
            filter: UserSearchFilter {
                username: Some("alice".to_string()),
                registered_after: Some("2999-01-01T00:00:00Z".parse().unwrap()),
                ..user_search_filter()
            },
            ..search_users_query()
        },
    );
    let response: PaginatedResults<UserSearchResult> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;
    assert_eq!(response.total_items, 0);
    assert_eq!(response.results.len(), 0);
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_for_search"))]
async fn test_search_users_hides_banned_users(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::SearchUsers).await;

    // grace_hopper is banned
    for (hide_banned, expected_users) in [(false, 1), (true, 0)] {
        let req = search_users_request(
            &user.token,
            SearchUsersQuery {
                filter: UserSearchFilter {
                    username: Some("grace_hopper".to_string()),
                    hide_banned,
                    ..user_search_filter()
                },
                ..search_users_query()
            },
        );
        let response: PaginatedResults<UserSearchResult> =
            common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;
        assert_eq!(response.total_items, expected_users);
        assert_eq!(response.results.len() as i64, expected_users);
    }
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_with_permissions"))]
async fn test_search_users_filters_by_any_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) =
        create_test_app_and_login(pool, TestUser::SearchUsersWithPermissions).await;

    let req = search_users_request(
        &user.token,
        SearchUsersQuery {
            filter: UserSearchFilter {
                username: Some("perm_".to_string()),
                permissions: Some(vec![
                    UserPermission::UploadTorrent,
                    UserPermission::DownloadTorrent,
                ]),
                permissions_match: Some(UserPermissionMatchMode::Any),
                ..user_search_filter()
            },
            ..search_users_query()
        },
    );
    let response: PaginatedResults<UserSearchResult> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(response.total_items, 3);
    let mut usernames: Vec<&str> = response
        .results
        .iter()
        .map(|user| user.username.as_str())
        .collect();
    usernames.sort_unstable();
    assert_eq!(usernames, ["perm_both", "perm_download", "perm_upload"]);
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_with_permissions"))]
async fn test_search_users_filters_by_all_permissions(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) =
        create_test_app_and_login(pool, TestUser::SearchUsersWithPermissions).await;

    let req = search_users_request(
        &user.token,
        SearchUsersQuery {
            filter: UserSearchFilter {
                username: Some("perm_".to_string()),
                permissions: Some(vec![
                    UserPermission::UploadTorrent,
                    UserPermission::DownloadTorrent,
                ]),
                permissions_match: Some(UserPermissionMatchMode::All),
                ..user_search_filter()
            },
            ..search_users_query()
        },
    );
    let response: PaginatedResults<UserSearchResult> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(response.total_items, 1);
    assert_eq!(response.results[0].username, "perm_both");
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_with_permissions"))]
async fn test_search_users_permission_filter_requires_set_and_view_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::SearchUsers).await;

    let req = search_users_request(
        &user.token,
        SearchUsersQuery {
            filter: UserSearchFilter {
                permissions: Some(vec![UserPermission::UploadTorrent]),
                ..user_search_filter()
            },
            ..search_users_query()
        },
    );

    let response = test::call_service(&service, req).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(fixtures("with_test_users", "with_test_users_for_search"))]
async fn test_search_users_lite_limits_to_five_results(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/search/users/lite?username=_")
        .insert_header(auth_header(&user.token))
        .to_request();

    let response: Vec<UserLite> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    // Should return at most 5 results even though there are more users with "_" in their username
    assert!(response.len() <= 5);
}

#[sqlx::test(fixtures("with_test_users", "with_hierarchy_user_classes"))]
async fn test_search_users_order_by_class_follows_class_hierarchy(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::SearchUsers).await;

    let req = search_users_request(
        &user.token,
        SearchUsersQuery {
            filter: UserSearchFilter {
                username: Some("_user".to_string()),
                ..user_search_filter()
            },
            order_by: UserSearchOrderBy::Class,
            order_by_direction: OrderByDirection::Desc,
            ..search_users_query()
        },
    );

    let response: PaginatedResults<UserSearchResult> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    let class_names: Vec<&str> = response
        .results
        .iter()
        .map(|user| user.class_name.as_str())
        .collect();
    assert_eq!(
        class_names,
        [
            "elite_class",
            "advanced_class",
            "basic_class",
            "basic_class",
            "basic_class"
        ]
    );
}
