use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::utils::compute_diff;
use arcadia_storage::{
    models::{
        donation::{Donation, EditedDonation},
        user::UserPermission,
        user_edit_change_log::NewUserEditChangeLog,
    },
    validation::Validate,
};

#[utoipa::path(
    put,
    operation_id = "Edit donation",
    tag = "Donation",
    path = "/api/donations",
    security(
        ("http" = ["Bearer"])
    ),
    request_body = EditedDonation,
    responses(
        (status = 200, description = "Successfully edited the donation", body=Donation),
    )
)]
pub async fn exec(
    request: Json<EditedDonation>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    request.validate()?;

    let existing_donation = arc.pool.find_donation_by_id(request.id).await?;

    let can_edit_as_creator = existing_donation.created_by_id == user.sub
        && arc
            .pool
            .user_has_permission(user.sub, &UserPermission::CreateDonation)
            .await?;
    if !can_edit_as_creator {
        arc.pool
            .require_permission(user.sub, &UserPermission::EditDonation, req.path())
            .await?;
    }

    arc.pool.find_user_with_id(request.donated_by_id).await?;

    let updated_donation = arc.pool.update_donation(&request).await?;

    if let Some(edits) = compute_diff(&existing_donation, &updated_donation, &[]) {
        arc.pool
            .create_user_edit_change_log(&NewUserEditChangeLog {
                item_type: "donation".to_string(),
                item_id: existing_donation.id,
                edited_by_id: user.sub,
                edits,
            })
            .await?;
    }

    Ok(HttpResponse::Ok().json(updated_donation))
}
