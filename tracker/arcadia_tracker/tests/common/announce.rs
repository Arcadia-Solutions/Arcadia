use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use actix_http::Request;
use actix_web::{
    Error,
    dev::{Service, ServiceResponse},
    http::StatusCode,
    test,
    web::Bytes,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

pub(crate) const TORRENT_1: [u8; 20] =
    *b"\x11\x22\x33\x44\x55\x66\x77\x88\x99\xAA\xBB\xCC\xDD\xEE\xFF\x00\x11\x22\x33\x44";
/// Passkey of user 10
pub(crate) const BP_USER: &str = "f4037c66dd3e13044e0d2f9b891c3839";
/// Passkey of user 11
pub(crate) const LOW_BP_USER: &str = "g5037c66dd3e13044e0d2f9b891c3840";
pub(crate) const API_KEY: &str = "amazing_api_key_of_32_characters";
pub(crate) const LOCALHOST: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

#[derive(Debug, Deserialize)]
pub(crate) struct WrappedError {
    #[serde(rename = "failure reason")]
    pub(crate) failure_reason: String,
}

/// URL-encodes the info_hash bytes
pub(crate) fn url_encode_info_hash(info_hash: &[u8; 20]) -> String {
    percent_encoding::percent_encode(info_hash, percent_encoding::NON_ALPHANUMERIC).to_string()
}

/// Creates a valid peer_id for testing (must be 20 bytes)
/// Uses libtorrent format which starts with '-' followed by client identifier
pub(crate) fn test_peer_id() -> [u8; 20] {
    let mut peer_id = [0u8; 20];
    peer_id[0] = b'-';
    // Use '-lt0F01-' prefix which is in the allowed clients list
    peer_id[1..8].copy_from_slice(b"lt0F01-");
    // Fill rest with test data
    peer_id[8..].fill(b'1');
    peer_id
}

/// Announces from `ip` with the `peer`th peer_id of the user and the other parameters in `query`.
/// Returns the body of the response, or the failure reason if refused.
pub(crate) async fn announce_from(
    service: &impl Service<Request, Response = ServiceResponse, Error = Error>,
    ip: IpAddr,
    passkey: &str,
    info_hash: &[u8; 20],
    peer: u8,
    query: &str,
) -> Result<Bytes, String> {
    let mut peer_id = test_peer_id();
    peer_id[19] = peer;
    let peer_id = percent_encoding::percent_encode(&peer_id, percent_encoding::NON_ALPHANUMERIC);
    let info_hash = url_encode_info_hash(info_hash);
    let req = test::TestRequest::get()
        .uri(&format!(
            "/announce/{passkey}?info_hash={info_hash}&peer_id={peer_id}&{query}"
        ))
        .insert_header(("User-Agent", "test-agent/1.0"))
        .peer_addr(SocketAddr::new(ip, 0))
        .to_request();

    let body = test::read_body(test::call_service(service, req).await).await;
    match serde_bencode::from_bytes::<WrappedError>(&body) {
        Ok(error) => Err(error.failure_reason),
        Err(_) => Ok(body),
    }
}

/// Request of the backend to the tracker
pub(crate) async fn api_put(
    service: &impl Service<Request, Response = ServiceResponse, Error = Error>,
    uri: &str,
    payload: impl Serialize,
) -> StatusCode {
    let req = test::TestRequest::put()
        .uri(uri)
        .insert_header(("x-api-key", API_KEY))
        .set_json(payload)
        .to_request();
    test::call_service(service, req).await.status()
}

pub(crate) async fn execute(pool: &PgPool, query: &'static str) {
    sqlx::query(query)
        .execute(pool)
        .await
        .expect("Failed to execute query");
}
