use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;

#[api_path(
	put,
	operation_id = "Resolve staff PM",
	tag = "StaffPM",
	path = "/api/staff-pms/{id}/resolve",
	params(("id" = i64, Path, description = "Staff PM id")),
	security(("http" = ["Bearer"])) ,
)]
pub async fn exec(
    arc: Data<Arcadia>,
    user: Authdata,
    id: Path<i64>,
    req: HttpRequest,
) -> Result<Reply<arcadia_storage::models::staff_pm::StaffPm>> {
    let staff_pm_id = id.into_inner();
    let updated = arc
        .pool
        .resolve_staff_pm(staff_pm_id, user.sub, req.path())
        .await?;
    arc.pool
        .mark_notifications_staff_pm_messages_as_read(staff_pm_id)
        .await?;
    Ok(Reply(updated))
}
