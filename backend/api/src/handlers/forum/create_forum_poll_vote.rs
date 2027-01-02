use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    forum::{ForumPollHierarchy, UserCreatedForumPollVote},
    user::UserPermission,
};

#[api_path(
    post,
    operation_id = "Create forum poll vote",
    tag = "Forum",
    path = "/api/forum/poll/vote",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    forum_poll_vote: Json<UserCreatedForumPollVote>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<ForumPollHierarchy, 201>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::CreateForumPollVote, req.path())
        .await?;

    let forum_poll = arc
        .pool
        .create_forum_poll_vote(&forum_poll_vote, user.sub)
        .await?;

    Ok(Reply(forum_poll))
}
