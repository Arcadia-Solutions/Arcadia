use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::models::{
    staff_pm::{StaffPmMessage, UserCreatedStaffPmMessage},
    user::UserPermission,
};

#[utoipa::path(
	post,
	operation_id = "Create staff PM message",
	tag = "StaffPM",
	path = "/api/staff-pms/messages",
	security(("http" = ["Bearer"])) ,
	responses((status = 201, description = "Created staff PM message", body = StaffPmMessage))
)]
pub async fn exec(
    message: Json<UserCreatedStaffPmMessage>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    let can_read_staff_pm = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::ReadStaffPm)
        .await?;
    // Allow creator (non-staff) to reply only to their own thread, and staff to any. We'll rely on DB check in get step.
    // Quick check: ensure user has access to thread
    let staff_pm = arc
        .pool
        .get_staff_pm(message.staff_pm_id, user.sub, can_read_staff_pm)
        .await?;
    if staff_pm.pointer("/created_by/id") != Some(&user.sub.into()) {
        arc.pool
            .require_permission(user.sub, &UserPermission::ReplyStaffPm, req.path())
            .await?;
    }
    let created = arc.pool.create_staff_pm_message(&message, user.sub).await?;
    Ok(HttpResponse::Created().json(created))
}
