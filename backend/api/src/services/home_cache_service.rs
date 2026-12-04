use crate::Arcadia;
use arcadia_common::error::Result;
use arcadia_storage::{
    models::{
        common::OrderByDirection,
        home_stats::HomeStats,
        site_highlight::SiteHighlightForHome,
        title_group::TitleGroupHierarchyLite,
        title_group_comment::TitleGroupCommentSearchResult,
        title_group_rating::{
            SiteWideTitleGroupRatingSearchQuery, TitleGroupRatingSearchOrderByColumn,
            TitleGroupRatingWithTitleGroup,
        },
        torrent::{TorrentSearch, TorrentSearchOrderByColumn},
    },
    redis::{RedisInterface, RedisPoolInterface},
};
use rand::RngExt as _;
use serde::{Deserialize, Serialize};

// the cache is stored under a key holding the current generation, which an invalidation replaces.
// a rebuild that read the database before an invalidation then writes under the replaced
// generation, where nobody reads it, instead of bringing back outdated data
const HOME_CACHE_GENERATION_REDIS_KEY: &str = "home_page_generation";
const HOME_CACHE_INITIAL_GENERATION: &str = "initial";
// the stats count the rows of most tables, they don't need to be exact
const HOME_CACHE_SECONDS: usize = 300;
const HOME_LIST_SIZE: u32 = 5;

/// The parts of the home page that are the same for every user
#[derive(Serialize, Deserialize)]
pub struct HomeCache {
    pub stats: HomeStats,
    pub latest_uploads: Vec<TitleGroupHierarchyLite>,
    pub latest_title_group_comments: Vec<TitleGroupCommentSearchResult>,
    pub latest_title_group_ratings: Vec<TitleGroupRatingWithTitleGroup>,
    pub site_highlights: Vec<SiteHighlightForHome>,
}

fn home_cache_redis_key(generation: &str) -> String {
    format!("home_page:{generation}")
}

async fn read_home_cache_generation<R: RedisPoolInterface>(
    arc: &Arcadia<R>,
) -> std::result::Result<String, String> {
    let generation = arc
        .redis_pool
        .connection()
        .await
        .map_err(|error| error.to_string())?
        .get(HOME_CACHE_GENERATION_REDIS_KEY)
        .await
        .map_err(|error| error.to_string())?;
    Ok(generation.unwrap_or_else(|| HOME_CACHE_INITIAL_GENERATION.to_string()))
}

async fn read_home_cache<R: RedisPoolInterface>(
    arc: &Arcadia<R>,
    generation: &str,
) -> std::result::Result<Option<HomeCache>, String> {
    let cached_home = arc
        .redis_pool
        .connection()
        .await
        .map_err(|error| error.to_string())?
        .get(home_cache_redis_key(generation))
        .await
        .map_err(|error| error.to_string())?;
    cached_home
        .map(|cached_home| serde_json::from_str(&cached_home).map_err(|error| error.to_string()))
        .transpose()
}

async fn write_home_cache<R: RedisPoolInterface>(
    arc: &Arcadia<R>,
    generation: &str,
    home_cache: &HomeCache,
) -> std::result::Result<(), String> {
    let serialized_home_cache =
        serde_json::to_string(home_cache).map_err(|error| error.to_string())?;
    arc.redis_pool
        .connection()
        .await
        .map_err(|error| error.to_string())?
        .set_ex(
            home_cache_redis_key(generation),
            serialized_home_cache,
            HOME_CACHE_SECONDS,
        )
        .await
        .map_err(|error| error.to_string())
}

/// The cache only saves database work: when redis fails, the home page is built from the database
pub async fn find_home_cache<R: RedisPoolInterface>(arc: &Arcadia<R>) -> Result<HomeCache> {
    // read before the database, so that an invalidation happening during the rebuild discards it
    let generation = match read_home_cache_generation(arc).await {
        Ok(generation) => Some(generation),
        Err(error) => {
            log::warn!("Could not read the home page cache generation: {error}");
            None
        }
    };
    if let Some(generation) = &generation {
        match read_home_cache(arc, generation).await {
            Ok(Some(home_cache)) => return Ok(home_cache),
            Ok(None) => {}
            Err(error) => log::warn!("Could not read the home page cache: {error}"),
        }
    }

    let latest_uploads_form = TorrentSearch {
        title_group_name: None,
        title_group_tags: None,
        title_group_include_empty_groups: false,
        title_group_content_type: Vec::new(),
        title_group_category: Vec::new(),
        edition_group_source: Vec::new(),
        torrent_video_resolution: Vec::new(),
        torrent_language: Vec::new(),
        torrent_reported: None,
        torrent_staff_checked: None,
        torrent_trumpable: None,
        torrent_created_by_id: None,
        torrent_snatched_by_id: None,
        torrent_created_by_username: None,
        torrent_snatched_by_username: None,
        page: 1,
        page_size: HOME_LIST_SIZE.into(),
        order_by_column: TorrentSearchOrderByColumn::TorrentCreatedAt,
        order_by_public_rating_domain: None,
        order_by_direction: OrderByDirection::Desc,
        artist_id: None,
        collage_id: None,
        series_id: None,
        user_id_bookmarks: None,
    };
    let latest_ratings_form = SiteWideTitleGroupRatingSearchQuery {
        user_id: None,
        minimum_rating: 0,
        maximum_rating: 100,
        content: None,
        order_by_column: TitleGroupRatingSearchOrderByColumn::CreatedAt,
        order_by_direction: OrderByDirection::Desc,
        page: 1,
        page_size: HOME_LIST_SIZE,
    };

    let (
        stats,
        latest_uploads,
        latest_title_group_comments,
        latest_title_group_ratings,
        site_highlights,
    ) = tokio::try_join!(
        arc.pool.find_home_stats(),
        arc.pool.find_latest_uploads(&latest_uploads_form),
        arc.pool.find_latest_title_group_comments(HOME_LIST_SIZE),
        arc.pool
            .search_title_group_ratings_site_wide(&latest_ratings_form),
        arc.pool.find_enabled_site_highlights_for_home(),
    )?;
    let home_cache = HomeCache {
        stats,
        latest_uploads,
        latest_title_group_comments,
        latest_title_group_ratings: latest_title_group_ratings.results,
        site_highlights,
    };

    if let Some(generation) = generation
        && let Err(error) = write_home_cache(arc, &generation, &home_cache).await
    {
        log::warn!("Could not write the home page cache: {error}");
    }
    Ok(home_cache)
}

/// Called after a change to something listed on the home page, the next visit rebuilds the cache.
/// A failure is only logged, the change it follows is already saved and the cache expires anyway
pub async fn invalidate_home_cache<R: RedisPoolInterface>(arc: &Arcadia<R>) {
    let new_generation: u64 = rand::rng().random();
    let replacement = match arc.redis_pool.connection().await {
        Ok(mut redis) => {
            redis
                .set(HOME_CACHE_GENERATION_REDIS_KEY, new_generation.to_string())
                .await
        }
        Err(error) => Err(error),
    };
    if let Err(error) = replacement {
        log::warn!("Could not invalidate the home page cache: {error}");
    }
}
