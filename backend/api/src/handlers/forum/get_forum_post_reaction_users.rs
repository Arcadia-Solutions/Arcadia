use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpResponse,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_storage::models::reaction::{ForumPostReactionUsers, GetForumPostReactionUsersQuery};

#[utoipa::path(
    get,
    operation_id = "Get forum post reaction users",
    tag = "Forum",
    path = "/api/forum/post/reaction/users",
    params(GetForumPostReactionUsersQuery),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully retrieved the users who reacted", body=Vec<ForumPostReactionUsers>),
    )
)]
pub async fn exec(
    query: Query<GetForumPostReactionUsersQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .ensure_forum_post_visible(user.sub, query.forum_post_id)
        .await?;

    let grouped_users = arc
        .pool
        .find_forum_post_reaction_users(query.forum_post_id)
        .await?;

    Ok(HttpResponse::Ok().json(grouped_users))
}
