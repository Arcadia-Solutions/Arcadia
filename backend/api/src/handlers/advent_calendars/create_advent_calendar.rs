use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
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
    post,
    operation_id = "Create advent calendar",
    tag = "Advent Calendars",
    path = "/api/advent-calendars",
    security(
        ("http" = ["Bearer"])
    ),
    request_body = UserCreatedAdventCalendar,
)]
pub async fn exec(
    payload: Json<UserCreatedAdventCalendar>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<AdventCalendar>> {
    payload.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::ManageAdventCalendars, req.path())
        .await?;

    let created = arc.pool.create_advent_calendar(&payload, user.sub).await?;
    Ok(Reply(created))
}
