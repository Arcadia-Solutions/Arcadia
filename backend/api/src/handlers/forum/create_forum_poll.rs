use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{
        forum::{ForumPoll, UserCreatedForumPoll},
        user::UserPermission,
    },
    validation::Validate,
};

#[api_path(
    post,
    operation_id = "Create forum poll",
    tag = "Forum",
    path = "/api/forum/poll",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    forum_poll: Json<UserCreatedForumPoll>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<ForumPoll, 201>> {
    forum_poll.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::CreateForumThread, req.path())
        .await?;
    arc.pool
        .ensure_forum_thread_visible(user.sub, forum_poll.forum_thread_id)
        .await?;

    let forum_poll = arc.pool.create_forum_poll(&forum_poll, user.sub).await?;

    Ok(Reply(forum_poll))
}
