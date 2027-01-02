use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{HttpRequest, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{advent_calendar::AdventCalendarLite, user::UserPermission};

#[api_path(
    get,
    operation_id = "List advent calendars",
    tag = "Advent Calendars",
    path = "/api/advent-calendars",
    security(
        ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<Vec<AdventCalendarLite>>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ManageAdventCalendars, req.path())
        .await?;

    let calendars = arc.pool.find_advent_calendars_lite().await?;
    Ok(Reply(calendars))
}
