use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{
        advent_calendar::{AdventCalendar, UserCreatedAdventCalendar},
        user::UserPermission,
    },
    validation::Validate,
};

#[api_path(
    put,
    operation_id = "Edit advent calendar",
    tag = "Advent Calendars",
    path = "/api/advent-calendars/{id}",
    security(
        ("http" = ["Bearer"])
    ),
    params(("id" = i32, Path, description = "Advent calendar id")),
    request_body = UserCreatedAdventCalendar,
)]
pub async fn exec(
    path: Path<i32>,
    payload: Json<UserCreatedAdventCalendar>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<AdventCalendar>> {
    payload.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::ManageAdventCalendars, req.path())
        .await?;

    let edited = arc
        .pool
        .update_advent_calendar(path.into_inner(), &payload)
        .await?;
    Ok(Reply(edited))
}
