use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{forum::DeleteRelatedForumThreadQuery, user::UserPermission};

#[api_path(
    delete,
    operation_id = "Delete related forum thread",
    tag = "Related Forum Threads",
    path = "/api/related-forum-threads",
    params(DeleteRelatedForumThreadQuery),
    security(
        ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully deleted the related forum thread"),
    )
)]
pub async fn exec(
    query: Query<DeleteRelatedForumThreadQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(
            user.sub,
            &UserPermission::ManageRelatedForumThread,
            req.path(),
        )
        .await?;
    arc.pool
        .ensure_forum_thread_visible(user.sub, query.forum_thread_id)
        .await?;

    arc.pool.delete_related_forum_thread(&query).await?;

    Ok(HttpResponse::Ok().finish())
}
