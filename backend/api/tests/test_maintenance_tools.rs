use crate::common::{
    TestUser, authenticated_request, build_test_torrent_upload_request, call_and_read_body_json,
    create_test_app_with_config, login_as, spawn_http_server, website,
};
use actix_http::Request;
use actix_web::{
    Error,
    dev::{Service, ServiceResponse},
    http::{Method, StatusCode},
    test::{call_service, read_body},
};
use arcadia_api::config::{Config, ExternalSourcePlugin};
use arcadia_storage::{
    connection_pool::ConnectionPool,
    models::{title_group::ContentType, user::UserPermission},
};
use bip_metainfo::Metainfo;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::{collections::BTreeMap, sync::Arc, time::Duration};

const USER_ID: i32 = 100;

/// An app with the given configuration, and the token of a user that can use the maintenance tools.
async fn app_of_maintainer(
    pool: &PgPool,
    config: Config,
) -> (
    impl Service<Request, Response = ServiceResponse, Error = Error> + use<>,
    String,
) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool.clone()));
    pool.update_user_permissions(
        USER_ID,
        &[
            UserPermission::UseMaintenanceTools,
            UserPermission::DownloadTorrent,
            UserPermission::UploadTorrent,
        ],
    )
    .await
    .unwrap();
    let service = create_test_app_with_config(pool, config).await;
    let user = login_as(&service, TestUser::Standard).await;
    (service, user.token)
}

fn run_tool(tool: &str, token: &str, body: Option<Value>) -> Request {
    let uri = format!("/api/maintenance-tools/{tool}");
    authenticated_request(Method::POST, &uri, token, body)
}

fn config_with_source_tag(source_tag: Option<&str>) -> Config {
    let mut config = Config::load();
    config.tracker.torrent_source_tag = source_tag.map(str::to_owned);
    config
}

/// Adds 110 torrents (ids 1001 to 1110) to torrent 1, more than a batch of the rehash. Their
/// info dictionaries only differ by the name of the file.
async fn replace_torrents_with_many_unhashed_ones(pool: &PgPool) {
    sqlx::raw_sql(
        r#"
        DELETE FROM torrents WHERE id = 2;
        INSERT INTO torrents (id, edition_group_id, created_by_id, info_hash, info_dict, release_name,
            release_group, description, file_amount_per_type, uploaded_as_anonymous, file_list,
            mediainfo, trumpable, staff_checked, container, size)
        SELECT 1000 + n, edition_group_id, created_by_id, decode(lpad(to_hex(n), 40, '0'), 'hex'),
            overlay(info_dict PLACING convert_to(lpad(n::text, 8, '0'), 'UTF8')
                FROM position('test.txt'::bytea IN info_dict)),
            release_name, release_group, description, file_amount_per_type, uploaded_as_anonymous,
            file_list, mediainfo, trumpable, staff_checked, container, size
        FROM torrents, generate_series(1, 110) AS n
        WHERE id = 1;
        SELECT setval('torrents_id_seq', 2000);
        "#,
    )
    .execute(pool)
    .await
    .unwrap();
}

async fn info_hashes(pool: &PgPool) -> Vec<(i32, Vec<u8>)> {
    sqlx::query_as("SELECT id, info_hash FROM torrents ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_rehashed_torrents_have_the_hash_of_the_downloaded_file(pool: PgPool) {
    replace_torrents_with_many_unhashed_ones(&pool).await;

    let (service, token) = app_of_maintainer(&pool, config_with_source_tag(Some("Arcadia"))).await;
    let request = build_test_torrent_upload_request(&token, "GROUP").await;
    let response = call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::CREATED);

    // the uploaded torrent already has the hash of the first tag
    for (source_tag, updated_torrents_amount) in
        [(Some("Arcadia"), 111), (Some("Other"), 112), (None, 112)]
    {
        let (service, token) = app_of_maintainer(&pool, config_with_source_tag(source_tag)).await;
        for expected_amount in [updated_torrents_amount, 0] {
            let request = run_tool("rehash-torrents", &token, None);
            let response: Value = call_and_read_body_json(&service, request).await;
            assert_eq!(response["updated_torrents_amount"], expected_amount);
        }

        for (id, info_hash) in info_hashes(&pool).await {
            let uri = format!("/api/torrents?id={id}");
            let request = authenticated_request(Method::GET, &uri, &token, None);
            let file = read_body(call_service(&service, request).await).await;
            let downloaded_info_hash = Metainfo::from_bytes(&file).unwrap().info().info_hash();
            assert_eq!(info_hash, downloaded_info_hash.as_ref(), "torrent {id}");

            let contains = |text: &[u8]| file.windows(text.len()).any(|window| window == text);
            assert!(contains(b"7:privatei1e"));
            assert_eq!(contains(b"6:source"), source_tag.is_some());
            if let Some(tag) = source_tag {
                assert!(contains(format!("6:source{}:{tag}", tag.len()).as_bytes()));
            }
        }
    }
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_rehash_changes_nothing_when_a_torrent_can_not_be_parsed(pool: PgPool) {
    replace_torrents_with_many_unhashed_ones(&pool).await;
    sqlx::query("UPDATE torrents SET info_dict = 'de' WHERE id = 1110")
        .execute(&pool)
        .await
        .unwrap();
    let info_hashes_before = info_hashes(&pool).await;

    let (service, token) = app_of_maintainer(&pool, config_with_source_tag(Some("Arcadia"))).await;
    let response = call_service(&service, run_tool("rehash-torrents", &token, None)).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(info_hashes(&pool).await, info_hashes_before);
}

// Title groups 1 and 2 have a torrent, 3 and 4 only have deleted torrents
#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_deletable_title_group"
))]
async fn test_empty_title_groups_are_listed_and_deleted_within_the_given_dates(pool: PgPool) {
    sqlx::query("UPDATE title_groups SET created_at = '2020-01-01T00:00:00Z' WHERE id = 4")
        .execute(&pool)
        .await
        .unwrap();
    let (service, token) = app_of_maintainer(&pool, Config::load()).await;

    for (query, amount, ids) in [
        ("", 2, vec![4, 3]),
        ("?created_after=2024-01-01T00:00:00Z", 1, vec![3]),
        ("?created_before=2024-01-01T00:00:00Z", 1, vec![4]),
        ("?count_only=true", 2, vec![]),
        (
            "?count_only=true&created_after=2024-01-01T00:00:00Z",
            1,
            vec![],
        ),
    ] {
        let uri = format!("/api/maintenance-tools/empty-title-groups{query}");
        let request = authenticated_request(Method::GET, &uri, &token, None);
        let response: Value = call_and_read_body_json(&service, request).await;
        assert_eq!(response["amount"], amount, "{query}");
        let listed_ids: Vec<&Value> = response["title_groups"]
            .as_array()
            .unwrap()
            .iter()
            .map(|title_group| &title_group["id"])
            .collect();
        assert_eq!(listed_ids, ids, "{query}");
    }

    for (body, deleted_amount, remaining_ids) in [
        // not empty
        (json!({ "title_group_ids": [1] }), 0, vec![1, 2, 3, 4]),
        (
            json!({ "title_group_ids": [3], "created_before": "2024-01-01T00:00:00Z" }),
            0,
            vec![1, 2, 3, 4],
        ),
        (
            json!({ "created_after": "2024-01-01T00:00:00Z" }),
            1,
            vec![1, 2, 4],
        ),
        (json!({}), 1, vec![1, 2]),
    ] {
        let request = run_tool("delete-empty-title-groups", &token, Some(body.clone()));
        let response: Value = call_and_read_body_json(&service, request).await;
        assert_eq!(
            response["deleted_title_groups_amount"], deleted_amount,
            "{body}"
        );
        let ids: Vec<i32> = sqlx::query_scalar("SELECT id FROM title_groups ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
        assert_eq!(ids, remaining_ids, "{body}");
    }
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_artist",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_affiliated_artist",
    "with_artist_peer_stats",
    "with_test_peers",
    "with_deletable_title_group",
    "with_test_title_group_ratings",
    "with_test_title_group_comments",
    "with_test_torrent_request",
    "with_test_collage",
    "with_test_invitations",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_post"
))]
async fn test_recompute_cached_amounts_restores_every_drifted_amount(pool: PgPool) {
    sqlx::raw_sql(
        r#"
        INSERT INTO title_group_ratings (title_group_id, user_id, rating) VALUES (1, 101, 50);
        INSERT INTO forum_posts (forum_thread_id, content, created_by_id)
        VALUES (100, 'first answer', 101), (100, 'second answer', 101);
        INSERT INTO torrent_request_comments (torrent_request_id, created_by_id, content)
        VALUES (1, 100, 'first'), (1, 100, 'second');
        -- voting twice on a request counts once
        INSERT INTO torrent_request_votes (torrent_request_id, created_by_id) VALUES (1, 100), (1, 100);
        UPDATE torrent_requests SET filled_by_user_id = 101, filled_by_torrent_id = 1, filled_at = NOW();

        UPDATE users SET title_groups = 77, edition_groups = 77, torrents = 77, forum_posts = 77,
            forum_threads = 77, title_group_comments = 77, title_group_ratings = 77,
            request_comments = 77, requests_voted = 77, requests_filled = 77, collages_started = 77,
            invited = 77;
        UPDATE artists SET title_groups_amount = 77, edition_groups_amount = 77, torrents_amount = 77,
            seeders_amount = 77, leechers_amount = 77, snatches_amount = 77, total_size = 77;
        UPDATE title_groups SET user_rating_average = 77, user_rating_count = 77;
        UPDATE torrents SET seeders = 77, leechers = 77;
        UPDATE forum_threads SET posts_amount = 77;
        UPDATE forum_sub_categories SET threads_amount = 77, posts_amount = 77;
        "#,
    )
    .execute(&pool)
    .await
    .unwrap();

    let (service, token) = app_of_maintainer(&pool, Config::load()).await;
    let request = run_tool("recompute-cached-amounts", &token, None);
    assert_eq!(
        call_service(&service, request).await.status(),
        StatusCode::OK
    );

    let amounts_by_id = async |query: &'static str| -> Vec<(i64, Vec<i64>)> {
        sqlx::query_as(query).fetch_all(&pool).await.unwrap()
    };

    // the deleted torrents still count for their uploader
    assert_eq!(
        amounts_by_id(
            "SELECT id::BIGINT, ARRAY[title_groups, edition_groups, torrents, forum_posts,
                 forum_threads, title_group_comments, title_group_ratings, request_comments,
                 requests_voted, requests_filled, collages_started, invited]::BIGINT[]
             FROM users WHERE id IN (1, 100, 101, 102, 191) ORDER BY id"
        )
        .await,
        [
            (1, vec![2, 2, 3, 1, 1, 5, 0, 0, 0, 0, 0, 0]),
            (100, vec![2, 3, 4, 4, 4, 0, 2, 2, 1, 0, 2, 0]),
            (101, vec![0, 0, 0, 2, 0, 0, 1, 0, 0, 1, 3, 0]),
            (102, vec![0; 12]),
            (191, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]),
        ]
    );
    // artist 1 has torrent 1 and the deleted torrent 100, artist 2 only has deleted torrents
    assert_eq!(
        amounts_by_id(
            "SELECT id, ARRAY[title_groups_amount, edition_groups_amount, torrents_amount,
                 seeders_amount, leechers_amount, snatches_amount, total_size]::BIGINT[]
             FROM artists ORDER BY id"
        )
        .await,
        [
            (1, vec![1, 1, 1, 2, 1, 7, 701714089]),
            (2, vec![1, 2, 0, 0, 0, 0, 0]),
        ]
    );
    assert_eq!(
        amounts_by_id(
            "SELECT id::BIGINT, ARRAY[seeders, leechers] FROM torrents WHERE id IN (1, 2) ORDER BY id"
        )
        .await,
        [(1, vec![2, 1]), (2, vec![0, 0])]
    );
    assert_eq!(
        amounts_by_id(
            "SELECT id, ARRAY[posts_amount] FROM forum_threads WHERE id >= 100 ORDER BY id"
        )
        .await,
        [
            (100, vec![3]),
            (101, vec![1]),
            (102, vec![1]),
            (103, vec![1])
        ]
    );
    assert_eq!(
        amounts_by_id(
            "SELECT id::BIGINT, ARRAY[threads_amount, posts_amount]
             FROM forum_sub_categories WHERE id >= 100 ORDER BY id"
        )
        .await,
        [(100, vec![3, 5]), (101, vec![1, 1])]
    );
    let ratings: Vec<(i32, Option<f32>, i32)> = sqlx::query_as(
        "SELECT id, user_rating_average, user_rating_count FROM title_groups ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        ratings,
        [
            (1, Some(65.0), 2),
            (2, Some(40.0), 1),
            (3, None, 0),
            (4, None, 0)
        ]
    );
}

fn config_with_ip_check_provider(url: &str) -> Config {
    let mut config = Config::load();
    config.api.ip_check_providers = serde_json::from_value(json!({
        "example": {
            "priority": 1,
            "url": format!("{url}/{{ip}}"),
            "fields": { "city": "city", "is_vpn": "vpn" }
        }
    }))
    .unwrap();
    config
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_only_the_missing_checks_of_public_registration_ips_are_done(pool: PgPool) {
    // every other user registered from a private ip
    sqlx::raw_sql(
        "UPDATE users SET registered_from_ip = '8.8.8.8' WHERE id = 100;
         UPDATE users SET registered_from_ip = '1.1.1.1' WHERE id = 101;
         UPDATE users SET registered_from_ip = '9.9.9.9', registration_ip_check_provider = 'former',
             registration_ip_city = 'Paris' WHERE id = 102;",
    )
    .execute(&pool)
    .await
    .unwrap();
    let checks = async || -> Vec<(i32, String, Option<String>, Option<bool>)> {
        sqlx::query_as(
            "SELECT id, registration_ip_check_provider, registration_ip_city, registration_ip_is_vpn
             FROM users WHERE registration_ip_check_provider IS NOT NULL ORDER BY id",
        )
        .fetch_all(&pool)
        .await
        .unwrap()
    };
    let former_check = (102, "former".to_owned(), Some("Paris".to_owned()), None);

    let (failing_url, _) = spawn_http_server("500 Internal Server Error", "{}".to_owned());
    let (service, token) =
        app_of_maintainer(&pool, config_with_ip_check_provider(&failing_url)).await;
    let request = run_tool("check-missing-registration-ips", &token, None);
    assert_eq!(
        call_service(&service, request).await.status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(checks().await, std::slice::from_ref(&former_check));

    let answer = json!({ "city": "Berlin", "vpn": true }).to_string();
    let (url, requests) = spawn_http_server("200 OK", answer);
    let (service, token) = app_of_maintainer(&pool, config_with_ip_check_provider(&url)).await;
    for expected_amount in [2, 0] {
        let request = run_tool("check-missing-registration-ips", &token, None);
        let response: Value = call_and_read_body_json(&service, request).await;
        assert_eq!(response["checked_users_amount"], expected_amount);
    }
    let new_check = |id| {
        (
            id,
            "example".to_owned(),
            Some("Berlin".to_owned()),
            Some(true),
        )
    };
    assert_eq!(
        checks().await,
        [new_check(100), new_check(101), former_check]
    );
    let requested_paths: Vec<String> = requests
        .try_iter()
        .map(|request| request.split(' ').nth(1).unwrap().to_owned())
        .collect();
    assert_eq!(requested_paths, ["/8.8.8.8", "/1.1.1.1"]);
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_missing_public_ratings_are_created_then_fetched_in_the_background(pool: PgPool) {
    let answer = json!({ "status": "rated", "rating": 8.2, "votes": 1234 }).to_string();
    let (plugin_url, _requests) = spawn_http_server("200 OK", answer);
    let mut discogs = website(vec![ContentType::Music]);
    discogs.domain = "discogs.com".to_owned();
    discogs.rating_scale = Some("/ 10".to_owned());
    let mut config = Config::load();
    config.scrapers = vec![ExternalSourcePlugin {
        id: "example".to_owned(),
        placeholder: String::new(),
        sources: BTreeMap::from([("discogs".to_owned(), discogs)]),
        title_url: format!("{plugin_url}/scrape"),
        ratings_url: Some(format!("{plugin_url}/ratings")),
        timeout_seconds: 30,
    }];
    let (service, token) = app_of_maintainer(&pool, config).await;

    // the only link of the two title groups on a website the plugin collects the ratings of
    for expected_amount in [1, 0] {
        let request = run_tool("fetch-missing-public-ratings", &token, None);
        let response: Value = call_and_read_body_json(&service, request).await;
        assert_eq!(response["created_ratings_amount"], expected_amount);
    }

    let mut ratings: Vec<(String, Option<f64>, Option<i64>)> = Vec::new();
    for _ in 0..100 {
        ratings = sqlx::query_as("SELECT external_link, rating, votes FROM public_ratings")
            .fetch_all(&pool)
            .await
            .unwrap();
        if ratings.iter().all(|(_, rating, _)| rating.is_some()) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let link = "https://www.discogs.com/master/1154826-The-Beatles-Love-Me-Do".to_owned();
    assert_eq!(ratings, [(link, Some(8.2), Some(1234))]);
}
