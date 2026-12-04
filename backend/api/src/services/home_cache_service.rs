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
use serde::{Serialize, de::DeserializeOwned};

// the stats count the rows of most tables, they don't need to be exact
const HOME_CACHE_SECONDS: usize = 300;
const HOME_LIST_SIZE: u32 = 5;
// each section is stored under a key holding its current generation, which an invalidation replaces.
// a rebuild that read the database before an invalidation then writes under the replaced
// generation, where nobody reads it, instead of bringing back outdated data
const HOME_CACHE_INITIAL_GENERATION: &str = "initial";

/// The parts of the home page that are the same for every user, cached separately so that a
/// change only rebuilds the part listing it
#[derive(Clone, Copy)]
pub enum HomeCacheSection {
    /// never invalidated, only expires
    Stats,
    LatestUploads,
    LatestTitleGroupComments,
    LatestTitleGroupRatings,
    SiteHighlights,
}

impl HomeCacheSection {
    fn name(self) -> &'static str {
        match self {
            Self::Stats => "stats",
            Self::LatestUploads => "latest_uploads",
            Self::LatestTitleGroupComments => "latest_title_group_comments",
            Self::LatestTitleGroupRatings => "latest_title_group_ratings",
            Self::SiteHighlights => "site_highlights",
        }
    }

    fn generation_redis_key(self) -> String {
        format!("home_page_generation:{}", self.name())
    }

    fn redis_key(self, generation: &str) -> String {
        format!("home_page:{}:{generation}", self.name())
    }
}

pub struct HomeCache {
    pub stats: HomeStats,
    pub latest_uploads: Vec<TitleGroupHierarchyLite>,
    pub latest_title_group_comments: Vec<TitleGroupCommentSearchResult>,
    pub latest_title_group_ratings: Vec<TitleGroupRatingWithTitleGroup>,
    pub site_highlights: Vec<SiteHighlightForHome>,
}

async fn read_section_generation<R: RedisPoolInterface>(
    arc: &Arcadia<R>,
    section: HomeCacheSection,
) -> std::result::Result<String, String> {
    let generation = arc
        .redis_pool
        .connection()
        .await
        .map_err(|error| error.to_string())?
        .get(section.generation_redis_key())
        .await
        .map_err(|error| error.to_string())?;
    Ok(generation.unwrap_or_else(|| HOME_CACHE_INITIAL_GENERATION.to_string()))
}

async fn read_section<R: RedisPoolInterface, T: DeserializeOwned>(
    arc: &Arcadia<R>,
    section: HomeCacheSection,
    generation: &str,
) -> std::result::Result<Option<T>, String> {
    let cached_section = arc
        .redis_pool
        .connection()
        .await
        .map_err(|error| error.to_string())?
        .get(section.redis_key(generation))
        .await
        .map_err(|error| error.to_string())?;
    cached_section
        .map(|cached_section| {
            serde_json::from_str(&cached_section).map_err(|error| error.to_string())
        })
        .transpose()
}

async fn write_section<R: RedisPoolInterface, T: Serialize>(
    arc: &Arcadia<R>,
    section: HomeCacheSection,
    generation: &str,
    value: &T,
) -> std::result::Result<(), String> {
    let serialized_value = serde_json::to_string(value).map_err(|error| error.to_string())?;
    arc.redis_pool
        .connection()
        .await
        .map_err(|error| error.to_string())?
        .set_ex(
            section.redis_key(generation),
            serialized_value,
            HOME_CACHE_SECONDS,
        )
        .await
        .map_err(|error| error.to_string())
}

/// The cache only saves database work: when redis fails, the section is read from the database
async fn find_cached_section<R, T>(
    arc: &Arcadia<R>,
    section: HomeCacheSection,
    query: impl Future<Output = Result<T>>,
) -> Result<T>
where
    R: RedisPoolInterface,
    T: Serialize + DeserializeOwned,
{
    // read before the database, so that an invalidation happening during the rebuild discards it
    let generation = match read_section_generation(arc, section).await {
        Ok(generation) => Some(generation),
        Err(error) => {
            log::warn!("Could not read the home page cache generation: {error}");
            None
        }
    };
    if let Some(generation) = &generation {
        match read_section(arc, section, generation).await {
            Ok(Some(value)) => return Ok(value),
            Ok(None) => {}
            Err(error) => log::warn!("Could not read the home page cache: {error}"),
        }
    }

    let value = query.await?;
    if let Some(generation) = generation
        && let Err(error) = write_section(arc, section, &generation, &value).await
    {
        log::warn!("Could not write the home page cache: {error}");
    }
    Ok(value)
}

pub async fn find_home_cache<R: RedisPoolInterface>(arc: &Arcadia<R>) -> Result<HomeCache> {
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
        find_cached_section(arc, HomeCacheSection::Stats, arc.pool.find_home_stats()),
        find_cached_section(
            arc,
            HomeCacheSection::LatestUploads,
            arc.pool.find_latest_uploads(&latest_uploads_form)
        ),
        find_cached_section(
            arc,
            HomeCacheSection::LatestTitleGroupComments,
            arc.pool.find_latest_title_group_comments(HOME_LIST_SIZE)
        ),
        find_cached_section(arc, HomeCacheSection::LatestTitleGroupRatings, async {
            Ok(arc
                .pool
                .search_title_group_ratings_site_wide(&latest_ratings_form)
                .await?
                .results)
        }),
        find_cached_section(
            arc,
            HomeCacheSection::SiteHighlights,
            arc.pool.find_enabled_site_highlights_for_home()
        ),
    )?;
    Ok(HomeCache {
        stats,
        latest_uploads,
        latest_title_group_comments,
        latest_title_group_ratings,
        site_highlights,
    })
}

/// Called after a change to something listed in a section of the home page, the next visit
/// rebuilds that section. A failure is only logged, the change it follows is already saved and
/// the section expires anyway
pub async fn invalidate_home_cache<R: RedisPoolInterface>(
    arc: &Arcadia<R>,
    section: HomeCacheSection,
) {
    let new_generation: u64 = rand::rng().random();
    let replacement = match arc.redis_pool.connection().await {
        Ok(mut redis) => {
            redis
                .set(section.generation_redis_key(), new_generation.to_string())
                .await
        }
        Err(error) => Err(error),
    };
    if let Err(error) = replacement {
        log::warn!("Could not invalidate the home page cache: {error}");
    }
}
