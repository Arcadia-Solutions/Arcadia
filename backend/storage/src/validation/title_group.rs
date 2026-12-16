use arcadia_common::error::{Error, Result};
use url::Url;

use super::Validate;
use crate::models::{
    title_group::{EditedTitleGroup, UserCreatedTitleGroup},
    title_group_rating::{EditedTitleGroupRating, UserCreatedTitleGroupRating},
};

pub fn validate_rating(rating: i16) -> Result<()> {
    if (0..=100).contains(&rating) {
        Ok(())
    } else {
        Err(Error::TitleGroupRatingOutOfRange)
    }
}

// trailers end up in a <video>/<iframe> src, any other scheme (javascript:, data:...) must never be stored
fn validate_trailer_urls(trailer_urls: &[String]) -> Result<()> {
    for trailer_url in trailer_urls {
        if !Url::parse(trailer_url).is_ok_and(|url| matches!(url.scheme(), "http" | "https")) {
            return Err(Error::InvalidTrailerUrl(trailer_url.clone()));
        }
    }
    Ok(())
}

impl Validate for UserCreatedTitleGroup {
    fn validate(&self) -> Result<()> {
        validate_trailer_urls(&self.trailers)
    }
}

impl Validate for EditedTitleGroup {
    fn validate(&self) -> Result<()> {
        validate_trailer_urls(&self.trailers)
    }
}

impl Validate for UserCreatedTitleGroupRating {
    fn validate(&self) -> Result<()> {
        validate_rating(self.rating)
    }
}

impl Validate for EditedTitleGroupRating {
    fn validate(&self) -> Result<()> {
        validate_rating(self.rating)
    }
}
