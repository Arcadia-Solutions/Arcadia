use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::forum::ForumItemId;
use arcadia_storage::{
    models::{
        forum::{ForumThread, UserCreatedForumThread},
        user::UserPermission,
    },
    validation::Validate,
};

#[api_path(
    post,
    operation_id = "Create forum thread",
    tag = "Forum",
    path = "/api/forum/thread",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    mut forum_thread: Json<UserCreatedForumThread>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<ForumThread, 201>> {
    forum_thread.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::CreateForumThread, req.path())
        .await?;
    arc.pool
        .ensure_forum_item_visible(
            user.sub,
            ForumItemId::SubCategory(forum_thread.forum_sub_category_id),
        )
        .await?;

    let forum_thread = arc
        .pool
        .create_forum_thread(&mut forum_thread, user.sub)
        .await?;

    Ok(Reply(forum_thread))
}
