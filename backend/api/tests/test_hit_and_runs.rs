use crate::common::{
    TestUser, auth_header, call_and_read_body_json, create_test_app, create_test_app_and_login,
    login_as,
};
use actix_web::{
    http::StatusCode,
    test::{TestRequest, call_service},
};
use arcadia_storage::{
    connection_pool::ConnectionPool,
    models::{
        common::PaginatedResults,
        notification::NotificationCounts,
        title_group::TitleGroupHierarchyLite,
        user::{Profile, PublicProfile},
    },
};
use sqlx::PgPool;
use std::sync::Arc;

/// The (torrent_id, confirmed) of the unread hit and runs of the user, by torrent id
async fn unread_hit_and_runs(pool: &ConnectionPool, user_id: i32) -> Vec<(i32, bool)> {
    let mut hit_and_runs: Vec<(i32, bool)> = pool
        .find_all_notifications(user_id, false)
        .await
        .unwrap()
        .hit_and_runs
        .into_iter()
        .map(|hit_and_run| (hit_and_run.torrent_id, hit_and_run.confirmed))
        .collect();
    hit_and_runs.sort_unstable();
    hit_and_runs
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_hit_and_runs"
))]
async fn test_hit_and_runs_lifecycle(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    pool.update_hit_and_runs().await.unwrap();

    // the confirmed one is unread again, even though its notification was read while pending
    assert_eq!(
        unread_hit_and_runs(&pool, 100).await,
        [(1, false), (2, true)]
    );
    assert_eq!(unread_hit_and_runs(&pool, 101).await, []);
    // seeding again does not clear a confirmed one
    assert_eq!(unread_hit_and_runs(&pool, 102).await, [(1, true)]);
    assert_eq!(unread_hit_and_runs(&pool, 1).await, [(1, false)]);
    assert_eq!(pool.count_hit_and_runs(100).await.unwrap(), Some(1));
    assert_eq!(pool.count_hit_and_runs(102).await.unwrap(), Some(1));

    // nothing changes, and the user is not warned again for the same hit and run
    assert_eq!(pool.update_hit_and_runs().await.unwrap(), 0);
    assert!(pool.is_user_warned(100).await.unwrap());
    let warnings = pool.find_user_warnings(100).await.unwrap();
    assert_eq!(warnings.len(), 1);
    assert!(!warnings[0].ban);
    assert_eq!(
        (warnings[0].expires_at.unwrap() - warnings[0].created_at).num_days(),
        7
    );
    let counts = pool.find_notification_counts(100).await.unwrap();
    assert_eq!((counts.conversations, counts.hit_and_runs), (1, 2));
    assert!(!pool.is_user_warned(1).await.unwrap());

    // disabling the hit and runs hides them all, enabling them again brings them back
    let mut settings = pool.get_arcadia_settings().await.unwrap();
    let seed_time_requirement_hours = settings.seed_time_requirement_hours.take();
    pool.update_arcadia_settings(&settings).await.unwrap();
    pool.update_hit_and_runs().await.unwrap();
    assert_eq!(unread_hit_and_runs(&pool, 100).await, []);
    let counts = pool.find_notification_counts(100).await.unwrap();
    assert_eq!(counts.hit_and_runs, 0);
    assert_eq!(pool.count_hit_and_runs(100).await.unwrap(), None);

    settings.seed_time_requirement_hours = seed_time_requirement_hours;
    pool.update_arcadia_settings(&settings).await.unwrap();
    assert_eq!(
        unread_hit_and_runs(&pool, 100).await,
        [(1, false), (2, true)]
    );
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_hit_and_runs",
    "with_deleted_torrents"
))]
async fn test_deleted_torrents_have_no_hit_and_run(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    pool.update_hit_and_runs().await.unwrap();

    for user_id in [1, 100, 101, 102] {
        assert_eq!(unread_hit_and_runs(&pool, user_id).await, []);
        assert_eq!(pool.count_hit_and_runs(user_id).await.unwrap(), Some(0));
        assert!(!pool.is_user_warned(user_id).await.unwrap());
    }
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_hit_and_runs"
))]
async fn test_hit_and_runs_are_only_visible_with_the_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    pool.update_hit_and_runs().await.unwrap();
    let service = create_test_app(Arc::clone(&pool)).await;

    let search_uri = "/api/search/torrents/lite?torrent_hit_and_run_by_id=100&page=1&page_size=5&order_by_column=torrent_created_at&order_by_direction=desc&title_group_include_empty_groups=false";
    for (test_user, allowed) in [
        (TestUser::Standard, true),
        (TestUser::ViewForeignHitAndRuns, true),
        (TestUser::SeeParanoiaHiddenUserInfo, false),
    ] {
        let user = login_as(&service, test_user).await;
        let get = |uri: &str| {
            TestRequest::get()
                .uri(uri)
                .insert_header(auth_header(&user.token))
                .to_request()
        };

        let profile: PublicProfile =
            call_and_read_body_json(&service, get("/api/users?id=100")).await;
        assert_eq!(profile.hit_and_runs, allowed.then_some(1));

        if !allowed {
            let response = call_service(&service, get(search_uri)).await;
            assert_eq!(response.status(), StatusCode::FORBIDDEN);
            continue;
        }
        let search: PaginatedResults<TitleGroupHierarchyLite> =
            call_and_read_body_json(&service, get(search_uri)).await;
        let torrent_ids: Vec<i32> = search
            .results
            .iter()
            .flat_map(|title_group| &title_group.edition_groups.0)
            .flat_map(|edition_group| &edition_group.torrents.0)
            .map(|torrent| torrent.id)
            .collect();
        assert_eq!(torrent_ids, [2]);
    }

    let user = login_as(&service, TestUser::Standard).await;
    let request = TestRequest::get()
        .uri("/api/users/me")
        .insert_header(auth_header(&user.token))
        .to_request();
    let profile: Profile = call_and_read_body_json(&service, request).await;
    assert_eq!(profile.hit_and_runs, Some(1));
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_hit_and_runs"
))]
async fn test_mark_hit_and_runs_as_read(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    pool.update_hit_and_runs().await.unwrap();
    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;
    let request = |request: TestRequest, uri: &str| {
        request
            .uri(uri)
            .insert_header(auth_header(&user.token))
            .to_request()
    };

    for (uri, expected_unread) in [
        ("/api/notifications/hit-and-runs/1/read", 1),
        ("/api/notifications/hit_and_runs/read-all", 0),
    ] {
        let response = call_service(&service, request(TestRequest::post(), uri)).await;
        assert_eq!(response.status(), StatusCode::OK);
        let counts: NotificationCounts = call_and_read_body_json(
            &service,
            request(TestRequest::get(), "/api/notifications/counts"),
        )
        .await;
        assert_eq!(counts.hit_and_runs, expected_unread, "{uri}");
    }

    // the notification of the other user for the same torrent is untouched
    assert_eq!(unread_hit_and_runs(&pool, 1).await.len(), 1);
}
