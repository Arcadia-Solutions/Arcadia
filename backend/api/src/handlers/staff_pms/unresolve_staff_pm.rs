use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Path},
};
use arcadia_common::error::Result;

#[utoipa::path(
	put,
	operation_id = "Unresolve staff PM",
	tag = "StaffPM",
	path = "/api/staff-pms/{id}/unresolve",
	params(("id" = i64, Path, description = "Staff PM id")),
	security(("http" = ["Bearer"])) ,
	responses((status = 200, description = "Unresolved staff PM", body = arcadia_storage::models::staff_pm::StaffPm))
)]
pub async fn exec(
    arc: Data<Arcadia>,
    user: Authdata,
    id: Path<i64>,
    req: HttpRequest,
) -> Result<HttpResponse> {
    let updated = arc
        .pool
        .unresolve_staff_pm(id.into_inner(), user.sub, req.path())
        .await?;
    Ok(HttpResponse::Ok().json(updated))
}
