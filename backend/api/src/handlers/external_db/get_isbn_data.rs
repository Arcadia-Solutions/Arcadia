use crate::{
    Arcadia,
    handlers::scrapers::ExternalDBData,
    middlewares::auth_middleware::Authdata,
    services::external_db_service::{
        check_if_existing_title_group_with_link_exists, respond_with_scraped_data,
    },
};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::{
    error::{Error, Result},
    isbn::isbn_10_to_13,
};
use arcadia_storage::models::{
    artist::{AffiliatedArtistHierarchy, UserCreatedAffiliatedArtist, UserCreatedArtist},
    edition_group::{
        EditionGroupAttributes, UserCreatedEditionGroup, create_default_edition_group,
    },
    title_group::{ContentType, UserCreatedTitleGroup, create_default_title_group},
};
use chrono::{DateTime, NaiveDate};
use futures::future::try_join_all;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Description {
    Typed {
        #[expect(unused, reason = "only present to tell the untagged variants apart")]
        #[serde(rename = "type")]
        type_: String,
        value: String,
    },
    Untyped(String),
}

impl AsRef<str> for Description {
    fn as_ref(&self) -> &str {
        match self {
            Description::Typed { value, .. } | Description::Untyped(value) => value,
        }
    }
}

impl From<Description> for String {
    fn from(d: Description) -> Self {
        match d {
            Description::Typed { value, .. } | Description::Untyped(value) => value,
        }
    }
}

#[derive(Debug, Deserialize)]
struct Work {
    title: String,
    description: Option<Description>,
    first_publish_date: Option<String>,
    #[serde(default)]
    authors: Vec<WorkAuthor>,
    #[serde(default)]
    covers: Vec<i64>,
}

#[derive(Debug, Deserialize)]
struct WorkAuthor {
    author: Link,
}

#[derive(Debug, Deserialize)]
struct Link {
    key: String,
}

#[derive(Debug, Deserialize)]
struct Author {
    name: String,
    bio: Option<Description>,
}

/// Every field but `works` is missing from some editions
#[derive(Debug, Deserialize)]
struct Book {
    #[serde(default)]
    works: Vec<Link>,
    #[serde(default)]
    authors: Vec<Link>,
    #[serde(default)]
    covers: Vec<i64>,
}

const OPENLIBRARY_URL: &str = "https://openlibrary.org";

/// Merged records are left behind as redirects, which can themselves point to a later redirect
const MAX_REDIRECTS: usize = 5;

/// Fetches the record at `key` (e.g. `/works/OL1W`), following redirect records, and returns it
/// along with its canonical key
async fn fetch_record<T: DeserializeOwned>(
    client: &reqwest::Client,
    key: &str,
) -> Result<(String, T)> {
    let mut key = key.to_owned();
    for _ in 0..=MAX_REDIRECTS {
        let record = client
            .get(format!("{OPENLIBRARY_URL}{key}.json"))
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?;
        match record.pointer("/type/key").and_then(Value::as_str) {
            Some("/type/redirect") => {
                key = record
                    .get("location")
                    .and_then(Value::as_str)
                    .ok_or_else(|| Error::ExternalSourcePluginError("openlibrary".to_owned()))?
                    .to_owned();
            }
            _ => return Ok((key, serde_json::from_value(record)?)),
        }
    }
    Err(Error::ExternalSourcePluginError("openlibrary".to_owned()))
}

/// The date with its missing month and day set to the first ones, and whether only its year can be
/// relied on. OpenLibrary dates are free text, only the common forms are parsed.
fn parse_date(date: &str) -> (Option<NaiveDate>, bool) {
    if let Ok(full_date) = NaiveDate::parse_from_str(date, "%B %d, %Y") {
        return (Some(full_date), false);
    }
    let incomplete_date = date
        .parse()
        .ok()
        .and_then(|year| NaiveDate::from_ymd_opt(year, 1, 1))
        .or_else(|| NaiveDate::parse_from_str(&format!("1 {date}"), "%d %B %Y").ok());
    (incomplete_date, incomplete_date.is_some())
}

/// `isbn` is the isbn of the book: every external source is called with the same query parameter,
/// which lets the interface call all of them the same way.
pub async fn exec(isbn: &str, arc: &Data<Arcadia>, user: Authdata) -> Result<HttpResponse> {
    // ISBN-10 may end with an X check digit, both forms are accepted with or without hyphens
    let isbn = isbn.replace('-', "");
    if !lazy_regex::regex_is_match!(r"^(?:\d{9}[\dXx]|\d{13})$", &isbn) {
        return Err(Error::InvalidIsbn);
    }
    // the queried isbn is the one of this exact edition, the ones the edition lists can belong to
    // other bindings
    let isbn_13 = if isbn.len() == 13 {
        isbn.clone()
    } else {
        isbn_10_to_13(&isbn)?
    };

    let response = arc
        .http_client
        .get(format!("{OPENLIBRARY_URL}/isbn/{isbn}.json"))
        .send()
        .await?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(Error::IsbnNotFound);
    }
    let book = response.error_for_status()?.json::<Book>().await?;

    // there usually is only 1 work for an isbn (and there should only be 1 in theory as well)
    let work_key = &book
        .works
        .first()
        .ok_or_else(|| Error::ExternalSourcePluginError("openlibrary".to_owned()))?
        .key;
    let (work_key, work) = fetch_record::<Work>(&arc.http_client, work_key).await?;
    let work_group_url = format!("{OPENLIBRARY_URL}{work_key}");

    if let Some(response) =
        check_if_existing_title_group_with_link_exists(&arc.pool, &work_group_url).await?
    {
        return Ok(response);
    }

    // many editions only list their authors on the work
    let author_keys = if book.authors.is_empty() {
        work.authors
            .into_iter()
            .map(|author| author.author)
            .collect()
    } else {
        book.authors
    };
    let authors = try_join_all(
        author_keys
            .iter()
            .map(|link| fetch_record::<Author>(&arc.http_client, &link.key)),
    )
    .await?;

    let artists = arc
        .pool
        .create_artists(
            &authors
                .into_iter()
                .map(|(key, author)| UserCreatedArtist {
                    name: author.name,
                    aliases: vec![],
                    description: author.bio.map(String::from).unwrap_or_default(),
                    pictures: vec![],
                    external_links: vec![format!("{OPENLIBRARY_URL}{key}")],
                })
                .collect::<Vec<UserCreatedArtist>>(),
            user.sub,
        )
        .await?;

    // deleted covers are left as -1, the edition cover is preferred over the work ones
    let covers = book
        .covers
        .iter()
        .chain(&work.covers)
        .find(|cover_id| **cover_id > 0)
        .map(|cover_id| format!("https://covers.openlibrary.org/b/id/{cover_id}-L.jpg"))
        .into_iter()
        .collect();

    let (original_release_date, original_release_date_only_year_known) = work
        .first_publish_date
        .as_deref()
        .map_or((None, false), parse_date);
    let title_group = UserCreatedTitleGroup {
        name: work.title,
        description: work.description.map(String::from).unwrap_or_default(),
        external_links: vec![work_group_url],
        original_release_date,
        original_release_date_only_year_known,
        covers,
        content_type: ContentType::Book,
        affiliated_artists: artists
            .iter()
            .map(|artist| UserCreatedAffiliatedArtist {
                artist_id: artist.id,
                title_group_id: 0,
                roles: vec![],
                nickname: None,
            })
            .collect(),
        ..create_default_title_group()
    };

    let edition_group = UserCreatedEditionGroup {
        attributes: EditionGroupAttributes {
            isbn_13: Some(isbn_13),
            ..EditionGroupAttributes::default()
        },
        ..create_default_edition_group()
    };

    let external_db_data = ExternalDBData {
        title_group: Some(title_group),
        edition_group: Some(edition_group),
        affiliated_artists: artists
            .iter()
            .map(|artist| AffiliatedArtistHierarchy {
                id: 0,
                artist: artist.clone(),
                title_group_id: 0,
                artist_id: artist.id,
                roles: vec![],
                nickname: None,
                created_at: DateTime::default(),
                created_by_id: 0,
            })
            .collect::<Vec<AffiliatedArtistHierarchy>>(),
        existing_title_group_id: None,
    };

    respond_with_scraped_data(
        &arc.pool,
        arc.rehost_image_host(),
        user.sub,
        external_db_data,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialization_moby_dick() {
        let moby_dick = serde_json::from_str::<Work>(include_str!("testdata/OL102749W.json"));

        assert!(moby_dick.is_ok());

        let moby_dick = moby_dick.unwrap();

        assert_eq!(moby_dick.title, "Moby Dick");
        assert!(moby_dick.description.is_some());
        assert_eq!(
            moby_dick.description.unwrap().as_ref(),
            "\"Command the murderous chalices! Drink ye harpooners! Drink and swear, ye men that man the deathful whaleboat's bow -- Death to Moby Dick!\" So Captain Ahab binds his crew to fulfil his obsession -- the destruction of the great white whale. Under his lordly but maniacal command the Pequod's commercial mission is perverted to one of vengeance. To Ahab, the monster that destroyed his body is not a creature, but the symbol of \"some unknown but still reasoning thing.\" Uncowed by natural disasters, ill omens, even death, Ahab urges his ship towards \"the undeliverable, nameless perils of the whale.\" Key letters from Melville to Nathaniel Hawthorne are printed at the end of this volume. - Back cover."
        );
        assert!(moby_dick.first_publish_date.is_none());
    }

    #[test]
    fn test_deserialization_les_mis() {
        let les_mis = serde_json::from_str::<Work>(include_str!("testdata/OL1063588W.json"));

        assert!(les_mis.is_ok());

        let les_mis = les_mis.unwrap();

        assert_eq!(les_mis.title, "Les Misérables");
        assert!(les_mis.description.is_some());
        assert_eq!(
            les_mis.description.unwrap().as_ref(),
            "In this story of the trials of the peasant Jean Valjean--a man unjustly imprisoned, baffled by destiny, and hounded by his nemesis, the magnificently realized, ambiguously malevolent police detective Javert--Hugo achieves the sort of rare imaginative resonance that allows a work of art to transcend its genre."
        );
        assert_eq!(les_mis.first_publish_date, Some("1863".into()));
    }

    #[test]
    fn test_parse_date() {
        // OpenLibrary published date is not normalized, try a couple varieties.
        for (date, expected) in [
            (
                "February 19, 1994",
                (NaiveDate::from_ymd_opt(1994, 2, 19), false),
            ),
            ("April 1993", (NaiveDate::from_ymd_opt(1993, 4, 1), true)),
            ("1970", (NaiveDate::from_ymd_opt(1970, 1, 1), true)),
            ("circa 1970", (None, false)),
            ("", (None, false)),
        ] {
            assert_eq!(parse_date(date), expected, "{date}");
        }
    }
}
