use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as BASE64_URL};
use parking_lot::Mutex;
use rand::RngExt as _;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};
use subtle::ConstantTimeEq;

/// Both the authorization codes and the opaque access tokens are only used during the login.
pub const OAUTH_TOKEN_LIFETIME: Duration = Duration::from_secs(600);

/// A single-use authorization code, exchanged for an access token at the token endpoint. The
/// only client and its redirect URI are configured, so neither is stored.
pub struct AuthorizationCode {
    pub user_id: i32,
    pub code_challenge: String,
}

/// Constant-time comparison of a presented client secret against the configured one.
pub fn secrets_match(presented_secret: &str, expected_secret: &str) -> bool {
    presented_secret
        .as_bytes()
        .ct_eq(expected_secret.as_bytes())
        .into()
}

/// Values stored under random tokens until they expire, kept in memory: losing them on a restart
/// only makes the users logging in at that moment start over.
pub struct ExpiringTokens<Value> {
    entries: Mutex<HashMap<String, (Value, Instant)>>,
}

impl<Value> Default for ExpiringTokens<Value> {
    fn default() -> Self {
        Self {
            entries: Mutex::default(),
        }
    }
}

impl<Value> ExpiringTokens<Value> {
    /// Generates 32 random bytes, base64url encoded without padding, and stores `value` under
    /// it until it expires.
    pub fn store_with_new_token(&self, value: Value) -> String {
        let raw_bytes: [u8; 32] = rand::rng().random();
        let token = BASE64_URL.encode(raw_bytes);
        let now = Instant::now();
        let mut entries = self.entries.lock();
        // the expired entries are removed here, there are only as many as logins in the last
        // OAUTH_TOKEN_LIFETIME
        entries.retain(|_, (_, expires_at)| *expires_at > now);
        entries.insert(token.clone(), (value, now + OAUTH_TOKEN_LIFETIME));
        token
    }

    /// Reads the value stored under a token and removes it, so that it can never be used twice.
    pub fn take(&self, token: &str) -> Option<Value> {
        self.entries
            .lock()
            .remove(token)
            .filter(|(_, expires_at)| *expires_at > Instant::now())
            .map(|(value, _)| value)
    }
}

impl<Value: Clone> ExpiringTokens<Value> {
    /// Reads the value stored under a token.
    pub fn find(&self, token: &str) -> Option<Value> {
        self.entries
            .lock()
            .get(token)
            .filter(|(_, expires_at)| *expires_at > Instant::now())
            .map(|(value, _)| value.clone())
    }
}

/// PKCE S256 check: `BASE64URL(SHA256(code_verifier))` must equal the stored challenge.
pub fn pkce_challenge_matches(code_verifier: &str, code_challenge: &str) -> bool {
    BASE64_URL.encode(Sha256::digest(code_verifier.as_bytes())) == code_challenge
}
