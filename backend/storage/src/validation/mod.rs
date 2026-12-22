//! Checks on a form's own content, run by handlers before anything else. Rules that depend on
//! the database state stay in the repositories, where they run in the same transaction as the
//! write they guard.

pub mod advent_calendar;
pub mod arcadia_settings;
pub mod auth;
pub mod edition_group;
pub mod forum;
pub mod shop;
pub mod site_highlight;
pub mod title_group;
pub mod torrent;
pub mod torrent_request;
pub mod user;
pub mod user_badge;

use arcadia_common::error::{Error, Result};

pub trait Validate {
    fn validate(&self) -> Result<()>;
}

fn require_not_blank(value: &str, error: Error) -> Result<()> {
    if value.trim().is_empty() {
        return Err(error);
    }
    Ok(())
}
