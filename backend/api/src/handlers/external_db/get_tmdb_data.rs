use std::str::FromStr;

use crate::{
    Arcadia,
    handlers::scrapers::{ExternalDBData, ScrapedAffiliatedArtist},
    middlewares::{auth_middleware::Authdata, side_effects::SideEffect},
    services::external_db_service::{
        check_if_existing_title_group_with_link_exists, create_affiliated_artists,
        create_scraped_series, respond_with_scraped_data,
    },
};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::{Error, Result};
use arcadia_storage::models::{
    artist::ArtistRole,
    edition_group::{UserCreatedEditionGroup, create_default_edition_group},
    series::{SeriesLite, UserCreatedSeries},
    title_group::{ContentType, UserCreatedTitleGroup, create_default_title_group},
    torrent::Language,
};
use lazy_regex::regex;
use serde::Deserialize;
use tmdb_api::client::Client;
use tmdb_api::client::reqwest::Client as ReqwestClient;
use tmdb_api::common::LanguageParams;
use tmdb_api::common::credits::{Cast, Crew};
use tmdb_api::genre::Genre;
use tmdb_api::people::PersonShort;
use tmdb_api::tvshow::{SeasonBase, TVShowBase, aggregate_credits::TVShowAggregateCredits};

pub fn map_crew_job_to_role(job: &str) -> Option<ArtistRole> {
    match job {
        "Director" => Some(ArtistRole::Director),
        "Series Director" => Some(ArtistRole::SeriesDirector),
        "Producer" => Some(ArtistRole::Producer),
        "Executive Producer" => Some(ArtistRole::ExecutiveProducer),
        "Co-Executive Producer" => Some(ArtistRole::CoExecutiveProducer),
        "Co-Producer" => Some(ArtistRole::CoProducer),
        "Writer" => Some(ArtistRole::Writer),
        "Screenplay" => Some(ArtistRole::Screenplay),
        "Teleplay" => Some(ArtistRole::Teleplay),
        "Story" => Some(ArtistRole::Story),
        "Series Composition" => Some(ArtistRole::SeriesComposition),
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

/// The crate's own type also holds the episodes, and refuses the ones having no production code.
#[derive(Deserialize)]
struct TVShowDetails {
    #[serde(flatten)]
    inner: TVShowBase,
    created_by: Vec<PersonShort>,
    genres: Vec<Genre>,
    tagline: Option<String>,
}

/// The crate only covers the external ids of the movies.
#[derive(Deserialize)]
struct TVShowExternalIds {
    imdb_id: Option<String>,
}

/// The countries selectable in the title group form.
fn country_name(iso_3166_1: &str) -> Option<&'static str> {
    let name = match iso_3166_1 {
        "GB" => "UK",
        "US" => "USA",
        "FR" => "France",
        "AR" => "Argentina",
        "AU" => "Australia",
        "AT" => "Austria",
        "BE" => "Belgium",
        "BR" => "Brazil",
        "CA" => "Canada",
        "CL" => "Chile",
        "CN" => "China",
        "CO" => "Colombia",
        "CZ" => "Czech Republic",
        "DK" => "Denmark",
        "EG" => "Egypt",
        "FI" => "Finland",
        "DE" => "Germany",
        "GR" => "Greece",
        "HK" => "Hong Kong",
        "HU" => "Hungary",
        "IN" => "India",
        "ID" => "Indonesia",
        "IE" => "Ireland",
        "IL" => "Israel",
        "IT" => "Italy",
        "JP" => "Japan",
        "MY" => "Malaysia",
        "MX" => "Mexico",
        "NL" => "Netherlands",
        "NZ" => "New Zealand",
        "NG" => "Nigeria",
        "NO" => "Norway",
        "PK" => "Pakistan",
        "PH" => "Philippines",
        "PL" => "Poland",
        "PT" => "Portugal",
        "RO" => "Romania",
        "RU" => "Russia",
        "SA" => "Saudi Arabia",
        "SG" => "Singapore",
        "ZA" => "South Africa",
        "KR" => "South Korea",
        "ES" => "Spain",
        "SE" => "Sweden",
        "CH" => "Switzerland",
        "TW" => "Taiwan",
        "TH" => "Thailand",
        "TR" => "Turkey",
        "UA" => "Ukraine",
        "VN" => "Vietnam",
        _ => return None,
    };
    Some(name)
}

/// TMDB merges some genres of the shows, "Sci-Fi & Fantasy" for example.
fn tags_from_genres(genres: &[Genre]) -> Vec<String> {
    genres
        .iter()
        .flat_map(|genre| genre.name.split(" & "))
        .map(str::to_lowercase)
        .collect()
}

fn tmdb_image_urls(image_path: Option<&String>) -> Vec<String> {
    image_path
        .map(|path| format!("https://image.tmdb.org/t/p/w1280{path}"))
        .into_iter()
        .collect()
}

/// The creators of the show, the actors of the season, and the members of its crew having a job
/// that corresponds to a role: the others (animators, set decorators...) are counted in hundreds.
fn scraped_artists_from_season(
    creators: &[PersonShort],
    credits: TVShowAggregateCredits,
) -> Vec<ScrapedAffiliatedArtist> {
    let creators = creators.iter().map(|creator| ScrapedAffiliatedArtist {
        name: creator.name.clone(),
        aliases: vec![],
        description: String::new(),
        pictures: tmdb_profile_picture_url(&creator.profile_path),
        external_links: tmdb_person_url(creator.id),
        roles: vec![ArtistRole::Creator],
        nickname: None,
    });

    let cast = credits.cast.into_iter().map(|member| {
        let characters: Vec<String> = member
            .roles
            .into_iter()
            .map(|role| role.character)
            .filter(|character| !character.is_empty())
            .collect();
        ScrapedAffiliatedArtist {
            name: member.inner.name,
            aliases: vec![],
            description: String::new(),
            pictures: tmdb_profile_picture_url(&member.inner.profile_path),
            external_links: tmdb_person_url(Some(member.inner.id)),
            roles: vec![ArtistRole::Actor],
            nickname: (!characters.is_empty()).then(|| characters.join(" / ")),
        }
    });

    let crew = credits.crew.into_iter().filter_map(|member| {
        let mut roles: Vec<ArtistRole> = Vec::new();
        for role in member
            .jobs
            .iter()
            .filter_map(|job| map_crew_job_to_role(&job.job))
        {
            if !roles.contains(&role) {
                roles.push(role);
            }
        }
        (!roles.is_empty()).then(|| ScrapedAffiliatedArtist {
            name: member.inner.name,
            aliases: vec![],
            description: String::new(),
            pictures: tmdb_profile_picture_url(&member.inner.profile_path),
            external_links: tmdb_person_url(Some(member.inner.id)),
            roles,
            nickname: None,
        })
    });

    creators.chain(cast).chain(crew).collect()
}

/// Gets the data of a season along with the series of its show, which is created when there is none
/// yet.
async fn get_tmdb_season_data(
    client: &Client<ReqwestClient>,
    show_id: u64,
    season_number: u64,
    season_url: &str,
    arc: &Arcadia,
    current_user_id: i32,
) -> Result<(ExternalDBData, SeriesLite)> {
    let show_path = format!("/tv/{show_id}");
    let season_path = format!("/tv/{show_id}/season/{season_number}");
    let credits_path = format!("/tv/{show_id}/season/{season_number}/aggregate_credits");
    let external_ids_path = format!("/tv/{show_id}/external_ids");
    let language_params = LanguageParams::default();
    let (tv_show, season, credits, videos, external_ids) = tokio::try_join!(
        client.execute::<TVShowDetails, _>(&show_path, &language_params),
        // without the episodes, for the same reason as `TVShowDetails`
        client.execute::<SeasonBase, _>(&season_path, &language_params),
        // the crate only covers the credits of the whole show, which have the same shape
        client.execute::<TVShowAggregateCredits, _>(&credits_path, &()),
        client.get_tvshow_season_videos(show_id, season_number, &language_params),
        client.execute::<TVShowExternalIds, _>(&external_ids_path, &()),
    )
    .map_err(tmdb_error)?;

    let affiliated_artists = create_affiliated_artists(
        &arc.pool,
        scraped_artists_from_season(&tv_show.created_by, credits),
        current_user_id,
    )
    .await?;

    let tags = tags_from_genres(&tv_show.genres);
    let show = tv_show.inner;
    let existing_series = arc
        .pool
        .find_series_of_tmdb_show(show_id, &show.name, &show.original_name)
        .await?;
    let series = match existing_series {
        Some(series) => series,
        None => {
            create_scraped_series(
                &arc.pool,
                arc.rehost_image_host(),
                current_user_id,
                UserCreatedSeries {
                    name: show.name,
                    description: show.overview.clone().unwrap_or_default(),
                    covers: tmdb_image_urls(show.poster_path.as_ref()),
                    banners: tmdb_image_urls(show.backdrop_path.as_ref()),
                    tags: tags.clone(),
                },
            )
            .await?
        }
    };

    let mut external_links = vec![season_url.to_string()];
    if let Some(imdb_id) = external_ids.imdb_id.filter(|imdb_id| !imdb_id.is_empty()) {
        // the specials are the season 0 on TMDB, and are not grouped in a season on IMDb
        external_links.push(if season_number == 0 {
            format!("https://www.imdb.com/title/{imdb_id}")
        } else {
            format!("https://www.imdb.com/title/{imdb_id}/episodes/?season={season_number}")
        });
    }

    let title_group = UserCreatedTitleGroup {
        // the name of the show is the one of the series
        name: season.name,
        description: season.overview.or(show.overview).unwrap_or_default(),
        original_language: Some(
            Language::from_str(&show.original_language).unwrap_or(Language::Other),
        ),
        country_from: show
            .origin_country
            .iter()
            .find_map(|country| country_name(country))
            .map(str::to_string),
        covers: tmdb_image_urls(season.poster_path.as_ref().or(show.poster_path.as_ref())),
        external_links,
        trailers: videos
            .results
            .iter()
            .filter(|video| video.kind == "Trailer")
            .filter_map(|video| video.url())
            .collect(),
        content_type: ContentType::TVShow,
        tags,
        tagline: tv_show.tagline.filter(|tagline| !tagline.is_empty()),
        original_release_date: season.air_date,
        series_id: Some(series.id),
        ..create_default_title_group()
    };

    let external_db_data = ExternalDBData {
        edition_group: Some(UserCreatedEditionGroup {
            release_date: title_group.original_release_date,
            ..create_default_edition_group()
        }),
        title_group: Some(title_group),
        affiliated_artists,
        existing_title_group_id: None,
    };
    Ok((external_db_data, series))
}

async fn get_tmdb_season(
    url: &str,
    show_id: u64,
    arc: &Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    let season_number = extract_season_number(url)?;
    // the same season can be pasted with or without the name of the show, or with query parameters
    let season_url = format!("https://www.themoviedb.org/tv/{show_id}/season/{season_number}");
    for link in [url, season_url.as_str()] {
        if let Some(response) =
            check_if_existing_title_group_with_link_exists(&arc.pool, link).await?
        {
            return Ok(response);
        }
    }

    let Some(api_key) = arc.api.tmdb_api_key.clone() else {
        return Err(Error::TMDBDataFetchingNotAvailable);
    };
    let client = build_tmdb_client(&arc.http_client, api_key);
    let (external_db_data, series) =
        get_tmdb_season_data(&client, show_id, season_number, &season_url, arc, user.sub).await?;

    let mut response = respond_with_scraped_data(
        &arc.pool,
        arc.rehost_image_host(),
        user.sub,
        external_db_data,
    )
    .await?;
    response.extensions_mut().insert(SideEffect::CustomMessage {
        message: format!(
            "This title will automatically be added to the series \"{}\" when it is created",
            series.name
        ),
    });

    Ok(response)
}

pub async fn exec(url: &str, arc: &Data<Arcadia>, user: Authdata) -> Result<HttpResponse> {
    let (media_type, id) = extract_media_type_and_id(url)?;
    if media_type == ContentType::TVShow {
        return get_tmdb_season(url, id, arc, user).await;
    }

    if let Some(response) = check_if_existing_title_group_with_link_exists(&arc.pool, url).await? {
        return Ok(response);
    }

    let Some(api_key) = arc.api.tmdb_api_key.clone() else {
        return Err(Error::TMDBDataFetchingNotAvailable);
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

pub fn extract_season_number(tmdb_show_url: &str) -> Result<u64> {
    regex!(r"^[^?#]*/tv/\d+[^/?#]*/season/(\d+)(?:[/?#]|$)")
        .captures(tmdb_show_url)
        .and_then(|captures| captures[1].parse().ok())
        .ok_or(Error::TMDBSeasonUrlRequired)
}
