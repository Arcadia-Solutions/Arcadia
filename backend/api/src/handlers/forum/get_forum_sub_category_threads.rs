use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    forum::{ForumItemId, ForumSubCategoryHierarchy, GetForumSubCategoryThreadsQuery},
    user::UserPermission,
};
use serde_json::json;

#[api_path(
    get,
    operation_id = "Get forum sub-category threads",
    tag = "Forum",
    path = "/api/forum/sub-category",
    params(GetForumSubCategoryThreadsQuery),
    responses(
        (status = 200, description = "Returns the threads in the forum sub-category", body=ForumSubCategoryHierarchy),
    )
)]
pub async fn exec(
    arc: Data<Arcadia>,
    query: Query<GetForumSubCategoryThreadsQuery>,
    user: Authdata,
) -> Result<HttpResponse> {
    let mut sub_category = arc
        .pool
        .find_forum_sub_category_threads(&query, user.sub)
        .await?;

    if let Some(sub_category) = sub_category.as_object_mut()
        && arc
            .pool
            .user_has_permission(user.sub, &UserPermission::EditForumSubCategory)
            .await?
    {
        let item = ForumItemId::SubCategory(query.id);
        let allowed_users = arc.pool.find_forum_item_allowed_users(item).await?;
        sub_category.insert("allowed_users".into(), json!(allowed_users));
    }

    Ok(HttpResponse::Ok().json(sub_category))
}
