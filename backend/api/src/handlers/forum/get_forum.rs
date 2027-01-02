use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::forum::{ForumOverview, ForumSearchQuery};

#[api_path(get, operation_id = "Get forum", tag = "Forum", path = "/api/forum")]
pub async fn exec(arc: Data<Arcadia>, user: Authdata) -> Result<Reply<ForumOverview>> {
    let forum_categories = arc.pool.find_forum_categories_hierarchy(user.sub).await?;
    let search_forum_threads_form = ForumSearchQuery {
        thread_name: None,
        page_size: 5,
        page: 1,
    };
    let latest_posts_in_threads = arc
        .pool
        .search_forum_threads(&search_forum_threads_form, user.sub)
        .await?;

    Ok(Reply(ForumOverview {
        forum_categories,
        latest_posts_in_threads: latest_posts_in_threads.results,
    }))
}
