use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json, Path},
};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::user::{EditedUser, UserPermission},
    validation::Validate,
};

#[utoipa::path(
    put,
    operation_id = "Staff edit user",
    tag = "User",
    path = "/api/users/{id}/profile",
    security(("http" = ["Bearer"])),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "Successfully edited the user, `current_password` is ignored and a pending change of their email is cancelled"),
        (status = 400, description = "Invalid email"),
        (status = 403, description = "Insufficient permissions"),
    )
)]
pub async fn exec(
    user_id: Path<i32>,
    form: Json<EditedUser>,
    current_user: Authdata,
    arc: Data<Arcadia>,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(current_user.sub, &UserPermission::EditUser, req.path())
        .await?;
    form.validate()?;
    arc.validate_image_urls(&form.avatar)?;

    let edited_user = arc.pool.find_user_with_id(*user_id).await?;
    let email_changed = form.email != edited_user.email;
    if email_changed {
        arc.ensure_not_demo_mode()?;
        // password reset links are sent to the email
        arc.pool
            .require_permission(
                current_user.sub,
                &UserPermission::GenerateResetPasswordToken,
                req.path(),
            )
            .await?;
    }

    arc.pool.update_user(*user_id, &form, email_changed).await?;

    Ok(HttpResponse::Ok().finish())
}
