use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::staff_pm::{StaffPm, UserCreatedStaffPm};

#[api_path(
	post,
	operation_id = "Create staff PM",
	tag = "StaffPM",
	path = "/api/staff-pms",
	security(("http" = ["Bearer"])) ,
)]
pub async fn exec(
    mut conversation: Json<UserCreatedStaffPm>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<StaffPm, 201>> {
    let created = arc
        .pool
        .create_staff_pm(&mut conversation, user.sub)
        .await?;
    Ok(Reply(created))
}
