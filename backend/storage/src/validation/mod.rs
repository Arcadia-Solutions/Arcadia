//! Checks on a form's own content, run by handlers before anything is written. The forms whose
//! rules also depend on something else (the enabled vote currencies, the name in the url...) have
//! their own `validate` method taking it as parameter. Rules that depend on the database state, such
//! as the content type of the title group, are run by the repositories.

pub mod advent_calendar;
pub mod arcadia_settings;
pub mod auth;
pub mod edition_group;
pub mod forum;
pub mod shop;
pub mod site_highlight;
pub mod title_group;
pub mod title_group_tag;
pub mod top;
pub mod torrent;
pub mod torrent_request;
pub mod user;
pub mod user_badge;
pub mod wiki;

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
