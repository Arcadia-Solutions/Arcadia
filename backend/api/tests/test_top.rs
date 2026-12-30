use std::sync::Arc;

use actix_web::{http::StatusCode, test};
use arcadia_storage::{
    connection_pool::ConnectionPool,
    models::{
        top::{TopArtist, TopTitleGroup},
        user::LoginResponse,
    },
};
use serde::de::DeserializeOwned;
use sqlx::PgPool;

use crate::common::{
    TestUser, auth_header, call_and_read_body_json_with_status, create_test_app_and_login,
};

async fn get_top<Item: DeserializeOwned>(
    service: &impl actix_web::dev::Service<
        actix_http::Request,
        Response = actix_web::dev::ServiceResponse,
        Error = actix_web::Error,
    >,
    path_and_query: &str,
    user: &LoginResponse,
) -> Vec<Item> {
    let request = test::TestRequest::get()
        .uri(path_and_query)
        .insert_header(auth_header(&user.token))
        .to_request();
    call_and_read_body_json_with_status(service, request, StatusCode::OK).await
}

/// The id and the snatches of the title groups of the top, in order
async fn get_top_title_groups(
    service: &impl actix_web::dev::Service<
        actix_http::Request,
        Response = actix_web::dev::ServiceResponse,
        Error = actix_web::Error,
    >,
    path_and_query: &str,
    user: &LoginResponse,
) -> Vec<(i32, i64)> {
    get_top::<TopTitleGroup>(service, &format!("/api/torrents/top{path_and_query}"), user)
        .await
        .iter()
        .map(|top_title_group| (top_title_group.title_group.id, top_title_group.snatches))
        .collect()
}

#[sqlx::test(fixtures("with_test_users", "with_test_torrent_stats", "with_test_top"))]
async fn test_top_title_groups_of_default_periods(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    for (query, expected_top) in [
        ("?period=last_day&tag_match_mode=any", vec![(10, 2)]),
        (
            "?period=last_week&tag_match_mode=any",
            vec![(10, 2), (11, 1)],
        ),
        (
            "?period=last_week&tag_match_mode=any&tags[]=live",
            vec![(11, 1)],
        ),
        // the snatches of the deleted torrent are not counted
        (
            "?period=all_time&tag_match_mode=any",
            vec![(11, 9), (10, 7)],
        ),
        (
            "?period=all_time&tag_match_mode=any&tags[]=drama&tags[]=live",
            vec![(11, 9), (10, 7)],
        ),
        (
            "?period=all_time&tag_match_mode=all&tags[]=drama&tags[]=live&tags[]=live",
            vec![(11, 9)],
        ),
        // an unknown tag matches nothing
        (
            "?period=all_time&tag_match_mode=all&tags[]=drama&tags[]=unknown",
            vec![],
        ),
        // the tops filtered by tags didn't replace the cached one
        (
            "?period=all_time&tag_match_mode=any",
            vec![(11, 9), (10, 7)],
        ),
    ] {
        assert_eq!(
            get_top_title_groups(&service, query, &user).await,
            expected_top,
            "{query}"
        );
    }
}

#[sqlx::test(fixtures("with_test_users", "with_test_torrent_stats", "with_test_top"))]
async fn test_top_title_groups_of_custom_period(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    for (query, expected_top) in [
        (
            "?from=2025-01-01&to=2025-01-31&tag_match_mode=any",
            vec![(10, 1)],
        ),
        // the last day is part of the period
        (
            "?from=2025-01-01&to=2025-02-12&tag_match_mode=any",
            vec![(11, 2), (10, 1)],
        ),
        (
            "?from=2025-02-11&to=2025-02-11&tag_match_mode=any",
            vec![(11, 1)],
        ),
        (
            "?from=2025-01-01&to=2025-02-12&tag_match_mode=any&tags[]=live",
            vec![(11, 2)],
        ),
    ] {
        let path_and_query = format!("/custom-period{query}");
        assert_eq!(
            get_top_title_groups(&service, &path_and_query, &user).await,
            expected_top,
            "{query}"
        );
    }

    for invalid_period in [
        "from=2025-02-01&to=2025-01-01",
        "from=2025-01-01&to=%2B262142-12-31",
    ] {
        let request = test::TestRequest::get()
            .uri(&format!(
                "/api/torrents/top/custom-period?{invalid_period}&tag_match_mode=any"
            ))
            .insert_header(auth_header(&user.token))
            .to_request();
        let response = test::call_service(&service, request).await;
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "{invalid_period}"
        );
    }
}

#[sqlx::test(fixtures("with_test_users", "with_test_torrent_stats", "with_test_top"))]
async fn test_top_title_groups_are_cached_without_the_deleted_ones(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;
    let query = "?period=last_week&tag_match_mode=any";

    assert_eq!(
        get_top_title_groups(&service, query, &user).await,
        vec![(10, 2), (11, 1)]
    );

    pool.merge_title_groups(10, 11).await.unwrap();

    // the snatches moved to the title group 11 are only counted once the cache expires
    assert_eq!(
        get_top_title_groups(&service, query, &user).await,
        vec![(11, 1)]
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_torrent_stats", "with_test_top"))]
async fn test_top_artists(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;

    // the artist 20 is affiliated to both title groups, the artist 21 only to the title group 11
    for (path_and_query, expected_top) in [
        ("?period=last_day&tag_match_mode=any", vec![(20, 2)]),
        (
            "?period=last_week&tag_match_mode=any",
            vec![(20, 3), (21, 1)],
        ),
        (
            "?period=all_time&tag_match_mode=any",
            vec![(20, 16), (21, 9)],
        ),
        // only the snatches of the title groups with the tag are counted
        (
            "?period=all_time&tag_match_mode=any&tags[]=live",
            vec![(20, 9), (21, 9)],
        ),
        (
            "/custom-period?from=2025-01-01&to=2025-02-12&tag_match_mode=any",
            vec![(20, 3), (21, 2)],
        ),
    ] {
        let top: Vec<TopArtist> = get_top(
            &service,
            &format!("/api/artists/top{path_and_query}"),
            &user,
        )
        .await;
        assert_eq!(
            top.iter()
                .map(|artist| (artist.id, artist.snatches))
                .collect::<Vec<_>>(),
            expected_top,
            "{path_and_query}"
        );
    }

    pool.delete_artist(20).await.unwrap();

    // cached, without the deleted artist
    let top: Vec<TopArtist> = get_top(
        &service,
        "/api/artists/top?period=last_week&tag_match_mode=any",
        &user,
    )
    .await;
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].name, "Top Artist B");
    assert_eq!(top[0].picture.as_deref(), Some("https://example.com/b.jpg"));
}
