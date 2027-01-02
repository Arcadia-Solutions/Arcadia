use arcadia_common::error::{Error, Result};
use lazy_regex::regex;
use lettre::Address;

use super::Validate;
use crate::models::{
    user::{
        EditedUser, Register, UserChangedPassword, UserRequestedPasswordReset, UserResetPassword,
    },
    user_application::UserCreatedUserApplication,
};

/// Also refuses the addresses the mailer can not send emails to.
pub fn validate_email(email: &str) -> Result<()> {
    if !regex!(r"^[^\s@]+@[^\s@]+\.[^\s@]+$").is_match(email) || email.parse::<Address>().is_err() {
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

fn validate_new_password(password: &str, password_verify: &str) -> Result<()> {
    validate_password(password)?;
    validate_password_verification(password, password_verify)
}

impl Validate for Register {
    fn validate(&self) -> Result<()> {
        validate_email(&self.email)?;
        validate_username(&self.username)?;
        validate_new_password(&self.password, &self.password_verify)
    }
}

impl Validate for UserCreatedUserApplication {
    fn validate(&self) -> Result<()> {
        if self.body.trim().is_empty() {
            return Err(Error::UserApplicationEmpty);
        }
        validate_email(&self.email)
    }
}

impl Validate for UserChangedPassword {
    fn validate(&self) -> Result<()> {
        validate_new_password(&self.new_password, &self.new_password_verify)
    }
}

impl Validate for UserRequestedPasswordReset {
    fn validate(&self) -> Result<()> {
        validate_email(&self.email)
    }
}

impl Validate for UserResetPassword {
    fn validate(&self) -> Result<()> {
        validate_new_password(&self.new_password, &self.new_password_verify)
    }
}

impl Validate for EditedUser {
    fn validate(&self) -> Result<()> {
        validate_email(&self.email)
    }
}
