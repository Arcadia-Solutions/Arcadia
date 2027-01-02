use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::advent_calendar::PublishedAdventCalendar,
    services::advent_calendar_service::build_published_advent_calendar,
};
use chrono::Utc;

#[api_path(
    get,
    operation_id = "Get published advent calendar",
    tag = "Advent Calendars",
    path = "/api/advent-calendars/published",
    security(
        ("http" = ["Bearer"])
    ),
)]
pub async fn exec(arc: Data<Arcadia>, user: Authdata) -> Result<Reply<PublishedAdventCalendar>> {
    let calendar = arc.pool.find_published_advent_calendar().await?;
    let openings = arc
        .pool
        .find_advent_calendar_door_openings_of_user(user.sub, calendar.id)
        .await?;
    Ok(Reply(build_published_advent_calendar(
        calendar,
        &openings,
        Utc::now(),
    )))
}
