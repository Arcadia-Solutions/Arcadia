use crate::common;

use actix_web::{
    http::{Method, StatusCode},
    test,
};
use arcadia_storage::{
    connection_pool::ConnectionPool,
    models::{common::PaginatedResults, user_edit_change_log::UserEditChangeLogResult},
};
use common::{
    TestUser, auth_header, authenticated_request, call_and_read_body_json,
    call_and_read_body_json_with_status, create_test_app_and_login,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;

#[sqlx::test(fixtures("with_test_users"))]
async fn test_user_without_permission_cannot_search_user_edit_change_logs(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/user-edit-change-logs?sort_by_column=edited_at&sort_by_direction=desc&page=1&page_size=50")
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_user_with_permission_can_search_user_edit_change_logs(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::SearchUserEditChangeLogs).await;

    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/user-edit-change-logs?sort_by_column=edited_at&sort_by_direction=desc&page=1&page_size=50")
        .to_request();

    let result =
        call_and_read_body_json::<PaginatedResults<UserEditChangeLogResult>, _>(&service, req)
            .await;

    assert_eq!(result.page, 1);
    assert_eq!(result.page_size, 50);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_search_filters_by_user_id(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::SearchUserEditChangeLogs).await;

    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/user-edit-change-logs?user_id=100&sort_by_column=edited_at&sort_by_direction=desc&page=1&page_size=50")
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_search_filters_by_item_type(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::SearchUserEditChangeLogs).await;

    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/user-edit-change-logs?item_type=artist&sort_by_column=edited_at&sort_by_direction=desc&page=1&page_size=50")
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_edit_change_logs"))]
async fn test_search_sorts_by_item_type(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::SearchUserEditChangeLogs).await;

    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/user-edit-change-logs?sort_by_column=item_type&sort_by_direction=desc&page=1&page_size=50")
        .to_request();

    let result =
        call_and_read_body_json::<PaginatedResults<UserEditChangeLogResult>, _>(&service, req)
            .await;

    let ids: Vec<i64> = result.results.iter().map(|log| log.id).collect();
    assert_eq!(ids, vec![2, 3, 1]);
}

// --- Delete single user edit change log ---

#[sqlx::test(fixtures("with_test_users"))]
async fn test_user_without_permission_cannot_delete_user_edit_change_log(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::delete()
        .insert_header(auth_header(&user.token))
        .uri("/api/user-edit-change-logs?id=1")
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_edit_change_logs"))]
async fn test_user_with_permission_can_delete_user_edit_change_log(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) =
        create_test_app_and_login(pool.clone(), TestUser::DeleteUserEditChangeLog).await;

    // Delete a specific change log entry
    let req = test::TestRequest::delete()
        .insert_header(auth_header(&user.token))
        .uri("/api/user-edit-change-logs?id=1")
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    // Verify the entry was actually deleted by searching
    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/user-edit-change-logs?sort_by_column=edited_at&sort_by_direction=desc&page=1&page_size=50")
        .to_request();

    let result =
        call_and_read_body_json::<PaginatedResults<UserEditChangeLogResult>, _>(&service, req)
            .await;

    assert_eq!(result.total_items, 2);
    assert!(result.results.iter().all(|log| log.id != 1));
}

// --- Delete all user edit change logs ---

#[sqlx::test(fixtures("with_test_users"))]
async fn test_user_without_permission_cannot_delete_all_user_edit_change_logs(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::delete()
        .insert_header(auth_header(&user.token))
        .uri("/api/user-edit-change-logs/all")
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(fixtures("with_test_users", "with_test_user_edit_change_logs"))]
async fn test_user_with_permission_can_delete_all_user_edit_change_logs(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) =
        create_test_app_and_login(pool.clone(), TestUser::DeleteUserEditChangeLog).await;

    // Delete all change log entries
    let req = test::TestRequest::delete()
        .insert_header(auth_header(&user.token))
        .uri("/api/user-edit-change-logs/all")
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    // Verify all entries were deleted by searching
    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/user-edit-change-logs?sort_by_column=edited_at&sort_by_direction=desc&page=1&page_size=50")
        .to_request();

    let result =
        call_and_read_body_json::<PaginatedResults<UserEditChangeLogResult>, _>(&service, req)
            .await;

    assert_eq!(result.total_items, 0);
    assert!(result.results.is_empty());
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_title_group_comments",
    "with_test_artist",
    "with_test_series",
    "with_test_collage",
    "with_test_donations",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_only_what_was_saved_is_logged(pool: PgPool) {
    sqlx::raw_sql(
        "UPDATE users SET permissions = '{edit_artist,edit_series,edit_title_group_comment,
         edit_title_group,edit_collage,edit_donation,edit_forum_post}' WHERE id = 100;
         UPDATE title_groups SET external_links = '{https://rated.example.com}' WHERE id = 1;
         INSERT INTO public_ratings (external_link, provider, rating, votes, collected_at)
         VALUES ('https://rated.example.com', 'test', 8, 10, NOW());
         ALTER TABLE artists ADD CHECK (name <> 'refused');
         ALTER TABLE series ADD CHECK (name <> 'refused');
         ALTER TABLE title_group_comments ADD CHECK (content <> 'refused');
         ALTER TABLE title_groups ADD CHECK (name <> 'refused');
         ALTER TABLE collage ADD CHECK (name <> 'refused');
         ALTER TABLE donations ADD CHECK (note <> 'refused');
         ALTER TABLE forum_posts ADD CHECK (content <> 'refused');",
    )
    .execute(&pool)
    .await
    .unwrap();
    let connection_pool = Arc::new(ConnectionPool::with_pg_pool(pool.clone()));
    let (service, user) =
        create_test_app_and_login(Arc::clone(&connection_pool), TestUser::Standard).await;
    let logs = async || -> Vec<(String, i64, i32, Value)> {
        sqlx::query_as("SELECT item_type, item_id, edited_by_id, edits FROM user_edit_change_logs")
            .fetch_all(&pool)
            .await
            .unwrap()
    };

    // refused by the constraints added above
    let text = "refused";
    for (uri, body) in [
        (
            "/api/artists",
            json!({
                "id": 1, "name": text, "aliases": [], "description": "", "pictures": [],
                "external_links": []
            }),
        ),
        (
            "/api/series",
            json!({
                "id": 1, "name": text, "description": "", "covers": [], "banners": [], "tags": []
            }),
        ),
        (
            "/api/title-groups/comments/1",
            json!({ "content": text, "locked": false }),
        ),
        (
            "/api/title-groups",
            json!({
                "id": 1, "content_type": "music", "covers": [], "description": "a description",
                "category": "Single", "original_release_date": "1962-10-05",
                "external_links": [], "name": text, "name_aliases": [],
                "original_release_date_only_year_known": false, "screenshots": [], "trailers": []
            }),
        ),
        (
            "/api/collages",
            json!({ "id": 1, "name": text, "description": "", "tags": [], "category": "Personal" }),
        ),
        (
            "/api/donations",
            json!({
                "id": 1, "donated_by_id": 100, "donated_at": "2026-01-01T00:00:00Z",
                "amount": 1.0, "note": text
            }),
        ),
        (
            "/api/forum/post",
            json!({ "id": 100, "content": text, "sticky": false, "locked": false }),
        ),
    ] {
        let request = authenticated_request(Method::PUT, uri, &user.token, Some(body));
        let status = test::call_service(&service, request).await.status();
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{uri}");
        assert_eq!(logs().await, [], "{uri}");
    }

    // the mention is saved, and logged, as a link
    let edit =
        json!({ "id": 100, "content": "hi @user_edit_art", "sticky": false, "locked": false });
    let request = authenticated_request(Method::PUT, "/api/forum/post", &user.token, Some(edit));
    let post: Value =
        call_and_read_body_json_with_status(&service, request, StatusCode::CREATED).await;
    assert_ne!(post["content"], "hi @user_edit_art");
    let edits = json!({
        "content": {
            "old": "This is the first post in the test thread",
            "new": post["content"]
        }
    });
    let forum_post_log = ("forum_post".to_owned(), 100, 100, edits);
    assert_eq!(logs().await, std::slice::from_ref(&forum_post_log));

    // the collected rating of the removed link disappears, which is not an edit of the user
    let title_group = connection_pool.find_title_group(1).await.unwrap();
    assert_eq!(title_group.public_ratings.as_array().unwrap().len(), 1);
    let mut edit = json!(title_group);
    edit["external_links"] = json!([]);
    let request = authenticated_request(Method::PUT, "/api/title-groups", &user.token, Some(edit));
    let edited: Value = call_and_read_body_json(&service, request).await;
    assert_eq!(edited["public_ratings"], json!([]));
    let edits = json!({ "external_links": { "old": ["https://rated.example.com"], "new": [] } });
    assert_eq!(
        logs().await,
        [forum_post_log, ("title_group".to_owned(), 1, 100, edits)]
    );
}
