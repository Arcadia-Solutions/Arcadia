use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{forum::DeleteForumThreadQuery, user::UserPermission};

#[api_path(
    delete,
    operation_id = "Delete forum thread",
    tag = "Forum",
    path = "/api/forum/thread",
    params(
        ("id" = i64, Query, description = "Forum thread ID to delete")
    ),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully deleted the forum thread and all its posts"),
    )
)]
pub async fn exec(
    delete_request: Query<DeleteForumThreadQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::DeleteForumThread, req.path())
        .await?;
    arc.pool
        .ensure_forum_thread_visible(user.sub, delete_request.id)
        .await?;

    arc.pool.delete_forum_thread(delete_request.id).await?;

    Ok(HttpResponse::Ok().finish())
}
