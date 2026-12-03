use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::{
        common::OrderByDirection,
        forum::{ForumPostAndThreadName, ForumSearchQuery, ForumSearchResult},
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
    redis::RedisPoolInterface,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct HomePage {
    recent_announcements: Vec<ForumPostAndThreadName>,
    stats: HomeStats,
    latest_uploads: Vec<TitleGroupHierarchyLite>,
    latest_posts_in_threads: Vec<ForumSearchResult>,
    latest_title_group_comments: Vec<TitleGroupCommentSearchResult>,
    latest_title_group_ratings: Vec<TitleGroupRatingWithTitleGroup>,
    bonus_points_alias: String,
    site_highlights: Vec<SiteHighlightForHome>,
}

#[utoipa::path(
    get,
    operation_id = "Get home data",
    tag = "Home",
    path = "/api/home",
    responses(
        (status = 200, description = "Successfully got the home page", body=HomePage),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    arc: Data<Arcadia<R>>,
    user: Authdata,
) -> Result<HttpResponse> {
    let search_forum_threads_form = ForumSearchQuery {
        thread_name: None,
        page_size: 5,
        page: 1,
    };
    let latest_ratings_form = SiteWideTitleGroupRatingSearchQuery {
        user_id: None,
        minimum_rating: 0,
        maximum_rating: 100,
        content: None,
        order_by_column: TitleGroupRatingSearchOrderByColumn::CreatedAt,
        order_by_direction: OrderByDirection::Desc,
        page: 1,
        page_size: 5,
    };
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
        page_size: 5,
        order_by_column: TorrentSearchOrderByColumn::TorrentCreatedAt,
        order_by_public_rating_domain: None,
        order_by_direction: OrderByDirection::Desc,
        artist_id: None,
        collage_id: None,
        series_id: None,
        user_id_bookmarks: None,
    };

    let (
        recent_announcements,
        stats,
        latest_uploads,
        latest_posts_in_threads,
        latest_title_group_comments,
        latest_title_group_ratings,
        site_highlights,
    ) = tokio::try_join!(
        arc.pool
            .find_first_thread_posts_in_sub_category(1, 5, user.sub),
        arc.pool.find_home_stats(),
        arc.pool
            .search_torrents(&latest_uploads_form, Some(user.sub), false),
        arc.pool
            .search_forum_threads(&search_forum_threads_form, user.sub),
        arc.pool.find_latest_title_group_comments(5),
        arc.pool
            .search_title_group_ratings_site_wide(&latest_ratings_form),
        arc.pool.find_enabled_site_highlights_for_home(),
    )?;

    let bonus_points_alias = arc.settings.lock().bonus_points_alias.clone();

    Ok(HttpResponse::Created().json(json!({
        "recent_announcements":recent_announcements,
        "stats": stats,
        "latest_uploads": latest_uploads.results,
        "latest_posts_in_threads": latest_posts_in_threads.results,
        "latest_title_group_comments": latest_title_group_comments,
        "latest_title_group_ratings": latest_title_group_ratings.results,
        "bonus_points_alias": bonus_points_alias,
        "site_highlights": site_highlights,
    })))
}
