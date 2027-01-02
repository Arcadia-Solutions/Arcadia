use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{ip_check::UserRegistrationIp, user::UserPermission};

/// The registration ip of the user and its stored check
#[api_path(
    get,
    operation_id = "Get user registration ip",
    tag = "User",
    path = "/api/users/{id}/registration-ip",
    security(("http" = ["Bearer"])),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 403, description = "Insufficient permissions"),
    )
)]
pub async fn exec(
    user_id: Path<i32>,
    current_user: Authdata,
    arc: Data<Arcadia>,
    req: HttpRequest,
) -> Result<Reply<UserRegistrationIp>> {
    arc.pool
        .require_permission(
            current_user.sub,
            &UserPermission::ViewRegistrationIps,
            req.path(),
        )
        .await?;

    Ok(Reply(arc.pool.find_user_registration_ip(*user_id).await?))
}
