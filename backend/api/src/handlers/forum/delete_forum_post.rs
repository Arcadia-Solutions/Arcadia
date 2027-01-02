use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{forum::DeleteForumPostQuery, user::UserPermission};

#[api_path(
    delete,
    operation_id = "Delete forum post",
    tag = "Forum",
    path = "/api/forum/post",
    params(
        ("id" = i64, Query, description = "Forum post ID to delete")
    ),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully deleted the forum post"),
    )
)]
pub async fn exec(
    delete_request: Query<DeleteForumPostQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::DeleteForumPost, req.path())
        .await?;
    arc.pool
        .ensure_forum_post_visible(user.sub, delete_request.id)
        .await?;

    arc.pool.delete_forum_post(delete_request.id).await?;

    Ok(HttpResponse::Ok().finish())
}
