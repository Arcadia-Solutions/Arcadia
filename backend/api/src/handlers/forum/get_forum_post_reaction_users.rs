use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::reaction::{ForumPostReactionUsers, GetForumPostReactionUsersQuery};

#[api_path(
    get,
    operation_id = "Get forum post reaction users",
    tag = "Forum",
    path = "/api/forum/post/reaction/users",
    params(GetForumPostReactionUsersQuery),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<GetForumPostReactionUsersQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<Vec<ForumPostReactionUsers>>> {
    arc.pool
        .ensure_forum_post_visible(user.sub, query.forum_post_id)
        .await?;

    let grouped_users = arc
        .pool
        .find_forum_post_reaction_users(query.forum_post_id)
        .await?;

    Ok(Reply(grouped_users))
}
