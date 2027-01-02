use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    forum::{ForumItemId, ForumSubCategoryAllowedPoster},
    user::UserPermission,
};

#[api_path(
    delete,
    operation_id = "Remove forum sub-category allowed poster",
    tag = "Forum",
    path = "/api/forum/sub-category/allowed-poster",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully removed the allowed poster"),
    )
)]
pub async fn exec(
    allowed_poster: Json<ForumSubCategoryAllowedPoster>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::EditForumSubCategory, req.path())
        .await?;
    arc.pool
        .ensure_forum_item_visible(
            user.sub,
            ForumItemId::SubCategory(allowed_poster.forum_sub_category_id),
        )
        .await?;

    arc.pool
        .remove_forum_sub_category_allowed_poster(
            allowed_poster.forum_sub_category_id,
            allowed_poster.user_id,
        )
        .await?;

    Ok(HttpResponse::Ok().finish())
}
