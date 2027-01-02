use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{emoji::EmojiEnabledUpdate, user::UserPermission};

#[api_path(
    put,
    operation_id = "Set emoji enabled",
    tag = "Emojis",
    path = "/api/emojis/enabled",
    request_body = EmojiEnabledUpdate,
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully updated whether the emoji is enabled"),
    )
)]
pub async fn exec(
    update: Json<EmojiEnabledUpdate>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::EditArcadiaSettings, req.path())
        .await?;

    arc.pool
        .set_emoji_enabled(update.id, update.enabled)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
