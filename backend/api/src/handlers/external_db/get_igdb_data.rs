use crate::{
    Arcadia, OUTBOUND_REQUEST_TIMEOUT,
    config::ApiConfig,
    handlers::scrapers::ExternalDBData,
    middlewares::{auth_middleware::Authdata, side_effects::SideEffect},
    services::external_db_service::{respond_with_existing_title_group, respond_with_scraped_data},
};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::{Error, Result};
use arcadia_storage::models::{
    edition_group::{UserCreatedEditionGroup, create_default_edition_group},
    title_group::{
        ContentType, Platform, TitleGroupCategory, UserCreatedTitleGroup,
        create_default_title_group,
    },
};
use chrono::{DateTime, NaiveDate};
use governor::{DefaultDirectRateLimiter, Quota, RateLimiter};
use igdb_rs::{Client, Game, Image, ImageSize, Query, Ref, image_url, quote};
use lazy_regex::regex;
use std::num::NonZeroU32;

const GAME_FIELDS: &[&str] = &[
    "name",
    "summary",
    "storyline",
    "first_release_date",
    "platforms",
    "alternative_names.name",
    "cover.image_id",
    "screenshots.image_id",
    "genres.name",
    "themes.name",
    "release_dates.date",
    "release_dates.human",
    "videos.name",
    "videos.video_id",
    "websites.type",
    "websites.url",
];

/// Popular games have dozens of them, and each one is rehosted before answering.
const MAX_SCREENSHOTS: usize = 8;

/// The ids of the website types worth linking to: official website, Wikipedia, Steam, itch.io,
/// Epic Games and GOG. The others are mostly social networks.
const LINKED_WEBSITE_TYPES: &[u64] = &[1, 3, 13, 15, 16, 17];

/// IGDB refuses the requests above this rate.
const MAX_REQUESTS_PER_SECOND: NonZeroU32 = NonZeroU32::new(4).unwrap();

/// Shared by every request, as it holds the access token and spaces the requests out.
pub struct IgdbClient {
    client: Client,
    rate_limiter: DefaultDirectRateLimiter,
}

impl IgdbClient {
    pub fn new(client: Client) -> Self {
        let quota = Quota::per_second(MAX_REQUESTS_PER_SECOND).allow_burst(NonZeroU32::MIN);
        Self {
            client,
            rate_limiter: RateLimiter::direct(quota),
        }
    }

    /// `None` when there is no game with this slug.
    pub async fn find_game(
        &self,
        slug: &str,
        fields: &[&str],
    ) -> std::result::Result<Option<Game>, igdb_rs::Error> {
        self.rate_limiter.until_ready().await;
        let query = Query::new()
            .fields(fields.iter().copied())
            .filter(format!("slug = {}", quote(slug)))
            .limit(1);
        Ok(self.client.games().query(&query).await?.into_iter().next())
    }
}

/// `None` when one of the credentials is missing.
pub fn build_igdb_client(config: &ApiConfig, http_client: reqwest::Client) -> Option<IgdbClient> {
    let client_id = config.igdb_client_id.as_ref()?;
    let client_secret = config.igdb_client_secret.as_ref()?;
    Some(IgdbClient::new(
        Client::new(client_id, client_secret)
            .timeout(OUTBOUND_REQUEST_TIMEOUT)
            .http_client(http_client),
    ))
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "used as a function pointer by map_err"
)]
fn igdb_error(error: igdb_rs::Error) -> Error {
    log::warn!("Failed to get data from IGDB: {error}");
    Error::IGDBDataFetchingError
}

pub fn extract_game_slug(igdb_url: &str) -> Result<&str> {
    regex!(r"^(?:https?://)?(?:www\.)?igdb\.com/games/([a-z0-9-]+)(?:[/?#]|$)")
        .captures(igdb_url)
        .and_then(|captures| captures.get(1))
        .map(|slug| slug.as_str())
        .ok_or(Error::InvalidIGDBUrl)
}

fn platform_from_igdb_id(platform_id: u64) -> Option<Platform> {
    let platform = match platform_id {
        3 => Platform::Linux,
        4 => Platform::N64,
        5 => Platform::Wii,
        6 => Platform::Windows,
        7 => Platform::Playstation,
        8 => Platform::Playstation2,
        9 => Platform::Playstation3,
        11 => Platform::Xbox,
        12 => Platform::Xbox360,
        13 => Platform::DOS,
        14 => Platform::MacOS,
        15 => Platform::Commodore64,
        16 => Platform::CommodoreAmiga,
        // the Famicom and the Super Famicom are separate platforms on IGDB
        18 | 99 => Platform::NES,
        19 | 58 => Platform::SNES,
        20 => Platform::DS,
        21 => Platform::GameCube,
        22 => Platform::GameBoyColor,
        23 => Platform::Dreamcast,
        24 => Platform::GameBoyAdvance,
        25 => Platform::AmstradCPC,
        29 => Platform::MegaDrive,
        32 => Platform::Saturn,
        33 => Platform::GameBoy,
        34 => Platform::Android,
        35 => Platform::GameGear,
        37 => Platform::ThreeDS,
        38 => Platform::PlaystationPortable,
        39 => Platform::IOS,
        41 => Platform::WiiU,
        46 => Platform::PlaystationVita,
        48 => Platform::Playstation4,
        49 => Platform::XboxOne,
        57 => Platform::BandaiWonderSwan,
        59 => Platform::Atari2600,
        60 => Platform::Atari7800,
        61 => Platform::AtariLynx,
        62 => Platform::AtariJaguar,
        63 => Platform::AtariST,
        64 => Platform::MasterSystem,
        66 => Platform::Atari5200,
        71 => Platform::CommodoreVIC20,
        75 => Platform::AppleII,
        84 => Platform::SG1000,
        87 => Platform::VirtualBoy,
        94 => Platform::CommodorePlus4,
        114 => Platform::AmigaCD32,
        123 => Platform::BandaiWonderSwanColor,
        130 => Platform::Switch,
        137 => Platform::New3DS,
        167 => Platform::Playstation5,
        169 => Platform::XboxSeriesXS,
        339 => Platform::Pico,
        476 => Platform::AppleBandaiPippin,
        508 => Platform::Switch2,
        _ => return None,
    };
    Some(platform)
}

/// The platform of the games released on a single one. The uploader has to pick it for the others,
/// as each platform has its own title group.
fn only_platform(game: &Game) -> Option<Platform> {
    let mut platforms = game.platforms.iter().map(|platform| match platform {
        Ref::Id(platform_id) => platform_from_igdb_id(*platform_id),
        Ref::Expanded(platform) => platform_from_igdb_id(platform.id),
    });
    let first_platform = platforms.next()??;
    platforms
        .all(|platform| platform.as_ref() == Some(&first_platform))
        .then_some(first_platform)
}

fn igdb_image_url(image: &Ref<Image>, size: ImageSize) -> Option<String> {
    let image_id = image.expanded()?.image_id.as_deref()?;
    Some(image_url(image_id, size))
}

/// The first release date, and whether only its year can be relied on: IGDB fills in the missing day
/// and month, and only the human readable date, "Mar 1995" or "Q3 1995" for example, tells it.
fn first_release_date(game: &Game) -> (Option<NaiveDate>, bool) {
    let Some(first_release_date) = game.first_release_date else {
        return (None, false);
    };
    let mut same_day_releases = game
        .release_dates
        .iter()
        .filter_map(Ref::expanded)
        .filter(|release| release.date == Some(first_release_date))
        .filter_map(|release| release.human.as_deref())
        .peekable();
    // the complete dates are the only ones with a comma, "Nov 21, 1995" for example
    let only_year_known =
        same_day_releases.peek().is_some() && !same_day_releases.any(|human| human.contains(','));
    let date = DateTime::from_timestamp(first_release_date.unix_timestamp(), 0)
        .map(|date_time| date_time.date_naive());
    (date, only_year_known)
}

/// Some genres and themes are followed by an abbreviation or an explanation, "Role-playing (RPG)"
/// for example, and others are merged, "Hack and slash/Beat 'em up" for example.
fn tags_from_name(name: &str) -> impl Iterator<Item = String> {
    name.split(" (")
        .next()
        .unwrap_or_default()
        .split('/')
        .map(str::to_string)
}

fn title_group_from_game(game: &Game) -> UserCreatedTitleGroup {
    let name = game.name.clone().unwrap_or_default();

    let mut name_aliases: Vec<String> = Vec::new();
    for alias in game
        .alternative_names
        .iter()
        .filter_map(|alternative_name| alternative_name.expanded()?.name.as_ref())
    {
        if *alias != name && !name_aliases.contains(alias) {
            name_aliases.push(alias.clone());
        }
    }

    let websites = game
        .websites
        .iter()
        .filter_map(Ref::expanded)
        .filter(|website| {
            matches!(&website.kind, Some(Ref::Id(id)) if LINKED_WEBSITE_TYPES.contains(id))
        })
        .filter_map(|website| website.url.clone());

    let (original_release_date, original_release_date_only_year_known) = first_release_date(game);

    UserCreatedTitleGroup {
        name,
        name_aliases,
        description: game
            .summary
            .clone()
            .or_else(|| game.storyline.clone())
            .unwrap_or_default(),
        covers: game
            .cover
            .iter()
            .filter_map(|cover| igdb_image_url(cover, ImageSize::Hd1080))
            .collect(),
        screenshots: game
            .screenshots
            .iter()
            .filter_map(|screenshot| igdb_image_url(screenshot, ImageSize::Hd1080))
            .take(MAX_SCREENSHOTS)
            .collect(),
        external_links: websites.collect(),
        trailers: game
            .videos
            .iter()
            .filter_map(Ref::expanded)
            .filter(|video| {
                video
                    .name
                    .as_ref()
                    .is_some_and(|name| name.to_lowercase().contains("trailer"))
            })
            .filter_map(|video| video.video_id.as_ref())
            .map(|video_id| format!("https://www.youtube.com/watch?v={video_id}"))
            .collect(),
        category: Some(TitleGroupCategory::Game),
        content_type: ContentType::Software,
        tags: game
            .genres
            .iter()
            .chain(&game.themes)
            .filter_map(|tag| tag.expanded()?.name.as_deref())
            .flat_map(tags_from_name)
            .collect(),
        platform: only_platform(game),
        original_release_date,
        original_release_date_only_year_known,
        ..create_default_title_group()
    }
}

pub async fn exec(url: &str, arc: &Data<Arcadia>, user: Authdata) -> Result<HttpResponse> {
    let slug = extract_game_slug(url)?;
    let game_url = format!("https://www.igdb.com/games/{slug}");

    let client = arc
        .igdb_client
        .as_ref()
        .ok_or(Error::IGDBDataFetchingNotAvailable)?;
    let game = client
        .find_game(slug, GAME_FIELDS)
        .await
        .map_err(igdb_error)?
        .ok_or(Error::ExternalResourceNotFound("igdb"))?;

    let mut title_group = title_group_from_game(&game);

    let existing_title_groups = arc.pool.find_title_groups_sharing_link(&game_url).await?;
    if title_group.platform.is_some()
        && let Some(existing_title_group) = existing_title_groups
            .iter()
            .find(|existing| existing.platform == title_group.platform)
    {
        return Ok(respond_with_existing_title_group(existing_title_group.id));
    }

    // every platform of the game shares the link, so it belongs to the master group
    title_group.master_group_id = Some(
        arc.pool
            .find_or_create_master_group_with_link(&game_url, &title_group.name, user.sub)
            .await?,
    );

    let external_db_data = ExternalDBData {
        edition_group: Some(UserCreatedEditionGroup {
            release_date: title_group.original_release_date,
            release_date_only_year_known: title_group.original_release_date_only_year_known,
            ..create_default_edition_group()
        }),
        title_group: Some(title_group),
        affiliated_artists: vec![],
        existing_title_group_id: None,
    };

    let mut response = respond_with_scraped_data(
        &arc.pool,
        arc.rehost_image_host(),
        user.sub,
        external_db_data,
    )
    .await?;
    if !existing_title_groups.is_empty() {
        let platforms = existing_title_groups
            .iter()
            .map(|existing| {
                existing.platform.as_ref().map_or_else(
                    || String::from("unknown platform"),
                    |platform| format!("{platform:?}"),
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        response.extensions_mut().insert(SideEffect::CustomMessage {
            message: format!(
                "This game already has a title group for: {platforms}. Only create one for another platform"
            ),
        });
    }

    Ok(response)
}
