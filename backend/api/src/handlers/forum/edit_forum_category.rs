use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::utils::compute_diff_with_allowed_users;
use arcadia_storage::{
    models::{
        forum::{EditedForumCategory, ForumCategory, ForumItemId},
        user::UserPermission,
        user_edit_change_log::NewUserEditChangeLog,
    },
    validation::Validate,
};

#[api_path(
    put,
    operation_id = "Edit forum category",
    tag = "Forum",
    path = "/api/forum/category",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    mut edited_category: Json<EditedForumCategory>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<ForumCategory>> {
    edited_category.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::EditForumCategory, req.path())
        .await?;

    let item = ForumItemId::Category(edited_category.id);
    arc.pool.ensure_forum_item_visible(user.sub, item).await?;

    let original_category = arc.pool.find_forum_category(edited_category.id).await?;
    // the allowed users are sorted by id, as the edited ones are before comparing them
    let original_allowed_user_ids: Vec<i32> = arc
        .pool
        .find_forum_item_allowed_users(item)
        .await?
        .iter()
        .map(|allowed_user| allowed_user.id)
        .collect();
    edited_category.allowed_user_ids.sort_unstable();
    edited_category.allowed_user_ids.dedup();
    let allowed_users_changed = original_allowed_user_ids != edited_category.allowed_user_ids;

    let change_log = compute_diff_with_allowed_users(
        &original_category,
        &original_allowed_user_ids,
        &edited_category,
        &["id"],
    )
    .map(|edits| NewUserEditChangeLog {
        item_type: "forum_category".to_string(),
        item_id: original_category.id as i64,
        edited_by_id: user.sub,
        edits,
    });

    let updated_category = arc
        .pool
        .update_forum_category(
            &edited_category,
            allowed_users_changed,
            user.sub,
            change_log.as_ref(),
        )
        .await?;

    Ok(Reply(updated_category))
}
