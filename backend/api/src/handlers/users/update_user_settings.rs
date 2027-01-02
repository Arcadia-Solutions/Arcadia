use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserSettings;

#[api_path(
    put,
    operation_id = "Update user settings",
    tag = "User",
    path = "/api/users/settings",
    security(
        ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully updated user settings"),
    )
)]
pub async fn exec(
    settings: Json<UserSettings>,
    user: Authdata,
    arc: Data<Arcadia>,
) -> Result<HttpResponse> {
    arc.pool.update_user_settings(user.sub, &settings).await?;
    Ok(HttpResponse::Ok().finish())
}
