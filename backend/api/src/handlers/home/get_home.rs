use crate::{
    Arcadia, middlewares::auth_middleware::Authdata, services::home_cache_service::find_home_cache,
};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::{
        forum::{ForumPostAndThreadName, ForumSearchQuery, ForumSearchResult},
        home_stats::HomeStats,
        site_highlight::SiteHighlightForHome,
        title_group::TitleGroupHierarchyLite,
        title_group_comment::TitleGroupCommentSearchResult,
        title_group_rating::TitleGroupRatingWithTitleGroup,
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

    // the announcements and forum posts depend on the forum sections the user can see
    let (recent_announcements, latest_posts_in_threads, home_cache) = tokio::try_join!(
        arc.pool
            .find_first_thread_posts_in_sub_category(1, 5, user.sub),
        arc.pool
            .search_forum_threads(&search_forum_threads_form, user.sub),
        find_home_cache(&arc),
    )?;

    let bonus_points_alias = arc.settings.lock().bonus_points_alias.clone();

    Ok(HttpResponse::Created().json(json!({
        "recent_announcements":recent_announcements,
        "stats": home_cache.stats,
        "latest_uploads": home_cache.latest_uploads,
        "latest_posts_in_threads": latest_posts_in_threads.results,
        "latest_title_group_comments": home_cache.latest_title_group_comments,
        "latest_title_group_ratings": home_cache.latest_title_group_ratings,
        "bonus_points_alias": bonus_points_alias,
        "site_highlights": home_cache.site_highlights,
    })))
}
