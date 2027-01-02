use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{user::UserPermission, user_badge::ReorderUserBadges},
    validation::Validate,
};

#[api_path(
    put,
    operation_id = "Reorder user badges",
    tag = "User Badge",
    path = "/api/user-badges/reorder",
    security(("http" = ["Bearer"])),
    responses(
        (status = 200, description = "Successfully reordered the user badges"),
    )
)]
pub async fn exec(
    reorder: Json<ReorderUserBadges>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    reorder.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::EditUserBadge, req.path())
        .await?;

    arc.pool.reorder_user_badges(&reorder).await?;

    Ok(HttpResponse::Ok().finish())
}
