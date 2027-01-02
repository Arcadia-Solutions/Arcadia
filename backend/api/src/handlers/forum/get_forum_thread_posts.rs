use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    common::PaginatedResults,
    forum::{ForumPostHierarchy, GetForumThreadPostsQuery},
};

#[api_path(
    get,
    operation_id = "Get forum thread posts",
    tag = "Forum",
    path = "/api/forum/thread/posts",
    params(GetForumThreadPostsQuery)
)]
pub async fn exec(
    arc: Data<Arcadia>,
    query: Query<GetForumThreadPostsQuery>,
    user: Authdata,
) -> Result<Reply<PaginatedResults<ForumPostHierarchy>>> {
    arc.pool
        .ensure_forum_thread_visible(user.sub, query.thread_id)
        .await?;

    let thread = arc
        .pool
        .find_forum_thread_posts(query.into_inner(), user.sub)
        .await?;

    Ok(Reply(thread))
}
