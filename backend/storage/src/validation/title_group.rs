use arcadia_common::error::{Error, Result};
use chrono::NaiveDate;
use url::Url;

use super::Validate;
use crate::models::{
    master_group::EditedMasterGroup,
    title_group::{
        ContentType, EditedTitleGroup, SimilarTitleGroupsLink, TitleGroupCategory,
        UserCreatedTitleGroup,
    },
    title_group_rating::{
        EditedTitleGroupRating, TitleGroupRatingSearchQuery, UserCreatedTitleGroupRating,
    },
};

const MINIMUM_DESCRIPTION_LENGTH: usize = 10;

/// Applies to the title groups and to their edition groups, same as isReleaseDateRequired in the
/// frontend
pub fn require_release_date(
    content_type: &ContentType,
    release_date: Option<NaiveDate>,
) -> Result<()> {
    let is_optional = matches!(
        content_type,
        ContentType::Video | ContentType::Book | ContentType::Collection
    );
    if release_date.is_none() && !is_optional {
        return Err(Error::RequiredFieldMissing("release date"));
    }
    Ok(())
}

/// Only the content types with selectableCategories in the frontend require one
fn require_category(
    content_type: &ContentType,
    category: Option<&TitleGroupCategory>,
) -> Result<()> {
    let has_categories = matches!(
        content_type,
        ContentType::Book
            | ContentType::Music
            | ContentType::Movie
            | ContentType::Software
            | ContentType::Collection
    );
    if category.is_none() && has_categories {
        return Err(Error::RequiredFieldMissing("category"));
    }
    Ok(())
}

fn validate_name_and_description(name: &str, description: &str) -> Result<()> {
    if name.is_empty() {
        return Err(Error::RequiredFieldMissing("name"));
    }
    if description.chars().count() < MINIMUM_DESCRIPTION_LENGTH {
        return Err(Error::TitleGroupDescriptionTooShort(
            MINIMUM_DESCRIPTION_LENGTH,
        ));
    }
    Ok(())
}

pub fn validate_rating(rating: i16) -> Result<()> {
    if (0..=100).contains(&rating) {
        Ok(())
    } else {
        Err(Error::TitleGroupRatingOutOfRange)
    }
}

fn is_http_url(url: &str) -> bool {
    Url::parse(url).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}

// trailers end up in a <video>/<iframe> src, any other scheme (javascript:, data:...) must never be stored
fn validate_trailer_urls(trailer_urls: &[String]) -> Result<()> {
    for trailer_url in trailer_urls {
        if !is_http_url(trailer_url) {
            return Err(Error::InvalidTrailerUrl(trailer_url.clone()));
        }
    }
    Ok(())
}

impl Validate for UserCreatedTitleGroup {
    fn validate(&self) -> Result<()> {
        validate_name_and_description(&self.name, &self.description)?;
        require_category(&self.content_type, self.category.as_ref())?;
        require_release_date(&self.content_type, self.original_release_date)?;
        validate_trailer_urls(&self.trailers)
    }
}

impl Validate for EditedTitleGroup {
    fn validate(&self) -> Result<()> {
        validate_name_and_description(&self.name, &self.description)?;
        require_category(&self.content_type, self.category.as_ref())?;
        require_release_date(&self.content_type, self.original_release_date)?;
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

impl Validate for TitleGroupRatingSearchQuery {
    fn validate(&self) -> Result<()> {
        if self.minimum_rating > self.maximum_rating {
            return Err(Error::TitleGroupRatingRangeInverted);
        }
        Ok(())
    }
}

impl Validate for EditedMasterGroup {
    fn validate(&self) -> Result<()> {
        if self.name.is_empty() {
            return Err(Error::RequiredFieldMissing("name"));
        }
        // the external links end up in a link, same risk as the trailers
        match self.external_links.iter().find(|link| !is_http_url(link)) {
            Some(link) => Err(Error::InvalidExternalLink(link.clone())),
            None => Ok(()),
        }
    }
}

impl Validate for SimilarTitleGroupsLink {
    fn validate(&self) -> Result<()> {
        if self.group_1 == self.group_2 {
            return Err(Error::TitleGroupCannotBeLinkedToItself);
        }
        Ok(())
    }
}
