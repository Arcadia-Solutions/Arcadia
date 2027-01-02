use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserPermission;

#[api_path(
    delete,
    operation_id = "Delete advent calendar",
    tag = "Advent Calendars",
    path = "/api/advent-calendars/{id}",
    security(
        ("http" = ["Bearer"])
    ),
    params(("id" = i32, Path, description = "Advent calendar id")),
    responses(
        (status = 200, description = "Successfully deleted the advent calendar"),
    )
)]
pub async fn exec(
    path: Path<i32>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ManageAdventCalendars, req.path())
        .await?;

    arc.pool.delete_advent_calendar(path.into_inner()).await?;
    Ok(HttpResponse::Ok().finish())
}
