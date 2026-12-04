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
use serde::{Deserialize, Serialize};

const HOME_CACHE_REDIS_KEY: &str = "home_page";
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

pub async fn find_home_cache<R: RedisPoolInterface>(arc: &Arcadia<R>) -> Result<HomeCache> {
    let mut redis = arc.redis_pool.connection().await?;
    if let Some(cached_home) = redis.get(HOME_CACHE_REDIS_KEY).await? {
        return Ok(serde_json::from_str(&cached_home)?);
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

    redis
        .set_ex(
            HOME_CACHE_REDIS_KEY,
            serde_json::to_string(&home_cache)?,
            HOME_CACHE_SECONDS,
        )
        .await?;
    Ok(home_cache)
}

/// Called after a change to something listed on the home page, the next visit rebuilds the cache
pub async fn invalidate_home_cache<R: RedisPoolInterface>(arc: &Arcadia<R>) -> Result<()> {
    arc.redis_pool
        .connection()
        .await?
        .delete(HOME_CACHE_REDIS_KEY)
        .await?;
    Ok(())
}
