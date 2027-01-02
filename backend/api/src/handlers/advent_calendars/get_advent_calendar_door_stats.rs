use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    advent_calendar::{AdventCalendarDoorStats, AdventCalendarDoorStatsQuery},
    user::UserPermission,
};

#[api_path(
    get,
    operation_id = "Get advent calendar door stats",
    tag = "Advent Calendars",
    path = "/api/advent-calendars/doors/{door_id}/stats",
    security(
        ("http" = ["Bearer"])
    ),
    params(
        ("door_id" = i32, Path, description = "Advent calendar door id"),
        AdventCalendarDoorStatsQuery
    ),
)]
pub async fn exec(
    path: Path<i32>,
    query: Query<AdventCalendarDoorStatsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<AdventCalendarDoorStats>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ManageAdventCalendars, req.path())
        .await?;

    let stats = arc
        .pool
        .find_advent_calendar_door_stats(path.into_inner(), &query)
        .await?;
    Ok(Reply(stats))
}
