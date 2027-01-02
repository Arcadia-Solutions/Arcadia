use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{HttpRequest, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{arcadia_settings::ArcadiaSettings, user::UserPermission};

#[api_path(
    get,
    operation_id = "Get Arcadia settings",
    tag = "Arcadia Settings",
    path = "/api/arcadia-settings",
    security(
        ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<ArcadiaSettings>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::EditArcadiaSettings, req.path())
        .await?;

    let settings = arc.settings.lock().clone();
    Ok(Reply(settings))
}
