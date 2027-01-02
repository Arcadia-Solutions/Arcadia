use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{ip_check::IpCheck, user::UserPermission};

/// The result of the check is not stored
#[api_path(
    get,
    operation_id = "Check user registration ip",
    tag = "User",
    path = "/api/users/{id}/registration-ip/check",
    security(("http" = ["Bearer"])),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 400, description = "The registration ip is not a public address"),
        (status = 403, description = "Insufficient permissions"),
        (status = 503, description = "Every ip check provider failed, or none is configured"),
    )
)]
pub async fn exec(
    user_id: Path<i32>,
    current_user: Authdata,
    arc: Data<Arcadia>,
    req: HttpRequest,
) -> Result<Reply<IpCheck>> {
    arc.pool
        .require_permission(
            current_user.sub,
            &UserPermission::ViewRegistrationIps,
            req.path(),
        )
        .await?;

    let registration_ip = arc.pool.find_user_registration_ip(*user_id).await?;
    let check = arc
        .api
        .ip_check_providers
        .check_ip(&arc.http_client, registration_ip.registered_from_ip.ip())
        .await?;

    Ok(Reply(check))
}
