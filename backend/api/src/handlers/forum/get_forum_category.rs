use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    forum::{ForumCategoryEnriched, ForumItemId},
    user::UserPermission,
};
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct GetForumCategoryQuery {
    pub id: i32,
}

#[api_path(
    get,
    operation_id = "Get forum category",
    tag = "Forum",
    path = "/api/forum/category",
    params(GetForumCategoryQuery),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<GetForumCategoryQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<ForumCategoryEnriched>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::EditForumCategory, req.path())
        .await?;
    let item = ForumItemId::Category(query.id);
    arc.pool.ensure_forum_item_visible(user.sub, item).await?;

    let category = arc.pool.find_forum_category(query.id).await?;
    let allowed_users = arc.pool.find_forum_item_allowed_users(item).await?;

    Ok(Reply(ForumCategoryEnriched {
        category,
        allowed_users,
    }))
}
