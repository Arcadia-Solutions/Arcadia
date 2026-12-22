use crate::common::{
    FakeTracker, TestUser, TrackerRequest, authenticated_request, create_test_app_and_login,
    pool_with_fake_tracker, pool_with_tracker_url,
};
use actix_web::{
    http::{Method, StatusCode},
    test::call_service,
};
use arcadia_periodic_tasks::periodic_tasks::inactive_users::ban_inactive_users;
use arcadia_storage::services::token_invalidation_service::TokenInvalidations;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;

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
        let request = authenticated_request(
            Method::POST,
            "/api/users/warn",
            &staff.token,
            warning(100, ban),
        );
        let response = call_service(&service, request).await;
        assert_eq!(response.status(), StatusCode::CREATED);
        assert_eq!(tracker.take_requests(), expected_requests);
    }
    assert!(pool.is_user_banned(100).await.unwrap());
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_ban_succeeds_when_the_tracker_is_unreachable(pool: PgPool) {
    // nothing listens on the port once the listener is dropped
    let address = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let pool = pool_with_tracker_url(pool, &format!("http://{address}"));
    let (service, staff) = create_test_app_and_login(pool.clone(), TestUser::WarnBanUser).await;

    let request = authenticated_request(
        Method::POST,
        "/api/users/warn",
        &staff.token,
        warning(100, true),
    );
    let response = call_service(&service, request).await;

    assert_eq!(response.status(), StatusCode::CREATED);
    assert!(pool.is_user_banned(100).await.unwrap());
    assert_eq!(pool.find_user_warnings(100).await.unwrap().len(), 1);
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

    for (method, uri, body, status) in [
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
        let request = authenticated_request(method, uri, &staff.token, body);
        assert_eq!(call_service(&service, request).await.status(), status);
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
        [banned_user_deletion(200), banned_user_deletion(201),]
    );

    // everyone eligible is already banned
    ban_inactive_users(pool, token_invalidations).await.unwrap();
    assert_eq!(tracker.take_requests(), []);
}
