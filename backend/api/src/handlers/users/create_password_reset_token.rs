use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::{Error, Result};
use arcadia_macros::api_path;
use arcadia_storage::{
    models::user::{GeneratedPasswordResetToken, UserPermission},
    repositories::auth_repository::PasswordResetTokenRecipient,
};

#[api_path(
    post,
    operation_id = "Create password reset token",
    tag = "User",
    path = "/api/users/{id}/password-reset-token",
    security(("http" = ["Bearer"])),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 403, description = "Insufficient privileges"),
        (status = 404, description = "User not found"),
    )
)]
pub async fn exec(
    user_id: Path<i32>,
    current_user: Authdata,
    arc: Data<Arcadia>,
    req: HttpRequest,
) -> Result<Reply<GeneratedPasswordResetToken, 201>> {
    arc.ensure_not_demo_mode()?;

    arc.pool
        .require_permission(
            current_user.sub,
            &UserPermission::GenerateResetPasswordToken,
            req.path(),
        )
        .await?;

    let target_user_id = *user_id;
    let (token, expires_at) = arc
        .pool
        .create_password_reset_token(PasswordResetTokenRecipient::GeneratedByStaff {
            user_id: target_user_id,
        })
        .await?
        .ok_or(Error::UserWithIdNotFound(target_user_id))?;

    let reset_url = format!(
        "{}/reset-password?token={}",
        arc.api.frontend_url.as_str().trim_end_matches('/'),
        token
    );

    Ok(Reply(GeneratedPasswordResetToken {
        reset_url,
        expires_at,
    }))
}
