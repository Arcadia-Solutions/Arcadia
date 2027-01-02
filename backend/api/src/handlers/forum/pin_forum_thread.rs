use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{forum::PinForumThread, user::UserPermission};

#[api_path(
    put,
    operation_id = "Pin forum thread",
    tag = "Forum",
    path = "/api/forum/thread/pin",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully pinned/unpinned the thread"),
    )
)]
pub async fn exec(
    form: Json<PinForumThread>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::PinForumThread, req.path())
        .await?;
    arc.pool
        .ensure_forum_thread_visible(user.sub, form.thread_id)
        .await?;

    arc.pool.pin_forum_thread(&form).await?;

    Ok(HttpResponse::Ok().finish())
}
