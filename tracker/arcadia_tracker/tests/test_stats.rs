#![expect(
    clippy::expect_used,
    reason = "panicking is acceptable in test-only code"
)]

#[path = "common/announce.rs"]
mod client;
mod common;

use actix_http::Request;
use actix_web::{
    App, Error,
    dev::{Service, ServiceResponse},
    http::StatusCode,
    test,
    web::Data,
};
use arcadia_shared::tracker::models::{peer, peer_id::PeerId, torrent::APIUpdateTorrentFactors};
use arcadia_tracker::{
    Tracker,
    routes::init,
    scheduler::{self, flush, reap},
};
use chrono::{DateTime, Duration, SubsecRound, Utc};
use client::{
    API_KEY, BP_USER, LOCALHOST, LOW_BP_USER, TORRENT_1, announce_from, api_put, execute,
    test_peer_id,
};
use sqlx::{PgPool, postgres::PgPoolOptions};

/// (uploaded, real_uploaded, downloaded, real_downloaded)
type Stats = (i64, i64, i64, i64);
type Date = Option<DateTime<Utc>>;

async fn create_test_app(
    pool: PgPool,
) -> (
    Data<Tracker>,
    impl Service<Request, Response = ServiceResponse, Error = Error>,
) {
    let tracker = common::create_test_tracker(pool, common::test_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;
    (tracker, service)
}

/// Announces on torrent 1 with the `peer`th client of the user
async fn announce(
    service: &impl Service<Request, Response = ServiceResponse, Error = Error>,
    passkey: &str,
    peer: u8,
    (uploaded, downloaded, left): (u64, u64, u64),
    event: &str,
) {
    let query =
        format!("port=6969&uploaded={uploaded}&downloaded={downloaded}&left={left}&event={event}");
    announce_from(service, LOCALHOST, passkey, &TORRENT_1, peer, &query)
        .await
        .expect("accepted announce");
}

/// What the user transferred since the registration, users start with 1 byte downloaded
async fn user_stats(pool: &PgPool, user_id: i32) -> Stats {
    sqlx::query_as(
        "SELECT uploaded, real_uploaded, downloaded - 1, real_downloaded - 1 FROM users WHERE id = $1",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .expect("Failed to query user")
}

/// Fails when the user has several activities
async fn activity_stats(pool: &PgPool, user_id: i32) -> Stats {
    let activities: Vec<Stats> = sqlx::query_as(
        "SELECT uploaded, real_uploaded, downloaded, real_downloaded FROM torrent_activities WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .expect("Failed to query activities");
    let [activity] = activities[..] else {
        panic!("expected a single activity: {activities:?}");
    };
    activity
}

/// (completed_at, first_seen_seeding_at, last_seen_seeding_at) of the user's activity
async fn activity_dates(pool: &PgPool, user_id: i32) -> [Date; 3] {
    let dates: (Date, Date, Date) = sqlx::query_as(
        "SELECT completed_at, first_seen_seeding_at, last_seen_seeding_at FROM torrent_activities WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .expect("Failed to query activity");
    dates.into()
}

/// (seeders, leechers, times_completed) of torrent 1
async fn torrent_stats(pool: &PgPool) -> (i64, i64, i32) {
    sqlx::query_as("SELECT seeders, leechers, times_completed FROM torrents WHERE id = 1")
        .fetch_one(pool)
        .await
        .expect("Failed to query torrent")
}

/// Date of the last announce of the peer, with the precision of the database
fn last_announce(tracker: &Tracker, user_id: u32, peer: u8) -> Date {
    let mut peer_id = test_peer_id();
    peer_id[19] = peer;
    let index = peer::Index {
        user_id,
        peer_id: PeerId(peer_id),
    };
    let torrents = tracker.torrents.lock();
    let peer = torrents
        .get(&1)
        .and_then(|torrent| torrent.peers.get(&index))
        .expect("known peer");
    Some(peer.updated_at.trunc_subsecs(6))
}

/// Flushing after each announce or once for all of them has to give the same totals.
#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_stats_do_not_depend_on_when_they_are_flushed(pool: PgPool) {
    execute(
        &pool,
        "UPDATE torrents SET upload_factor = 133, download_factor = 33 WHERE id = 1",
    )
    .await;
    let (tracker, service) = create_test_app(pool.clone()).await;

    for (user_id, passkey, flush_each_time, completed_before) in
        [(10, BP_USER, true, 0), (11, LOW_BP_USER, false, 1)]
    {
        for (n, (uploaded, downloaded, left, event, seeders, leechers, completed)) in [
            (0, 0, 1000, "started", 0, 1, 0),
            (101, 100, 900, "", 0, 1, 0),
            (151, 101, 899, "", 0, 1, 0),
            (151, 1000, 0, "completed", 1, 0, 1),
            (151, 1000, 0, "", 1, 0, 1),
            (202, 1000, 0, "stopped", 0, 0, 1),
        ]
        .into_iter()
        .enumerate()
        {
            let ip = format!("10.0.0.{n}").parse().expect("valid ip");
            let query = format!(
                "port={n}&uploaded={uploaded}&downloaded={downloaded}&left={left}&event={event}"
            );
            announce_from(&service, ip, passkey, &TORRENT_1, 1, &query)
                .await
                .expect("accepted announce");
            if flush_each_time {
                flush(&tracker).await;
                assert_eq!(
                    torrent_stats(&pool).await,
                    (seeders, leechers, completed),
                    "announce {n}"
                );
            }
        }
        // the second flush has nothing left to write
        flush(&tracker).await;
        flush(&tracker).await;

        // rounded down on each announce: 134 + 66 + 67 uploaded, 33 + 0 + 296 downloaded
        let expected = (267, 202, 329, 1000);
        assert_eq!(user_stats(&pool, user_id).await, expected);
        assert_eq!(activity_stats(&pool, user_id).await, expected);
        assert_eq!(torrent_stats(&pool).await, (0, 0, completed_before + 1));

        // the only peer has the content of the last announce, and the date of the first one
        type PeerRow = (String, i32, String, i64, i64, i64, bool, bool, bool);
        let peers: Vec<PeerRow> = sqlx::query_as(
            r#"SELECT host(ip), port, agent, uploaded, downloaded, "left", active, seeder,
                created_at < updated_at FROM peers WHERE user_id = $1"#,
        )
        .bind(user_id)
        .fetch_all(&pool)
        .await
        .expect("Failed to query peers");
        assert_eq!(
            peers,
            [(
                "10.0.0.5".to_string(),
                5,
                "test-agent/1.0".to_string(),
                202,
                1000,
                0,
                false,
                true,
                true
            )]
        );
    }
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_factors_set_by_the_backend_apply_to_the_next_announce(pool: PgPool) {
    let (tracker, service) = create_test_app(pool.clone()).await;
    let mut settings = tracker.settings.read().clone();
    announce(&service, BP_USER, 1, (0, 0, 9000), "started").await;

    let (mut uploaded, mut downloaded) = (0, 0);
    // The best factor for the user wins between the one of the torrent and the global one
    for (n, (torrent_factors, global_factors, credited)) in [
        ((100, 100), (100, 100), (1000, 1000)),
        ((100, 0), (100, 100), (1000, 0)),
        ((100, 100), (100, 0), (1000, 0)),
        ((200, 50), (100, 100), (2000, 500)),
        ((100, 100), (150, 25), (1500, 250)),
        ((200, 50), (150, 25), (2000, 250)),
        ((0, 100), (0, 100), (0, 1000)),
        ((100, 100), (100, 100), (1000, 1000)),
    ]
    .into_iter()
    .enumerate()
    {
        let factors = APIUpdateTorrentFactors {
            upload_factor: torrent_factors.0,
            download_factor: torrent_factors.1,
        };
        assert_eq!(
            api_put(&service, "/api/torrents/1/up-down-factors", factors).await,
            StatusCode::OK
        );
        settings.global_upload_factor = global_factors.0;
        settings.global_download_factor = global_factors.1;
        assert_eq!(
            api_put(&service, "/api/settings", &settings).await,
            StatusCode::OK
        );

        let total = (n as u64 + 1) * 1000;
        announce(&service, BP_USER, 1, (total, total, 1000), "").await;
        flush(&tracker).await;

        uploaded += credited.0;
        downloaded += credited.1;
        let expected = (uploaded, total as i64, downloaded, total as i64);
        let context = format!("torrent {torrent_factors:?}, global {global_factors:?}");
        assert_eq!(user_stats(&pool, 10).await, expected, "{context}");
        assert_eq!(activity_stats(&pool, 10).await, expected, "{context}");
    }
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_client_restarts_are_counted_from_the_new_counters(pool: PgPool) {
    let (tracker, service) = create_test_app(pool.clone()).await;

    for (n, (uploaded, downloaded, event, total_uploaded, total_downloaded)) in [
        // what a new peer transferred before its first announce is unknown to the tracker
        (500, 400, "started", 0, 0),
        (700, 1000, "", 200, 600),
        // restarted without a stopped event
        (10, 20, "started", 200, 600),
        (110, 70, "", 300, 650),
        // only one of the counters is lower
        (50, 170, "", 300, 650),
        (60, 180, "", 310, 660),
        (160, 5, "", 310, 660),
        (200, 5, "stopped", 350, 660),
        // started again with the same counters, then with a reset before a stopped event
        (200, 5, "started", 350, 660),
        (250, 15, "", 400, 670),
        (0, 0, "stopped", 400, 670),
        (0, 0, "started", 400, 670),
        (1, 2, "", 401, 672),
    ]
    .into_iter()
    .enumerate()
    {
        // the counters are continued from the ones of the database
        if n == 3 {
            let req = test::TestRequest::post()
                .uri("/api/reload")
                .insert_header(("x-api-key", API_KEY))
                .to_request();
            assert_eq!(
                test::call_service(&service, req).await.status(),
                StatusCode::OK
            );
        }
        announce(&service, BP_USER, 1, (uploaded, downloaded, 1000), event).await;
        flush(&tracker).await;
        let expected = (
            total_uploaded,
            total_uploaded,
            total_downloaded,
            total_downloaded,
        );
        assert_eq!(user_stats(&pool, 10).await, expected, "announce {n}");
        assert_eq!(activity_stats(&pool, 10).await, expected, "announce {n}");
    }
    assert_eq!(torrent_stats(&pool).await, (0, 1, 0));
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_stats_of_several_clients_and_users_on_a_torrent(pool: PgPool) {
    let (tracker, service) = create_test_app(pool.clone()).await;

    for (passkey, peer) in [(BP_USER, 1), (BP_USER, 2), (LOW_BP_USER, 1)] {
        announce(&service, passkey, peer, (0, 0, 1000), "started").await;
    }
    announce(&service, BP_USER, 1, (100, 1000, 0), "completed").await;
    announce(&service, BP_USER, 2, (30, 400, 600), "").await;
    announce(&service, LOW_BP_USER, 1, (7, 70, 930), "").await;
    let first_completion = last_announce(&tracker, 10, 1);
    flush(&tracker).await;

    assert_eq!(user_stats(&pool, 10).await, (130, 130, 1400, 1400));
    assert_eq!(activity_stats(&pool, 10).await, (130, 130, 1400, 1400));
    assert_eq!(user_stats(&pool, 11).await, (7, 7, 70, 70));
    assert_eq!(activity_stats(&pool, 11).await, (7, 7, 70, 70));
    assert_eq!(torrent_stats(&pool).await, (1, 2, 1));
    assert_eq!(activity_dates(&pool, 10).await[0], first_completion);
    assert_eq!(activity_dates(&pool, 11).await[0], None);

    // The first client repeats its completed event, the second one completes after a flush
    announce(&service, BP_USER, 1, (110, 1000, 0), "completed").await;
    announce(&service, BP_USER, 2, (50, 1000, 0), "completed").await;
    // Both clients of the other user complete before the same flush, the first one repeating it
    announce(&service, LOW_BP_USER, 2, (0, 0, 1000), "started").await;
    announce(&service, LOW_BP_USER, 1, (10, 1000, 0), "completed").await;
    let other_user_completion = last_announce(&tracker, 11, 1);
    announce(&service, LOW_BP_USER, 2, (5, 1000, 0), "completed").await;
    announce(&service, LOW_BP_USER, 1, (10, 1000, 0), "completed").await;
    flush(&tracker).await;

    assert_eq!(user_stats(&pool, 10).await, (160, 160, 2000, 2000));
    assert_eq!(activity_stats(&pool, 10).await, (160, 160, 2000, 2000));
    assert_eq!(user_stats(&pool, 11).await, (15, 15, 2000, 2000));
    assert_eq!(activity_stats(&pool, 11).await, (15, 15, 2000, 2000));
    // one completion per client
    assert_eq!(torrent_stats(&pool).await, (4, 0, 4));
    assert_eq!(activity_dates(&pool, 10).await[0], first_completion);
    assert_eq!(activity_dates(&pool, 11).await[0], other_user_completion);
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_seeding_dates_are_only_set_by_a_seeder(pool: PgPool) {
    let (tracker, service) = create_test_app(pool.clone()).await;

    for event in ["started", ""] {
        announce(&service, BP_USER, 1, (0, 0, 1000), event).await;
        flush(&tracker).await;
        assert_eq!(activity_dates(&pool, 10).await, [None; 3]);
    }

    announce(&service, BP_USER, 1, (0, 1000, 0), "completed").await;
    let completed = last_announce(&tracker, 10, 1);
    flush(&tracker).await;
    assert_eq!(activity_dates(&pool, 10).await, [completed; 3]);

    announce(&service, BP_USER, 1, (0, 1000, 0), "").await;
    let last_seeding = last_announce(&tracker, 10, 1);
    flush(&tracker).await;
    assert_eq!(
        activity_dates(&pool, 10).await,
        [completed, completed, last_seeding]
    );

    // Leeching again, for example after some files were deleted
    announce(&service, BP_USER, 1, (0, 1000, 500), "").await;
    flush(&tracker).await;
    assert_eq!(
        activity_dates(&pool, 10).await,
        [completed, completed, last_seeding]
    );
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_inactive_peers_coming_back(pool: PgPool) {
    let (tracker, service) = create_test_app(pool.clone()).await;
    let active_peers = async || -> i64 {
        sqlx::query_scalar("SELECT COUNT(*) FROM peers WHERE active")
            .fetch_one(&pool)
            .await
            .expect("Failed to query peers")
    };

    announce(&service, BP_USER, 1, (100, 0, 0), "started").await;
    announce(&service, LOW_BP_USER, 1, (100, 0, 1000), "started").await;
    flush(&tracker).await;
    assert_eq!(torrent_stats(&pool).await, (1, 1, 0));

    for peer in tracker.torrents.lock()[&1].peers.values_mut() {
        peer.updated_at -= Duration::hours(2);
    }
    execute(
        &pool,
        "UPDATE peers SET updated_at = updated_at - INTERVAL '2 hours'",
    )
    .await;
    reap(&tracker).await;
    flush(&tracker).await;
    assert_eq!(torrent_stats(&pool).await, (0, 0, 0));
    assert_eq!(active_peers().await, 0);

    // What was transferred in the meantime is counted, the leecher completed the torrent
    announce(&service, BP_USER, 1, (150, 0, 0), "").await;
    announce(&service, LOW_BP_USER, 1, (120, 1000, 0), "").await;
    flush(&tracker).await;
    assert_eq!(torrent_stats(&pool).await, (2, 0, 1));
    assert_eq!(active_peers().await, 2);
    assert_eq!(user_stats(&pool, 10).await, (50, 50, 0, 0));
    assert_eq!(user_stats(&pool, 11).await, (20, 20, 1000, 1000));
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_failed_flush_is_written_once_by_the_next_one(pool: PgPool) {
    // Not lock_timeout: its error (55P03) is not one of the transient ones that are retried
    let options = (*pool.connect_options())
        .clone()
        .options([("statement_timeout", "2000")]);
    let tracker_pool = PgPoolOptions::new()
        .connect_with(options)
        .await
        .expect("Failed to connect");
    let (tracker, service) = create_test_app(tracker_pool.clone()).await;

    announce(&service, BP_USER, 1, (0, 0, 1000), "started").await;
    flush(&tracker).await;
    announce(&service, BP_USER, 1, (300, 1000, 0), "completed").await;
    let completed = last_announce(&tracker, 10, 1);
    let announce_unknown_torrent = async || {
        let query = "port=6969&uploaded=0&downloaded=0&left=0";
        announce_from(&service, LOCALHOST, BP_USER, &[0; 20], 1, query)
            .await
            .expect_err("unknown torrent");
    };
    announce_unknown_torrent().await;

    // Writes on these tables time out, after the peers are written in the same transaction as the
    // activities
    let mut lock = pool.begin().await.expect("Failed to begin");
    sqlx::query("LOCK TABLE users, torrents, torrent_activities, announce_errors IN SHARE MODE")
        .execute(&mut *lock)
        .await
        .expect("Failed to lock");
    // The announces are queued while the flush is waiting, before its older updates are put back
    tokio::join!(
        flush(&tracker),
        announce(&service, BP_USER, 1, (500, 1000, 0), ""),
        announce_unknown_torrent()
    );
    let peer_uploaded = async || -> i64 {
        sqlx::query_scalar("SELECT uploaded FROM peers")
            .fetch_one(&pool)
            .await
            .expect("Failed to query peer")
    };
    let announce_errors = async || -> Vec<i64> {
        sqlx::query_scalar("SELECT occurrences FROM announce_errors")
            .fetch_all(&pool)
            .await
            .expect("Failed to query announce errors")
    };
    assert_eq!(peer_uploaded().await, 0);
    assert_eq!(torrent_stats(&pool).await, (0, 1, 0));
    assert!(announce_errors().await.is_empty());
    assert_eq!(user_stats(&pool, 10).await, (0, 0, 0, 0));
    assert_eq!(activity_stats(&pool, 10).await, (0, 0, 0, 0));
    lock.rollback().await.expect("Failed to unlock");

    for _ in 0..2 {
        flush(&tracker).await;
        assert_eq!(peer_uploaded().await, 500);
        assert_eq!(user_stats(&pool, 10).await, (500, 500, 1000, 1000));
        assert_eq!(activity_stats(&pool, 10).await, (500, 500, 1000, 1000));
        assert_eq!(activity_dates(&pool, 10).await[0], completed);
        assert_eq!(torrent_stats(&pool).await, (1, 0, 1));
        assert_eq!(announce_errors().await, [2]);
    }

    // the test database can't be dropped while it is in use
    tracker_pool.close().await;
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_stopping_the_scheduler_does_not_lose_the_running_flush(pool: PgPool) {
    let mut config = common::test_config();
    config.tracker.flush_interval_milliseconds = 1;
    let tracker = common::create_test_tracker(pool.clone(), config).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;
    announce(&service, BP_USER, 1, (0, 0, 1000), "started").await;
    announce(&service, BP_USER, 1, (300, 1000, 0), "completed").await;

    let mut lock = pool.begin().await.expect("Failed to begin");
    sqlx::query("LOCK TABLE users IN SHARE MODE")
        .execute(&mut *lock)
        .await
        .expect("Failed to lock");

    let (stop_scheduler, stop) = tokio::sync::oneshot::channel();
    tokio::join!(scheduler::handle(&tracker, stop), async {
        // The flush took the updates out of the queue, and waits for the lock to write them
        while !tracker.user_updates.lock().is_empty() {
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        }
        stop_scheduler.send(()).expect("the scheduler is running");
        lock.rollback().await.expect("Failed to unlock");
    });

    assert_eq!(user_stats(&pool, 10).await, (300, 300, 1000, 1000));
}

/// 1 PiB, the highest counter that is accepted
const MAX_COUNTER: u64 = 1 << 50;

/// The updates of all the users are written by the same queries: a value that they can't store
/// would lose the stats of everybody.
#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_huge_counters_do_not_lose_the_stats_of_the_other_users(pool: PgPool) {
    execute(
        &pool,
        "UPDATE torrents SET upload_factor = 32767 WHERE id = 1",
    )
    .await;
    let (tracker, service) = create_test_app(pool.clone()).await;
    for passkey in [BP_USER, LOW_BP_USER] {
        announce(&service, passkey, 1, (0, 0, 1000), "started").await;
    }

    for query in [
        "port=1&uploaded=18446744073709551615&downloaded=0&left=0",
        "port=1&uploaded=0&downloaded=9223372036854775808&left=0",
    ] {
        assert!(
            announce_from(&service, LOCALHOST, BP_USER, &TORRENT_1, 1, query)
                .await
                .is_err(),
            "{query}"
        );
    }
    announce(
        &service,
        BP_USER,
        1,
        (MAX_COUNTER, MAX_COUNTER, i64::MAX as u64),
        "",
    )
    .await;
    announce(&service, BP_USER, 2, (0, 0, u64::MAX), "started").await;
    announce(&service, LOW_BP_USER, 1, (100, 200, 800), "").await;
    flush(&tracker).await;

    let lefts: Vec<i64> = sqlx::query_scalar(r#"SELECT "left" FROM peers ORDER BY user_id"#)
        .fetch_all(&pool)
        .await
        .expect("Failed to query peers");
    assert_eq!(lefts, [i64::MAX, i64::MAX, 800]);

    let max = MAX_COUNTER as i64;
    // 32767 % of 1 PiB
    let credited = 368_923_622_475_122_606;
    let other = (32767, 100, 200, 200);
    assert_eq!(user_stats(&pool, 10).await, (credited, max, max, max));
    assert_eq!(activity_stats(&pool, 10).await, (credited, max, max, max));
    assert_eq!(user_stats(&pool, 11).await, other);
    assert_eq!(activity_stats(&pool, 11).await, other);
}

/// The totals stop at the highest value of the columns, no matter how many updates it takes to
/// reach it.
#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_totals_stop_at_the_highest_value_of_the_columns(pool: PgPool) {
    let (tracker, service) = create_test_app(pool.clone()).await;
    for (passkey, peer) in [(BP_USER, 1), (BP_USER, 2), (LOW_BP_USER, 1)] {
        announce(&service, passkey, peer, (0, 0, 1000), "started").await;
    }
    flush(&tracker).await;

    for round in 1..=2 {
        for (passkey, peer) in [(BP_USER, 1), (BP_USER, 2), (LOW_BP_USER, 1)] {
            let counter = round * 100;
            announce(&service, passkey, peer, (counter, counter, 800), "").await;
        }
        // what the queue holds after merging lots of announces
        for (index, update) in tracker.peer_updates.lock().records.iter_mut() {
            if index.user_id == 10 {
                update.uploaded_delta = u64::MAX;
                update.downloaded_delta = u64::MAX;
                update.real_uploaded_delta = u64::MAX;
                update.real_downloaded_delta = u64::MAX;
            }
        }
        for (index, update) in tracker.user_updates.lock().records.iter_mut() {
            if index.user_id == 10 {
                update.uploaded_delta = u64::MAX;
                update.downloaded_delta = u64::MAX;
                update.real_uploaded_delta = u64::MAX;
                update.real_downloaded_delta = u64::MAX;
            }
        }
        flush(&tracker).await;

        const MAX: i64 = i64::MAX;
        assert_eq!(user_stats(&pool, 10).await, (MAX, MAX, MAX - 1, MAX - 1));
        assert_eq!(activity_stats(&pool, 10).await, (MAX, MAX, MAX, MAX));
        let other = round as i64 * 100;
        assert_eq!(user_stats(&pool, 11).await, (other, other, other, other));
        assert_eq!(
            activity_stats(&pool, 11).await,
            (other, other, other, other)
        );
    }
}
