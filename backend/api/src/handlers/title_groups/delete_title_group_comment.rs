use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserPermission;

#[api_path(
    delete,
    operation_id = "Delete title group comment",
    tag = "Title Group",
    path = "/api/title-groups/comments/{id}",
    params(
        ("id" = i64, Path, description = "Comment id")
    ),
    security(
        ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully deleted the comment"),
    )
)]
pub async fn exec(
    path: Path<i64>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(
            user.sub,
            &UserPermission::DeleteTitleGroupComment,
            req.path(),
        )
        .await?;

    arc.pool
        .delete_title_group_comment(path.into_inner())
        .await?;
    arc.home_page_cache.latest_title_group_comments.invalidate();

    Ok(HttpResponse::Ok().finish())
}
