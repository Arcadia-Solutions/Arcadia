use arcadia_common::error::{Error, Result};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use lazy_regex::regex;

pub fn validate_email(email: &str) -> Result<()> {
    if !regex!(r"^[^\s@]+@[^\s@]+\.[^\s@]+$").is_match(email) {
        return Err(Error::InvalidEmailAddress);
    }
    Ok(())
}

/// Prefix of the nicknames ergo hands out to anonymous IRC guests (`guest-nickname-format`).
/// Reserved so that a member can never be mistaken for a guest on IRC, and vice versa.
const IRC_GUEST_NICKNAME_PREFIX: &str = "guest-";

pub fn validate_username(username: &str) -> Result<()> {
    if !regex!(r"^[a-zA-Z0-9_-]{4,15}$").is_match(username) {
        return Err(Error::InvalidUsername);
    }
    if username
        .to_ascii_lowercase()
        .starts_with(IRC_GUEST_NICKNAME_PREFIX)
    {
        return Err(Error::InvalidUsername);
    }
    Ok(())
}

pub fn verify_password(password: &str, password_hash: &str) -> Result<()> {
    Argon2::default()
        .verify_password(password.as_bytes(), password_hash)
        .map_err(|_| Error::WrongUsernameOrPassword)
}

pub fn validate_password(password: &str) -> Result<()> {
    if password.len() < 12 {
        return Err(Error::InvalidPassword(
            "Password must be at least 12 characters long".to_string(),
        ));
    }
    if !password.chars().any(|c| c.is_uppercase()) {
        return Err(Error::InvalidPassword(
            "Password must contain at least one uppercase letter".to_string(),
        ));
    }
    if !password.chars().any(|c| c.is_lowercase()) {
        return Err(Error::InvalidPassword(
            "Password must contain at least one lowercase letter".to_string(),
        ));
    }
    if !password.chars().any(|c| c.is_numeric()) {
        return Err(Error::InvalidPassword(
            "Password must contain at least one number".to_string(),
        ));
    }
    Ok(())
}

pub fn validate_password_verification(password: &str, password_verify: &str) -> Result<()> {
    if password != password_verify {
        return Err(Error::PasswordsDoNotMatch);
    }
    Ok(())
}

/// Validates a new password and its confirmation, then hashes it to a PHC string (Argon2id v19).
#[expect(
    clippy::unwrap_used,
    reason = "hashing only fails on invalid argon2 params, the defaults are valid"
)]
pub fn validate_and_hash_password(password: &str, password_verify: &str) -> Result<String> {
    validate_password(password)?;
    validate_password_verification(password, password_verify)?;
    Ok(Argon2::default()
        .hash_password(password.as_bytes())
        .unwrap()
        .to_string())
}
