use crate::{common, mocks};
use actix_web::http::StatusCode;
use actix_web::test;
use arcadia_storage::connection_pool::ConnectionPool;
use arcadia_storage::models::common::{OrderByDirection, PaginatedResults};
use arcadia_storage::models::forum::{
    EditedForumCategory, EditedForumSubCategory, ForumItemId, ForumSearchResult, ForumThreadSortBy,
    ForumThreadSortDirection,
};
use arcadia_storage::models::user_edit_change_log::{
    SearchUserEditChangeLogsQuery, UserEditChangeLogSortByColumn,
};
use common::{TestUser, auth_header, create_test_app_and_login};
use mocks::mock_redis::MockRedisPool;
use serde_json::Value;
use sqlx::PgPool;
use std::sync::Arc;

fn get_forum_thread_103(token: &str) -> actix_http::Request {
    test::TestRequest::get()
        .uri("/api/forum/thread?id=103")
        .insert_header(auth_header(token))
        .to_request()
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post",
    "with_test_forum_access_restrictions"
))]
async fn test_hidden_forum_items_are_not_listed_nor_reachable(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) =
        create_test_app_and_login(pool, MockRedisPool::default(), TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/forum")
        .insert_header(auth_header(&user.token))
        .to_request();
    let overview: Value =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;
    let test_category = overview["forum_categories"]
        .as_array()
        .unwrap()
        .iter()
        .find(|category| category["id"] == 100)
        .unwrap();
    let sub_category_ids: Vec<&Value> = test_category["sub_categories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|sub_category| &sub_category["id"])
        .collect();
    assert_eq!(sub_category_ids, [100]);

    let req = test::TestRequest::get()
        .uri("/api/search/forum?page=1&page_size=10&thread_name=")
        .insert_header(auth_header(&user.token))
        .to_request();
    let search: PaginatedResults<ForumSearchResult> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;
    let mut thread_ids: Vec<i64> = search.results.iter().map(|r| r.thread_id).collect();
    thread_ids.sort_unstable();
    // thread 1 is the welcome thread of the initial schema
    assert_eq!(thread_ids, [1, 100, 101, 102]);
    assert_eq!(search.total_items, 4);

    // thread 103 is hidden through its sub category
    let resp = test::call_service(&service, get_forum_thread_103(&user.token)).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    let req = test::TestRequest::post()
        .uri("/api/forum/post")
        .insert_header(auth_header(&user.token))
        .set_json(serde_json::json!({"content": "hello", "forum_thread_id": 103}))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

fn edited_sub_category_101(
    minimum_user_class_name: Option<&str>,
    allowed_user_ids: Vec<i32>,
) -> EditedForumSubCategory {
    EditedForumSubCategory {
        id: 101,
        name: "Test Sub Category 2".into(),
        thread_sort_by: ForumThreadSortBy::LatestPost,
        thread_sort_direction: ForumThreadSortDirection::Descending,
        minimum_user_class_name: minimum_user_class_name.map(Into::into),
        allowed_user_ids,
        new_threads_restricted: false,
    }
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post",
    "with_test_forum_access_restrictions"
))]
async fn test_editing_allowed_users_of_a_forum_item(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, editor) = create_test_app_and_login(
        pool.clone(),
        MockRedisPool::default(),
        TestUser::EditForumSubCategory,
    )
    .await;

    // removing themselves would hide the sub category from the editor
    let req = test::TestRequest::put()
        .uri("/api/forum/sub-category")
        .insert_header(auth_header(&editor.token))
        .set_json(edited_sub_category_101(Some("member"), vec![]))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    let req = test::TestRequest::put()
        .uri("/api/forum/sub-category")
        .insert_header(auth_header(&editor.token))
        .set_json(edited_sub_category_101(Some("member"), vec![110, 999_999]))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    // a failing edit leaves the allowed users untouched
    let mut edit_with_empty_name = edited_sub_category_101(Some("member"), vec![110, 100]);
    edit_with_empty_name.name = " ".into();
    let req = test::TestRequest::put()
        .uri("/api/forum/sub-category")
        .insert_header(auth_header(&editor.token))
        .set_json(edit_with_empty_name)
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let allowed_users = pool
        .find_forum_item_allowed_users(ForumItemId::SubCategory(101))
        .await
        .unwrap();
    assert_eq!(allowed_users.len(), 1);
    assert_eq!(allowed_users[0].id, 110);

    let req = test::TestRequest::put()
        .uri("/api/forum/sub-category")
        .insert_header(auth_header(&editor.token))
        .set_json(edited_sub_category_101(Some("member"), vec![110, 100]))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let req = test::TestRequest::get()
        .uri("/api/forum/sub-category?id=101&page=1&page_size=50")
        .insert_header(auth_header(&editor.token))
        .to_request();
    let sub_category: Value =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;
    assert_eq!(sub_category["minimum_user_class_name"], "member");

    // user_basic now sees thread 103, but not who else is allowed in its sub category
    let (service, user) =
        create_test_app_and_login(pool.clone(), MockRedisPool::default(), TestUser::Standard).await;
    let resp = test::call_service(&service, get_forum_thread_103(&user.token)).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let req = test::TestRequest::get()
        .uri("/api/forum/sub-category?id=101&page=1&page_size=50")
        .insert_header(auth_header(&user.token))
        .to_request();
    let sub_category: Value =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;
    assert!(sub_category["allowed_users"].is_null());

    // an editor who can't see the sub category can't change who is allowed in it
    let (service, editor_without_access) = create_test_app_and_login(
        pool,
        MockRedisPool::default(),
        TestUser::ForumSubCategoryFlow,
    )
    .await;
    let req = test::TestRequest::put()
        .uri("/api/forum/sub-category")
        .insert_header(auth_header(&editor_without_access.token))
        .set_json(edited_sub_category_101(Some("member"), vec![]))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post",
    "with_test_forum_access_restrictions"
))]
async fn test_minimum_user_class_of_a_forum_item(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    // user_basic (100) is promoted to elite, which comes after member
    pool.change_user_class(100, "elite", false).await.unwrap();
    let (service, user) =
        create_test_app_and_login(pool.clone(), MockRedisPool::default(), TestUser::Standard).await;
    let resp = test::call_service(&service, get_forum_thread_103(&user.token)).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let (service, editor) = create_test_app_and_login(
        pool.clone(),
        MockRedisPool::default(),
        TestUser::EditForumSubCategory,
    )
    .await;
    let req = test::TestRequest::put()
        .uri("/api/forum/sub-category")
        .insert_header(auth_header(&editor.token))
        .set_json(edited_sub_category_101(Some("unknown"), vec![110]))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    // deleting member restricts its forum items to the class its users are moved to
    pool.delete_user_class("member", "elite").await.unwrap();
    let sub_category = pool.find_forum_sub_category_raw(101).await.unwrap();
    assert_eq!(
        sub_category.minimum_user_class_name.as_deref(),
        Some("elite")
    );

    // clearing the minimum user class shows the sub category to every class
    let (flow_service, newbie) = create_test_app_and_login(
        pool.clone(),
        MockRedisPool::default(),
        TestUser::ForumSubCategoryFlow,
    )
    .await;
    let resp = test::call_service(&flow_service, get_forum_thread_103(&newbie.token)).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let req = test::TestRequest::put()
        .uri("/api/forum/sub-category")
        .insert_header(auth_header(&editor.token))
        .set_json(edited_sub_category_101(None, vec![110]))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let resp = test::call_service(&flow_service, get_forum_thread_103(&newbie.token)).await;
    assert_eq!(resp.status(), StatusCode::OK);

    // elite was promoted from the deleted member, it is now promoted from newbie
    let req = test::TestRequest::put()
        .uri("/api/forum/sub-category")
        .insert_header(auth_header(&editor.token))
        .set_json(edited_sub_category_101(Some("newbie"), vec![110]))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let (elite_service, elite) =
        create_test_app_and_login(pool.clone(), MockRedisPool::default(), TestUser::Standard).await;
    let resp = test::call_service(&elite_service, get_forum_thread_103(&elite.token)).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let change_logs = pool
        .search_user_edit_change_logs(SearchUserEditChangeLogsQuery {
            user_id: Some(110),
            item_type: Some("forum_sub_category".into()),
            sort_by_column: UserEditChangeLogSortByColumn::EditedAt,
            sort_by_direction: OrderByDirection::Desc,
            page: 1,
            page_size: 1,
        })
        .await
        .unwrap();
    assert_eq!(
        change_logs.results[0].edits["minimum_user_class_name"],
        serde_json::json!({"old": null, "new": "newbie"})
    );

    // restricting category 100 to elites hides it from its newbie editor
    let (service, category_editor) = create_test_app_and_login(
        pool.clone(),
        MockRedisPool::default(),
        TestUser::EditForumCategory,
    )
    .await;
    let req = test::TestRequest::put()
        .uri("/api/forum/category")
        .insert_header(auth_header(&category_editor.token))
        .set_json(EditedForumCategory {
            id: 100,
            name: "Test Category".into(),
            minimum_user_class_name: Some("elite".into()),
            allowed_user_ids: vec![],
        })
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    let req = test::TestRequest::put()
        .uri("/api/forum/category")
        .insert_header(auth_header(&category_editor.token))
        .set_json(EditedForumCategory {
            id: 100,
            name: "Test Category".into(),
            minimum_user_class_name: Some("elite".into()),
            allowed_user_ids: vec![108],
        })
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    // being allowed in sub category 101 doesn't override its hidden category
    let (service, allowed_user) = create_test_app_and_login(
        pool,
        MockRedisPool::default(),
        TestUser::EditForumSubCategory,
    )
    .await;
    let resp = test::call_service(&service, get_forum_thread_103(&allowed_user.token)).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}
