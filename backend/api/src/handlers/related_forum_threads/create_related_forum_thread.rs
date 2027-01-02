use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{forum::CreateRelatedForumThread, user::UserPermission};

#[api_path(
    post,
    operation_id = "Create related forum thread",
    tag = "Related Forum Threads",
    path = "/api/related-forum-threads",
    security(
        ("http" = ["Bearer"])
    ),
    request_body = CreateRelatedForumThread,
    responses(
        (status = 200, description = "Successfully created the related forum thread"),
    )
)]
pub async fn exec(
    payload: Json<CreateRelatedForumThread>,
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
        .ensure_forum_thread_visible(user.sub, payload.forum_thread_id)
        .await?;

    arc.pool
        .create_related_forum_thread(&payload, user.sub)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
