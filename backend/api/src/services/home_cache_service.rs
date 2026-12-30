use crate::{Arcadia, services::cache_service::CachedSection};
use arcadia_common::error::Result;
use arcadia_storage::models::{
    common::OrderByDirection,
    home_stats::HomeStats,
    site_highlight::SiteHighlightForHome,
    title_group::TitleGroupHierarchyLite,
    title_group_comment::TitleGroupCommentSearchResult,
    title_group_rating::{
        SiteWideTitleGroupRatingSearchQuery, TitleGroupRatingSearchOrderByColumn,
        TitleGroupRatingWithTitleGroup,
    },
};
use std::{sync::Arc, time::Duration};

// the stats count the rows of most tables, they don't need to be exact
const HOME_CACHE_DURATION: Duration = Duration::from_secs(300);
const HOME_LIST_SIZE: u32 = 5;

/// The parts of the home page that are the same for every user, cached separately so that a
/// change only rebuilds the part listing it
#[derive(Default)]
pub struct HomePageCache {
    /// not invalidated by the changes to what it counts, only expires
    stats: CachedSection<HomeStats>,
    pub latest_uploads: CachedSection<Vec<TitleGroupHierarchyLite>>,
    pub latest_title_group_comments: CachedSection<Vec<TitleGroupCommentSearchResult>>,
    pub latest_title_group_ratings: CachedSection<Vec<TitleGroupRatingWithTitleGroup>>,
    pub site_highlights: CachedSection<Vec<SiteHighlightForHome>>,
}

impl HomePageCache {
    /// Invalidates every section, after the whole database was replaced
    pub fn invalidate_all_sections(&self) {
        self.stats.invalidate();
        self.invalidate_title_group_sections();
    }

    /// Invalidates the sections listing title groups, outdated by a change to a title group
    pub fn invalidate_title_group_sections(&self) {
        self.latest_uploads.invalidate();
        self.latest_title_group_comments.invalidate();
        self.latest_title_group_ratings.invalidate();
        self.site_highlights.invalidate();
    }
}

pub struct HomeCache {
    pub stats: Arc<HomeStats>,
    pub latest_uploads: Arc<Vec<TitleGroupHierarchyLite>>,
    pub latest_title_group_comments: Arc<Vec<TitleGroupCommentSearchResult>>,
    pub latest_title_group_ratings: Arc<Vec<TitleGroupRatingWithTitleGroup>>,
    pub site_highlights: Arc<Vec<SiteHighlightForHome>>,
}

pub async fn find_home_cache(arc: &Arcadia) -> Result<HomeCache> {
    let cache = &arc.home_page_cache;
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
        cache
            .stats
            .find_or_rebuild(HOME_CACHE_DURATION, arc.pool.find_home_stats()),
        cache.latest_uploads.find_or_rebuild(
            HOME_CACHE_DURATION,
            arc.pool.find_latest_uploads(HOME_LIST_SIZE.into())
        ),
        cache.latest_title_group_comments.find_or_rebuild(
            HOME_CACHE_DURATION,
            arc.pool.find_latest_title_group_comments(HOME_LIST_SIZE)
        ),
        cache
            .latest_title_group_ratings
            .find_or_rebuild(HOME_CACHE_DURATION, async {
                Ok(arc
                    .pool
                    .search_title_group_ratings_site_wide(&latest_ratings_form)
                    .await?
                    .results)
            }),
        cache.site_highlights.find_or_rebuild(
            HOME_CACHE_DURATION,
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
