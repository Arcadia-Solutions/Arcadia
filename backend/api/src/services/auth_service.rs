use arcadia_common::error::{Error, Result};
use arcadia_storage::{connection_pool::ConnectionPool, models::user::TwoFactorAuthenticationCode};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use totp_rs::{Builder, Secret};

/// Runs on the blocking threads, as argon2 would stall the other requests of the async worker.
#[expect(
    clippy::expect_used,
    reason = "joining only fails if the verification panics"
)]
pub async fn verify_password(password: &str, password_hash: &str) -> Result<()> {
    let password = password.to_owned();
    let password_hash = password_hash.to_owned();
    tokio::task::spawn_blocking(move || {
        Argon2::default().verify_password(password.as_bytes(), password_hash.as_str())
    })
    .await
    .expect("the password verification panicked")
    .map_err(|_| Error::WrongUsernameOrPassword)
}

/// Hashes a password to a PHC string (Argon2id v19), on the blocking threads like
/// [`verify_password`].
#[expect(
    clippy::expect_used,
    reason = "hashing only fails on invalid argon2 params, the defaults are valid"
)]
pub async fn hash_password(password: &str) -> String {
    let password = password.to_owned();
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .expect("the default argon2 params are valid")
            .to_string()
    })
    .await
    .expect("the password hashing panicked")
}

/// Checks a code of the TOTP app against the secret, and returns the TOTP step it belongs to.
pub fn check_two_factor_authentication_code(secret: &str, code: &str) -> Result<i64> {
    Secret::try_from_base32(secret)
        .ok()
        .and_then(|secret| Builder::new().with_secret(secret).build().ok())
        .and_then(|totp| totp.check_current(code.trim()))
        .and_then(|step| i64::try_from(step).ok())
        .ok_or(Error::InvalidTwoFactorAuthenticationCode)
}

/// Checks a code of the TOTP app, or one of the recovery codes, of a user who enabled two factor
/// authentication, and marks it as used so it cannot be replayed.
pub async fn verify_two_factor_authentication_code(
    pool: &ConnectionPool,
    user_id: i32,
    secret: &str,
    code: &TwoFactorAuthenticationCode,
) -> Result<()> {
    let accepted = if code.is_recovery_code {
        pool.use_two_factor_authentication_recovery_code(user_id, code.code.trim())
            .await?
    } else {
        let step = check_two_factor_authentication_code(secret, &code.code)?;
        pool.use_two_factor_authentication_step(user_id, secret, step)
            .await?
    };
    if !accepted {
        return Err(Error::InvalidTwoFactorAuthenticationCode);
    }
    Ok(())
}
