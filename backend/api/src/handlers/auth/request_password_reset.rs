use crate::{Arcadia, services::email_service::EmailService};
use actix_web::{
    HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::{models::user::UserRequestedPasswordReset, validation::Validate};

#[utoipa::path(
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
        let result = match arc
            .pool
            .create_requested_password_reset_token(&form.email)
            .await
        {
            Ok(Some(token)) => {
                email_service
                    .send_password_reset_email(&form.email, &token)
                    .await
            }
            Ok(None) => Ok(()),
            Err(error) => Err(error),
        };
        if let Err(error) = result {
            log::error!("Failed to send a requested password reset link: {error}");
        }
    });

    Ok(HttpResponse::Ok().finish())
}
