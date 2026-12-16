use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::{
        forum::{ForumPost, UserCreatedForumPost},
        user::UserPermission,
    },
    redis::RedisPoolInterface,
    validation::Validate,
};

#[utoipa::path(
    post,
    operation_id = "Create forum post",
    tag = "Forum",
    path = "/api/forum/post",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully created the forum post", body=ForumPost),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    forum_post: Json<UserCreatedForumPost>,
    arc: Data<Arcadia<R>>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    forum_post.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::CreateForumPost, req.path())
        .await?;
    arc.pool
        .ensure_forum_thread_visible(user.sub, forum_post.forum_thread_id)
        .await?;

    let forum_post = arc.pool.create_forum_post(&forum_post, user.sub).await?;

    Ok(HttpResponse::Created().json(forum_post))
}
