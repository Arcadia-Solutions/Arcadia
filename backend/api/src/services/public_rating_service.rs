use std::time::Duration;

use actix_web::web::Data;
use arcadia_common::{
    error::{Error, Result},
    metrics::record_public_ratings_rows,
};
use arcadia_storage::models::{
    title_group::ContentType,
    title_group_public_rating::{CollectedPublicRating, PublicRatingToFetch},
};
use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use futures::future::join_all;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    Arcadia,
    handlers::{
        external_db::{
            get_igdb_data::extract_game_slug,
            get_plugin_data::PluginFailure,
            get_tmdb_data::{build_tmdb_client, extract_media_type_and_id},
        },
        scrapers::ScrapedPublicRating,
    },
};

/// The provider of the built in TMDB ratings.
const TMDB_PROVIDER: &str = "tmdb";

/// The provider of the built in IGDB ratings.
const IGDB_PROVIDER: &str = "igdb";

/// What a provider answers when asked for the rating of a link.
#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum RatingAnswer {
    Rated(CollectedPublicRating),
    /// No new rating for now, e.g. the stored one is recent enough.
    RetryLater,
    /// The provider does not handle the link, its rating is deleted.
    Unsupported,
}

/// What asking a provider for a rating changed.
enum FetchOutcome {
    /// The first rating collected for the link.
    Added,
    /// The rating or its votes differ from the stored ones.
    Updated,
    /// The provider does not handle the link.
    Deleted,
    /// The provider had no new rating, or answered with the stored one.
    Unchanged,
    /// The message of the provider, or why it could not be asked.
    Failed(String),
}

/// What a fetch of the due ratings did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct PublicRatingsFetchSummary {
    pub asked: u64,
    /// ratings collected for a link that had none yet
    pub added: u64,
    /// ratings whose value or votes changed
    pub updated: u64,
    /// ratings of the links their provider does not handle
    pub deleted: u64,
    /// the provider had no new rating, or answered with the stored one
    pub unchanged: u64,
    /// the provider could not be asked, or answered with an error
    pub failed: u64,
}

/// A rating a provider failed to answer with when it was refetched.
#[derive(Serialize, ToSchema)]
pub struct PublicRatingFetchFailure {
    pub external_link: String,
    /// the message of the provider, or why it could not be asked
    pub error: String,
}

/// What a scraper plugin is asked the rating of.
#[derive(Serialize)]
struct PluginRatingQuery<'a> {
    url: &'a str,
    /// absent when no rating was collected yet
    #[serde(skip_serializing_if = "Option::is_none")]
    last_collected_at: Option<DateTime<Utc>>,
    /// absent when the plugin was never asked about the link
    #[serde(skip_serializing_if = "Option::is_none")]
    last_asked_at: Option<DateTime<Utc>>,
    /// absent when no title group listing the link has one
    #[serde(skip_serializing_if = "Option::is_none")]
    original_release_date: Option<NaiveDate>,
    /// present when a user asked for the rating, the plugin should then not answer `retry_later`
    /// because the stored rating is recent
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    manual_fetch: bool,
}

/// TMDB when its API key is set, IGDB when it is available, and the scraper plugins collecting
/// ratings.
fn rating_providers(arc: &Arcadia) -> Vec<String> {
    arc.api
        .tmdb_api_key
        .as_ref()
        .map(|_| TMDB_PROVIDER.to_string())
        .into_iter()
        .chain(arc.igdb_client.as_ref().map(|_| IGDB_PROVIDER.to_string()))
        .chain(
            arc.scrapers
                .iter()
                .filter(|plugin| plugin.ratings_url.is_some())
                .map(|plugin| plugin.id.clone()),
        )
        .collect()
}

/// The provider asked for the rating of the link: TMDB and IGDB for their own links when they are
/// available, else the first plugin collecting the ratings of the link's website.
fn link_provider<'a>(arc: &'a Arcadia, link: &str) -> Option<&'a str> {
    if arc.api.tmdb_api_key.is_some() && extract_media_type_and_id(link).is_ok() {
        return Some(TMDB_PROVIDER);
    }
    if arc.igdb_client.is_some() && extract_game_slug(link).is_ok() {
        return Some(IGDB_PROVIDER);
    }
    arc.scrapers
        .iter()
        .find(|plugin| plugin.collects_rating_of(link))
        .map(|plugin| plugin.id.as_str())
}

/// Creates the ratings to fetch for the given links, or reassigns them when their provider changed,
/// those no provider handles are skipped. Returns how many were created or reassigned.
pub async fn create_public_ratings_to_fetch(
    arc: &Arcadia,
    external_links: &[String],
) -> Result<u64> {
    let (external_links, providers): (Vec<String>, Vec<String>) = external_links
        .iter()
        .filter_map(|link| Some((link.clone(), link_provider(arc, link)?.to_string())))
        .unzip();

    arc.pool
        .create_public_ratings_to_fetch(&external_links, &providers)
        .await
}

/// Saves the rating a plugin found while scraping a title, when it is the provider of the link. A
/// failure is only logged, the rating is asked for once the title group is created.
pub async fn save_scraped_public_rating(
    arc: &Arcadia,
    plugin_id: &str,
    scraped_rating: &ScrapedPublicRating,
) {
    if link_provider(arc, &scraped_rating.external_link) != Some(plugin_id) {
        log::warn!(
            "plugin '{plugin_id}' answered with the rating of '{}', a link it does not collect the ratings of",
            scraped_rating.external_link
        );
        return;
    }
    let collected_rating = CollectedPublicRating {
        rating: scraped_rating.rating,
        votes: scraped_rating.votes,
    };
    if let Err(error) = arc
        .pool
        .save_public_rating(&scraped_rating.external_link, plugin_id, &collected_rating)
        .await
    {
        log::error!(
            "could not save the rating of '{}' scraped by '{plugin_id}': {error}",
            scraped_rating.external_link
        );
    }
}

/// Creates the ratings of the links of a title group or a master group, then fetches the new ones in
/// the background. The group is saved already, so a failure is only logged: its ratings are created
/// again at its next edit or by the maintenance tool.
pub async fn fetch_public_ratings_of_links(arc: &Data<Arcadia>, external_links: &[String]) {
    match create_public_ratings_to_fetch(arc, external_links).await {
        Ok(_) => spawn_public_ratings_fetch(arc.clone(), Some(external_links.to_vec())),
        Err(error) => {
            log::error!("could not create the public ratings of {external_links:?}: {error}");
        }
    }
}

/// Fetches every rating due in the background. Restricted to the given links when
/// `external_links` is set.
pub fn spawn_public_ratings_fetch(arc: Data<Arcadia>, external_links: Option<Vec<String>>) {
    tokio::spawn(async move {
        if let Err(error) = fetch_all_due_public_ratings(&arc, external_links.as_deref()).await {
            log::error!("could not fetch the public ratings: {error}");
        }
    });
}

/// Deletes the ratings of the links no title group lists anymore, then fetches every rating due.
/// Returns how many were asked for.
pub async fn run_public_ratings_periodic_task(arc: &Arcadia) -> Result<u64> {
    // a rating scraped with a title stays this long for the title to be uploaded
    let unlisted_deleted =
        arc.pool
            .delete_unlisted_public_ratings(
                arc.periodic_tasks.public_ratings_retry_seconds.get() as f64
            )
            .await?;
    let summary = fetch_all_due_public_ratings(arc, None).await?;
    record_public_ratings_rows(&[
        ("added", summary.added),
        ("updated", summary.updated),
        ("deleted", summary.deleted),
        ("unlisted_deleted", unlisted_deleted),
        ("unchanged", summary.unchanged),
        ("failed", summary.failed),
    ]);
    Ok(summary.asked)
}

/// Asks the providers for every rating that was never asked for, or not for
/// `public_ratings_retry_seconds`, `public_ratings_batch_size` at a time. Restricted to the given
/// links when `external_links` is set.
pub async fn fetch_all_due_public_ratings(
    arc: &Arcadia,
    external_links: Option<&[String]>,
) -> Result<PublicRatingsFetchSummary> {
    let providers = rating_providers(arc);
    // a rating claimed during this run is not due again before it ends, however long it takes
    let run_started_at = Utc::now();
    let batch_size = arc.periodic_tasks.public_ratings_batch_size.get();
    let mut summary = PublicRatingsFetchSummary::default();
    loop {
        // claiming a rating marks it as tried, so it is out of the next batches
        let ratings_to_fetch = arc
            .pool
            .claim_public_ratings_to_fetch(
                external_links,
                &providers,
                arc.periodic_tasks.public_ratings_retry_seconds.get() as f64,
                run_started_at,
                batch_size,
            )
            .await?;

        let outcomes = join_all(
            ratings_to_fetch
                .iter()
                .map(|rating_to_fetch| fetch_public_rating(arc, rating_to_fetch, false)),
        )
        .await
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
        for outcome in outcomes {
            match outcome {
                FetchOutcome::Added => summary.added += 1,
                FetchOutcome::Updated => summary.updated += 1,
                FetchOutcome::Deleted => summary.deleted += 1,
                FetchOutcome::Unchanged => summary.unchanged += 1,
                FetchOutcome::Failed(_) => summary.failed += 1,
            }
        }

        summary.asked += ratings_to_fetch.len() as u64;
        if (ratings_to_fetch.len() as i64) < batch_size {
            return Ok(summary);
        }
    }
}

/// Asks the providers for the ratings of the given links right away, however recently they were
/// asked, creating the missing ones. Errors when no provider handles one of the links, returns the
/// links whose provider failed otherwise.
pub async fn refetch_public_ratings(
    arc: &Arcadia,
    external_links: &[String],
) -> Result<Vec<PublicRatingFetchFailure>> {
    if let Some(link) = external_links
        .iter()
        .find(|link| link_provider(arc, link).is_none())
    {
        return Err(Error::NoPublicRatingProvider(link.clone()));
    }
    create_public_ratings_to_fetch(arc, external_links).await?;
    let ratings_to_fetch = arc
        .pool
        .claim_public_ratings_to_fetch(
            Some(external_links),
            &rating_providers(arc),
            0.0,
            Utc::now(),
            external_links.len() as i64,
        )
        .await?;

    let mut failures = Vec::new();
    for (rating_to_fetch, result) in ratings_to_fetch.iter().zip(
        join_all(
            ratings_to_fetch
                .iter()
                .map(|rating_to_fetch| fetch_public_rating(arc, rating_to_fetch, true)),
        )
        .await,
    ) {
        if let FetchOutcome::Failed(error) = result? {
            failures.push(PublicRatingFetchFailure {
                external_link: rating_to_fetch.external_link.clone(),
                error,
            });
        }
    }
    Ok(failures)
}

/// A provider failing is only logged and returned, the rating is asked for again at the next
/// retry. `manual` makes the provider refresh the rating even when the stored one is recent.
async fn fetch_public_rating(
    arc: &Arcadia,
    rating_to_fetch: &PublicRatingToFetch,
    manual: bool,
) -> Result<FetchOutcome> {
    let is_built_in = matches!(
        rating_to_fetch.provider.as_str(),
        TMDB_PROVIDER | IGDB_PROVIDER
    );
    // the plugins decide themselves whether their rating needs a refresh
    if is_built_in && !manual && is_recently_collected(rating_to_fetch) {
        return Ok(FetchOutcome::Unchanged);
    }

    let answer = match rating_to_fetch.provider.as_str() {
        TMDB_PROVIDER => ask_tmdb(arc, rating_to_fetch).await,
        IGDB_PROVIDER => ask_igdb(arc, rating_to_fetch).await,
        _ => ask_plugin(arc, rating_to_fetch, manual).await,
    };

    match answer {
        Ok(RatingAnswer::Rated(collected_rating)) => {
            arc.pool
                .save_public_rating(
                    &rating_to_fetch.external_link,
                    &rating_to_fetch.provider,
                    &collected_rating,
                )
                .await?;
            Ok(if rating_to_fetch.collected_at.is_none() {
                FetchOutcome::Added
            } else if rating_to_fetch.rating == Some(collected_rating.rating)
                && rating_to_fetch.votes == Some(collected_rating.votes)
            {
                FetchOutcome::Unchanged
            } else {
                FetchOutcome::Updated
            })
        }
        Ok(RatingAnswer::Unsupported) => {
            arc.pool.delete_public_rating(rating_to_fetch).await?;
            Ok(FetchOutcome::Deleted)
        }
        Ok(RatingAnswer::RetryLater) => Ok(FetchOutcome::Unchanged),
        Err(error) => {
            log::warn!(
                "could not get the rating of '{}' from '{}': {error}",
                rating_to_fetch.external_link,
                rating_to_fetch.provider
            );
            Ok(FetchOutcome::Failed(error))
        }
    }
}

async fn ask_plugin(
    arc: &Arcadia,
    rating_to_fetch: &PublicRatingToFetch,
    manual_fetch: bool,
) -> std::result::Result<RatingAnswer, String> {
    let (ratings_url, timeout_seconds) = arc
        .scrapers
        .iter()
        .find(|plugin| plugin.id == rating_to_fetch.provider)
        .and_then(|plugin| Some((plugin.ratings_url.as_ref()?, plugin.timeout_seconds)))
        .ok_or("the plugin no longer collects ratings")?;

    // plugins run alongside arcadia, so their requests must never go through the outbound proxy
    let response = arc
        .internal_http_client
        .get(ratings_url)
        .query(&PluginRatingQuery {
            url: &rating_to_fetch.external_link,
            last_collected_at: rating_to_fetch.collected_at,
            last_asked_at: rating_to_fetch.last_tried_fetching_at,
            original_release_date: rating_to_fetch.original_release_date,
            manual_fetch,
        })
        .timeout(Duration::from_secs(timeout_seconds))
        .send()
        .await
        .map_err(|error| error.to_string())?;

    let status = response.status();
    let body = response.bytes().await.map_err(|error| error.to_string())?;
    if !status.is_success() {
        return Err(match serde_json::from_slice::<PluginFailure>(&body) {
            Ok(failure) if !failure.error.trim().is_empty() => failure.error,
            _ => format!("answered with {status}"),
        });
    }
    serde_json::from_slice::<RatingAnswer>(&body).map_err(|error| error.to_string())
}

/// Whether the stored rating of a built in provider does not need a refresh yet.
fn is_recently_collected(rating_to_fetch: &PublicRatingToFetch) -> bool {
    // the rating of a recent release still moves a lot, an older one barely does
    let is_recent_release = rating_to_fetch
        .original_release_date
        .is_some_and(|release_date| Utc::now().date_naive() - release_date < TimeDelta::days(30));
    let refresh_after = if is_recent_release {
        TimeDelta::days(1)
    } else {
        TimeDelta::days(60)
    };
    rating_to_fetch
        .collected_at
        .is_some_and(|collected_at| Utc::now() - collected_at < refresh_after)
}

/// The rating given by the users of IGDB, the one of the critics comes from other websites.
async fn ask_igdb(
    arc: &Arcadia,
    rating_to_fetch: &PublicRatingToFetch,
) -> std::result::Result<RatingAnswer, String> {
    let slug =
        extract_game_slug(&rating_to_fetch.external_link).map_err(|error| error.to_string())?;
    let game = arc
        .igdb_client
        .as_ref()
        .ok_or("IGDB is not available")?
        .find_game(slug, &["rating", "rating_count"])
        .await
        .map_err(|error| error.to_string())?
        .ok_or("the game does not exist on IGDB")?;

    // both are missing until a user rates the game
    Ok(match (game.rating, game.rating_count) {
        (Some(rating), Some(votes)) => RatingAnswer::Rated(CollectedPublicRating {
            rating,
            votes: votes as i64,
        }),
        _ => RatingAnswer::RetryLater,
    })
}

async fn ask_tmdb(
    arc: &Arcadia,
    rating_to_fetch: &PublicRatingToFetch,
) -> std::result::Result<RatingAnswer, String> {
    let (media_type, id) = extract_media_type_and_id(&rating_to_fetch.external_link)
        .map_err(|error| error.to_string())?;
    let api_key = arc
        .api
        .tmdb_api_key
        .clone()
        .ok_or("the TMDB API key is not set")?;
    let client = build_tmdb_client(&arc.http_client, api_key);

    let (rating, votes) = if media_type == ContentType::Movie {
        let movie = client
            .get_movie_details(id, &Default::default())
            .await
            .map_err(|error| error.to_string())?;
        (movie.inner.vote_average, movie.inner.vote_count)
    } else {
        let tv_show = client
            .get_tvshow_details(id, &Default::default())
            .await
            .map_err(|error| error.to_string())?;
        (tv_show.inner.vote_average, tv_show.inner.vote_count)
    };

    Ok(RatingAnswer::Rated(CollectedPublicRating {
        rating,
        votes: votes as i64,
    }))
}
