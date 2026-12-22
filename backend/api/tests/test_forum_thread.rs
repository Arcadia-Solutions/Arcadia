use crate::common;
use actix_web::http::Method;
use common::{authenticated_request, create_test_app, login_as};
use serde_json::{Value, json};

use actix_web::http::StatusCode;
use actix_web::test;
use arcadia_storage::connection_pool::ConnectionPool;
use arcadia_storage::models::common::PaginatedResults;
use arcadia_storage::models::forum::{
    EditedForumSubCategory, EditedForumThread, ForumPost, ForumPostHierarchy,
    ForumSubCategoryHierarchy, ForumThread, ForumThreadEnriched, ForumThreadSortBy,
    ForumThreadSortDirection, UserCreatedForumPost, UserCreatedForumThread,
};
use arcadia_storage::models::user::UserPermission;
use common::{TestUser, auth_header, create_test_app_and_login};
use sqlx::PgPool;
use std::sync::Arc;

// ============================================================================
// CREATE THREAD TESTS
// ============================================================================

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category"
))]
async fn test_create_thread_success(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let create_body = UserCreatedForumThread {
        forum_sub_category_id: 100,
        name: "My First Thread".into(),
        first_post: UserCreatedForumPost {
            content: "This is the first post content".into(),
            forum_thread_id: 0, // Will be set by the server
        },
    };

    let req = test::TestRequest::post()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&create_body)
        .to_request();

    let thread: ForumThread =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;

    assert_eq!(thread.name, "My First Thread");
    assert_eq!(thread.forum_sub_category_id, 100);
    assert_eq!(thread.created_by_id, 100);
    assert_eq!(thread.posts_amount, 1);
    assert!(!thread.pinned);
    assert!(!thread.locked);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category"
))]
async fn test_create_thread_without_auth(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = common::create_test_app(pool).await;

    let create_body = UserCreatedForumThread {
        forum_sub_category_id: 100,
        name: "Should Fail".into(),
        first_post: UserCreatedForumPost {
            content: "This should not be created".into(),
            forum_thread_id: 0,
        },
    };

    let req = test::TestRequest::post()
        .uri("/api/forum/thread")
        .set_json(&create_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category"
))]
async fn test_create_thread_with_empty_name(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let create_body = UserCreatedForumThread {
        forum_sub_category_id: 100,
        name: "".into(),
        first_post: UserCreatedForumPost {
            content: "First post".into(),
            forum_thread_id: 0,
        },
    };

    let req = test::TestRequest::post()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&create_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category"
))]
async fn test_create_thread_with_empty_post(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let create_body = UserCreatedForumThread {
        forum_sub_category_id: 100,
        name: "Thread Name".into(),
        first_post: UserCreatedForumPost {
            content: "".into(),
            forum_thread_id: 0,
        },
    };

    let req = test::TestRequest::post()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&create_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_create_thread_with_invalid_sub_category(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let create_body = UserCreatedForumThread {
        forum_sub_category_id: 999, // Non-existent sub-category
        name: "Thread Name".into(),
        first_post: UserCreatedForumPost {
            content: "First post".into(),
            forum_thread_id: 0,
        },
    };

    let req = test::TestRequest::post()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&create_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

// ============================================================================
// GET THREAD TESTS
// ============================================================================

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_get_thread_success(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/forum/thread?id=100")
        .insert_header(auth_header(&user.token))
        .to_request();

    let thread: ForumThreadEnriched =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(thread.id, 100);
    assert_eq!(thread.name, "Test Thread");
    assert_eq!(thread.forum_sub_category_id, 100);
    assert_eq!(thread.forum_sub_category_name, "Test Sub Category");
    assert_eq!(thread.forum_category_name, "Test Category");
    assert_eq!(thread.created_by_id, 100);
    assert!(!thread.pinned);
    assert!(!thread.locked);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_get_thread_without_auth(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = common::create_test_app(pool).await;

    let req = test::TestRequest::get()
        .uri("/api/forum/thread?id=100")
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_get_nonexistent_thread(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/forum/thread?id=999")
        .insert_header(auth_header(&user.token))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

// ============================================================================
// EDIT THREAD TESTS - OWNERSHIP
// ============================================================================

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_owner_can_edit_thread_name(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let edit_body = EditedForumThread {
        id: 100,
        forum_sub_category_id: 100,
        name: "Updated Thread Name".into(),
        locked: false,
    };

    let req = test::TestRequest::put()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&edit_body)
        .to_request();

    let edited: ForumThreadEnriched =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(edited.id, 100);
    assert_eq!(edited.name, "Updated Thread Name");
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_owner_can_move_thread_to_different_sub_category(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let edit_body = EditedForumThread {
        id: 100,
        forum_sub_category_id: 101, // Move to different sub-category
        name: "Test Thread".into(),
        locked: false,
    };

    let req = test::TestRequest::put()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&edit_body)
        .to_request();

    let edited: ForumThreadEnriched =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(edited.forum_sub_category_id, 101);
    assert_eq!(edited.forum_sub_category_name, "Test Sub Category 2");
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_non_owner_cannot_edit_thread(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    // First, login as staff user (101) and create a thread owned by them
    let (service, staff_user) = create_test_app_and_login(pool.clone(), TestUser::EditArtist).await;

    let create_body = UserCreatedForumThread {
        forum_sub_category_id: 100,
        name: "Staff User Thread".into(),
        first_post: UserCreatedForumPost {
            content: "Thread created by staff user".into(),
            forum_thread_id: 0,
        },
    };

    let req = test::TestRequest::post()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&staff_user.token))
        .set_json(&create_body)
        .to_request();

    let thread: ForumThread =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;

    // Now login as a different non-staff user (100) and try to edit the staff user's thread
    let (service2, standard_user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let edit_body = EditedForumThread {
        id: thread.id, // Thread owned by user 101 (staff)
        forum_sub_category_id: 100,
        name: "Unauthorized Edit Attempt".into(),
        locked: false,
    };

    let req = test::TestRequest::put()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&standard_user.token))
        .set_json(&edit_body)
        .to_request();

    let resp = test::call_service(&service2, req).await;
    // Non-owner, non-staff user should not be able to edit the thread
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_staff_can_edit_any_thread(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    // Thread 100 is owned by user 100 (standard user)
    // Login as staff user
    let (service, staff) = create_test_app_and_login(pool, TestUser::EditForumThread).await;

    let edit_body = EditedForumThread {
        id: 100, // Thread owned by user 100
        forum_sub_category_id: 100,
        name: "Staff Edited Thread".into(),
        locked: false,
    };

    let req = test::TestRequest::put()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&staff.token))
        .set_json(&edit_body)
        .to_request();

    let edited: ForumThreadEnriched =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(edited.name, "Staff Edited Thread");
    assert!(!edited.pinned);
    assert!(!edited.locked);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_edit_permission_can_lock_and_unlock_thread(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::EditForumThread).await;

    for locked in [true, false] {
        let req = test::TestRequest::put()
            .uri("/api/forum/thread")
            .insert_header(auth_header(&user.token))
            .set_json(&EditedForumThread {
                id: 100,
                forum_sub_category_id: 100,
                name: "Test Thread".into(),
                locked,
            })
            .to_request();

        let edited: ForumThreadEnriched =
            common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;
        assert_eq!(edited.locked, locked);
    }
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_owner_without_edit_permission_cannot_lock_thread(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::put()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&EditedForumThread {
            id: 100,
            forum_sub_category_id: 100,
            name: "Test Thread".into(),
            locked: true,
        })
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_edit_thread_without_auth(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = common::create_test_app(pool).await;

    let edit_body = EditedForumThread {
        id: 100,
        forum_sub_category_id: 100,
        name: "Should Fail".into(),
        locked: false,
    };

    let req = test::TestRequest::put()
        .uri("/api/forum/thread")
        .set_json(&edit_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_edit_nonexistent_thread(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let edit_body = EditedForumThread {
        id: 999, // Non-existent thread
        forum_sub_category_id: 100,
        name: "Should Fail".into(),
        locked: false,
    };

    let req = test::TestRequest::put()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&edit_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_edit_thread_with_empty_name(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let edit_body = EditedForumThread {
        id: 100,
        forum_sub_category_id: 100,
        name: "".into(), // Empty name
        locked: false,
    };

    let req = test::TestRequest::put()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&edit_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

// ============================================================================
// THREAD LOCKING TESTS
// ============================================================================

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_cannot_post_in_locked_thread(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    // Thread 101 is locked
    let post_body = UserCreatedForumPost {
        content: "This should fail".into(),
        forum_thread_id: 101,
    };

    let req = test::TestRequest::post()
        .uri("/api/forum/post")
        .insert_header(auth_header(&user.token))
        .set_json(&post_body)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

// ============================================================================
// INTEGRATION TESTS
// ============================================================================

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category"
))]
async fn test_create_thread_add_posts_edit_thread_flow(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    // Create thread
    let create_body = UserCreatedForumThread {
        forum_sub_category_id: 100,
        name: "Integration Test Thread".into(),
        first_post: UserCreatedForumPost {
            content: "First post content".into(),
            forum_thread_id: 0,
        },
    };

    let req = test::TestRequest::post()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&create_body)
        .to_request();

    let thread: ForumThread =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;
    let thread_id = thread.id;

    // Add a second post
    let post_body = UserCreatedForumPost {
        content: "Second post content".into(),
        forum_thread_id: thread_id,
    };

    let req = test::TestRequest::post()
        .uri("/api/forum/post")
        .insert_header(auth_header(&user.token))
        .set_json(&post_body)
        .to_request();

    let _post: ForumPost =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;

    // Edit the thread
    let edit_body = EditedForumThread {
        id: thread_id,
        forum_sub_category_id: 100,
        name: "Updated Integration Test Thread".into(),
        locked: false,
    };

    let req = test::TestRequest::put()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&edit_body)
        .to_request();

    let edited: ForumThreadEnriched =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(edited.name, "Updated Integration Test Thread");
    assert!(!edited.pinned);
    assert_eq!(edited.posts_amount, 2);

    // Get the thread to verify all changes
    let req = test::TestRequest::get()
        .uri(&format!("/api/forum/thread?id={}", thread_id))
        .insert_header(auth_header(&user.token))
        .to_request();

    let fetched: ForumThreadEnriched =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(fetched.name, "Updated Integration Test Thread");
    assert!(!fetched.pinned);
    assert_eq!(fetched.posts_amount, 2);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category"
))]
async fn test_move_thread_with_posts_between_sub_categories(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    // Get initial counters for sub-categories 100 and 101
    let req = test::TestRequest::get()
        .uri("/api/forum/sub-category?id=100&page=1&page_size=50")
        .insert_header(auth_header(&user.token))
        .to_request();
    let sub_cat_100_initial: ForumSubCategoryHierarchy =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    let req = test::TestRequest::get()
        .uri("/api/forum/sub-category?id=101&page=1&page_size=50")
        .insert_header(auth_header(&user.token))
        .to_request();
    let sub_cat_101_initial: ForumSubCategoryHierarchy =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    // Create thread in sub-category 100
    let create_body = UserCreatedForumThread {
        forum_sub_category_id: 100,
        name: "Thread to Move".into(),
        first_post: UserCreatedForumPost {
            content: "First post".into(),
            forum_thread_id: 0,
        },
    };

    let req = test::TestRequest::post()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&create_body)
        .to_request();

    let thread: ForumThread =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;
    assert_eq!(thread.forum_sub_category_id, 100);

    // Add a post
    let post_body = UserCreatedForumPost {
        content: "Second post".into(),
        forum_thread_id: thread.id,
    };

    let req = test::TestRequest::post()
        .uri("/api/forum/post")
        .insert_header(auth_header(&user.token))
        .set_json(&post_body)
        .to_request();

    let _: ForumPost =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;

    // Verify sub-category 100 counters increased after thread creation
    let req = test::TestRequest::get()
        .uri("/api/forum/sub-category?id=100&page=1&page_size=50")
        .insert_header(auth_header(&user.token))
        .to_request();
    let sub_cat_100_after_create: ForumSubCategoryHierarchy =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(
        sub_cat_100_after_create.threads_amount,
        sub_cat_100_initial.threads_amount + 1
    );
    assert_eq!(
        sub_cat_100_after_create.posts_amount,
        sub_cat_100_initial.posts_amount + 2
    );

    // Move thread to sub-category 101
    let edit_body = EditedForumThread {
        id: thread.id,
        forum_sub_category_id: 101,
        name: "Thread to Move".into(),
        locked: false,
    };

    let req = test::TestRequest::put()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&edit_body)
        .to_request();

    let edited: ForumThreadEnriched =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(edited.forum_sub_category_id, 101);
    assert_eq!(edited.forum_sub_category_name, "Test Sub Category 2");
    assert_eq!(edited.posts_amount, 2); // Posts should remain intact

    // Verify sub-category counters after move
    let req = test::TestRequest::get()
        .uri("/api/forum/sub-category?id=100&page=1&page_size=50")
        .insert_header(auth_header(&user.token))
        .to_request();
    let sub_cat_100_after_move: ForumSubCategoryHierarchy =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    let req = test::TestRequest::get()
        .uri("/api/forum/sub-category?id=101&page=1&page_size=50")
        .insert_header(auth_header(&user.token))
        .to_request();
    let sub_cat_101_after_move: ForumSubCategoryHierarchy =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    // Sub-category 100 should be back to initial values
    assert_eq!(
        sub_cat_100_after_move.threads_amount,
        sub_cat_100_initial.threads_amount
    );
    assert_eq!(
        sub_cat_100_after_move.posts_amount,
        sub_cat_100_initial.posts_amount
    );

    // Sub-category 101 should have increased by the thread's values
    assert_eq!(
        sub_cat_101_after_move.threads_amount,
        sub_cat_101_initial.threads_amount + 1
    );
    assert_eq!(
        sub_cat_101_after_move.posts_amount,
        sub_cat_101_initial.posts_amount + 2
    );
}

// ============================================================================
// GET THREAD POSTS TESTS (PAGINATION)
// ============================================================================

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_get_thread_posts_success(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/forum/thread/posts?thread_id=100&page_size=10")
        .insert_header(auth_header(&user.token))
        .to_request();

    let posts: PaginatedResults<ForumPostHierarchy> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert!(posts.total_items > 0);
    let created_by = &posts.results[0].created_by;
    assert_eq!(created_by.id, 100);
    assert_eq!(created_by.username, "user_basic");
    assert_eq!(created_by.class_name, "newbie");
    assert_eq!(created_by.avatar, None);
    assert_eq!(created_by.custom_title, None);
    assert!(!created_by.banned && !created_by.warned);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post",
    "with_test_empty_forum_sub_category"
))]
async fn test_get_forum_latest_post_in_sub_category(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/forum")
        .insert_header(auth_header(&user.token))
        .to_request();
    let overview: serde_json::Value =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    let sub_categories = overview["forum_categories"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|category| category["sub_categories"].as_array().unwrap())
        .collect::<Vec<_>>();
    let latest_post = &sub_categories
        .iter()
        .find(|sub_category| sub_category["id"] == 100)
        .unwrap()["latest_post_in_thread"];
    assert_eq!(latest_post["id"], 102);
    assert_eq!(latest_post["thread_id"], 102);
    assert_eq!(latest_post["name"], "Pinned Thread");
    assert_eq!(
        latest_post["created_by"],
        serde_json::json!({"id": 100, "username": "user_basic", "warned": false, "banned": false})
    );
    // a sub category without any post has no latest post
    assert!(
        sub_categories
            .iter()
            .find(|sub_category| sub_category["id"] == 102)
            .unwrap()["latest_post_in_thread"]
            .is_null()
    );
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category"
))]
async fn test_get_thread_posts_with_multiple_posts_pagination(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    // Create a thread
    let create_body = UserCreatedForumThread {
        forum_sub_category_id: 100,
        name: "Thread with Many Posts".into(),
        first_post: UserCreatedForumPost {
            content: "First post".into(),
            forum_thread_id: 0,
        },
    };

    let req = test::TestRequest::post()
        .uri("/api/forum/thread")
        .insert_header(auth_header(&user.token))
        .set_json(&create_body)
        .to_request();

    let thread: ForumThread =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;

    // Add 5 more posts
    for i in 2..=6 {
        let post_body = UserCreatedForumPost {
            content: format!("Post number {}", i),
            forum_thread_id: thread.id,
        };

        let req = test::TestRequest::post()
            .uri("/api/forum/post")
            .insert_header(auth_header(&user.token))
            .set_json(&post_body)
            .to_request();

        let _: ForumPost =
            common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;
    }

    // Get first page with page_size=3
    let req = test::TestRequest::get()
        .uri(&format!(
            "/api/forum/thread/posts?thread_id={}&page=1&page_size=3",
            thread.id
        ))
        .insert_header(auth_header(&user.token))
        .to_request();

    let page1: PaginatedResults<ForumPostHierarchy> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(page1.results.len(), 3);
    assert_eq!(page1.total_items, 6);
    assert_eq!(page1.page, 1);

    // Get second page
    let req = test::TestRequest::get()
        .uri(&format!(
            "/api/forum/thread/posts?thread_id={}&page=2&page_size=3",
            thread.id
        ))
        .insert_header(auth_header(&user.token))
        .to_request();

    let page2: PaginatedResults<ForumPostHierarchy> =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(page2.results.len(), 3);
    assert_eq!(page2.page, 2);

    // Ensure different posts on different pages
    assert_ne!(page1.results[0].id, page2.results[0].id);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_get_thread_posts_without_auth(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = common::create_test_app(pool).await;

    let req = test::TestRequest::get()
        .uri("/api/forum/thread/posts?thread_id=100&page_size=10")
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_get_posts_for_nonexistent_thread(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/forum/thread/posts?thread_id=999&page_size=10")
        .insert_header(auth_header(&user.token))
        .to_request();

    let resp = test::call_service(&service, req).await;
    // Should return empty results or error
    assert!(resp.status() == StatusCode::OK || resp.status() == StatusCode::NOT_FOUND);
}

// ============================================================================
// GET SUB-CATEGORY THREADS TESTS
// ============================================================================

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_get_sub_category_threads_success(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/forum/sub-category?id=100&page=1&page_size=50")
        .insert_header(auth_header(&user.token))
        .to_request();

    let sub_category: ForumSubCategoryHierarchy =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(sub_category.id, 100);
    assert_eq!(sub_category.name, "Test Sub Category");
    assert!(sub_category.threads.is_some());

    let threads = sub_category.threads.unwrap();
    // Should have at least the test threads (100, 101, 102 are in sub-category 100)
    assert!(threads.len() >= 3);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_sub_category_threads_show_pinned_threads(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/forum/sub-category?id=100&page=1&page_size=50")
        .insert_header(auth_header(&user.token))
        .to_request();

    let sub_category: ForumSubCategoryHierarchy =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    let threads = sub_category.threads.unwrap();

    // Thread 102 is pinned
    let pinned_thread = threads.iter().find(|t| t.id == 102);
    assert!(pinned_thread.is_some());
    assert!(pinned_thread.unwrap().pinned);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_sub_category_threads_show_locked_threads(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/forum/sub-category?id=100&page=1&page_size=50")
        .insert_header(auth_header(&user.token))
        .to_request();

    let sub_category: ForumSubCategoryHierarchy =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    let threads = sub_category.threads.unwrap();

    // Thread 101 is locked
    let locked_thread = threads.iter().find(|t| t.id == 101);
    assert!(locked_thread.is_some());
    assert!(locked_thread.unwrap().locked);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_get_sub_category_threads_without_auth(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = common::create_test_app(pool).await;

    let req = test::TestRequest::get()
        .uri("/api/forum/sub-category?id=100&page=1&page_size=50")
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_get_nonexistent_sub_category_threads(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/forum/sub-category?id=999&page=1&page_size=50")
        .insert_header(auth_header(&user.token))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

// ============================================================================
// SUB-CATEGORY THREAD SORT ORDER TESTS
// ============================================================================

async fn set_thread_sort_by<S>(
    service: &S,
    token: &str,
    thread_sort_by: ForumThreadSortBy,
    thread_sort_direction: ForumThreadSortDirection,
) where
    S: actix_web::dev::Service<
            actix_http::Request,
            Response = actix_web::dev::ServiceResponse,
            Error = actix_web::Error,
        >,
{
    let edit_body = EditedForumSubCategory {
        id: 100,
        name: "Test Sub Category".into(),
        new_threads_restricted: false,
        thread_sort_by,
        thread_sort_direction,
        minimum_user_class_name: None,
        allowed_user_ids: vec![],
    };

    let req = test::TestRequest::put()
        .uri("/api/forum/sub-category")
        .insert_header(auth_header(token))
        .set_json(&edit_body)
        .to_request();

    let resp = test::call_service(service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
}

async fn get_sub_category_thread_ids<S>(service: &S, token: &str, page_and_order: &str) -> Vec<i64>
where
    S: actix_web::dev::Service<
            actix_http::Request,
            Response = actix_web::dev::ServiceResponse,
            Error = actix_web::Error,
        >,
{
    let req = test::TestRequest::get()
        .uri(&format!("/api/forum/sub-category?id=100&{page_and_order}"))
        .insert_header(auth_header(token))
        .to_request();

    let sub_category: ForumSubCategoryHierarchy =
        common::call_and_read_body_json_with_status(service, req, StatusCode::OK).await;

    sub_category
        .threads
        .unwrap()
        .into_iter()
        .map(|thread| thread.id)
        .collect()
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_threads_for_sorting"
))]
async fn test_sub_category_threads_sorted_by_latest_post_by_default(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let ids = get_sub_category_thread_ids(&service, &user.token, "page=1&page_size=50").await;

    assert_eq!(ids, vec![200, 202, 201]);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_threads_for_sorting"
))]
async fn test_sub_category_threads_sorted_and_paginated_by_user(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let first_page_by_name = get_sub_category_thread_ids(
        &service,
        &user.token,
        "page=1&page_size=2&order_by_column=name&order_by_direction=asc",
    )
    .await;
    let second_page_by_views = get_sub_category_thread_ids(
        &service,
        &user.token,
        "page=2&page_size=2&order_by_column=views_count&order_by_direction=asc",
    )
    .await;

    assert_eq!(first_page_by_name, vec![201, 200]);
    assert_eq!(second_page_by_views, vec![201]);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_threads_for_sorting"
))]
async fn test_sub_category_threads_sorted_by_created_at(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::EditForumSubCategory).await;

    set_thread_sort_by(
        &service,
        &staff.token,
        ForumThreadSortBy::CreatedAt,
        ForumThreadSortDirection::Descending,
    )
    .await;
    let ids = get_sub_category_thread_ids(&service, &staff.token, "page=1&page_size=50").await;

    assert_eq!(ids, vec![202, 201, 200]);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_threads_for_sorting"
))]
async fn test_sub_category_threads_sorted_by_created_at_ascending(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::EditForumSubCategory).await;

    set_thread_sort_by(
        &service,
        &staff.token,
        ForumThreadSortBy::CreatedAt,
        ForumThreadSortDirection::Ascending,
    )
    .await;
    let ids = get_sub_category_thread_ids(&service, &staff.token, "page=1&page_size=50").await;

    assert_eq!(ids, vec![200, 201, 202]);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_threads_for_sorting"
))]
async fn test_sub_category_threads_sorted_by_name(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::EditForumSubCategory).await;

    set_thread_sort_by(
        &service,
        &staff.token,
        ForumThreadSortBy::Name,
        ForumThreadSortDirection::Ascending,
    )
    .await;
    let ids = get_sub_category_thread_ids(&service, &staff.token, "page=1&page_size=50").await;

    assert_eq!(ids, vec![201, 200, 202]);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_threads_for_sorting"
))]
async fn test_sub_category_threads_sorted_by_name_descending(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::EditForumSubCategory).await;

    set_thread_sort_by(
        &service,
        &staff.token,
        ForumThreadSortBy::Name,
        ForumThreadSortDirection::Descending,
    )
    .await;
    let ids = get_sub_category_thread_ids(&service, &staff.token, "page=1&page_size=50").await;

    assert_eq!(ids, vec![202, 200, 201]);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_threads_for_sorting"
))]
async fn test_sub_category_threads_sorted_by_posts_amount(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::EditForumSubCategory).await;

    set_thread_sort_by(
        &service,
        &staff.token,
        ForumThreadSortBy::PostsAmount,
        ForumThreadSortDirection::Descending,
    )
    .await;
    let ids = get_sub_category_thread_ids(&service, &staff.token, "page=1&page_size=50").await;

    assert_eq!(ids, vec![202, 200, 201]);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_threads_for_sorting"
))]
async fn test_sub_category_threads_sorted_by_posts_amount_ascending(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::EditForumSubCategory).await;

    set_thread_sort_by(
        &service,
        &staff.token,
        ForumThreadSortBy::PostsAmount,
        ForumThreadSortDirection::Ascending,
    )
    .await;
    let ids = get_sub_category_thread_ids(&service, &staff.token, "page=1&page_size=50").await;

    assert_eq!(ids, vec![201, 200, 202]);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_threads_for_sorting"
))]
async fn test_sub_category_threads_sorted_by_views_count(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::EditForumSubCategory).await;

    set_thread_sort_by(
        &service,
        &staff.token,
        ForumThreadSortBy::ViewsCount,
        ForumThreadSortDirection::Descending,
    )
    .await;
    let ids = get_sub_category_thread_ids(&service, &staff.token, "page=1&page_size=50").await;

    assert_eq!(ids, vec![201, 202, 200]);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_threads_for_sorting"
))]
async fn test_sub_category_threads_sorted_by_views_count_ascending(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::EditForumSubCategory).await;

    set_thread_sort_by(
        &service,
        &staff.token,
        ForumThreadSortBy::ViewsCount,
        ForumThreadSortDirection::Ascending,
    )
    .await;
    let ids = get_sub_category_thread_ids(&service, &staff.token, "page=1&page_size=50").await;

    assert_eq!(ids, vec![200, 202, 201]);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_threads_for_sorting"
))]
async fn test_sub_category_threads_sorted_by_latest_post_ascending(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::EditForumSubCategory).await;

    set_thread_sort_by(
        &service,
        &staff.token,
        ForumThreadSortBy::LatestPost,
        ForumThreadSortDirection::Ascending,
    )
    .await;
    let ids = get_sub_category_thread_ids(&service, &staff.token, "page=1&page_size=50").await;

    assert_eq!(ids, vec![201, 202, 200]);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_pinned_threads_always_first_regardless_of_sort_by(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) = create_test_app_and_login(pool, TestUser::EditForumSubCategory).await;

    // Thread 102 is pinned but was created before threads 100/101; name-sorting
    // must not push it below unpinned threads that sort earlier alphabetically.
    set_thread_sort_by(
        &service,
        &staff.token,
        ForumThreadSortBy::Name,
        ForumThreadSortDirection::Ascending,
    )
    .await;
    let ids = get_sub_category_thread_ids(&service, &staff.token, "page=1&page_size=50").await;

    assert_eq!(ids[0], 102);
}

fn edited_forum_post(content: &str) -> Option<Value> {
    Some(json!({ "id": 100, "content": content, "sticky": false, "locked": false }))
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_forum_post_can_be_edited_by_its_author_or_with_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(pool).await;
    let author = login_as(&service, TestUser::Standard).await;
    let other_user = login_as(&service, TestUser::EditArtist).await;
    let moderator = login_as(&service, TestUser::EditForumPost).await;

    for (token, expected_status) in [
        (&other_user.token, StatusCode::FORBIDDEN),
        (&author.token, StatusCode::CREATED),
        (&moderator.token, StatusCode::CREATED),
    ] {
        let request = authenticated_request(
            Method::PUT,
            "/api/forum/post",
            token,
            edited_forum_post("edited"),
        );
        let response = test::call_service(&service, request).await;
        assert_eq!(response.status(), expected_status);
    }
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post",
    "with_locked_test_forum_post"
))]
async fn test_locked_forum_post_cannot_be_edited_by_its_author(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, author) = create_test_app_and_login(pool, TestUser::Standard).await;

    let request = authenticated_request(
        Method::PUT,
        "/api/forum/post",
        &author.token,
        edited_forum_post("unlocked"),
    );
    let response = test::call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

// ============================================================================
// PIN AND RELATED THREADS TESTS
// ============================================================================

// thread 103 is hidden from the newbies by the access restrictions
#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post",
    "with_test_forum_access_restrictions"
))]
async fn test_pin_and_unpin_visible_threads_only(pool: PgPool) {
    let connection_pool = Arc::new(ConnectionPool::with_pg_pool(pool.clone()));
    connection_pool
        .update_user_permissions(100, &[UserPermission::PinForumThread])
        .await
        .unwrap();
    let (service, user) = create_test_app_and_login(connection_pool, TestUser::Standard).await;

    for (thread_id, pin, expected_status, pinned_threads) in [
        (100, true, StatusCode::OK, vec![100, 102]),
        (102, false, StatusCode::OK, vec![100]),
        (103, true, StatusCode::NOT_FOUND, vec![100]),
        (999, true, StatusCode::NOT_FOUND, vec![100]),
    ] {
        let request = authenticated_request(
            Method::PUT,
            "/api/forum/thread/pin",
            &user.token,
            Some(json!({ "thread_id": thread_id, "pin": pin })),
        );
        let response = test::call_service(&service, request).await;
        assert_eq!(response.status(), expected_status, "thread {thread_id}");
        let pinned: Vec<i64> =
            sqlx::query_scalar("SELECT id FROM forum_threads WHERE pinned ORDER BY id")
                .fetch_all(&pool)
                .await
                .unwrap();
        assert_eq!(pinned, pinned_threads, "thread {thread_id}");
    }
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_series",
    "with_test_artist",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post",
    "with_test_forum_access_restrictions"
))]
async fn test_create_and_delete_related_threads(pool: PgPool) {
    let connection_pool = Arc::new(ConnectionPool::with_pg_pool(pool.clone()));
    connection_pool
        .update_user_permissions(100, &[UserPermission::ManageRelatedForumThread])
        .await
        .unwrap();
    let (service, user) = create_test_app_and_login(connection_pool, TestUser::Standard).await;

    for item_type in ["title_group", "series", "artist"] {
        let request = authenticated_request(
            Method::POST,
            "/api/related-forum-threads",
            &user.token,
            Some(json!({ "item_type": item_type, "item_id": 999, "forum_thread_id": 100 })),
        );
        let response = test::call_service(&service, request).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{item_type}");

        for (method, thread_id, expected_status, related_threads) in [
            (Method::POST, 100, StatusCode::OK, vec![100]),
            (Method::POST, 101, StatusCode::OK, vec![100, 101]),
            // already related
            (Method::POST, 100, StatusCode::OK, vec![100, 101]),
            // hidden from the user
            (Method::POST, 103, StatusCode::NOT_FOUND, vec![100, 101]),
            (Method::DELETE, 100, StatusCode::OK, vec![101]),
            (Method::DELETE, 100, StatusCode::NOT_FOUND, vec![101]),
        ] {
            let case = format!("{method} thread {thread_id} of the {item_type}");
            let request = if method == Method::POST {
                authenticated_request(
                    method,
                    "/api/related-forum-threads",
                    &user.token,
                    Some(json!({
                        "item_type": item_type, "item_id": 1, "forum_thread_id": thread_id
                    })),
                )
            } else {
                let uri = format!(
                    "/api/related-forum-threads?item_type={item_type}&item_id=1&forum_thread_id={thread_id}"
                );
                authenticated_request(method, &uri, &user.token, None)
            };
            let response = test::call_service(&service, request).await;
            assert_eq!(response.status(), expected_status, "{case}");

            let related: Vec<(i64, i32)> = sqlx::query_as(
                "SELECT forum_thread_id, created_by_id FROM (
                     SELECT 'title_group' AS item_type, title_group_id AS item_id, * FROM title_group_related_threads
                     UNION ALL SELECT 'series', series_id, * FROM series_related_threads
                     UNION ALL SELECT 'artist', artist_id, * FROM artist_related_threads
                 ) related WHERE item_type = $1 AND item_id = 1 ORDER BY forum_thread_id",
            )
            .bind(item_type)
            .fetch_all(&pool)
            .await
            .unwrap();
            let expected: Vec<(i64, i32)> = related_threads.iter().map(|id| (*id, 100)).collect();
            assert_eq!(related, expected, "{case}");
        }
    }
}
