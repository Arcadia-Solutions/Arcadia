use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::models::{forum::PinForumThread, user::UserPermission};

#[utoipa::path(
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
