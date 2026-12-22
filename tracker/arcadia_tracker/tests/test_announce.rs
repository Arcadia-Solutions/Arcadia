#![expect(
    clippy::expect_used,
    reason = "panicking is acceptable in test-only code"
)]

#[path = "common/announce.rs"]
mod client;
mod common;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use actix_http::Request;
use actix_web::{
    App, Error, FromRequest,
    body::MessageBody,
    dev::{Service, ServiceResponse},
    http::{StatusCode, header::HeaderValue},
    test,
};
use arcadia_shared::tracker::models::{
    torrent::{APIInsertTorrent, APIUpdateTorrentFactors, InfoHash},
    user::{APIDeleteUser, APIInsertUser, APIUpdateUserMaxSnatchesPerDay, UserDeletionReason},
};
use arcadia_tracker::{
    announce::handlers::announce::handle_announce::{ClientIp, UserAgent},
    config::Config,
    routes::init,
    scheduler::{flush, reap},
};
use chrono::Duration;
use client::{
    API_KEY, BP_USER, LOCALHOST, LOW_BP_USER, TORRENT_1, WrappedError, announce_from, api_put,
    execute, test_peer_id, url_encode_info_hash,
};
use serde::{Deserialize, de::DeserializeOwned};
use sqlx::PgPool;

async fn create_test_app(
    pool: PgPool,
) -> impl Service<Request, Response = ServiceResponse, Error = Error> {
    let tracker = common::create_test_tracker(pool, common::test_config()).await;

    test::init_service(App::new().app_data(tracker).configure(init)).await
}

async fn read_body_bencode<T: DeserializeOwned, B: MessageBody>(
    resp: ServiceResponse<B>,
) -> Result<T, serde_bencode::Error> {
    let body = test::read_body(resp).await;
    serde_bencode::from_bytes(&body)
}

#[derive(Debug, Deserialize)]
#[expect(
    dead_code,
    reason = "deserialized to check the response shape, not every field is asserted"
)]
struct AnnounceResponse {
    #[serde(rename = "complete")]
    seeders: u32,
    #[serde(rename = "incomplete")]
    leechers: u32,
    #[serde(rename = "downloaded")]
    times_completed: u32,
    interval: u32,
    #[serde(rename = "min interval")]
    min_interval: u32,
    #[serde(default, deserialize_with = "deserialize_optional_bytes")]
    peers: Option<Vec<u8>>,
    #[serde(
        default,
        deserialize_with = "deserialize_optional_bytes",
        rename = "peers6"
    )]
    peers6: Option<Vec<u8>>,
}

fn deserialize_optional_bytes<'de, D>(deserializer: D) -> Result<Option<Vec<u8>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct BytesVisitor;

    impl<'de> serde::de::Visitor<'de> for BytesVisitor {
        type Value = Option<Vec<u8>>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a byte string or sequence")
        }

        fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Ok(Some(v.to_vec()))
        }

        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
        where
            A: serde::de::SeqAccess<'de>,
        {
            let mut vec = Vec::new();
            while let Some(elem) = seq.next_element::<u8>()? {
                vec.push(elem);
            }
            Ok(Some(vec))
        }
    }

    deserializer.deserialize_any(BytesVisitor)
}

#[sqlx::test(fixtures("with_test_user"))]
async fn test_announce_invalid_passkey(pool: PgPool) {
    let service = create_test_app(pool).await;

    let invalid_passkey = "invalid_passkey_too_short";
    let info_hash_bytes = [
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF,
        0x00, 0x11, 0x22, 0x33, 0x44,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started",
            invalid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;

    let error: WrappedError = read_body_bencode(resp)
        .await
        .expect("Failed to decode error response");
    assert!(
        error.failure_reason.contains("Invalid passkey"),
        "Expected 'Invalid passkey' in failure reason, got: {}",
        error.failure_reason
    );
}

#[sqlx::test(fixtures("with_test_user"))]
async fn test_announce_passkey_not_found(pool: PgPool) {
    let service = create_test_app(pool).await;

    // Use a valid format passkey but one that doesn't exist
    let non_existent_passkey = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab";
    let info_hash_bytes = [
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF,
        0x00, 0x11, 0x22, 0x33, 0x44,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started",
            non_existent_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;

    let error: WrappedError = read_body_bencode(resp)
        .await
        .expect("Failed to decode error response");

    assert_eq!(
        error.failure_reason,
        "User does not exist. Please re-download the .torrent file."
    );
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_announce_info_hash_not_found(pool: PgPool) {
    let service = create_test_app(pool).await;

    let valid_passkey = "d2037c66dd3e13044e0d2f9b891c3837";
    // Use an info_hash that doesn't exist in the database
    let info_hash_bytes = [0xFF; 20];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;

    let error: WrappedError = read_body_bencode(resp)
        .await
        .expect("Failed to decode error response");

    assert_eq!(error.failure_reason, "InfoHash not found.");
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_announce_successful_started(pool: PgPool) {
    let service = create_test_app(pool).await;

    let valid_passkey = "d2037c66dd3e13044e0d2f9b891c3837";
    // Info hash from with_test_torrent.sql: \x112233445566778899aabbccddeeff0011223344
    let info_hash_bytes = [
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF,
        0x00, 0x11, 0x22, 0x33, 0x44,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    let status = resp.status();

    if !status.is_success() {
        let body = test::read_body(resp).await;
        let body_str = String::from_utf8_lossy(&body);
        panic!(
            "Expected success, got status {}. Body: {}",
            status, body_str
        );
    }

    let announce_resp: AnnounceResponse = read_body_bencode(resp)
        .await
        .expect("Failed to decode announce response");

    assert_eq!(announce_resp.seeders, 0, "Should have 0 seeders initially");
    assert_eq!(
        announce_resp.leechers, 1,
        "Should have 1 leecher (this peer)"
    );
    assert_eq!(
        announce_resp.times_completed, 0,
        "Should have 0 completions"
    );
    assert!(
        announce_resp.interval >= 1800,
        "Interval should be at least 1800"
    );
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_announce_completed_event(pool: PgPool) {
    let service = create_test_app(pool).await;

    let valid_passkey = "d2037c66dd3e13044e0d2f9b891c3837";
    let info_hash_bytes = [
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF,
        0x00, 0x11, 0x22, 0x33, 0x44,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    // First announce with started event
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=1000&left=0&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let _resp = test::call_service(&service, req).await;

    // Now announce with completed event
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=1000&left=0&event=completed&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    let status = resp.status();

    if !status.is_success() {
        let body = test::read_body(resp).await;
        let body_str = String::from_utf8_lossy(&body);
        panic!(
            "Expected success, got status {}. Body: {}",
            status, body_str
        );
    }

    let announce_resp: AnnounceResponse = read_body_bencode(resp)
        .await
        .expect("Failed to decode announce response");

    // After completing, should be a seeder
    assert!(
        announce_resp.seeders >= 1,
        "Should have at least 1 seeder after completion"
    );
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_announce_stopped_event(pool: PgPool) {
    let service = create_test_app(pool).await;

    let valid_passkey = "d2037c66dd3e13044e0d2f9b891c3837";
    let info_hash_bytes = [
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF,
        0x00, 0x11, 0x22, 0x33, 0x44,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    // First announce with started event
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let _resp = test::call_service(&service, req).await;

    // Now announce with stopped event
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=100&downloaded=200&left=800&event=stopped&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    let status = resp.status();

    if !status.is_success() {
        let body = test::read_body(resp).await;
        let body_str = String::from_utf8_lossy(&body);
        panic!(
            "Expected success, got status {}. Body: {}",
            status, body_str
        );
    }

    let announce_resp: AnnounceResponse = read_body_bencode(resp)
        .await
        .expect("Failed to decode announce response");

    // After stopping, should no longer count as leecher
    assert_eq!(
        announce_resp.leechers, 0,
        "Should have 0 leechers after stopping"
    );
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_announce_missing_user_agent(pool: PgPool) {
    let service = create_test_app(pool).await;

    let valid_passkey = "d2037c66dd3e13044e0d2f9b891c3837";
    let info_hash_bytes = [
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF,
        0x00, 0x11, 0x22, 0x33, 0x44,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        // Note: No User-Agent header
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;

    let error: WrappedError = read_body_bencode(resp)
        .await
        .expect("Failed to decode error response");
    assert_eq!(error.failure_reason, "user-agent is missing");
}

#[sqlx::test(fixtures(
    "with_test_user_snatch_limit",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_announce_snatch_limit_under(pool: PgPool) {
    let service = create_test_app(pool).await;

    // User with max_snatches_per_day = 2
    let valid_passkey = "e3037c66dd3e13044e0d2f9b891c3838";
    let info_hash_bytes = [
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF,
        0x00, 0x11, 0x22, 0x33, 0x44,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    // Announce as leecher (left > 0) - should succeed since under limit
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    let status = resp.status();

    if !status.is_success() {
        let body = test::read_body(resp).await;
        let body_str = String::from_utf8_lossy(&body);
        panic!(
            "Expected success, got status {}. Body: {}",
            status, body_str
        );
    }

    let announce_resp: AnnounceResponse = read_body_bencode(resp)
        .await
        .expect("Failed to decode announce response");

    assert_eq!(
        announce_resp.leechers, 1,
        "Should have 1 leecher (this peer)"
    );
}

#[sqlx::test(fixtures(
    "with_test_user_snatch_limit",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_torrent_2",
    "with_test_torrent_3"
))]
async fn test_announce_snatch_limit_exceeded(pool: PgPool) {
    let service = create_test_app(pool).await;

    // User with max_snatches_per_day = 2
    let valid_passkey = "e3037c66dd3e13044e0d2f9b891c3838";
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    // First torrent - should succeed
    let info_hash_1 = [
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF,
        0x00, 0x11, 0x22, 0x33, 0x44,
    ];
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, url_encode_info_hash(&info_hash_1), peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success(), "First torrent should succeed");

    // Second torrent - should succeed (at limit)
    let info_hash_2 = [
        0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0x00, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF,
        0x00, 0x11, 0x22, 0x33, 0x55,
    ];
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, url_encode_info_hash(&info_hash_2), peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success(), "Second torrent should succeed");

    // Third torrent - should fail (exceeds limit of 2)
    let info_hash_3 = [
        0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0x00, 0x11, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF,
        0x00, 0x11, 0x22, 0x33, 0x66,
    ];
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, url_encode_info_hash(&info_hash_3), peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();
    let resp = test::call_service(&service, req).await;

    let error: WrappedError = read_body_bencode(resp)
        .await
        .expect("Failed to decode error response");
    assert_eq!(
        error.failure_reason,
        "You have already leeched 2 torrents in the past 24h."
    );
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_announce_bonus_points_deducted(pool: PgPool) {
    let service = create_test_app(pool.clone()).await;

    // User with 100 BP downloading torrent with 50 BP cost
    let valid_passkey = "f4037c66dd3e13044e0d2f9b891c3839";
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    let status = resp.status();

    if !status.is_success() {
        let body = test::read_body(resp).await;
        let body_str = String::from_utf8_lossy(&body);
        panic!(
            "Expected success, got status {}. Body: {}",
            status, body_str
        );
    }

    // Verify bonus points were deducted
    let row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 10")
        .fetch_one(&pool)
        .await
        .expect("Failed to query user");

    assert_eq!(
        row.0, 50,
        "User should have 50 BP after deduction (100 - 50)"
    );
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_announce_insufficient_bonus_points(pool: PgPool) {
    let service = create_test_app(pool.clone()).await;

    // User with 30 BP trying to download torrent with 50 BP cost
    let valid_passkey = "g5037c66dd3e13044e0d2f9b891c3840";
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;

    let error: WrappedError = read_body_bencode(resp)
        .await
        .expect("Failed to decode error response");
    assert_eq!(
        error.failure_reason,
        "Not enough bonus points to download this torrent (cost: 50 BP)."
    );

    // Verify bonus points were NOT deducted
    let row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 11")
        .fetch_one(&pool)
        .await
        .expect("Failed to query user");

    assert_eq!(row.0, 30, "User should still have 30 BP");
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_announce_uploader_free_snatch(pool: PgPool) {
    // Get the actual user ID (may not be 1 depending on DB sequence)
    let user_row: (i32,) =
        sqlx::query_as("SELECT id FROM users WHERE passkey = 'd2037c66dd3e13044e0d2f9b891c3837'")
            .fetch_one(&pool)
            .await
            .expect("Failed to query user");
    let actual_user_id = user_row.0;

    // Set bonus points and ensure torrent's created_by_id matches user
    sqlx::query("UPDATE users SET bonus_points = 100 WHERE id = $1")
        .bind(actual_user_id)
        .execute(&pool)
        .await
        .expect("Failed to set bonus points");
    sqlx::query("UPDATE torrents SET created_by_id = $1 WHERE id = 100")
        .bind(actual_user_id)
        .execute(&pool)
        .await
        .expect("Failed to update torrent creator");

    let service = create_test_app(pool.clone()).await;

    // Uploader downloading their own torrent
    let valid_passkey = "d2037c66dd3e13044e0d2f9b891c3837";
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    let status = resp.status();

    if !status.is_success() {
        let body = test::read_body(resp).await;
        let body_str = String::from_utf8_lossy(&body);
        panic!(
            "Expected success, got status {}. Body: {}",
            status, body_str
        );
    }

    // Verify bonus points were NOT deducted (uploader is exempt)
    let row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = $1")
        .bind(actual_user_id)
        .fetch_one(&pool)
        .await
        .expect("Failed to query user");

    assert_eq!(
        row.0, 100,
        "Uploader should still have 100 BP (not deducted)"
    );
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_announce_no_double_bonus_points_deduction(pool: PgPool) {
    let service = create_test_app(pool.clone()).await;

    let valid_passkey = "f4037c66dd3e13044e0d2f9b891c3839";
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    // First announce - should deduct 50 BP
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success(), "First announce should succeed");

    // Insert a torrent_activities row to simulate that the peer data was flushed to DB
    sqlx::query(
        "INSERT INTO torrent_activities (torrent_id, user_id, downloaded) VALUES (100, 10, 500)",
    )
    .execute(&pool)
    .await
    .expect("Failed to insert torrent activity");

    // Stop the peer first
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=500&left=500&event=stopped&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();
    let _ = test::call_service(&service, req).await;

    // Second announce (resuming download) - should NOT deduct again
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=500&left=500&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success(), "Second announce should succeed");

    // Verify bonus points were only deducted once (100 - 50 = 50)
    let row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 10")
        .fetch_one(&pool)
        .await
        .expect("Failed to query user");

    assert_eq!(row.0, 50, "User should have 50 BP (only one deduction)");
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_announce_no_deduction_when_no_download_between_announces(pool: PgPool) {
    let service = create_test_app(pool.clone()).await;

    let valid_passkey = "f4037c66dd3e13044e0d2f9b891c3839";
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    // First announce with no download - should deduct 50 BP
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success(), "First announce should succeed");

    // Second announce with no download - should NOT deduct again
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success(), "Second announce should succeed");

    let row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 10")
        .fetch_one(&pool)
        .await
        .expect("Failed to query user");

    assert_eq!(
        row.0, 50,
        "User should have 50 BP (only one deduction across two announces with no download)"
    );
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_announce_no_deduction_when_peer_already_flushed_as_leecher(pool: PgPool) {
    // Simulates: user leeched earlier (0 bytes transferred), was flushed to peers
    // table, then disconnected. In-memory peer is gone; on re-announce we must
    // still detect the prior leech via the peers table and skip re-deduction.
    let prior_peer_id: [u8; 20] = [1u8; 20];
    sqlx::query(
        "INSERT INTO peers (peer_id, ip, port, agent, uploaded, downloaded, \"left\", \
         seeder, active, created_at, updated_at, torrent_id, user_id) \
         VALUES ($1, '127.0.0.1'::inet, 6969, 'test-agent/1.0', 0, 0, 1000, \
         false, false, NOW(), NOW(), 100, 10)",
    )
    .bind(&prior_peer_id[..])
    .execute(&pool)
    .await
    .expect("Failed to insert prior peer row");

    // Deduct once up-front to mimic the first leech attempt that was paid for.
    sqlx::query("UPDATE users SET bonus_points = 50 WHERE id = 10")
        .execute(&pool)
        .await
        .expect("Failed to simulate prior deduction");

    let service = create_test_app(pool.clone()).await;

    let valid_passkey = "f4037c66dd3e13044e0d2f9b891c3839";
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    // Use a different peer_id to simulate a fresh client session
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert!(
        resp.status().is_success(),
        "Re-announce after disconnect should succeed"
    );

    let row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 10")
        .fetch_one(&pool)
        .await
        .expect("Failed to query user");

    assert_eq!(
        row.0, 50,
        "User should still have 50 BP (no second deduction; peers row blocks it)"
    );
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost",
    "with_bonus_transfer_to_uploader"
))]
async fn test_bonus_points_transfer_to_uploader(pool: PgPool) {
    // Get uploader's initial BP
    let uploader_row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    let uploader_initial_bp = uploader_row.0;

    let service = create_test_app(pool.clone()).await;

    let valid_passkey = "f4037c66dd3e13044e0d2f9b891c3839"; // user 10
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success());

    // Verify uploader received the 50 BP
    let uploader_row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(uploader_row.0, uploader_initial_bp + 50);
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost",
    "with_bonus_transfer_to_seeders"
))]
async fn test_bonus_points_transfer_to_seeders(pool: PgPool) {
    // Get seeders' initial BP (users 1 and 20 are seeders from fixture)
    let seeder1_row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    let seeder1_initial_bp = seeder1_row.0;
    let seeder2_row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 20")
        .fetch_one(&pool)
        .await
        .unwrap();
    let seeder2_initial_bp = seeder2_row.0;

    let service = create_test_app(pool.clone()).await;

    let valid_passkey = "f4037c66dd3e13044e0d2f9b891c3839"; // user 10
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success());

    // Verify each seeder received 25 BP (50 / 2 seeders), no matter how many clients they have
    let seeder1_row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(seeder1_row.0, seeder1_initial_bp + 25);

    let seeder2_row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 20")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(seeder2_row.0, seeder2_initial_bp + 25);
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost",
    "with_bonus_transfer_to_none"
))]
async fn test_bonus_points_transfer_to_none(pool: PgPool) {
    // Get uploader's initial BP
    let uploader_row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    let uploader_initial_bp = uploader_row.0;

    let service = create_test_app(pool.clone()).await;

    let valid_passkey = "f4037c66dd3e13044e0d2f9b891c3839"; // user 10
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success());

    // Verify uploader did NOT receive any BP (transfer_to = none)
    let uploader_row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(uploader_row.0, uploader_initial_bp);
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_delete_torrent_rejects_announce(pool: PgPool) {
    let service = create_test_app(pool).await;

    let valid_passkey = "d2037c66dd3e13044e0d2f9b891c3837";
    let info_hash_bytes = [
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF,
        0x00, 0x11, 0x22, 0x33, 0x44,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    // Delete the torrent via the tracker API
    let req = test::TestRequest::delete()
        .uri("/api/torrents/1")
        .insert_header(("x-api-key", "amazing_api_key_of_32_characters"))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success(), "Delete should succeed");

    // Announce on the deleted torrent should fail
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;

    let error: WrappedError = read_body_bencode(resp)
        .await
        .expect("Failed to decode error response");
    assert_eq!(error.failure_reason, "Torrent has been deleted.");
}

/// Inserts a completed torrent activity, i.e. the user already snatched the torrent once.
async fn insert_completed_activity(pool: &PgPool, torrent_id: i32, user_id: i32) {
    sqlx::query(
        "INSERT INTO torrent_activities (torrent_id, user_id, grabbed_at, completed_at, downloaded) \
         VALUES ($1, $2, NOW(), NOW(), 1000)",
    )
    .bind(torrent_id)
    .bind(user_id)
    .execute(pool)
    .await
    .expect("Failed to insert completed torrent activity");
}

/// Inserts a grab-only torrent activity, i.e. the user downloaded the .torrent file
/// but never announced on the torrent.
async fn insert_grabbed_only_activity(pool: &PgPool, torrent_id: i32, user_id: i32) {
    sqlx::query(
        "INSERT INTO torrent_activities (torrent_id, user_id, grabbed_at) \
         VALUES ($1, $2, NOW())",
    )
    .bind(torrent_id)
    .bind(user_id)
    .execute(pool)
    .await
    .expect("Failed to insert grabbed-only torrent activity");
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_announce_bonus_points_deducted_after_grab_only_activity(pool: PgPool) {
    // The user downloaded the .torrent file (grab-only activity) and announces
    // for the first time: the snatch cost must be charged even when
    // charge_bonus_points_on_resnatch is disabled, since nothing was paid yet.
    insert_grabbed_only_activity(&pool, 100, 10).await;

    let service = create_test_app(pool.clone()).await;

    let valid_passkey = "f4037c66dd3e13044e0d2f9b891c3839";
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success(), "First announce should succeed");

    let row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 10")
        .fetch_one(&pool)
        .await
        .expect("Failed to query user");

    assert_eq!(row.0, 50, "User should be charged for the first snatch");
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost",
    "with_charge_bonus_points_on_resnatch"
))]
async fn test_announce_bonus_points_deducted_on_resnatch_when_enabled(pool: PgPool) {
    insert_completed_activity(&pool, 100, 10).await;

    let service = create_test_app(pool.clone()).await;

    let valid_passkey = "f4037c66dd3e13044e0d2f9b891c3839";
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success(), "Re-snatch should succeed");

    let row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 10")
        .fetch_one(&pool)
        .await
        .expect("Failed to query user");

    assert_eq!(row.0, 50, "User should be charged again for the re-snatch");
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_announce_no_bonus_points_deducted_on_resnatch_when_disabled(pool: PgPool) {
    insert_completed_activity(&pool, 100, 10).await;

    let service = create_test_app(pool.clone()).await;

    let valid_passkey = "f4037c66dd3e13044e0d2f9b891c3839";
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success(), "Re-snatch should succeed");

    let row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 10")
        .fetch_one(&pool)
        .await
        .expect("Failed to query user");

    assert_eq!(row.0, 100, "User should not be charged for the re-snatch");
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost",
    "with_charge_bonus_points_on_resnatch"
))]
async fn test_announce_no_deduction_when_seeding_resumes(pool: PgPool) {
    // User completed the torrent and restarts their client to seed it again:
    // the announce carries left=0, so no snatch cost may be charged, even with
    // charge_bonus_points_on_resnatch enabled.
    insert_completed_activity(&pool, 100, 10).await;

    let service = create_test_app(pool.clone()).await;

    let valid_passkey = "f4037c66dd3e13044e0d2f9b891c3839";
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=1000&downloaded=1000&left=0&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success(), "Seeding resume should succeed");

    let row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 10")
        .fetch_one(&pool)
        .await
        .expect("Failed to query user");

    assert_eq!(row.0, 100, "Resuming seeding must not deduct bonus points");
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_announce_error_is_recorded_for_the_user(pool: PgPool) {
    let tracker = common::create_test_tracker(pool.clone(), common::test_config()).await;
    let service = test::init_service(
        actix_web::App::new()
            .app_data(tracker.clone())
            .configure(arcadia_tracker::routes::init),
    )
    .await;

    // User with 30 BP trying to download torrent with 50 BP cost, twice
    let valid_passkey = "g5037c66dd3e13044e0d2f9b891c3840";
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let peer_id_encoded =
        percent_encoding::percent_encode(&test_peer_id(), percent_encoding::NON_ALPHANUMERIC)
            .to_string();
    for _ in 0..2 {
        let req = test::TestRequest::get()
            .uri(&format!(
                "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
                valid_passkey, url_encode_info_hash(&info_hash_bytes), peer_id_encoded
            ))
            .insert_header(("User-Agent", "test-agent/1.0"))
            .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
            .to_request();
        test::call_service(&service, req).await;
    }

    arcadia_tracker::scheduler::flush(&tracker).await;

    let row: (i32, String, i64) =
        sqlx::query_as("SELECT user_id, error_code::text, occurrences FROM announce_errors")
            .fetch_one(&pool)
            .await
            .expect("the announce error should be recorded");
    assert_eq!(row, (11, "insufficient_bonus_points".to_string(), 2));
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost",
    "with_snatch_bonus_points_factors"
))]
async fn test_snatch_bonus_points_factors_applied(pool: PgPool) {
    // Torrent snatch cost is 50. Site-wide factors: cost_factor = 200% (snatcher charged 100),
    // reward_factor = 50% (uploader receives 25). The two factors are independent.
    let uploader_row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    let uploader_initial_bp = uploader_row.0;

    let service = create_test_app(pool.clone()).await;

    let valid_passkey = "f4037c66dd3e13044e0d2f9b891c3839"; // user 10, starts with 100 BP
    let info_hash_bytes = [
        0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{}?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success());

    // Snatcher charged 50 * 200 / 100 = 100, so 100 - 100 = 0.
    let snatcher_row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 10")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        snatcher_row.0, 0,
        "Snatcher charged cost * cost_factor / 100"
    );

    // Uploader receives 50 * 50 / 100 = 25.
    let uploader_row: (i64,) = sqlx::query_as("SELECT bonus_points FROM users WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        uploader_row.0,
        uploader_initial_bp + 25,
        "Receiver credited cost * reward_factor / 100"
    );
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_announce_legacy_fallback_route(pool: PgPool) {
    let service = create_test_app(pool).await;

    let valid_passkey = "d2037c66dd3e13044e0d2f9b891c3837";
    let info_hash_bytes = [
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF,
        0x00, 0x11, 0x22, 0x33, 0x44,
    ];
    let info_hash_encoded = url_encode_info_hash(&info_hash_bytes);
    let peer_id = test_peer_id();
    let peer_id_encoded =
        percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC).to_string();

    // Verify announce using legacy /{passkey}/announce fallback route
    let req = test::TestRequest::get()
        .uri(&format!(
            "/{}/announce?info_hash={}&peer_id={}&port=6969&uploaded=0&downloaded=0&left=1000&event=started&compact=1",
            valid_passkey, info_hash_encoded, peer_id_encoded
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0))
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert!(resp.status().is_success());

    let announce_response: AnnounceResponse = read_body_bencode(resp)
        .await
        .expect("Failed to decode announce response");
    assert!(
        announce_response.interval >= 1800,
        "Interval should be at least 1800"
    );
    assert_eq!(announce_response.min_interval, 1800);
    assert_eq!(
        announce_response.leechers, 1,
        "Should have 1 leecher (this peer)"
    );
}

const TORRENT_2: [u8; 20] =
    *b"\x22\x33\x44\x55\x66\x77\x88\x99\x00\xAA\xBB\xCC\xDD\xEE\xFF\x00\x11\x22\x33\x55";
/// Torrent 100, uploaded by user 1, with a snatch cost of 50 BP
const PAID_TORRENT: [u8; 20] =
    *b"\xAA\xBB\xCC\xDD\xEE\xFF\x00\x11\x22\x33\x44\x55\x66\x77\x88\x99\xAA\xBB\xCC\xDD";

/// Announces with the `peer`th peer_id of the user, and returns the failure reason if refused.
async fn announce(
    service: &impl Service<Request, Response = ServiceResponse, Error = Error>,
    passkey: &str,
    info_hash: &[u8; 20],
    peer: u8,
    left: u32,
    event: &str,
) -> Result<(), String> {
    let query = format!("port=6969&uploaded=0&downloaded=0&left={left}&event={event}&compact=1");
    let body = announce_from(service, LOCALHOST, passkey, info_hash, peer, &query).await?;
    serde_bencode::from_bytes::<AnnounceResponse>(&body).expect("Failed to decode response");
    Ok(())
}

/// (user id, bonus points) of all the users
async fn balances(pool: &PgPool) -> Vec<(i32, i64)> {
    sqlx::query_as("SELECT id, bonus_points FROM users ORDER BY id")
        .fetch_all(pool)
        .await
        .expect("Failed to query users")
}

/// (user id, amount, torrent id) of all the bonus points logs
async fn bonus_points_logs(pool: &PgPool) -> Vec<(i32, i64, i64)> {
    sqlx::query_as(
        "SELECT user_id, amount, item_id FROM bonus_points_logs ORDER BY user_id, item_id",
    )
    .fetch_all(pool)
    .await
    .expect("Failed to query bonus points logs")
}

fn snatch_limit_reached(max: u32) -> Result<(), String> {
    Err(format!(
        "You have already leeched {max} torrents in the past 24h."
    ))
}

fn peer_limit_reached() -> Result<(), String> {
    Err("You already have 10 peers on this torrent. Ignoring.".to_string())
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost",
    "with_bonus_transfer_to_seeders"
))]
async fn test_snatch_limit_refusal_charges_and_pays_nobody(pool: PgPool) {
    execute(
        &pool,
        "UPDATE users SET bonus_points = 1000, max_snatches_per_day = 0 WHERE id = 10",
    )
    .await;
    let initial_balances = balances(&pool).await;

    for transfer_to in [
        "UPDATE arcadia_settings SET snatched_torrent_bonus_points_transferred_to = 'current_seeders'",
        "UPDATE arcadia_settings SET snatched_torrent_bonus_points_transferred_to = 'uploader'",
    ] {
        execute(&pool, transfer_to).await;
        let service = create_test_app(pool.clone()).await;

        for _ in 0..3 {
            assert_eq!(
                announce(&service, BP_USER, &PAID_TORRENT, 1, 1000, "started").await,
                snatch_limit_reached(0)
            );
        }

        assert_eq!(balances(&pool).await, initial_balances, "{transfer_to}");
        assert_eq!(bonus_points_logs(&pool).await, [], "{transfer_to}");
    }
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost",
    "with_bonus_transfer_to_uploader"
))]
async fn test_peer_limit_boundary_and_refusal_charges_nobody(pool: PgPool) {
    execute(
        &pool,
        "UPDATE users SET max_snatches_per_day = 1 WHERE id = 10",
    )
    .await;
    let initial_balances = balances(&pool).await;
    let tracker = common::create_test_tracker(pool.clone(), common::test_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;

    // Exactly max_peers_per_torrent_per_user (10) peers are allowed
    for peer in 1..=10 {
        assert_eq!(
            announce(&service, BP_USER, &PAID_TORRENT, peer, 0, "started").await,
            Ok(()),
            "peer {peer}"
        );
    }

    // The 11th is refused, seeding or leeching, and on every retry
    for left in [0, 1000, 1000, 1000] {
        assert_eq!(
            announce(&service, BP_USER, &PAID_TORRENT, 11, left, "started").await,
            peer_limit_reached(),
            "left {left}"
        );
    }
    assert_eq!(balances(&pool).await, initial_balances);
    assert_eq!(bonus_points_logs(&pool).await, []);

    // Peers that are already known are not affected by the limit
    assert_eq!(
        announce(&service, BP_USER, &PAID_TORRENT, 10, 0, "").await,
        Ok(())
    );

    // Once a peer is gone, a leecher can be the 10th. The refusals did not use the only daily snatch
    assert_eq!(
        announce(&service, BP_USER, &PAID_TORRENT, 1, 0, "stopped").await,
        Ok(())
    );
    assert_eq!(
        announce(&service, BP_USER, &PAID_TORRENT, 11, 1000, "started").await,
        Ok(())
    );
    assert_eq!(
        announce(&service, BP_USER, &PAID_TORRENT, 12, 1000, "started").await,
        peer_limit_reached()
    );
    assert_eq!(
        bonus_points_logs(&pool).await,
        [(1, 50, 100), (10, -50, 100)]
    );

    // Inactive peers don't count towards the limit, and can come back even when it is reached
    for (index, peer) in tracker.torrents.lock()[&100].peers.iter_mut() {
        if index.peer_id.0[19] == 2 {
            peer.is_active = false;
        }
    }
    for (peer, expected) in [(12, Ok(())), (2, Ok(())), (13, peer_limit_reached())] {
        assert_eq!(
            announce(&service, BP_USER, &PAID_TORRENT, peer, 0, "started").await,
            expected,
            "peer {peer}"
        );
    }
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_torrent_2",
    "with_test_torrent_snatch_cost",
    "with_charge_bonus_points_on_resnatch"
))]
async fn test_insufficient_bonus_points_does_not_use_a_daily_snatch(pool: PgPool) {
    execute(
        &pool,
        "UPDATE users SET max_snatches_per_day = 1 WHERE id = 11",
    )
    .await;
    execute(
        &pool,
        "UPDATE torrents SET bonus_points_snatch_cost = 20 WHERE id = 2",
    )
    .await;
    // Leeching torrent 2 is a resnatch, hence charged
    insert_completed_activity(&pool, 2, 11).await;

    let tracker = common::create_test_tracker(pool.clone(), common::test_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;

    // 30 BP are not enough for a cost of 50
    for _ in 0..2 {
        assert_eq!(
            announce(&service, LOW_BP_USER, &PAID_TORRENT, 1, 1000, "started").await,
            Err("Not enough bonus points to download this torrent (cost: 50 BP).".to_string())
        );
    }
    assert!(tracker.torrents.lock()[&100].peers.is_empty());
    assert_eq!(bonus_points_logs(&pool).await, []);

    // The only daily snatch is still available for an affordable torrent
    assert_eq!(
        announce(&service, LOW_BP_USER, &TORRENT_2, 1, 1000, "started").await,
        Ok(())
    );
    assert_eq!(bonus_points_logs(&pool).await, [(11, -20, 2)]);

    // A failed charge must not give back the snatch that an earlier announce used. The previous
    // resnatch is over, the next one has to be paid
    execute(
        &pool,
        "UPDATE torrent_activities SET last_seen_seeding_at = NOW()",
    )
    .await;
    assert_eq!(
        announce(&service, LOW_BP_USER, &TORRENT_2, 2, 1000, "started").await,
        Err("Not enough bonus points to download this torrent (cost: 20 BP).".to_string())
    );
    assert_eq!(
        announce(&service, LOW_BP_USER, &TORRENT_1, 1, 1000, "started").await,
        snatch_limit_reached(1)
    );
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_2",
    "with_test_torrent_snatch_cost"
))]
async fn test_accepted_snatch_is_charged_once_and_uses_the_daily_limit(pool: PgPool) {
    execute(
        &pool,
        "UPDATE users SET max_snatches_per_day = 1 WHERE id = 10",
    )
    .await;
    let tracker = common::create_test_tracker(pool.clone(), common::test_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;

    for event in ["started", ""] {
        assert_eq!(
            announce(&service, BP_USER, &PAID_TORRENT, 1, 1000, event).await,
            Ok(())
        );
    }
    assert_eq!(
        announce(&service, BP_USER, &TORRENT_2, 1, 1000, "started").await,
        snatch_limit_reached(1)
    );

    // Leeching the same torrent again from a new peer is allowed at the limit. The flushed peer
    // marks the torrent as already paid
    arcadia_tracker::scheduler::flush(&tracker).await;
    assert_eq!(
        announce(&service, BP_USER, &PAID_TORRENT, 2, 1000, "started").await,
        Ok(())
    );
    assert_eq!(bonus_points_logs(&pool).await, [(10, -50, 100)]);
    assert!(balances(&pool).await.contains(&(10, 50)));

    // The snatch is available again after 24h
    tracker.users.write()[&10].recent_leeches[0].1 -= 86400;
    assert_eq!(
        announce(&service, BP_USER, &TORRENT_2, 1, 1000, "started").await,
        Ok(())
    );
}

/// Whichever announce comes first, only the accepted ones may be charged.
#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_2",
    "with_test_torrent_snatch_cost"
))]
async fn test_concurrent_announces_are_only_charged_when_accepted(pool: PgPool) {
    execute(
        &pool,
        "UPDATE users SET bonus_points = 1000, max_snatches_per_day = 1 WHERE id = 10",
    )
    .await;
    execute(
        &pool,
        "UPDATE torrents SET bonus_points_snatch_cost = 50 WHERE id = 2",
    )
    .await;

    // 2 torrents for a single daily snatch
    let service = create_test_app(pool.clone()).await;
    let (first, second) = tokio::join!(
        announce(&service, BP_USER, &PAID_TORRENT, 1, 1000, "started"),
        announce(&service, BP_USER, &TORRENT_2, 1, 1000, "started"),
    );
    assert_eq!(
        [&first, &second].iter().filter(|r| r.is_ok()).count(),
        1,
        "{first:?} {second:?}"
    );
    assert!(balances(&pool).await.contains(&(10, 950)));

    // 2 new leechers for a single peer left before the limit
    execute(&pool, "UPDATE users SET bonus_points = 1000 WHERE id = 10").await;
    execute(&pool, "DELETE FROM bonus_points_logs").await;
    let service = create_test_app(pool.clone()).await;
    for peer in 1..=9 {
        assert_eq!(
            announce(&service, BP_USER, &PAID_TORRENT, peer, 0, "started").await,
            Ok(())
        );
    }
    let (first, second) = tokio::join!(
        announce(&service, BP_USER, &PAID_TORRENT, 10, 1000, "started"),
        announce(&service, BP_USER, &PAID_TORRENT, 11, 1000, "started"),
    );
    assert!(first.is_ok() || second.is_ok(), "{first:?} {second:?}");
    // The cost of a torrent is paid once, even when both are accepted
    assert!(
        balances(&pool).await.contains(&(10, 950)),
        "{first:?} {second:?}"
    );
}

const USER_NOT_FOUND: &str = "User does not exist. Please re-download the .torrent file.";

async fn delete_user(
    service: &impl Service<Request, Response = ServiceResponse, Error = Error>,
    user_id: u32,
    api_key: Option<&str>,
) -> StatusCode {
    let mut req = test::TestRequest::delete()
        .uri(&format!("/api/users/{user_id}"))
        .set_json(APIDeleteUser {
            reason: UserDeletionReason::Banned,
        });
    if let Some(api_key) = api_key {
        req = req.insert_header(("x-api-key", api_key));
    }
    // the authentication middleware refuses with an error, which `call_service` panics on
    match test::try_call_service(service, req.to_request()).await {
        Ok(response) => response.status(),
        Err(error) => error.as_response_error().status_code(),
    }
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_torrent_2"
))]
async fn test_deleted_user_is_refused_until_inserted_again(pool: PgPool) {
    execute(
        &pool,
        "UPDATE users SET max_snatches_per_day = 1 WHERE id = 10",
    )
    .await;
    let service = create_test_app(pool).await;
    assert_eq!(
        announce(&service, BP_USER, &TORRENT_1, 1, 1000, "started").await,
        Ok(())
    );

    // the second deletion is the one of an already banned user
    for _ in 0..2 {
        assert_eq!(
            delete_user(&service, 10, Some(API_KEY)).await,
            StatusCode::OK
        );
        // refused on the torrent they are already a peer of too
        for (torrent, event) in [
            (&TORRENT_1, ""),
            (&TORRENT_1, "stopped"),
            (&TORRENT_2, "started"),
        ] {
            assert_eq!(
                announce(&service, BP_USER, torrent, 1, 1000, event).await,
                Err(USER_NOT_FOUND.to_string())
            );
        }
    }
    assert_eq!(
        announce(&service, LOW_BP_USER, &TORRENT_1, 1, 1000, "started").await,
        Ok(())
    );

    let user = APIInsertUser {
        id: 10,
        passkey: BP_USER.parse().expect("valid passkey"),
        max_snatches_per_day: Some(1),
    };
    assert_eq!(api_put(&service, "/api/users", user).await, StatusCode::OK);

    assert_eq!(
        announce(&service, BP_USER, &TORRENT_1, 1, 1000, "").await,
        Ok(())
    );
    // the snatch made before the deletion still counts
    assert_eq!(
        announce(&service, BP_USER, &TORRENT_2, 1, 1000, "started").await,
        snatch_limit_reached(1)
    );
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_delete_user_without_effect_on_the_existing_users(pool: PgPool) {
    let service = create_test_app(pool).await;

    for (user_id, api_key, status) in [
        (999, Some(API_KEY), StatusCode::OK),
        (10, None, StatusCode::UNAUTHORIZED),
        (10, Some(""), StatusCode::UNAUTHORIZED),
        (
            10,
            Some("wrong_api_key_of_32_characters__"),
            StatusCode::UNAUTHORIZED,
        ),
    ] {
        assert_eq!(delete_user(&service, user_id, api_key).await, status);
        assert_eq!(
            announce(&service, BP_USER, &TORRENT_1, 1, 1000, "started").await,
            Ok(()),
            "{user_id} {api_key:?}"
        );
    }
}

const TORRENT_3: [u8; 20] =
    *b"\x33\x44\x55\x66\x77\x88\x99\x00\x11\xAA\xBB\xCC\xDD\xEE\xFF\x00\x11\x22\x33\x66";

/// The interval is random between announce_min and announce_max: with a single possible value the
/// whole response can be compared.
fn fixed_interval_config() -> Config {
    let mut config = common::test_config();
    config.tracker.announce_max = config.tracker.announce_min;
    config
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_peers_returned_to_leechers_and_seeders(pool: PgPool) {
    let tracker = common::create_test_tracker(pool, fixed_interval_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;

    let announce = async |passkey, peer, ip: &str, port, left| {
        let ip = ip.parse().expect("valid ip");
        let query = format!("port={port}&uploaded=0&downloaded=0&left={left}");
        announce_from(&service, ip, passkey, &TORRENT_1, peer, &query)
            .await
            .expect("accepted announce")
    };

    // Nothing to give to a seeder as long as nobody is leeching
    announce(LOW_BP_USER, 1, "10.0.0.1", 6881, 0).await;
    assert_eq!(
        announce(BP_USER, 1, "10.0.1.1", 1, 0).await.as_ref(),
        b"d8:completei2e10:downloadedi0e10:incompletei0e8:intervali1800e12:min intervali1800e5:peers0:e"
    );

    announce(LOW_BP_USER, 2, "10.0.0.2", 51413, 1000).await;
    announce(LOW_BP_USER, 3, "2001:db8::1", 6969, 0).await;
    announce(LOW_BP_USER, 4, "2001:db8::2", 258, 1000).await;
    announce(LOW_BP_USER, 5, "10.0.0.5", 5, 0).await;
    announce(LOW_BP_USER, 6, "10.0.0.6", 6, 1000).await;
    for (index, peer) in tracker.torrents.lock()[&1].peers.iter_mut() {
        if [5, 6].contains(&index.peer_id[19]) {
            peer.updated_at -= Duration::hours(2);
        }
    }
    reap(&tracker).await;

    // The user's own seeder is counted but not returned
    assert_eq!(
        announce(BP_USER, 2, "10.0.1.2", 2, 1000).await.as_ref(),
        b"d8:completei3e10:downloadedi0e10:incompletei3e8:intervali1800e12:min intervali1800e\
        5:peers12:\x0A\x00\x00\x01\x1A\xE1\x0A\x00\x00\x02\xC8\xD5\
        6:peers636:\
        \x20\x01\x0D\xB8\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x1B\x39\
        \x20\x01\x0D\xB8\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x02\x01\x02e"
    );
    assert_eq!(
        announce(BP_USER, 1, "10.0.1.1", 1, 0).await.as_ref(),
        b"d8:completei3e10:downloadedi0e10:incompletei3e8:intervali1800e12:min intervali1800e\
        5:peers6:\x0A\x00\x00\x02\xC8\xD5\
        6:peers618:\
        \x20\x01\x0D\xB8\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x02\x01\x02e"
    );
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_numwant_limits_the_returned_peers(pool: PgPool) {
    let mut config = common::test_config();
    config.tracker.numwant_default = 2;
    config.tracker.numwant_max = 5;
    let tracker = common::create_test_tracker(pool, config).await;
    let service = test::init_service(App::new().app_data(tracker).configure(init)).await;

    // The ports 1 to 3 are the ones of the seeders, 4 to 6 the ones of the leechers
    for peer in 1..=6 {
        let left = if peer <= 3 { 0 } else { 1000 };
        let query = format!("port={peer}&uploaded=0&downloaded=0&left={left}");
        announce_from(&service, LOCALHOST, LOW_BP_USER, &TORRENT_1, peer, &query)
            .await
            .expect("accepted announce");
    }

    for (params, seeders, leechers) in [
        ("left=1000", 2, 0),
        ("left=1000&numwant=0", 0, 0),
        ("left=1000&numwant=1", 1, 0),
        ("left=1000&numwant=3", 3, 0),
        ("left=1000&numwant=4", 3, 1),
        ("left=1000&numwant=5", 3, 2),
        ("left=1000&numwant=6", 3, 2),
        ("left=1000&numwant=1000000", 3, 2),
        ("left=0&numwant=2", 0, 2),
        ("left=0&numwant=5", 0, 3),
        ("left=0&numwant=5&event=stopped", 0, 0),
    ] {
        let query = format!("port=7&uploaded=0&downloaded=0&{params}");
        let body = announce_from(&service, LOCALHOST, BP_USER, &TORRENT_1, 1, &query)
            .await
            .expect("accepted announce");
        let response: AnnounceResponse =
            serde_bencode::from_bytes(&body).expect("Failed to decode response");
        let mut ports: Vec<u8> = response
            .peers
            .unwrap_or_default()
            .chunks(6)
            .map(|peer| peer[5])
            .collect();
        ports.sort_unstable();
        ports.dedup();
        assert_eq!(
            (
                ports.iter().filter(|port| (1..=3).contains(*port)).count(),
                ports.iter().filter(|port| (4..=6).contains(*port)).count(),
                ports.len()
            ),
            (seeders, leechers, seeders + leechers),
            "{params}"
        );
    }
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_announcing_too_early_returns_no_peers_but_is_credited(pool: PgPool) {
    let mut config = fixed_interval_config();
    config.tracker.announce_min_enforced = 1740;
    let tracker = common::create_test_tracker(pool.clone(), config).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;

    let announce = async |passkey, transferred, left, event| {
        let query = format!(
            "port=258&uploaded={transferred}&downloaded={transferred}&left={left}&event={event}"
        );
        announce_from(&service, LOCALHOST, passkey, &TORRENT_1, 1, &query)
            .await
            .expect("accepted announce")
    };
    let age_peers = |seconds| {
        for peer in tracker.torrents.lock()[&1].peers.values_mut() {
            peer.updated_at -= Duration::seconds(seconds);
        }
    };
    const LEECHING: &[u8] = b"d8:completei0e10:downloadedi0e10:incompletei2e8:intervali1800e12:min intervali1800e5:peers6:\x7F\x00\x00\x01\x01\x02e";
    const LEECHING_TOO_EARLY: &[u8] = b"d8:completei0e10:downloadedi0e10:incompletei0e8:intervali1800e12:min intervali1800e5:peers0:e";
    const SEEDING: &[u8] = b"d8:completei1e10:downloadedi1e10:incompletei1e8:intervali1800e12:min intervali1800e5:peers6:\x7F\x00\x00\x01\x01\x02e";
    const SEEDING_TOO_EARLY: &[u8] = b"d8:completei0e10:downloadedi1e10:incompletei0e8:intervali1800e12:min intervali1800e5:peers0:e";

    announce(LOW_BP_USER, 0, 1000, "started").await;
    for (n, (seconds_since_previous, left, event, expected)) in [
        (0, 1000, "started", LEECHING),
        (0, 1000, "", LEECHING_TOO_EARLY),
        (1700, 1000, "", LEECHING_TOO_EARLY),
        (1740, 1000, "", LEECHING),
        // only the first completed event is allowed at any time
        (0, 0, "completed", SEEDING),
        (0, 0, "completed", SEEDING_TOO_EARLY),
        (0, 0, "", SEEDING_TOO_EARLY),
        (1740, 0, "completed", SEEDING),
    ]
    .into_iter()
    .enumerate()
    {
        age_peers(seconds_since_previous);
        assert_eq!(
            announce(BP_USER, n * 100, left, event).await.as_ref(),
            expected,
            "{event:?} after {seconds_since_previous}s"
        );
        flush(&tracker).await;
        let credited: (i64, i64) =
            sqlx::query_as("SELECT uploaded, downloaded - 1 FROM users WHERE id = 10")
                .fetch_one(&pool)
                .await
                .expect("Failed to query user");
        assert_eq!(credited, (n as i64 * 100, n as i64 * 100), "announce {n}");
    }
}

#[sqlx::test]
async fn test_client_ip_comes_from_the_reverse_proxy_header(pool: PgPool) {
    const HEADER: &str = "X-Forwarded-For";
    let mut config = common::test_config();
    config.tracker.reverse_proxy_client_ip_header_name = Some(HEADER.to_owned());
    let behind_proxy = common::create_test_tracker(pool.clone(), config).await;
    let exposed = common::create_test_tracker(pool, common::test_config()).await;

    for (lines, expected) in [
        (["1.1.1.1", "203.0.113.7"], Ok("203.0.113.7")),
        (
            ["1.1.1.1, 2.2.2.2", "3.3.3.3, 203.0.113.7"],
            Ok("203.0.113.7"),
        ),
        // no fallback to the line that the client can forge
        (["1.1.1.1", "unknown"], Err("Internal tracker error.")),
    ] {
        let mut req = test::TestRequest::get()
            .app_data(behind_proxy.clone())
            .peer_addr(SocketAddr::new(LOCALHOST, 0));
        for line in lines {
            req = req.append_header((HEADER, line));
        }
        let client_ip = ClientIp::extract(&req.to_http_request()).await;
        assert_eq!(
            client_ip
                .map(|ip| ip.0.to_string())
                .map_err(|error| error.to_string()),
            expected.map(str::to_owned).map_err(str::to_owned),
            "{lines:?}"
        );
    }

    for (tracker, header, expected) in [
        (&behind_proxy, Some("203.0.113.7"), Some("203.0.113.7")),
        (&behind_proxy, Some("2001:db8::1"), Some("2001:db8::1")),
        // the first addresses are the ones that the client can forge
        (
            &behind_proxy,
            Some("1.1.1.1, 2.2.2.2 ,  203.0.113.7 "),
            Some("203.0.113.7"),
        ),
        (
            &behind_proxy,
            Some("garbage,203.0.113.7"),
            Some("203.0.113.7"),
        ),
        (&behind_proxy, Some("203.0.113.7, unknown"), None),
        (&behind_proxy, Some("203.0.113.7,"), None),
        (&behind_proxy, Some("203.0.113.7:6881"), None),
        (&behind_proxy, Some(""), None),
        (&behind_proxy, None, None),
        (&exposed, Some("203.0.113.7"), Some("127.0.0.1")),
        (&exposed, None, Some("127.0.0.1")),
    ] {
        let mut req = test::TestRequest::get()
            .app_data(tracker.clone())
            .peer_addr(SocketAddr::new(LOCALHOST, 0));
        if let Some(header) = header {
            req = req.insert_header((HEADER, header));
        }
        let client_ip = ClientIp::extract(&req.to_http_request()).await;
        assert_eq!(
            client_ip
                .map(|ip| ip.0.to_string())
                .map_err(|error| error.to_string()),
            expected
                .map(str::to_owned)
                .ok_or("Internal tracker error.".to_owned()),
            "{header:?}"
        );
    }
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_stopped_unknown_peer_succeeds_without_effect_on_the_stats(pool: PgPool) {
    let tracker = common::create_test_tracker(pool.clone(), fixed_interval_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;
    for (passkey, left) in [(LOW_BP_USER, 0), (BP_USER, 1000)] {
        assert_eq!(
            announce(&service, passkey, &TORRENT_1, 1, left, "started").await,
            Ok(())
        );
    }

    for left in [0, 1000] {
        let query = format!("port=1&uploaded=500&downloaded=700&left={left}&event=stopped");
        let body = announce_from(&service, LOCALHOST, BP_USER, &TORRENT_1, 2, &query).await;
        assert_eq!(
            body.expect("accepted announce").as_ref(),
            b"d8:completei1e10:downloadedi0e10:incompletei1e8:intervali1800e12:min intervali1800e5:peers0:e"
        );
    }
    assert_eq!(tracker.torrents.lock()[&1].peers.len(), 2);

    flush(&tracker).await;
    let torrent: (i64, i64, i32) =
        sqlx::query_as("SELECT seeders, leechers, times_completed FROM torrents WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("Failed to query torrent");
    assert_eq!(torrent, (1, 1, 0));
    // users start with 1 byte downloaded
    let user: (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT uploaded, real_uploaded, downloaded, real_downloaded FROM users WHERE id = 10",
    )
    .fetch_one(&pool)
    .await
    .expect("Failed to query user");
    assert_eq!(user, (0, 0, 1, 1));
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_malformed_query_parameters_are_refused(pool: PgPool) {
    let tracker = common::create_test_tracker(pool, common::test_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;

    let info_hash = url_encode_info_hash(&TORRENT_1);
    let valid = [
        ("info_hash", info_hash.as_str()),
        ("peer_id", "-lt0F01-111111111111"),
        ("port", "6969"),
        ("uploaded", "0"),
        ("downloaded", "0"),
        ("left", "0"),
        ("event", "started"),
        ("compact", "1"),
        ("numwant", "10"),
    ];
    // Announces with one of the parameters replaced, or removed when there is no value
    let announce = async |name: &str, value: Option<&str>| {
        let query: Vec<String> = valid
            .iter()
            .filter_map(|&(key, valid_value)| {
                let value = if key == name { value? } else { valid_value };
                Some(format!("{key}={value}"))
            })
            .collect();
        let req = test::TestRequest::get()
            .uri(&format!("/announce/{BP_USER}?{}", query.join("&")))
            .insert_header(("User-Agent", "test-agent/1.0"))
            .peer_addr(SocketAddr::new(LOCALHOST, 0))
            .to_request();
        let body = test::read_body(test::call_service(&service, req).await).await;
        serde_bencode::from_bytes::<WrappedError>(&body)
            .ok()
            .map(|error| error.failure_reason)
    };

    for (name, value, failure_reason) in [
        ("info_hash", None, "missing info_hash"),
        ("info_hash", Some(""), "invalid info_hash"),
        (
            "info_hash",
            Some("1234567890123456789"),
            "invalid info_hash",
        ),
        (
            "info_hash",
            Some("123456789012345678901"),
            "invalid info_hash",
        ),
        ("peer_id", None, "missing peer_id"),
        ("peer_id", Some("-lt0F01-11111111111"), "invalid peer id"),
        ("peer_id", Some("-lt0F01-1111111111111"), "invalid peer id"),
        ("port", None, "missing port"),
        ("port", Some(""), "invalid port"),
        ("port", Some("-1"), "invalid port"),
        ("port", Some("65536"), "invalid port"),
        ("uploaded", None, "Uploaded value is missing."),
        ("uploaded", Some("-1"), "invalid uploaded"),
        ("downloaded", None, "Downloaded value is missing."),
        ("downloaded", Some("1.5"), "invalid downloaded"),
        ("left", None, "Query parameter 'left' is missing."),
        ("left", Some("-1"), "invalid left"),
        // u64::MAX + 1
        ("left", Some("18446744073709551616"), "invalid left"),
        // 1 PiB + 1
        ("uploaded", Some("1125899906842625"), "invalid uploaded"),
        ("downloaded", Some("1125899906842625"), "invalid downloaded"),
        ("event", Some("finished"), "invalid event"),
        ("compact", Some("0"), "only compact=1 supported"),
        ("compact", Some("yes"), "invalid compact"),
        ("numwant", Some("-1"), "invalid numwant"),
    ] {
        assert_eq!(
            announce(name, value).await.as_deref(),
            Some(failure_reason),
            "{name}={value:?}"
        );
    }
    assert!(tracker.torrents.lock()[&1].peers.is_empty());

    for (name, value) in [
        ("port", Some("65535")),
        ("uploaded", Some("1125899906842624")),
        ("downloaded", Some("1125899906842624")),
        ("left", Some("9223372036854775807")),
        ("left", Some("18446744073709551615")),
        ("event", None),
        ("event", Some("")),
        ("event", Some("paused")),
        ("compact", None),
        ("numwant", None),
    ] {
        assert_eq!(announce(name, value).await, None, "{name}={value:?}");
    }
    assert_eq!(tracker.torrents.lock()[&1].peers.len(), 1);
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group"
))]
async fn test_torrent_inserted_by_the_backend_can_be_announced(pool: PgPool) {
    let tracker = common::create_test_tracker(pool.clone(), common::test_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;
    // uploaded after the tracker started
    execute(&pool, include_str!("fixtures/with_test_torrent_2.sql")).await;

    let factors = APIUpdateTorrentFactors {
        upload_factor: 100,
        download_factor: 100,
    };
    assert_eq!(
        api_put(&service, "/api/torrents/2/up-down-factors", factors).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        announce(&service, BP_USER, &TORRENT_2, 1, 1000, "started").await,
        Err("InfoHash not found.".to_string())
    );

    let torrent = APIInsertTorrent {
        id: 2,
        info_hash: InfoHash(TORRENT_2),
        is_deleted: false,
        seeders: 0,
        leechers: 0,
        times_completed: 0,
        download_factor: 50,
        upload_factor: 200,
    };
    assert_eq!(
        api_put(&service, "/api/torrents", torrent).await,
        StatusCode::OK
    );
    for (transferred, event) in [(0, "started"), (1000, "")] {
        let query = format!(
            "port=1&uploaded={transferred}&downloaded={transferred}&left=1000&event={event}"
        );
        announce_from(&service, LOCALHOST, BP_USER, &TORRENT_2, 1, &query)
            .await
            .expect("accepted announce");
    }
    flush(&tracker).await;

    let activity: (i32, i32, i64, i64) =
        sqlx::query_as("SELECT torrent_id, user_id, uploaded, downloaded FROM torrent_activities")
            .fetch_one(&pool)
            .await
            .expect("Failed to query activity");
    assert_eq!(activity, (2, 10, 2000, 500));
    let leechers: i64 = sqlx::query_scalar("SELECT leechers FROM torrents WHERE id = 2")
        .fetch_one(&pool)
        .await
        .expect("Failed to query torrent");
    assert_eq!(leechers, 1);
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_info_hashes_reload_only_replaces_the_info_hashes(pool: PgPool) {
    let tracker = common::create_test_tracker(pool.clone(), common::test_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;
    announce(&service, BP_USER, &TORRENT_1, 1, 1000, "started")
        .await
        .expect("accepted announce");
    let pending_updates = tracker.torrent_updates.lock().records.len();
    assert_eq!(pending_updates, 1);

    // inserted by the backend, but missing from the result of the reload's query
    tracker.infohash2id.write().insert(InfoHash(TORRENT_2), 2);
    let new_info_hash = [0xAB; 20];
    sqlx::query("UPDATE torrents SET info_hash = $1 WHERE id = 1")
        .bind(new_info_hash.as_slice())
        .execute(&pool)
        .await
        .expect("Failed to update the info hash");
    let req = test::TestRequest::post()
        .uri("/api/reload/info-hashes")
        .insert_header(("x-api-key", API_KEY))
        .to_request();
    assert_eq!(
        test::call_service(&service, req).await.status(),
        StatusCode::OK
    );

    assert_eq!(
        tracker.infohash2id.read().get(&InfoHash(TORRENT_2)),
        Some(&2)
    );
    assert_eq!(tracker.torrents.lock()[&1].peers.len(), 1);
    assert_eq!(
        tracker.torrent_updates.lock().records.len(),
        pending_updates
    );
    assert_eq!(
        announce(&service, BP_USER, &TORRENT_1, 1, 1000, "").await,
        Err("InfoHash not found.".to_string())
    );
    announce(&service, BP_USER, &new_info_hash, 1, 1000, "")
        .await
        .expect("accepted announce");
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_torrent_2",
    "with_test_torrent_3"
))]
async fn test_max_snatches_per_day_update_applies_to_the_next_announce(pool: PgPool) {
    let service = create_test_app(pool).await;
    let set_limit = async |user_id: u32, max_snatches_per_day| {
        let payload = APIUpdateUserMaxSnatchesPerDay {
            id: user_id,
            max_snatches_per_day,
        };
        let uri = format!("/api/users/{user_id}/max-snatches-per-day");
        api_put(&service, &uri, payload).await
    };

    assert_eq!(set_limit(999, Some(1)).await, StatusCode::NOT_FOUND);

    for (limit, torrent, expected) in [
        (Some(0), &TORRENT_1, snatch_limit_reached(0)),
        (Some(1), &TORRENT_1, Ok(())),
        (Some(1), &TORRENT_2, snatch_limit_reached(1)),
        (Some(2), &TORRENT_2, Ok(())),
        (Some(2), &TORRENT_3, snatch_limit_reached(2)),
        (None, &TORRENT_3, Ok(())),
    ] {
        assert_eq!(set_limit(10, limit).await, StatusCode::OK);
        assert_eq!(
            announce(&service, BP_USER, torrent, 1, 1000, "started").await,
            expected,
            "limit {limit:?}"
        );
    }
}

/// Passkey of the user inserted by `with_test_user`
const TEST_USER: &str = "d2037c66dd3e13044e0d2f9b891c3837";

const INSUFFICIENT_BONUS_POINTS: &str =
    "Not enough bonus points to download this torrent (cost: 50 BP).";

/// (user id, active, seeder) of all the peers
async fn stored_peers(pool: &PgPool) -> Vec<(i32, bool, bool)> {
    sqlx::query_as("SELECT user_id, active, seeder FROM peers ORDER BY user_id, peer_id")
        .fetch_all(pool)
        .await
        .expect("Failed to query peers")
}

#[sqlx::test]
async fn test_user_agents_that_can_not_be_stored_are_refused(_pool: PgPool) {
    for (user_agent, expected) in [
        (vec![b'a'; 64], Ok(())),
        (
            vec![b'a'; 65],
            Err("The user agent of this client is too long."),
        ),
        ("é".into(), Err("not decodable as utf-8")),
        (vec![0xff], Err("not decodable as utf-8")),
    ] {
        let value = HeaderValue::from_bytes(&user_agent).expect("valid header");
        let req = test::TestRequest::get()
            .insert_header(("User-Agent", value))
            .to_http_request();
        assert_eq!(
            UserAgent::extract(&req)
                .await
                .map(|_| ())
                .map_err(|error| error.to_string()),
            expected.map_err(str::to_owned),
            "{user_agent:?}"
        );
    }
    // the http library already refuses the NUL bytes, which postgres can't store
    assert!(HeaderValue::from_bytes(b"client\0").is_err());
}

/// A client whose announce was refused still sends its stopped event.
#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_stopped_unknown_peer_does_not_make_the_snatch_free(pool: PgPool) {
    let tracker = common::create_test_tracker(pool.clone(), common::test_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;

    for _ in 0..2 {
        assert_eq!(
            announce(&service, LOW_BP_USER, &PAID_TORRENT, 1, 1000, "started").await,
            Err(INSUFFICIENT_BONUS_POINTS.to_owned())
        );
        for left in [1000, 0] {
            assert_eq!(
                announce(&service, LOW_BP_USER, &PAID_TORRENT, 1, left, "stopped").await,
                Ok(())
            );
        }
        flush(&tracker).await;
        assert_eq!(stored_peers(&pool).await, []);
        let activities: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM torrent_activities")
            .fetch_one(&pool)
            .await
            .expect("Failed to count activities");
        assert_eq!(activities, 0);
    }
    assert_eq!(bonus_points_logs(&pool).await, []);
}

#[sqlx::test(fixtures(
    "with_test_user_bonus_points",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_stop_of_a_known_peer_is_stored_after_a_restart(pool: PgPool) {
    let tracker = common::create_test_tracker(pool.clone(), common::test_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;
    for (passkey, left) in [(BP_USER, 1000), (LOW_BP_USER, 0)] {
        assert_eq!(
            announce(&service, passkey, &TORRENT_1, 1, left, "started").await,
            Ok(())
        );
    }
    flush(&tracker).await;
    assert_eq!(
        stored_peers(&pool).await,
        [(10, true, false), (11, true, true)]
    );

    let tracker = common::create_test_tracker(pool.clone(), common::test_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;
    // the retry is from a peer that is not in memory anymore
    for _ in 0..2 {
        for (passkey, left) in [(BP_USER, 1000), (LOW_BP_USER, 0)] {
            assert_eq!(
                announce(&service, passkey, &TORRENT_1, 1, left, "stopped").await,
                Ok(())
            );
        }
        flush(&tracker).await;
        assert_eq!(
            stored_peers(&pool).await,
            [(10, false, false), (11, false, true)]
        );
    }
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_2",
    "with_test_torrent_snatch_cost"
))]
async fn test_leeching_after_seeding_is_charged_and_limited_once(pool: PgPool) {
    execute(
        &pool,
        "UPDATE users SET max_snatches_per_day = 1 WHERE id IN (10, 11)",
    )
    .await;
    let mut config = common::test_config();
    config.tracker.max_peers_per_torrent_per_user = 1;
    let tracker = common::create_test_tracker(pool.clone(), config).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;

    // The peer is already one of the peers of the user, the limit of 1 does not refuse it
    for (left, event) in [(0, "started"), (1000, ""), (900, ""), (0, ""), (1000, "")] {
        assert_eq!(
            announce(&service, BP_USER, &PAID_TORRENT, 1, left, event).await,
            Ok(()),
            "{left}"
        );
    }
    assert_eq!(bonus_points_logs(&pool).await, [(10, -50, 100)]);
    assert!(balances(&pool).await.contains(&(10, 50)));

    // The only daily snatch is used
    for (left, expected) in [(0, Ok(())), (1000, snatch_limit_reached(1))] {
        assert_eq!(
            announce(&service, BP_USER, &TORRENT_2, 1, left, "").await,
            expected
        );
    }

    // A refused peer stays a seeder: retrying is refused too, and does not use the daily snatch
    for (torrent, left, expected) in [
        (&PAID_TORRENT, 0, Ok(())),
        (
            &PAID_TORRENT,
            1000,
            Err(INSUFFICIENT_BONUS_POINTS.to_owned()),
        ),
        (
            &PAID_TORRENT,
            1000,
            Err(INSUFFICIENT_BONUS_POINTS.to_owned()),
        ),
        (&TORRENT_2, 0, Ok(())),
        (&TORRENT_2, 1000, Ok(())),
    ] {
        assert_eq!(
            announce(&service, LOW_BP_USER, torrent, 1, left, "").await,
            expected
        );
    }
    assert_eq!(bonus_points_logs(&pool).await, [(10, -50, 100)]);
}

/// Seeders downloading again, because they deleted files for example, already paid.
#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_user_low_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_leeching_after_seeding_is_free_when_nothing_is_owed(pool: PgPool) {
    execute(
        &pool,
        "UPDATE torrents SET created_by_id = (SELECT id FROM users WHERE username = 'test_user')",
    )
    .await;
    // completed before the snatch costs were logged
    insert_completed_activity(&pool, 100, 11).await;

    for setting in [
        "UPDATE arcadia_settings SET charge_bonus_points_on_resnatch = FALSE",
        "UPDATE arcadia_settings SET charge_bonus_points_on_resnatch = TRUE",
    ] {
        execute(&pool, setting).await;
        execute(&pool, "DELETE FROM bonus_points_logs").await;
        execute(&pool, "DELETE FROM torrent_activities WHERE user_id != 11").await;
        execute(&pool, "DELETE FROM peers").await;
        execute(&pool, "UPDATE users SET bonus_points = 100 WHERE id = 10").await;
        let tracker = common::create_test_tracker(pool.clone(), common::test_config()).await;
        let service =
            test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;

        for (passkey, left, event) in [
            (BP_USER, 1000, "started"),
            (BP_USER, 0, "completed"),
            (BP_USER, 1000, ""),
            (LOW_BP_USER, 0, "started"),
            (LOW_BP_USER, 1000, ""),
            (TEST_USER, 0, "started"),
            (TEST_USER, 1000, ""),
        ] {
            assert_eq!(
                announce(&service, passkey, &PAID_TORRENT, 1, left, event).await,
                Ok(()),
                "{setting} {passkey} {left}"
            );
            flush(&tracker).await;
        }
        // only the first leech of the user who had not completed the torrent yet
        assert_eq!(
            bonus_points_logs(&pool).await,
            [(10, -50, 100)],
            "{setting}"
        );
    }
}

/// Nothing is flushed, unless the test says so: only the payment itself tells that it was made.
#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_snatch_cost_is_paid_once_before_the_flush(pool: PgPool) {
    for (setting, charges_after_completing) in [
        (
            "UPDATE arcadia_settings SET charge_bonus_points_on_resnatch = FALSE",
            1,
        ),
        (
            "UPDATE arcadia_settings SET charge_bonus_points_on_resnatch = TRUE",
            2,
        ),
    ] {
        execute(&pool, setting).await;
        execute(&pool, "DELETE FROM bonus_points_logs").await;
        execute(&pool, "DELETE FROM torrent_activities").await;
        execute(&pool, "DELETE FROM peers").await;
        // enough for the first charge only
        execute(&pool, "UPDATE users SET bonus_points = 49 WHERE id = 10").await;
        let service = create_test_app(pool.clone()).await;

        // a refused charge is not a payment
        for _ in 0..2 {
            assert_eq!(
                announce(&service, BP_USER, &PAID_TORRENT, 1, 1000, "started").await,
                Err(INSUFFICIENT_BONUS_POINTS.to_owned())
            );
        }

        execute(&pool, "UPDATE users SET bonus_points = 1000 WHERE id = 10").await;
        for (peer, event) in [
            (1, "started"),
            (2, "started"),
            (1, "stopped"),
            (1, "started"),
        ] {
            assert_eq!(
                announce(&service, BP_USER, &PAID_TORRENT, peer, 1000, event).await,
                Ok(())
            );
        }
        // the tracker crashes before the flush
        let tracker = common::create_test_tracker(pool.clone(), common::test_config()).await;
        let service =
            test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;
        assert_eq!(
            announce(&service, BP_USER, &PAID_TORRENT, 1, 1000, "started").await,
            Ok(())
        );
        assert_eq!(
            bonus_points_logs(&pool).await,
            [(10, -50, 100)],
            "{setting}"
        );
        assert!(balances(&pool).await.contains(&(10, 950)), "{setting}");

        for event in ["completed", "stopped"] {
            assert_eq!(
                announce(&service, BP_USER, &PAID_TORRENT, 1, 0, event).await,
                Ok(())
            );
        }
        flush(&tracker).await;
        for peer in [3, 4] {
            assert_eq!(
                announce(&service, BP_USER, &PAID_TORRENT, peer, 1000, "started").await,
                Ok(())
            );
        }
        assert_eq!(
            bonus_points_logs(&pool).await,
            vec![(10, -50, 100); charges_after_completing],
            "{setting}"
        );
    }
}

/// The peers row is erased when the peer has been silent for too long, only the activity is left.
#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_leech_started_during_a_freeleech_is_not_charged_later(pool: PgPool) {
    execute(
        &pool,
        "UPDATE torrents SET download_factor = 0, bonus_points_snatch_cost = 0 WHERE id = 100",
    )
    .await;
    let tracker = common::create_test_tracker(pool.clone(), common::test_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;
    for (downloaded, left) in [(0, 1000), (400, 600)] {
        let query = format!("port=1&uploaded=0&downloaded={downloaded}&left={left}");
        announce_from(&service, LOCALHOST, BP_USER, &PAID_TORRENT, 1, &query)
            .await
            .expect("accepted announce");
    }
    flush(&tracker).await;
    let downloaded: (i64, i64) =
        sqlx::query_as("SELECT downloaded, real_downloaded FROM torrent_activities")
            .fetch_one(&pool)
            .await
            .expect("Failed to query activity");
    assert_eq!(downloaded, (0, 400));

    execute(&pool, "DELETE FROM peers").await;
    execute(
        &pool,
        "UPDATE torrents SET download_factor = 100, bonus_points_snatch_cost = 50 WHERE id = 100",
    )
    .await;
    let service = create_test_app(pool.clone()).await;
    assert_eq!(
        announce(&service, BP_USER, &PAID_TORRENT, 2, 600, "started").await,
        Ok(())
    );
    assert_eq!(bonus_points_logs(&pool).await, []);
    assert!(balances(&pool).await.contains(&(10, 100)));
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost"
))]
async fn test_only_the_paid_torrents_wait_for_the_user_row(pool: PgPool) {
    let service = create_test_app(pool.clone()).await;
    let mut lock = pool.begin().await.expect("Failed to begin");
    sqlx::query("SELECT id FROM users WHERE id = 10 FOR UPDATE")
        .execute(&mut *lock)
        .await
        .expect("Failed to lock");
    let started = |peer| {
        tokio::time::timeout(
            std::time::Duration::from_secs(1),
            announce(&service, BP_USER, &PAID_TORRENT, peer, 1000, "started"),
        )
    };

    assert!(started(1).await.is_err());
    execute(
        &pool,
        "UPDATE torrents SET bonus_points_snatch_cost = 0 WHERE id = 100",
    )
    .await;
    assert_eq!(started(2).await.expect("no wait"), Ok(()));
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent_snatch_cost",
    "with_bonus_transfer_to_uploader"
))]
async fn test_concurrent_peers_of_a_user_pay_the_snatch_cost_once(pool: PgPool) {
    let service = create_test_app(pool.clone()).await;
    let started = |peer| announce(&service, BP_USER, &PAID_TORRENT, peer, 1000, "started");
    let results = tokio::join!(started(1), started(2), started(3), started(4));
    assert_eq!(results, (Ok(()), Ok(()), Ok(()), Ok(())));
    assert_eq!(
        bonus_points_logs(&pool).await,
        [(1, 50, 100), (10, -50, 100)]
    );
    assert!(balances(&pool).await.contains(&(10, 50)));
}

#[sqlx::test(fixtures(
    "with_test_user",
    "with_test_user_bonus_points",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent"
))]
async fn test_client_not_in_whitelist_is_refused_and_recorded(pool: PgPool) {
    let tracker = common::create_test_tracker(pool.clone(), common::test_config()).await;
    let service = test::init_service(App::new().app_data(tracker.clone()).configure(init)).await;

    let info_hash = url_encode_info_hash(&TORRENT_1);
    for (peer_id, allowed) in [
        ("-TR3000-111111111111", false),
        // another version of an allowed client
        ("-lt0F02-111111111111", false),
        // allowed prefix, but not at the start
        ("-XXlt0F01-1111111111", false),
        ("-qB4500-111111111111", true),
    ] {
        let req = test::TestRequest::get()
            .uri(&format!(
                "/announce/{BP_USER}?info_hash={info_hash}&peer_id={peer_id}&port=6969&uploaded=0&downloaded=0&left=0"
            ))
            .insert_header(("User-Agent", "test-agent/1.0"))
            .peer_addr(SocketAddr::new(LOCALHOST, 0))
            .to_request();
        let body = test::read_body(test::call_service(&service, req).await).await;
        let failure_reason = serde_bencode::from_bytes::<WrappedError>(&body)
            .ok()
            .map(|error| error.failure_reason);
        let expected = (!allowed).then_some("torrent client not in whitelist");
        assert_eq!(failure_reason.as_deref(), expected, "{peer_id}");
    }
    flush(&tracker).await;

    let peers: Vec<Vec<u8>> = sqlx::query_scalar("SELECT peer_id FROM peers")
        .fetch_all(&pool)
        .await
        .expect("Failed to query peers");
    assert_eq!(peers, [b"-qB4500-111111111111"]);
    let errors: Vec<(i32, i32, String, Vec<u8>, i64)> = sqlx::query_as(
        "SELECT user_id, torrent_id, error_code::text, peer_id, occurrences FROM announce_errors",
    )
    .fetch_all(&pool)
    .await
    .expect("Failed to query announce errors");
    assert_eq!(
        errors,
        [(
            10,
            1,
            "torrent_client_not_in_whitelist".to_owned(),
            b"-XXlt0F01-1111111111".to_vec(),
            3
        )]
    );
}
