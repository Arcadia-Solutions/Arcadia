use std::str::FromStr;

use crate::{
    Arcadia,
    handlers::scrapers::{ExternalDBData, ScrapedAffiliatedArtist},
    middlewares::auth_middleware::Authdata,
    services::external_db_service::{
        check_if_existing_title_group_with_link_exists, create_affiliated_artists,
        respond_with_scraped_data,
    },
};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::{Error, Result};
use arcadia_storage::models::{
    artist::ArtistRole,
    edition_group::{UserCreatedEditionGroup, create_default_edition_group},
    title_group::{ContentType, UserCreatedTitleGroup, create_default_title_group},
    torrent::Language,
};
use lazy_regex::regex;
use tmdb_api::client::Client;
use tmdb_api::client::reqwest::Client as ReqwestClient;
use tmdb_api::common::credits::{Cast, Crew};

fn map_crew_job_to_role(job: &str) -> Option<ArtistRole> {
    match job {
        "Director" => Some(ArtistRole::Director),
        "Producer" | "Executive Producer" => Some(ArtistRole::Producer),
        "Writer" | "Screenplay" | "Story" => Some(ArtistRole::Writer),
        "Original Music Composer" | "Music" => Some(ArtistRole::Composer),
        "Director of Photography" => Some(ArtistRole::Cinematographer),
        "Editor" => Some(ArtistRole::Editor),
        _ => None,
    }
}

fn map_crew_job_to_roles(job: &str) -> Vec<ArtistRole> {
    map_crew_job_to_role(job).into_iter().collect()
}

fn tmdb_profile_picture_url(profile_path: &Option<String>) -> Vec<String> {
    profile_path
        .as_ref()
        .map(|path| vec![format!("https://image.tmdb.org/t/p/w500{path}")])
        .unwrap_or_default()
}

fn tmdb_person_url(person_id: Option<u64>) -> Vec<String> {
    person_id
        .map(|id| format!("https://www.themoviedb.org/person/{id}"))
        .into_iter()
        .collect()
}

fn scraped_artists_from_credits(cast: &[Cast], crew: &[Crew]) -> Vec<ScrapedAffiliatedArtist> {
    let mut scraped_artists: Vec<ScrapedAffiliatedArtist> = Vec::new();

    for member in cast {
        scraped_artists.push(ScrapedAffiliatedArtist {
            name: member.person.name.clone(),
            aliases: vec![],
            description: String::new(),
            pictures: tmdb_profile_picture_url(&member.person.profile_path),
            external_links: tmdb_person_url(member.person.id),
            roles: vec![ArtistRole::Actor],
            nickname: Some(member.character.clone()),
        });
    }

    for member in crew {
        scraped_artists.push(ScrapedAffiliatedArtist {
            name: member.person.name.clone(),
            aliases: vec![],
            description: String::new(),
            pictures: tmdb_profile_picture_url(&member.person.profile_path),
            external_links: tmdb_person_url(member.person.id),
            roles: map_crew_job_to_roles(&member.job),
            nickname: None,
        });
    }

    scraped_artists
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "used as a function pointer by map_err"
)]
fn tmdb_error(error: tmdb_api::error::Error) -> Error {
    match error {
        tmdb_api::error::Error::Server { code: 404, .. } => Error::ExternalResourceNotFound("tmdb"),
        _ => Error::TMDBDataFetchingError,
    }
}

async fn get_tmdb_movie_data(client: &Client<ReqwestClient>, id: u64) -> Result<ExternalDBData> {
    let tmdb_movie = client
        .get_movie_details(id, &Default::default())
        .await
        .map_err(tmdb_error)?;
    let mut title_group = UserCreatedTitleGroup {
        name: tmdb_movie.inner.original_title.clone(),
        name_aliases: (tmdb_movie.inner.title != tmdb_movie.inner.original_title)
            .then_some(vec![tmdb_movie.inner.title])
            .unwrap_or_default(),
        tags: tmdb_movie
            .genres
            .iter()
            .map(|g| g.name.clone().to_lowercase())
            .collect(),
        description: tmdb_movie.inner.overview,
        original_language: Some(
            Language::from_str(&tmdb_movie.inner.original_language).unwrap_or(Language::Other),
        ),
        original_release_date: tmdb_movie.inner.release_date,
        covers: vec![
            tmdb_movie
                .inner
                .poster_path
                .map(|path| format!("https://image.tmdb.org/t/p/w1280{path}"))
                .unwrap_or("".to_string()),
        ],
        content_type: ContentType::Movie,
        ..create_default_title_group()
    };

    if let Some(link) = tmdb_movie
        .imdb_id
        .map(|id| format!("https://www.imdb.com/title/{id}"))
    {
        title_group.external_links = vec![link];
    }

    let edition_group = UserCreatedEditionGroup {
        release_date: title_group.original_release_date,
        ..create_default_edition_group()
    };
    Ok(ExternalDBData {
        title_group: Some(title_group),
        edition_group: Some(edition_group),
        affiliated_artists: vec![],
        existing_title_group_id: None,
    })
}

pub async fn exec(url: &str, arc: &Data<Arcadia>, user: Authdata) -> Result<HttpResponse> {
    if let Some(response) = check_if_existing_title_group_with_link_exists(&arc.pool, url).await? {
        return Ok(response);
    }

    let Some(api_key) = arc.api.tmdb_api_key.clone() else {
        return Err(Error::TMDBDataFetchingNotAvailable);
    };
    // only movies can be scraped for now
    let (ContentType::Movie, id) = extract_media_type_and_id(url)? else {
        return Err(Error::InvalidTMDBUrl);
    };

    let client = build_tmdb_client(&arc.http_client, api_key);

    let mut external_db_data = get_tmdb_movie_data(&client, id).await?;

    // Fetch credits and create artists
    let credits = client
        .get_movie_credits(id, &Default::default())
        .await
        .map_err(tmdb_error)?;

    external_db_data.affiliated_artists = create_affiliated_artists(
        &arc.pool,
        scraped_artists_from_credits(&credits.cast, &credits.crew),
        user.sub,
    )
    .await?;

    if let Some(title_group) = &mut external_db_data.title_group {
        title_group.external_links.push(url.to_string());
    }

    respond_with_scraped_data(
        &arc.pool,
        arc.rehost_image_host(),
        user.sub,
        external_db_data,
    )
    .await
}

#[expect(
    clippy::expect_used,
    reason = "building only fails without an api key, which is always given"
)]
pub fn build_tmdb_client(http_client: &reqwest::Client, api_key: String) -> Client<ReqwestClient> {
    Client::builder()
        .with_executor(http_client.clone())
        .with_api_key(api_key)
        .build()
        .expect("Failed to build TMDB client")
}

pub fn extract_media_type_and_id(tmdb_url: &str) -> Result<(ContentType, u64)> {
    let captures = regex!(r"^(?:https?://)?(?:www\.)?themoviedb\.org/(movie|tv)/(\d+)(?:[-/?#]|$)")
        .captures(tmdb_url)
        .ok_or(Error::InvalidTMDBUrl)?;

    let media_type = match &captures[1] {
        "movie" => ContentType::Movie,
        _ => ContentType::TVShow,
    };
    let id = captures[2]
        .parse::<u64>()
        .map_err(|_| Error::InvalidTMDBUrl)?;

    Ok((media_type, id))
}
