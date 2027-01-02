use crate::Arcadia;
use actix_web::{
    HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::models::user::UserConfirmedEmail;

#[utoipa::path(
    post,
    operation_id = "Confirm email",
    tag = "Auth",
    path = "/api/auth/confirm-email",
    request_body(content = UserConfirmedEmail, content_type = "application/json"),
    responses(
        (status = 200, description = "Successfully confirmed the email"),
        (status = 400, description = "Invalid or expired token"),
        (status = 409, description = "The new email is already used by another account"),
    )
)]
pub async fn exec(form: Json<UserConfirmedEmail>, arc: Data<Arcadia>) -> Result<HttpResponse> {
    arc.pool.confirm_email(&form.token).await?;

    Ok(HttpResponse::Ok().finish())
}
