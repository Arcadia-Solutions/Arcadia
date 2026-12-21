use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::{
        forum::{ForumCategory, UserCreatedForumCategory},
        user::UserPermission,
    },
    validation::Validate,
};

#[utoipa::path(
    post,
    operation_id = "Create forum category",
    tag = "Forum",
    path = "/api/forum/category",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Successfully created the forum category", body=ForumCategory),
    )
)]
pub async fn exec(
    forum_category: Json<UserCreatedForumCategory>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    forum_category.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::CreateForumCategory, req.path())
        .await?;
    // choosing who can see the item is part of editing it
    if forum_category.minimum_user_class_name.is_some()
        || !forum_category.allowed_user_ids.is_empty()
    {
        arc.pool
            .require_permission(user.sub, &UserPermission::EditForumCategory, req.path())
            .await?;
    }

    let created_category = arc
        .pool
        .create_forum_category(&forum_category, user.sub)
        .await?;

    Ok(HttpResponse::Created().json(created_category))
}
