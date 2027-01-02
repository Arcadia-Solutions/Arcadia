use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::{Data, Path};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::advent_calendar::{
    AdventCalendarDoorOpeningAttempt, AdventCalendarDoorOpeningResult,
};

#[api_path(
    post,
    operation_id = "Open advent calendar door",
    tag = "Advent Calendars",
    path = "/api/advent-calendars/doors/{door_id}/open",
    security(
        ("http" = ["Bearer"])
    ),
    params(("door_id" = i32, Path, description = "Advent calendar door id")),
    request_body = AdventCalendarDoorOpeningAttempt,
)]
pub async fn exec(
    path: Path<i32>,
    payload: Json<AdventCalendarDoorOpeningAttempt>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<AdventCalendarDoorOpeningResult>> {
    let result = arc
        .pool
        .open_advent_calendar_door(user.sub, path.into_inner(), payload.passphrase.as_deref())
        .await?;

    Ok(Reply(result))
}
