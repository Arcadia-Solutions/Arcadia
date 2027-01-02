use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{HttpRequest, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{emoji::EmojiUsage, user::UserPermission};

#[api_path(
    get,
    operation_id = "Get emojis usage",
    tag = "Emojis",
    path = "/api/emojis/usage",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<Vec<EmojiUsage>>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::EditArcadiaSettings, req.path())
        .await?;

    let usage = arc.pool.find_emojis_usage().await?;

    Ok(Reply(usage))
}
