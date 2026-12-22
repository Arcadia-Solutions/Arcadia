use crate::common::{
    FakeTracker, TestUser, TrackerRequest, authenticated_request,
    build_test_torrent_upload_request, create_test_app, create_test_app_and_login,
    create_test_app_with_config, login_as, pool_with_fake_tracker, pool_with_tracker_url,
    read_body_json_data, spawn_http_server,
};
use actix_http::Request;
use actix_web::{
    Error,
    dev::{Service, ServiceResponse},
    http::{Method, StatusCode},
    test::{TestRequest, call_service},
};
use arcadia_api::{Arcadia, config::Config, services::demo_service::reset_demo};
use arcadia_periodic_tasks::periodic_tasks::{
    inactive_users::ban_inactive_users, user_classes::process_user_class_changes,
};
use arcadia_shared::tracker::models::{
    env::{ArcadiaSettingsForTracker, SnatchedTorrentBonusPointsTransferredTo},
    torrent::{APIInsertTorrent, APIUpdateTorrentFactors, InfoHash},
    user::{APIInsertUser, APIUpdateUserMaxSnatchesPerDay},
};
use arcadia_storage::{
    models::user::UserPermission, services::token_invalidation_service::TokenInvalidations,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;

/// The method and path of the requests received since the previous call, with their body parsed
/// into the struct the tracker's handler expects.
fn take_payloads<T: DeserializeOwned>(tracker: &FakeTracker) -> Vec<(String, T)> {
    tracker
        .take_requests()
        .into_iter()
        .map(|request| {
            assert_eq!(request.api_key.as_deref(), Some(FakeTracker::API_KEY));
            (
                format!("{} {}", request.method, request.path),
                serde_json::from_value(request.body).expect("body accepted by the tracker"),
            )
        })
        .collect()
}

async fn call_status<S>(
    service: &S,
    method: Method,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> StatusCode
where
    S: Service<Request, Response = ServiceResponse, Error = Error>,
{
    call_service(service, authenticated_request(method, uri, token, body))
        .await
        .status()
}

/// Nothing listens on this privileged port.
const UNREACHABLE_URL: &str = "http://127.0.0.1:1";

fn tracker_request(method: &str, path: &str, body: Value) -> TrackerRequest {
    TrackerRequest {
        method: method.to_owned(),
        path: path.to_owned(),
        api_key: Some(FakeTracker::API_KEY.to_owned()),
        body,
    }
}

fn banned_user_deletion(user_id: i32) -> TrackerRequest {
    let path = format!("/api/users/{user_id}");
    tracker_request("DELETE", &path, json!({ "reason": "banned" }))
}

fn warning(user_id: i32, ban: bool) -> Option<Value> {
    Some(json!({ "user_id": user_id, "expires_at": null, "reason": "cheating", "ban": ban }))
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_only_a_warning_with_ban_removes_the_user_from_the_tracker(pool: PgPool) {
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let (service, staff) = create_test_app_and_login(pool.clone(), TestUser::WarnBanUser).await;

    // the third warning bans an already banned user, the last one leaves them banned
    for (ban, expected_requests) in [
        (false, vec![]),
        (true, vec![banned_user_deletion(100)]),
        (true, vec![banned_user_deletion(100)]),
        (false, vec![]),
    ] {
        let body = warning(100, ban);
        let status = call_status(
            &service,
            Method::POST,
            "/api/users/warn",
            &staff.token,
            body,
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(tracker.take_requests(), expected_requests);
    }
    assert!(pool.is_user_banned(100).await.unwrap());
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_unban_inserts_the_user_back_in_the_tracker(pool: PgPool) {
    sqlx::query("UPDATE users SET max_snatches_per_day = 7 WHERE id = 100")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE users SET permissions = '{warn_user,ban_user,remove_user_warning}' WHERE id = 126",
    )
    .execute(&pool)
    .await
    .unwrap();
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let (service, staff) = create_test_app_and_login(pool.clone(), TestUser::WarnBanUser).await;

    for (method, uri, body, expected_status) in [
        (
            Method::POST,
            "/api/users/warn",
            warning(100, true),
            StatusCode::CREATED,
        ),
        (
            Method::DELETE,
            "/api/users/100/warnings",
            None,
            StatusCode::OK,
        ),
    ] {
        let status = call_status(&service, method, uri, &staff.token, body).await;
        assert_eq!(status, expected_status);
    }

    assert!(!pool.is_user_banned(100).await.unwrap());
    let passkey = pool.find_user_with_id(100).await.unwrap().passkey;
    assert_eq!(
        tracker.take_requests(),
        [
            banned_user_deletion(100),
            tracker_request(
                "PUT",
                "/api/users",
                json!({ "id": 100, "passkey": passkey, "max_snatches_per_day": 7 })
            ),
        ]
    );
}

#[sqlx::test(fixtures("with_inactive_users"))]
async fn test_inactivity_bans_remove_each_banned_user_from_the_tracker(pool: PgPool) {
    // makes a second user eligible, 202 (immune) and 203 (already banned) still are not
    sqlx::query("UPDATE users SET last_seen = NOW() - INTERVAL '181 days' WHERE id = 201")
        .execute(&pool)
        .await
        .unwrap();
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let mut settings = pool.get_arcadia_settings().await.unwrap();
    settings.inactive_user_ban_after_days = Some(180);
    pool.update_arcadia_settings(&settings).await.unwrap();
    let token_invalidations = Arc::new(TokenInvalidations::load(Arc::clone(&pool)).await.unwrap());

    ban_inactive_users(Arc::clone(&pool), Arc::clone(&token_invalidations))
        .await
        .unwrap();

    let mut requests = tracker.take_requests();
    requests.sort_by(|a, b| a.path.cmp(&b.path));
    assert_eq!(
        requests,
        [banned_user_deletion(200), banned_user_deletion(201)]
    );

    // everyone eligible is already banned
    ban_inactive_users(pool, token_invalidations).await.unwrap();
    assert_eq!(tracker.take_requests(), []);
}

#[sqlx::test(fixtures("with_expired_warnings"))]
async fn test_expired_bans_insert_only_the_unbanned_users_back(pool: PgPool) {
    sqlx::query("UPDATE users SET max_snatches_per_day = 4 WHERE id = 303")
        .execute(&pool)
        .await
        .unwrap();
    let (pool, tracker) = pool_with_fake_tracker(pool);

    // 300 was only warned, and 304 still has an active ban
    pool.clear_expired_warnings().await.unwrap();
    assert_eq!(
        take_payloads::<APIInsertUser>(&tracker),
        [(
            "PUT /api/users".to_owned(),
            APIInsertUser {
                id: 303,
                passkey: "d2037c66dd3e13044e0d2f9b891c3a03".parse().unwrap(),
                max_snatches_per_day: Some(4),
            }
        )]
    );

    pool.clear_expired_warnings().await.unwrap();
    assert_eq!(tracker.take_requests(), []);
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group", "with_test_edition_group"))]
async fn test_upload_inserts_the_torrent_in_the_tracker(pool: PgPool) {
    // different factors, so that swapping them does not go unnoticed
    sqlx::query(
        "ALTER TABLE torrents ALTER upload_factor SET DEFAULT 150, ALTER download_factor SET DEFAULT 50",
    )
    .execute(&pool)
    .await
    .unwrap();
    let (connection_pool, tracker) = pool_with_fake_tracker(pool.clone());
    let (service, user) = create_test_app_and_login(connection_pool, TestUser::Standard).await;
    let not_uploader = login_as(&service, TestUser::WarnBanUser).await;

    let request = build_test_torrent_upload_request(&not_uploader.token, "TESTGROUP").await;
    let response = call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(tracker.take_requests(), []);

    let request = build_test_torrent_upload_request(&user.token, "TESTGROUP").await;
    let response = call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let (id, info_hash): (i32, Vec<u8>) = sqlx::query_as("SELECT id, info_hash FROM torrents")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        take_payloads::<APIInsertTorrent>(&tracker),
        [(
            "PUT /api/torrents".to_owned(),
            APIInsertTorrent {
                id: id as u32,
                info_hash: InfoHash(info_hash.try_into().unwrap()),
                is_deleted: false,
                seeders: 0,
                leechers: 0,
                times_completed: 0,
                download_factor: 50,
                upload_factor: 150,
            }
        )]
    );

    // the same file was already uploaded, a deleted torrent still counts
    for is_deleted in [false, true] {
        sqlx::query("UPDATE torrents SET deleted_at = CASE WHEN $1 THEN NOW() END")
            .bind(is_deleted)
            .execute(&pool)
            .await
            .unwrap();
        let request = build_test_torrent_upload_request(&user.token, "TESTGROUP").await;
        let response = call_service(&service, request).await;
        assert_eq!(response.status(), StatusCode::CONFLICT, "{is_deleted}");
        assert_eq!(tracker.take_requests(), [], "{is_deleted}");
    }
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_torrents_of_basic_user",
    "with_test_torrent_of_basic_user_uploaded_two_days_ago"
))]
async fn test_only_an_accepted_deletion_reaches_the_tracker(pool: PgPool) {
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    // 1 was uploaded by someone else, 900 more than a day ago and 901 just now
    for (id, status, expected_requests) in [
        (1, StatusCode::FORBIDDEN, vec![]),
        (900, StatusCode::FORBIDDEN, vec![]),
        (
            901,
            StatusCode::OK,
            vec![tracker_request("DELETE", "/api/torrents/901", Value::Null)],
        ),
    ] {
        let body = json!({ "id": id, "deletion_reason": "duplicate" });
        assert_eq!(
            call_status(
                &service,
                Method::DELETE,
                "/api/torrents",
                &user.token,
                Some(body)
            )
            .await,
            status,
            "torrent {id}"
        );
        assert_eq!(tracker.take_requests(), expected_requests, "torrent {id}");
    }
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_only_an_accepted_factors_edit_reaches_the_tracker(pool: PgPool) {
    sqlx::query("UPDATE torrents SET deleted_at = NOW() WHERE id = 1")
        .execute(&pool)
        .await
        .unwrap();
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let (service, staff) =
        create_test_app_and_login(pool, TestUser::EditTorrentUpDownFactors).await;
    let user = login_as(&service, TestUser::Standard).await;
    let uri = "/api/torrents/up-down-factors";
    let body = Some(json!({ "torrent_id": 2, "upload_factor": 300, "download_factor": 0 }));

    let status = call_status(&service, Method::PUT, uri, &user.token, body.clone()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(tracker.take_requests(), []);

    // torrent 1 is deleted
    for id in [1, 999] {
        let body = Some(json!({ "torrent_id": id, "upload_factor": 300, "download_factor": 0 }));
        let status = call_status(&service, Method::PUT, uri, &staff.token, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "torrent {id}");
        assert_eq!(tracker.take_requests(), [], "torrent {id}");
    }

    let status = call_status(&service, Method::PUT, uri, &staff.token, body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        take_payloads::<APIUpdateTorrentFactors>(&tracker),
        [(
            "PUT /api/torrents/2/up-down-factors".to_owned(),
            APIUpdateTorrentFactors {
                upload_factor: 300,
                download_factor: 0,
            }
        )]
    );
}

#[sqlx::test]
async fn test_registration_inserts_the_user_in_the_tracker(pool: PgPool) {
    sqlx::query("UPDATE user_classes SET max_snatches_per_day = 12 WHERE name = 'newbie'")
        .execute(&pool)
        .await
        .unwrap();
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let service = create_test_app(pool.clone()).await;
    let register = || {
        TestRequest::post()
            .peer_addr("10.10.4.88:6881".parse().unwrap())
            .uri("/api/auth/register")
            .set_json(json!({
                "username": "newcomer",
                "password": "TestPassword123",
                "password_verify": "TestPassword123",
                "email": "newcomer@testdomain.com",
            }))
            .to_request()
    };

    let response = call_service(&service, register()).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let registered: Value = read_body_json_data(response).await;
    let user = pool.find_user_by_username("newcomer").await.unwrap();
    assert_eq!(registered["id"], user.id);
    assert_eq!(
        take_payloads::<APIInsertUser>(&tracker),
        [(
            "PUT /api/users".to_owned(),
            APIInsertUser {
                id: user.id as u32,
                passkey: user.passkey.parse().unwrap(),
                max_snatches_per_day: Some(12),
            }
        )]
    );

    // the username is taken
    let response = call_service(&service, register()).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(tracker.take_requests(), []);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_passkey_reset_sends_the_new_passkey_unless_the_user_is_banned(pool: PgPool) {
    sqlx::query("UPDATE users SET max_snatches_per_day = 7 WHERE id = 100")
        .execute(&pool)
        .await
        .unwrap();
    let (connection_pool, tracker) = pool_with_fake_tracker(pool.clone());
    let (service, user) =
        create_test_app_and_login(connection_pool.clone(), TestUser::Standard).await;
    let previous_passkey = connection_pool
        .find_user_with_id(100)
        .await
        .unwrap()
        .passkey;

    let uri = "/api/users/passkey";
    let status = call_status(&service, Method::PUT, uri, &user.token, None).await;
    assert_eq!(status, StatusCode::OK);
    let passkey = connection_pool
        .find_user_with_id(100)
        .await
        .unwrap()
        .passkey;
    assert_ne!(passkey, previous_passkey);
    assert_eq!(
        take_payloads::<APIInsertUser>(&tracker),
        [(
            "PUT /api/users".to_owned(),
            APIInsertUser {
                id: 100,
                passkey: passkey.parse().unwrap(),
                max_snatches_per_day: Some(7),
            }
        )]
    );

    // the token is not invalidated by a ban set directly in the database
    sqlx::query("UPDATE users SET banned = true WHERE id = 100")
        .execute(&pool)
        .await
        .unwrap();
    let status = call_status(&service, Method::PUT, uri, &user.token, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(tracker.take_requests(), []);
}

fn snatch_limit(id: u32, limit: Option<u32>) -> (String, APIUpdateUserMaxSnatchesPerDay) {
    (
        format!("PUT /api/users/{id}/max-snatches-per-day"),
        APIUpdateUserMaxSnatchesPerDay {
            id,
            max_snatches_per_day: limit,
        },
    )
}

#[sqlx::test(fixtures("with_test_users", "with_hierarchy_user_classes"))]
async fn test_user_class_change_sends_the_snatch_limit_of_the_new_class(pool: PgPool) {
    sqlx::query("UPDATE user_classes SET max_snatches_per_day = 9 WHERE name = 'advanced_class'")
        .execute(&pool)
        .await
        .unwrap();
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let (service, staff) = create_test_app_and_login(pool.clone(), TestUser::ChangeUserClass).await;
    let user = login_as(&service, TestUser::Standard).await;

    for (token, class_name, status, expected_payloads, stored_limit) in [
        (
            &user.token,
            "advanced_class",
            StatusCode::FORBIDDEN,
            vec![],
            None,
        ),
        (
            &staff.token,
            "unknown_class",
            StatusCode::NOT_FOUND,
            vec![],
            None,
        ),
        (
            &staff.token,
            "advanced_class",
            StatusCode::OK,
            vec![snatch_limit(1000, Some(9))],
            Some(9),
        ),
        // already in this class
        (
            &staff.token,
            "advanced_class",
            StatusCode::OK,
            vec![],
            Some(9),
        ),
        (
            &staff.token,
            "elite_class",
            StatusCode::OK,
            vec![snatch_limit(1000, None)],
            None,
        ),
    ] {
        let body = Some(json!({ "class_name": class_name }));
        assert_eq!(
            call_status(&service, Method::PUT, "/api/users/1000/class", token, body).await,
            status,
            "{class_name}"
        );
        assert_eq!(
            take_payloads::<APIUpdateUserMaxSnatchesPerDay>(&tracker),
            expected_payloads,
            "{class_name}"
        );
        let user = pool.find_user_with_id(1000).await.unwrap();
        assert_eq!(user.max_snatches_per_day, stored_limit, "{class_name}");
    }
}

#[sqlx::test(fixtures("with_test_users", "with_hierarchy_user_classes"))]
async fn test_user_class_deletion_sends_the_changed_snatch_limits(pool: PgPool) {
    sqlx::raw_sql(
        "UPDATE user_classes SET max_snatches_per_day = 9 WHERE name = 'advanced_class';
         UPDATE users SET max_snatches_per_day = 4 WHERE id = 1002;
         UPDATE users SET max_snatches_per_day = 9 WHERE id = 1003;",
    )
    .execute(&pool)
    .await
    .unwrap();
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let (service, staff) = create_test_app_and_login(pool, TestUser::DeleteUserClass).await;
    let uri = "/api/user-classes/basic_class";

    // 1003 already has the limit of the target class
    for (target, expected_status, expected_payloads) in [
        ("basic_class", StatusCode::BAD_REQUEST, vec![]),
        (
            "advanced_class",
            StatusCode::OK,
            vec![snatch_limit(1000, Some(9)), snatch_limit(1002, Some(9))],
        ),
    ] {
        let body = Some(json!({ "target_class_name": target }));
        let status = call_status(&service, Method::DELETE, uri, &staff.token, body).await;
        assert_eq!(status, expected_status, "{target}");
        let mut payloads = take_payloads::<APIUpdateUserMaxSnatchesPerDay>(&tracker);
        payloads.sort_by_key(|(_, payload)| payload.id);
        assert_eq!(payloads, expected_payloads, "{target}");
    }
}

#[sqlx::test(fixtures("with_test_users", "with_test_shop_balance", "with_buyable_promotion"))]
async fn test_bought_promotion_sends_the_snatch_limit_of_the_new_class(pool: PgPool) {
    sqlx::query("UPDATE user_classes SET max_snatches_per_day = 20 WHERE name = 'member'")
        .execute(&pool)
        .await
        .unwrap();
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    // there is no class above the bought one
    for (expected_status, expected_payloads) in [
        (StatusCode::OK, vec![snatch_limit(100, Some(20))]),
        (StatusCode::BAD_REQUEST, vec![]),
    ] {
        let uri = "/api/shop/buy-promotion";
        let status = call_status(&service, Method::POST, uri, &user.token, None).await;
        assert_eq!(status, expected_status);
        assert_eq!(
            take_payloads::<APIUpdateUserMaxSnatchesPerDay>(&tracker),
            expected_payloads
        );
    }
}

#[sqlx::test(fixtures("with_automatic_user_class_changes"))]
async fn test_automatic_class_changes_send_the_snatch_limit_of_the_changed_users(pool: PgPool) {
    sqlx::query(
        "UPDATE user_classes SET max_snatches_per_day = CASE name WHEN 'auto_newbie' THEN 3 ELSE 8 END
         WHERE name IN ('auto_newbie', 'auto_member')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let (pool, tracker) = pool_with_fake_tracker(pool);

    process_user_class_changes(pool).await.unwrap();

    // 2000 is promoted to auto_member and 2002 demoted to auto_newbie, the others keep their class
    let mut payloads = take_payloads::<APIUpdateUserMaxSnatchesPerDay>(&tracker);
    payloads.sort_by_key(|(_, payload)| payload.id);
    assert_eq!(
        payloads,
        [snatch_limit(2000, Some(8)), snatch_limit(2002, Some(3))]
    );
}

#[sqlx::test(fixtures("with_test_users", "with_hierarchy_user_classes"))]
async fn test_user_class_edit_sends_a_changed_snatch_limit_to_its_users_only(pool: PgPool) {
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let (service, staff) = create_test_app_and_login(pool.clone(), TestUser::EditUserClass).await;
    let user = login_as(&service, TestUser::Standard).await;
    let basic_class_users = [1000, 1002, 1003];
    let limits = |limit| basic_class_users.map(|id| snatch_limit(id, limit)).to_vec();

    for (token, limit, permissions, status, expected_payloads) in [
        (
            &user.token,
            Some(5),
            json!([]),
            StatusCode::FORBIDDEN,
            vec![],
        ),
        (
            &staff.token,
            Some(5),
            json!([]),
            StatusCode::OK,
            limits(Some(5)),
        ),
        (
            &staff.token,
            Some(5),
            json!(["edit_artist"]),
            StatusCode::OK,
            vec![],
        ),
        (
            &staff.token,
            None,
            json!(["edit_artist"]),
            StatusCode::OK,
            limits(None),
        ),
    ] {
        let class = pool.get_user_class_by_name("basic_class").await.unwrap();
        let mut body = serde_json::to_value(class).unwrap();
        body["max_snatches_per_day"] = json!(limit);
        body["new_permissions"] = permissions;
        let uri = "/api/user-classes/basic_class";
        assert_eq!(
            call_status(&service, Method::PUT, uri, token, Some(body)).await,
            status
        );
        let mut payloads = take_payloads::<APIUpdateUserMaxSnatchesPerDay>(&tracker);
        payloads.sort_by_key(|(_, payload)| payload.id);
        assert_eq!(payloads, expected_payloads);
    }
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_settings_update_sends_the_new_values(pool: PgPool) {
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let (service, staff) =
        create_test_app_and_login(pool.clone(), TestUser::EditArcadiaSettings).await;
    let user = login_as(&service, TestUser::Standard).await;
    let mut settings = pool.get_arcadia_settings().await.unwrap();
    settings.global_upload_factor = 200;
    settings.global_download_factor = 0;
    settings.global_snatch_bonus_points_cost_factor = 150;
    settings.global_snatch_bonus_points_reward_factor = 75;
    settings.snatched_torrent_bonus_points_transferred_to =
        Some(SnatchedTorrentBonusPointsTransferredTo::CurrentSeeders);
    settings.charge_bonus_points_on_resnatch = !settings.charge_bonus_points_on_resnatch;
    let charge_bonus_points_on_resnatch = settings.charge_bonus_points_on_resnatch;
    let uri = "/api/arcadia-settings";
    let body = Some(serde_json::to_value(settings).unwrap());

    let status = call_status(&service, Method::PUT, uri, &user.token, body.clone()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(tracker.take_requests(), []);

    let status = call_status(&service, Method::PUT, uri, &staff.token, body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        take_payloads::<ArcadiaSettingsForTracker>(&tracker),
        [(
            "PUT /api/settings".to_owned(),
            ArcadiaSettingsForTracker {
                global_upload_factor: 200,
                global_download_factor: 0,
                global_snatch_bonus_points_cost_factor: 150,
                global_snatch_bonus_points_reward_factor: 75,
                snatched_torrent_bonus_points_transferred_to: Some(
                    SnatchedTorrentBonusPointsTransferredTo::CurrentSeeders
                ),
                charge_bonus_points_on_resnatch,
            }
        )]
    );
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_demo_reset_reloads_the_tracker(pool: PgPool) {
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let settings = pool.get_arcadia_settings().await.unwrap();
    let arc = Arcadia::new(pool, Config::load(), settings).await.unwrap();

    reset_demo(
        &arc,
        include_str!("../../storage/migrations/fixtures/fixtures.sql"),
    )
    .await
    .unwrap();

    assert_eq!(
        tracker.take_requests(),
        [tracker_request("POST", "/api/reload", Value::Null)]
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group", "with_test_edition_group"))]
async fn test_rehash_reloads_the_info_hashes_of_the_tracker_when_some_changed(pool: PgPool) {
    let (pool, tracker) = pool_with_fake_tracker(pool);
    let permissions = [
        UserPermission::UseMaintenanceTools,
        UserPermission::UploadTorrent,
    ];
    pool.update_user_permissions(100, &permissions)
        .await
        .unwrap();
    let mut config = Config::load();
    config.tracker.torrent_source_tag = Some("Before".to_owned());
    let service = create_test_app_with_config(pool.clone(), config.clone()).await;
    let user = login_as(&service, TestUser::Standard).await;
    let request = build_test_torrent_upload_request(&user.token, "GROUP").await;
    let response = call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    tracker.take_requests();

    let reload = tracker_request("POST", "/api/reload/info-hashes", Value::Null);
    for (source_tag, expected_requests) in [("Before", vec![]), ("After", vec![reload])] {
        config.tracker.torrent_source_tag = Some(source_tag.to_owned());
        let service = create_test_app_with_config(pool.clone(), config.clone()).await;
        let user = login_as(&service, TestUser::Standard).await;
        let uri = "/api/maintenance-tools/rehash-torrents";
        let status = call_status(&service, Method::POST, uri, &user.token, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(tracker.take_requests(), expected_requests);
    }
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrents_of_basic_user"
))]
async fn test_actions_succeed_when_the_tracker_fails(pool: PgPool) {
    let (failing_url, _) = spawn_http_server("500 Internal Server Error", String::new());

    for (tracker_url, torrent_id, banned_user_id) in [
        (failing_url.as_str(), 900, 116),
        (UNREACHABLE_URL, 901, 120),
    ] {
        let pool = pool_with_tracker_url(pool.clone(), tracker_url);
        let (service, user) = create_test_app_and_login(pool.clone(), TestUser::Standard).await;
        let staff = login_as(&service, TestUser::WarnBanUser).await;
        let previous_passkey = pool.find_user_with_id(100).await.unwrap().passkey;

        for (token, method, uri, body, expected_status) in [
            (
                &user.token,
                Method::PUT,
                "/api/users/passkey",
                None,
                StatusCode::OK,
            ),
            (
                &staff.token,
                Method::POST,
                "/api/users/warn",
                warning(banned_user_id, true),
                StatusCode::CREATED,
            ),
            (
                &user.token,
                Method::DELETE,
                "/api/torrents",
                Some(json!({ "id": torrent_id, "deletion_reason": "duplicate" })),
                StatusCode::OK,
            ),
        ] {
            let status = call_status(&service, method, uri, token, body).await;
            assert_eq!(status, expected_status, "{uri} with {tracker_url}");
        }

        let passkey = pool.find_user_with_id(100).await.unwrap().passkey;
        assert_ne!(passkey, previous_passkey);
        assert!(pool.find_torrent(torrent_id).await.is_err());
        assert!(pool.is_user_banned(banned_user_id).await.unwrap());
        let warnings = pool.find_user_warnings(banned_user_id).await.unwrap();
        assert_eq!(warnings.len(), 1);
    }
}
