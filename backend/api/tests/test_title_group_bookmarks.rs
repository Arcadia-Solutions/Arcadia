use crate::common::{
    TestUser, authenticated_request, call_and_read_body_json, create_test_app_and_login,
};
use actix_web::{
    http::{Method, StatusCode},
    test,
};
use arcadia_storage::connection_pool::ConnectionPool;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;

const URI: &str = "/api/title-group-bookmarks";

async fn bookmarks(pool: &PgPool) -> Vec<(i64, i32, Option<String>)> {
    sqlx::query_as("SELECT id, user_id, description FROM title_group_bookmarks ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_only_own_bookmarks_can_be_seen_edited_and_removed(pool: PgPool) {
    sqlx::query(
        "INSERT INTO title_group_bookmarks (id, user_id, title_group_id, description)
         VALUES (10, 100, 1, 'own'), (11, 100, 2, 'other own'), (20, 101, 1, 'foreign')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let (service, user) = create_test_app_and_login(
        Arc::new(ConnectionPool::with_pg_pool(pool.clone())),
        TestUser::Standard,
    )
    .await;
    let get =
        |id: i64| authenticated_request(Method::GET, &format!("{URI}?id={id}"), &user.token, None);
    let edit = |id: i64, description: Option<&str>| {
        let body = json!({ "id": id, "description": description });
        authenticated_request(Method::PUT, URI, &user.token, Some(body))
    };
    let remove = |id: i64| {
        authenticated_request(Method::DELETE, &format!("{URI}?id={id}"), &user.token, None)
    };

    // the bookmark of another user and a missing one are both refused
    for id in [20, 99] {
        for request in [get(id), edit(id, Some("edited")), remove(id)] {
            let method = request.method().clone();
            let response = test::call_service(&service, request).await;
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{method} {id}");
            let body: Value = test::read_body_json(response).await;
            assert_eq!(body["error"], "could not find bookmark", "{method} {id}");
        }
    }
    let foreign = (20, 101, Some("foreign".to_owned()));
    assert_eq!(
        bookmarks(&pool).await,
        [
            (10, 100, Some("own".to_owned())),
            (11, 100, Some("other own".to_owned())),
            foreign.clone(),
        ]
    );

    let bookmark: Value = call_and_read_body_json(&service, get(10)).await;
    assert_eq!(bookmark["title_group_id"], 1);
    assert_eq!(bookmark["description"], "own");

    let edited: Value = call_and_read_body_json(&service, edit(10, Some("edited"))).await;
    assert_eq!(edited["description"], "edited");
    let _: Value = call_and_read_body_json(&service, edit(11, None)).await;
    assert_eq!(
        bookmarks(&pool).await,
        [
            (10, 100, Some("edited".to_owned())),
            (11, 100, None),
            foreign.clone(),
        ]
    );

    let response = test::call_service(&service, remove(10)).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(bookmarks(&pool).await, [(11, 100, None), foreign]);
}
