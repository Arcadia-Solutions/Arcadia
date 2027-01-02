use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserSettingsResponse;

#[api_path(
    get,
    operation_id = "Get user settings",
    tag = "User",
    path = "/api/users/settings",
    security(
        ("http" = ["Bearer"])
    ),
)]
pub async fn exec(user: Authdata, arc: Data<Arcadia>) -> Result<Reply<UserSettingsResponse>> {
    let settings = arc.pool.get_user_settings(user.sub).await?;
    Ok(Reply(settings))
}
