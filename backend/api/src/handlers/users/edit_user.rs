use crate::{
    Arcadia,
    middlewares::auth_middleware::Authdata,
    services::{auth_service::verify_password, email_domain_service::validate_email_domain},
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
        (status = 200, description = "Successfully edited the user"),
        (status = 400, description = "Invalid email or wrong current password"),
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
    if email_changed {
        arc.ensure_not_demo_mode()?;
        validate_email_domain(&arc, &form.email)?;
        verify_password(
            form.current_password
                .as_deref()
                .ok_or(Error::WrongUsernameOrPassword)?,
            &current_user.password_hash,
        )
        .await?;
    }

    arc.pool.update_user(user.sub, &form, email_changed).await?;

    Ok(HttpResponse::Ok().finish())
}
