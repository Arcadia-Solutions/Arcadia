use crate::common::{TestUser, auth_header, create_test_app_and_login};
use actix_web::test::{TestRequest, call_service, read_body, read_body_json};
use arcadia_api::middlewares::side_effects::{SideEffect, side_effects_middleware};
use arcadia_periodic_tasks::{
    config::formula_to_sql, periodic_tasks::bonus_points::update_seedtime_and_bonus_points,
};
use arcadia_storage::connection_pool::ConnectionPool;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::borrow::Borrow;
use std::sync::Arc;

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_bonus_points"
))]
async fn test_bonus_points_calculation(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    // Formula using all 3 variables: seedtime / 100 + size / 100000000 - seeders
    // Torrent 1: size=100MB, seeders=2 | Torrent 2: size=200MB, seeders=1
    // User 100: t1(200/100 + 1 - 2 = 1) + t2(300/100 + 2 - 1 = 4) = 5 total
    // User 101: t1(400/100 + 1 - 2 = 3) + t2(500/100 + 2 - 1 = 6) = 9 total
    // User 100 seeds torrent 1 from 3 clients, it must still be rewarded only once
    let formula_sql =
        formula_to_sql("seedtime / 100 + size / 100000000 - seeders", "t.seeders").unwrap();
    update_seedtime_and_bonus_points(Arc::clone(&pool), 0, formula_sql)
        .await
        .unwrap();

    let pg_pool: &PgPool = (*pool).borrow();

    // Verify torrent_activities bonus_points
    let activities: Vec<(i32, i32, i64)> = sqlx::query_as(
        "SELECT torrent_id, user_id, bonus_points FROM torrent_activities ORDER BY user_id, torrent_id",
    )
    .fetch_all(pg_pool)
    .await
    .unwrap();

    assert_eq!(activities.len(), 4);
    assert_eq!(activities[0], (1, 100, 1)); // user 100, torrent 1: 200/100 + 1 - 2 = 1
    assert_eq!(activities[1], (2, 100, 4)); // user 100, torrent 2: 300/100 + 2 - 1 = 4
    assert_eq!(activities[2], (1, 101, 3)); // user 101, torrent 1: 400/100 + 1 - 2 = 3
    assert_eq!(activities[3], (2, 101, 6)); // user 101, torrent 2: 500/100 + 2 - 1 = 6

    // Verify users bonus_points
    let user_100_bonus: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 100")
        .fetch_one(pg_pool)
        .await
        .unwrap();
    let user_101_bonus: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 101")
        .fetch_one(pg_pool)
        .await
        .unwrap();

    assert_eq!(user_100_bonus.0, 5); // 1 + 4 = 5
    assert_eq!(user_101_bonus.0, 9); // 3 + 6 = 9

    // Each seeded torrent must be counted once, whatever the number of clients seeding it
    let bonus_points_logs: Vec<(i32, i64, String)> =
        sqlx::query_as("SELECT user_id, amount, details FROM bonus_points_logs ORDER BY user_id")
            .fetch_all(pg_pool)
            .await
            .unwrap();

    assert_eq!(bonus_points_logs.len(), 2);
    assert_eq!(bonus_points_logs[0].0, 100);
    assert_eq!(bonus_points_logs[0].1, 5);
    assert!(bonus_points_logs[0].2.starts_with("seeding 2 torrents"));
    assert_eq!(bonus_points_logs[1].0, 101);
    assert_eq!(bonus_points_logs[1].1, 9);
    assert!(bonus_points_logs[1].2.starts_with("seeding 2 torrents"));

    // --- Test with LOG formula ---
    // Reset bonus_points for second test
    sqlx::query("UPDATE users SET bonus_points = 0 WHERE id IN (100, 101)")
        .execute(pg_pool)
        .await
        .unwrap();
    sqlx::query("UPDATE torrent_activities SET bonus_points = 0 WHERE user_id IN (100, 101)")
        .execute(pg_pool)
        .await
        .unwrap();

    // Formula with LOG using all 3 variables: LN(seedtime * size / 1000000000) + seeders
    // User 100: t1(LN(20)+2 ≈ 5) + t2(LN(60)+1 ≈ 5) = 10 total
    // User 101: t1(LN(40)+2 ≈ 6) + t2(LN(100)+1 ≈ 6) = 12 total
    let log_formula_sql =
        formula_to_sql("LN(seedtime * size / 1000000000) + seeders", "t.seeders").unwrap();
    update_seedtime_and_bonus_points(Arc::clone(&pool), 0, log_formula_sql)
        .await
        .unwrap();

    let log_activities: Vec<(i32, i32, i64)> = sqlx::query_as(
        "SELECT torrent_id, user_id, bonus_points FROM torrent_activities ORDER BY user_id, torrent_id",
    )
    .fetch_all(pg_pool)
    .await
    .unwrap();

    assert_eq!(log_activities.len(), 4);
    assert_eq!(log_activities[0], (1, 100, 5)); // LN(200*100M/1B) + 2 = LN(20) + 2 ≈ 5
    assert_eq!(log_activities[1], (2, 100, 5)); // LN(300*200M/1B) + 1 = LN(60) + 1 ≈ 5
    assert_eq!(log_activities[2], (1, 101, 6)); // LN(400*100M/1B) + 2 = LN(40) + 2 ≈ 6
    assert_eq!(log_activities[3], (2, 101, 6)); // LN(500*200M/1B) + 1 = LN(100) + 1 ≈ 6

    let user_100_log: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 100")
        .fetch_one(pg_pool)
        .await
        .unwrap();
    let user_101_log: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 101")
        .fetch_one(pg_pool)
        .await
        .unwrap();

    assert_eq!(user_100_log.0, 10); // 5 + 5 = 10
    assert_eq!(user_101_log.0, 12); // 6 + 6 = 12

    // Seed time is incremented once per torrent, even when seeded from several clients
    update_seedtime_and_bonus_points(
        Arc::clone(&pool),
        60,
        formula_to_sql("0", "t.seeders").unwrap(),
    )
    .await
    .unwrap();

    let seed_times: Vec<(i32, i32, i64)> = sqlx::query_as(
        "SELECT torrent_id, user_id, total_seed_time FROM torrent_activities ORDER BY user_id, torrent_id",
    )
    .fetch_all(pg_pool)
    .await
    .unwrap();

    assert_eq!(seed_times[0], (1, 100, 260)); // 200 + 60, not 200 + 3 * 60
    assert_eq!(seed_times[1], (2, 100, 360));
    assert_eq!(seed_times[2], (1, 101, 460));
    assert_eq!(seed_times[3], (2, 101, 560));
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_bonus_points",
    "with_bonus_points_per_seeding_client"
))]
async fn test_bonus_points_rewarded_per_seeding_client(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    // Same formula as the default test, but each seeding client is rewarded
    // User 100 seeds torrent 1 from 3 clients: t1(1 * 3 = 3) + t2(4) = 7 total
    // User 101 seeds each torrent from a single client: t1(3) + t2(6) = 9 total
    let formula_sql =
        formula_to_sql("seedtime / 100 + size / 100000000 - seeders", "t.seeders").unwrap();
    update_seedtime_and_bonus_points(Arc::clone(&pool), 0, formula_sql)
        .await
        .unwrap();

    let pg_pool: &PgPool = (*pool).borrow();

    let activities: Vec<(i32, i32, i64)> = sqlx::query_as(
        "SELECT torrent_id, user_id, bonus_points FROM torrent_activities ORDER BY user_id, torrent_id",
    )
    .fetch_all(pg_pool)
    .await
    .unwrap();

    assert_eq!(activities[0], (1, 100, 3)); // 1 point, rewarded for the 3 seeding clients
    assert_eq!(activities[1], (2, 100, 4));
    assert_eq!(activities[2], (1, 101, 3));
    assert_eq!(activities[3], (2, 101, 6));

    let user_100_bonus: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 100")
        .fetch_one(pg_pool)
        .await
        .unwrap();

    assert_eq!(user_100_bonus.0, 7); // 3 + 4 = 7
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_bonus_points",
    "with_test_torrent_not_staff_checked"
))]
async fn test_bonus_points_only_rewarded_for_staff_checked_torrents(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    // torrent 2 is not checked by staff, only torrent 1 rewards bonus points
    let formula_sql =
        formula_to_sql("seedtime / 100 + size / 100000000 - seeders", "t.seeders").unwrap();
    update_seedtime_and_bonus_points(Arc::clone(&pool), 0, formula_sql)
        .await
        .unwrap();

    let pg_pool: &PgPool = (*pool).borrow();
    let user_100_bonus: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 100")
        .fetch_one(pg_pool)
        .await
        .unwrap();

    assert_eq!(user_100_bonus.0, 1);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_bonus_points"
))]
async fn test_bonus_points_are_rewarded_once_after_a_deadlock(pool: PgPool) {
    // the last statement of the first update fails, sequences not being rolled back
    sqlx::raw_sql(
        "CREATE SEQUENCE attempts;
         CREATE FUNCTION fail_first_attempt() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             IF nextval('attempts') = 1 THEN
                 RAISE EXCEPTION USING ERRCODE = 'deadlock_detected';
             END IF;
             RETURN NULL;
         END $$;
         CREATE TRIGGER fail_first_attempt AFTER INSERT ON bonus_points_logs
         EXECUTE FUNCTION fail_first_attempt();",
    )
    .execute(&pool)
    .await
    .unwrap();

    let formula_sql = formula_to_sql("10", "t.seeders").unwrap();
    update_seedtime_and_bonus_points(
        Arc::new(ConnectionPool::with_pg_pool(pool.clone())),
        60,
        formula_sql,
    )
    .await
    .unwrap();

    // each of them seeds 2 torrents
    let bonus_points: Vec<i64> =
        sqlx::query_scalar("SELECT bonus_points FROM users WHERE id IN (100, 101)")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(bonus_points, [20, 20]);
    let seed_times: Vec<i64> = sqlx::query_scalar(
        "SELECT total_seed_time FROM torrent_activities ORDER BY user_id, torrent_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(seed_times, [260, 360, 460, 560]);
}

#[sqlx::test(fixtures("with_test_users", "with_bonus_points_per_endpoint"))]
async fn test_side_effects_award_bonus_points_of_the_matching_endpoint(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;
    let bonus_points_before = pool.find_user_with_id(100).await.unwrap().bonus_points;

    let request = TestRequest::get()
        .uri("/api/users/me")
        .insert_header(auth_header(&user.token))
        .to_request();
    let body: Value = read_body_json(call_service(&service, request).await).await;
    assert_eq!(
        body["side_effects"],
        json!([{ "type": "bonus_points", "amount": 7 }])
    );

    // matches a rule that never awards anything
    let request = TestRequest::get()
        .uri("/api/user-badges")
        .insert_header(auth_header(&user.token))
        .to_request();
    let body: Value = read_body_json(call_service(&service, request).await).await;
    assert_eq!(body["side_effects"], json!([]));

    // an empty response carries its side effects
    let request = TestRequest::post()
        .uri("/api/notifications/torrent-deletions/read")
        .insert_header(auth_header(&user.token))
        .set_json(json!({ "torrent_ids": [] }))
        .to_request();
    let response = call_service(&service, request).await;
    assert!(response.status().is_success());
    let body: Value = read_body_json(response).await;
    assert_eq!(
        body,
        json!({ "data": null, "side_effects": [{ "type": "bonus_points", "amount": 3 }] })
    );

    // and stays empty without any
    let request = TestRequest::post()
        .uri("/api/notifications/hit-and-runs/1/read")
        .insert_header(auth_header(&user.token))
        .to_request();
    let response = call_service(&service, request).await;
    assert!(response.status().is_success());
    assert!(read_body(response).await.is_empty());

    assert_eq!(
        pool.find_user_with_id(100).await.unwrap().bonus_points,
        bonus_points_before + 7 + 3
    );
}

#[actix_web::test]
async fn test_a_handler_can_send_a_custom_message() {
    let service = actix_web::test::init_service(
        actix_web::App::new()
            .wrap(actix_web::middleware::from_fn(side_effects_middleware))
            .default_service(actix_web::web::to(|| async {
                let mut response = actix_web::HttpResponse::Ok().json("some data");
                response.extensions_mut().insert(SideEffect::CustomMessage {
                    message: String::from("Something to know"),
                });
                response
            })),
    )
    .await;

    let body: Value =
        read_body_json(call_service(&service, TestRequest::get().to_request()).await).await;

    assert_eq!(
        body,
        json!({
            "data": "some data",
            "side_effects": [{ "type": "custom_message", "message": "Something to know" }]
        })
    );
}
