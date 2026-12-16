use arcadia_common::error::{Error, Result};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};

pub fn verify_password(password: &str, password_hash: &str) -> Result<()> {
    Argon2::default()
        .verify_password(password.as_bytes(), password_hash)
        .map_err(|_| Error::WrongUsernameOrPassword)
}

/// Hashes a password to a PHC string (Argon2id v19).
#[expect(
    clippy::unwrap_used,
    reason = "hashing only fails on invalid argon2 params, the defaults are valid"
)]
pub fn hash_password(password: &str) -> String {
    Argon2::default()
        .hash_password(password.as_bytes())
        .unwrap()
        .to_string()
}
