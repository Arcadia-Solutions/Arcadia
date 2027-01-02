use crate::{
    Arcadia,
    middlewares::auth_middleware::Authdata,
    services::{auth_service::verify_password, email_service::EmailService},
};
use actix_web::{
    HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::{Error, Result};
use arcadia_storage::{models::user::EditedUser, validation::Validate};

#[utoipa::path(
    put,
    operation_id = "Edit user",
    tag = "User",
    path = "/api/users",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully edited the user. When emails are enabled, a new email only applies once confirmed with the link sent to it, and submitting the current email cancels this change"),
        (status = 400, description = "Invalid email, wrong current password, or a confirmation link was sent less than an hour ago"),
    )
)]
pub async fn exec(
    form: Json<EditedUser>,
    user: Authdata,
    arc: Data<Arcadia>,
) -> Result<HttpResponse> {
    form.validate()?;
    arc.validate_image_urls(&form.avatar)?;

    let current_user = arc.pool.find_user_with_id(user.sub).await?;
    let email_changed = form.email != current_user.email;
    let confirmation_required = email_changed && arc.emails_enabled();
    if email_changed {
        arc.ensure_not_demo_mode()?;
        verify_password(
            form.current_password
                .as_deref()
                .ok_or(Error::WrongUsernameOrPassword)?,
            &current_user.password_hash,
        )
        .await?;
    }
    if confirmation_required {
        EmailService::send_email_confirmation_link(&arc, user.sub, Some(&form.email)).await?;
    }

    // the current email is kept until the new one is confirmed
    arc.pool
        .update_user(user.sub, &form, email_changed && !confirmation_required)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
