use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json, Path},
};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::user::{EditedUser, UserPermission},
    redis::RedisPoolInterface,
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
        (status = 200, description = "Successfully edited the user, `current_password` is ignored"),
        (status = 400, description = "Invalid email"),
        (status = 403, description = "Insufficient permissions"),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    user_id: Path<i32>,
    form: Json<EditedUser>,
    current_user: Authdata,
    arc: Data<Arcadia<R>>,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(current_user.sub, &UserPermission::EditUser, req.path())
        .await?;
    form.validate()?;
    arc.validate_image_urls(&form.avatar)?;

    let edited_user = arc.pool.find_user_with_id(*user_id).await?;
    if form.email != edited_user.email {
        arc.ensure_not_demo_mode()?;
    }

    arc.pool.update_user(*user_id, &form).await?;

    Ok(HttpResponse::Ok().finish())
}
