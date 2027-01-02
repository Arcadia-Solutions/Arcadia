use crate::{Arcadia, extractors::Json, services::auth_service::hash_password};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{models::user::UserResetPassword, validation::Validate};

#[api_path(
    post,
    operation_id = "Reset password",
    tag = "Auth",
    path = "/api/auth/reset-password",
    request_body(content = UserResetPassword, content_type = "application/json"),
    responses(
        (status = 200, description = "Successfully reset the password"),
        (status = 400, description = "Invalid password, or invalid or expired token"),
    )
)]
pub async fn exec(form: Json<UserResetPassword>, arc: Data<Arcadia>) -> Result<HttpResponse> {
    // the password is validated before the token is consumed, so that a rejected
    // password does not force the user to ask for a new link
    form.validate()?;

    let user_id = arc.pool.find_password_reset_token_user(&form.token).await?;

    let password_hash = hash_password(&form.new_password).await;

    arc.pool
        .update_user_password_hash(user_id, &password_hash, Some(&form.token))
        .await?;
    // whoever was logged in with the old password is logged out
    arc.auth.token_invalidations.invalidate(&[user_id]).await?;

    Ok(HttpResponse::Ok().finish())
}
