use arcadia_common::error::{Error, Result};
use chrono::NaiveDate;

use super::title_group::require_release_date;
use crate::models::{
    edition_group::{
        BookFormat, EditedEditionGroup, EditionGroupAttributes, Source, UserCreatedEditionGroup,
    },
    title_group::ContentType,
};

/// Books are always ebooks or audiobooks
pub fn require_book_format(
    content_type: &ContentType,
    book_format: Option<BookFormat>,
) -> Result<()> {
    if *content_type == ContentType::Book && book_format.is_none() {
        return Err(Error::BookFormatRequired);
    }
    Ok(())
}

fn validate_edition_group(
    content_type: &ContentType,
    source: Option<&Source>,
    release_date: Option<NaiveDate>,
    attributes: &EditionGroupAttributes,
) -> Result<()> {
    if source.is_none() {
        return Err(Error::RequiredFieldMissing("source"));
    }
    require_book_format(content_type, attributes.book_format)?;
    if *content_type == ContentType::Book
        && attributes.normalized_isbn_13().is_some_and(|isbn_13| {
            isbn_13.len() != 13 || !isbn_13.chars().all(|character| character.is_ascii_digit())
        })
    {
        return Err(Error::InvalidIsbn);
    }
    require_release_date(content_type, release_date)
}

impl UserCreatedEditionGroup {
    pub fn validate(&self, content_type: &ContentType) -> Result<()> {
        validate_edition_group(
            content_type,
            self.source.as_ref(),
            self.release_date,
            &self.attributes,
        )
    }
}

impl EditedEditionGroup {
    pub fn validate(&self, content_type: &ContentType) -> Result<()> {
        validate_edition_group(
            content_type,
            self.source.as_ref(),
            self.release_date,
            &self.attributes,
        )
    }
}
