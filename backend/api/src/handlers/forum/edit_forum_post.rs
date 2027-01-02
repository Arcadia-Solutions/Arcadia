use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    forum::{EditedForumPost, ForumPost},
    user::UserPermission,
    user_edit_change_log::NewUserEditChangeLog,
};
use arcadia_storage::utils::compute_diff;

#[api_path(
    put,
    operation_id = "Edit forum post",
    tag = "Forum",
    path = "/api/forum/post",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    edited_forum_post: Json<EditedForumPost>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<ForumPost>> {
    arc.pool
        .ensure_forum_post_visible(user.sub, edited_forum_post.id)
        .await?;

    let original_forum_post = arc.pool.find_forum_post(edited_forum_post.id).await?;

    if original_forum_post.created_by_id != user.sub
        || original_forum_post.locked
        || edited_forum_post.locked != original_forum_post.locked
        || edited_forum_post.sticky != original_forum_post.sticky
    {
        arc.pool
            .require_permission(user.sub, &UserPermission::EditForumPost, req.path())
            .await?;
    }

    let forum_post = arc.pool.update_forum_post(&edited_forum_post).await?;

    if let Some(edits) = compute_diff(&original_forum_post, &forum_post, &["updated_at"]) {
        arc.pool
            .create_user_edit_change_log(&NewUserEditChangeLog {
                item_type: "forum_post".to_string(),
                item_id: original_forum_post.id,
                edited_by_id: user.sub,
                edits,
            })
            .await?;
    }

    Ok(Reply(forum_post))
}
