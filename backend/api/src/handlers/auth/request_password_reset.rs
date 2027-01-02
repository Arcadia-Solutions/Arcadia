use crate::{Arcadia, extractors::Json, services::email_service::EmailService};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::user::UserRequestedPasswordReset,
    repositories::auth_repository::PasswordResetTokenRecipient, validation::Validate,
};

#[api_path(
    post,
    operation_id = "Request password reset",
    tag = "Auth",
    path = "/api/auth/request-password-reset",
    request_body(content = UserRequestedPasswordReset, content_type = "application/json"),
    responses(
        (status = 200, description = "A password reset link is sent if an active user without a valid one has this email"),
        (status = 400, description = "Invalid email"),
    )
)]
pub async fn exec(
    form: Json<UserRequestedPasswordReset>,
    arc: Data<Arcadia>,
) -> Result<HttpResponse> {
    arc.ensure_not_demo_mode()?;
    form.validate()?;
    let email_service = EmailService::new(&arc)?;

    // in the background, so the response time does not reveal whether the email belongs to a user
    tokio::spawn(async move {
        let token = match arc
            .pool
            .create_password_reset_token(PasswordResetTokenRecipient::RequestedByEmail {
                email: &form.email,
            })
            .await
        {
            Ok(Some((token, _))) => token,
            Ok(None) => return,
            Err(error) => {
                log::error!("Failed to create a requested password reset token: {error}");
                return;
            }
        };
        if let Err(error) = email_service
            .send_password_reset_email(&form.email, &token)
            .await
        {
            log::error!("Failed to send a requested password reset link: {error}");
            if let Err(error) = arc
                .pool
                .revoke_undelivered_password_reset_token(&token)
                .await
            {
                log::error!("Failed to revoke an undelivered password reset token: {error}");
            }
        }
    });

    Ok(HttpResponse::Ok().finish())
}
