use crate::common::{
    TestUser, assert_validation, authenticated_request, create_test_app_and_login,
};
use actix_web::http::{Method, StatusCode};
use arcadia_storage::connection_pool::ConnectionPool;
use serde_json::json;
use sqlx::PgPool;
use std::sync::Arc;

#[sqlx::test(fixtures("with_test_users"))]
async fn test_forms_are_properly_validated(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let wiki_link = json!({ "wiki_article_id_1": 1, "wiki_article_id_2": 1 });
    let title_group_link = json!({ "group_1": 1, "group_2": 1, "note": null });
    for (method, uri, body, expected_error) in [
        (
            Method::POST,
            "/api/wiki/articles/similar",
            Some(wiki_link.clone()),
            "a wiki article cannot be linked to itself",
        ),
        (
            Method::DELETE,
            "/api/wiki/articles/similar",
            Some(wiki_link),
            "a wiki article cannot be linked to itself",
        ),
        (
            Method::POST,
            "/api/title-groups/similar",
            Some(title_group_link.clone()),
            "a title group cannot be linked to itself",
        ),
        (
            Method::DELETE,
            "/api/title-groups/similar",
            Some(title_group_link),
            "a title group cannot be linked to itself",
        ),
        (
            Method::POST,
            "/api/title-groups/merge?source_title_group_id=1&target_title_group_id=1",
            None,
            "cannot merge a title group into itself",
        ),
        (
            Method::POST,
            "/api/title-group-tags/merge",
            Some(json!({ "source_tag_id": 1, "target_tag_id": 1 })),
            "a tag cannot be merged into itself",
        ),
        (
            Method::DELETE,
            "/api/user-classes/newbie",
            Some(json!({ "target_class_name": "newbie" })),
            "a user class cannot be replaced by itself",
        ),
        (
            Method::PUT,
            "/api/user-badges/reorder",
            Some(json!({ "badges": [{ "id": 1, "sort_order": 0 }, { "id": 1, "sort_order": 1 }] })),
            "a user badge cannot appear more than once in a reorder",
        ),
        (
            Method::POST,
            "/api/forum/poll",
            Some(json!({ "forum_thread_id": 1, "question": "question", "options": [" "] })),
            "forum poll must have at least one option",
        ),
    ] {
        let request = authenticated_request(method, uri, &user.token, body);
        assert_validation(&service, request, StatusCode::OK, Some(expected_error)).await;
    }
}
