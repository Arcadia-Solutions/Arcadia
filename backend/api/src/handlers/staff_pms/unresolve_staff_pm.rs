use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;

#[api_path(
	put,
	operation_id = "Unresolve staff PM",
	tag = "StaffPM",
	path = "/api/staff-pms/{id}/unresolve",
	params(("id" = i64, Path, description = "Staff PM id")),
	security(("http" = ["Bearer"])) ,
)]
pub async fn exec(
    arc: Data<Arcadia>,
    user: Authdata,
    id: Path<i64>,
    req: HttpRequest,
) -> Result<Reply<arcadia_storage::models::staff_pm::StaffPm>> {
    let updated = arc
        .pool
        .unresolve_staff_pm(id.into_inner(), user.sub, req.path())
        .await?;
    Ok(Reply(updated))
}
