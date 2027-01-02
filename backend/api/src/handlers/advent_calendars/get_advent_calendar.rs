use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{advent_calendar::AdventCalendar, user::UserPermission};

#[api_path(
    get,
    operation_id = "Get advent calendar",
    tag = "Advent Calendars",
    path = "/api/advent-calendars/{id}",
    security(
        ("http" = ["Bearer"])
    ),
    params(("id" = i32, Path, description = "Advent calendar id")),
)]
pub async fn exec(
    path: Path<i32>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<AdventCalendar>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ManageAdventCalendars, req.path())
        .await?;

    let calendar = arc.pool.find_advent_calendar(path.into_inner()).await?;
    Ok(Reply(calendar))
}
