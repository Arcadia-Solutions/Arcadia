use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::{
        forum::{ForumPoll, UserCreatedForumPoll},
        user::UserPermission,
    },
    redis::RedisPoolInterface,
    validation::Validate,
};

#[utoipa::path(
    post,
    operation_id = "Create forum poll",
    tag = "Forum",
    path = "/api/forum/poll",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Successfully created the forum poll", body=ForumPoll),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    forum_poll: Json<UserCreatedForumPoll>,
    arc: Data<Arcadia<R>>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    forum_poll.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::CreateForumThread, req.path())
        .await?;
    arc.pool
        .ensure_forum_thread_visible(user.sub, forum_poll.forum_thread_id)
        .await?;

    let forum_poll = arc.pool.create_forum_poll(&forum_poll, user.sub).await?;

    Ok(HttpResponse::Created().json(forum_poll))
}
