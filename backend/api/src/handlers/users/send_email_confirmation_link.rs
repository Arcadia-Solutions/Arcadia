use crate::{
    Arcadia, middlewares::auth_middleware::Authdata, services::email_service::EmailService,
};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;

#[api_path(
    post,
    operation_id = "Send email confirmation link",
    tag = "User",
    path = "/api/users/email-confirmation",
    security(("http" = ["Bearer"])),
    responses(
        (status = 200, description = "Successfully sent a confirmation link to the user's email"),
        (status = 400, description = "The email is already confirmed, or a link was sent less than an hour ago"),
    )
)]
pub async fn exec(user: Authdata, arc: Data<Arcadia>) -> Result<HttpResponse> {
    EmailService::send_email_confirmation_link(&arc, user.sub).await?;

    Ok(HttpResponse::Ok().finish())
}
