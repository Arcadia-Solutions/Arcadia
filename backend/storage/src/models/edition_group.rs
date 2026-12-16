use arcadia_common::error::{Error, Result};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{prelude::FromRow, types::Json};
use utoipa::ToSchema;

use super::{
    common::decode_from_json_columns,
    title_group::ContentType,
    torrent::{TorrentHierarchy, TorrentHierarchyLite},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "book_format_enum", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum BookFormat {
    Ebook,
    Audiobook,
}

/// The columns of the attributes that only exist for some content types, as sent by the client
#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
pub struct EditionGroupAttributes {
    pub record_label: Option<String>,
    pub catalogue_number: Option<String>,
    pub location: Option<String>,
    pub isbn_13: Option<String>,
    pub book_format: Option<BookFormat>,
}

/// Books are always ebooks or audiobooks, the format is cleared for the other content types
pub fn require_book_format(
    content_type: &ContentType,
    book_format: Option<BookFormat>,
) -> Result<()> {
    if *content_type == ContentType::Book && book_format.is_none() {
        return Err(Error::BookFormatRequired);
    }
    Ok(())
}

impl EditionGroupAttributes {
    /// Requires the format of books, clears the attributes that don't exist for the content type
    /// and removes the hyphens and spaces of the isbn-13, an empty isbn-13 clears it
    pub fn validated(self, content_type: &ContentType) -> Result<Self> {
        require_book_format(content_type, self.book_format)?;
        let mut attributes = self.of_content_type(content_type);
        attributes.isbn_13 = match attributes.isbn_13.as_deref().map(|isbn_13| {
            isbn_13
                .chars()
                .filter(|character| *character != '-' && !character.is_whitespace())
                .collect::<String>()
        }) {
            Some(isbn_13) if isbn_13.is_empty() => None,
            Some(isbn_13)
                if isbn_13.len() != 13
                    || !isbn_13.chars().all(|character| character.is_ascii_digit()) =>
            {
                return Err(Error::InvalidIsbn);
            }
            isbn_13 => isbn_13,
        };
        Ok(attributes)
    }

    /// Clears the attributes that don't exist for the content type, books without a format are
    /// ebooks
    pub fn of_content_type(self, content_type: &ContentType) -> Self {
        EditionGroupDetails::new(content_type, self).into()
    }
}

/// The attributes of an edition group that depend on the content type of its title group
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(tag = "content_type", rename_all = "snake_case")]
pub enum EditionGroupDetails {
    Movie,
    Video,
    #[serde(rename = "tv_show")]
    TVShow,
    Music {
        record_label: Option<String>,
        catalogue_number: Option<String>,
    },
    Podcast,
    Software,
    Book {
        book_format: BookFormat,
        isbn_13: Option<String>,
    },
    LivePerformance {
        location: Option<String>,
    },
    Collection,
}

impl EditionGroupDetails {
    pub fn new(content_type: &ContentType, attributes: EditionGroupAttributes) -> Self {
        let EditionGroupAttributes {
            record_label,
            catalogue_number,
            location,
            isbn_13,
            book_format,
        } = attributes;
        match content_type {
            ContentType::Movie => Self::Movie,
            ContentType::Video => Self::Video,
            ContentType::TVShow => Self::TVShow,
            ContentType::Music => Self::Music {
                record_label,
                catalogue_number,
            },
            ContentType::Podcast => Self::Podcast,
            ContentType::Software => Self::Software,
            ContentType::Book => Self::Book {
                book_format: book_format.unwrap_or(BookFormat::Ebook),
                isbn_13,
            },
            ContentType::LivePerformance => Self::LivePerformance { location },
            ContentType::Collection => Self::Collection,
        }
    }
}

impl From<EditionGroupDetails> for EditionGroupAttributes {
    fn from(details: EditionGroupDetails) -> Self {
        match details {
            EditionGroupDetails::Music {
                record_label,
                catalogue_number,
            } => Self {
                record_label,
                catalogue_number,
                ..Self::default()
            },
            EditionGroupDetails::Book {
                book_format,
                isbn_13,
            } => Self {
                book_format: Some(book_format),
                isbn_13,
                ..Self::default()
            },
            EditionGroupDetails::LivePerformance { location } => Self {
                location,
                ..Self::default()
            },
            _ => Self::default(),
        }
    }
}

/// A row of the `edition_group_details_columns` view
#[derive(Debug, Deserialize)]
pub struct EditionGroupDetailsColumns {
    pub content_type: ContentType,
    #[serde(flatten)]
    pub attributes: EditionGroupAttributes,
}

impl From<EditionGroupDetailsColumns> for EditionGroupDetails {
    fn from(columns: EditionGroupDetailsColumns) -> Self {
        Self::new(&columns.content_type, columns.attributes)
    }
}

decode_from_json_columns!(EditionGroupDetails, EditionGroupDetailsColumns);

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "source_enum")]
pub enum Source {
    #[sqlx(rename = "CD")]
    #[serde(rename = "CD")]
    Cd,
    Vinyl,
    Web,
    Soundboard,
    #[sqlx(rename = "SACD")]
    #[serde(rename = "SACD")]
    Sacd,
    #[sqlx(rename = "DAT")]
    #[serde(rename = "DAT")]
    Dat,
    Cassette,
    #[sqlx(rename = "Blu-Ray")]
    #[serde(rename = "Blu-Ray")]
    BluRay,
    LaserDisc,
    #[sqlx(rename = "HD-DVD")]
    #[serde(rename = "HD-DVD")]
    Hddvd,
    #[sqlx(rename = "HDTV")]
    #[serde(rename = "HDTV")]
    Hdtv,
    #[sqlx(rename = "PDTV")]
    #[serde(rename = "PDTV")]
    Pdtv,
    #[sqlx(rename = "TV")]
    #[serde(rename = "TV")]
    Tv,
    #[sqlx(rename = "VHS")]
    #[serde(rename = "VHS")]
    Vhs,
    Mixed,
    #[sqlx(rename = "Physical Book")]
    #[serde(rename = "Physical Book")]
    PhysicalBook,
    #[sqlx(rename = "DVD")]
    #[serde(rename = "DVD")]
    Dvd,
    Unknown,
}

// This represents encodes/transcodes of the same edition.
// All the torrents in it originate from the same source.
// It is independent people that produced multiple encodes/transcodes alongside the original one(s).
// Every attribute is specific to the edition, no information should be entered about the torrents or the title
#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct EditionGroup {
    pub id: i32,
    pub title_group_id: i32,
    pub name: Option<String>, // edition name, not title name, (also, for Collections, includes the optional subscription level/tier)
    #[schema(value_type = String, format = Date, nullable = true)]
    pub release_date: Option<NaiveDate>, // public release, (also, for Collections, date of the last (chronologically) item included)
    pub release_date_only_year_known: bool,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>, // database entry creation
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: DateTime<Utc>,
    pub created_by_id: i32,
    pub description: Option<String>, // specific to the edition
    pub distributor: Option<String>, // web: [web stores/distributors], physical: [shop if specific edition ?]
    pub covers: Vec<String>,
    pub external_links: Vec<String>, // (public DBs, other trackers)
    pub source: Option<Source>,
    pub details: EditionGroupDetails,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserCreatedEditionGroup {
    pub name: Option<String>,
    #[schema(value_type = String, format = Date, nullable = true)]
    pub release_date: Option<NaiveDate>,
    pub release_date_only_year_known: bool,
    pub description: Option<String>,
    pub distributor: Option<String>,
    pub covers: Vec<String>,
    pub external_links: Vec<String>,
    pub source: Option<Source>,
    #[serde(flatten)]
    pub attributes: EditionGroupAttributes,
    pub title_group_id: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct EditionGroupHierarchyLite {
    pub id: i32,
    pub title_group_id: i32,
    pub name: Option<String>,
    #[schema(value_type = String, format = Date, nullable = true)]
    pub release_date: Option<NaiveDate>,
    pub release_date_only_year_known: bool,
    pub distributor: Option<String>,
    pub covers: Vec<String>,
    pub source: Option<Source>,
    pub details: EditionGroupDetails,
    #[schema(value_type = Vec<TorrentHierarchyLite>)]
    pub torrents: Json<Vec<TorrentHierarchyLite>>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct EditionGroupHierarchy {
    pub id: i32,
    pub title_group_id: i32,
    pub name: Option<String>,
    #[schema(value_type = String, format = Date, nullable = true)]
    pub release_date: Option<NaiveDate>,
    pub release_date_only_year_known: bool,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>,
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: DateTime<Utc>,
    pub created_by_id: i32,
    pub description: Option<String>,
    pub distributor: Option<String>,
    pub covers: Vec<String>,
    pub external_links: Vec<String>,
    pub source: Option<Source>,
    pub details: EditionGroupDetails,
    pub torrents: Vec<TorrentHierarchy>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct EditionGroupInfoLite {
    pub id: i32,
    pub name: Option<String>,
    #[schema(value_type = String, format = Date, nullable = true)]
    pub release_date: Option<NaiveDate>,
    pub release_date_only_year_known: bool,
    pub distributor: Option<String>,
    pub source: Option<Source>,
    pub details: EditionGroupDetails,
}

pub fn create_default_edition_group() -> UserCreatedEditionGroup {
    UserCreatedEditionGroup {
        name: None,
        release_date: None,
        release_date_only_year_known: false,
        description: None,
        distributor: None,
        covers: vec![],
        external_links: vec![],
        source: None,
        attributes: EditionGroupAttributes::default(),
        title_group_id: 0,
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct EditedEditionGroup {
    pub id: i32,
    pub name: Option<String>,
    #[schema(value_type = String, format = Date, nullable = true)]
    pub release_date: Option<NaiveDate>,
    pub release_date_only_year_known: bool,
    pub description: Option<String>,
    pub distributor: Option<String>,
    pub covers: Vec<String>,
    pub external_links: Vec<String>,
    pub source: Option<Source>,
    #[serde(flatten)]
    pub attributes: EditionGroupAttributes,
}
