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
        forum::{ForumSubCategory, UserCreatedForumSubCategory},
        user::UserPermission,
    },
    validation::Validate,
};

#[api_path(
    post,
    operation_id = "Create forum sub-category",
    tag = "Forum",
    path = "/api/forum/sub-category",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    forum_sub_category: Json<UserCreatedForumSubCategory>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<ForumSubCategory, 201>> {
    forum_sub_category.validate()?;

    arc.pool
        .require_permission(
            user.sub,
            &UserPermission::CreateForumSubCategory,
            req.path(),
        )
        .await?;
    arc.pool
        .ensure_forum_item_visible(
            user.sub,
            ForumItemId::Category(forum_sub_category.forum_category_id),
        )
        .await?;
    // choosing who can see the item is part of editing it
    if forum_sub_category.minimum_user_class_name.is_some()
        || !forum_sub_category.allowed_user_ids.is_empty()
    {
        arc.pool
            .require_permission(user.sub, &UserPermission::EditForumSubCategory, req.path())
            .await?;
    }

    let created_sub_category = arc
        .pool
        .create_forum_sub_category(&forum_sub_category, user.sub)
        .await?;

    Ok(Reply(created_sub_category))
}
