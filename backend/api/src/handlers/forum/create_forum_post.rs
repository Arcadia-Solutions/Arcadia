use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{
        forum::{ForumPost, UserCreatedForumPost},
        user::UserPermission,
    },
    validation::Validate,
};

#[api_path(
    post,
    operation_id = "Create forum post",
    tag = "Forum",
    path = "/api/forum/post",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    forum_post: Json<UserCreatedForumPost>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<ForumPost, 201>> {
    forum_post.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::CreateForumPost, req.path())
        .await?;
    arc.pool
        .ensure_forum_thread_visible(user.sub, forum_post.forum_thread_id)
        .await?;

    let forum_post = arc.pool.create_forum_post(&forum_post, user.sub).await?;

    Ok(Reply(forum_post))
}
