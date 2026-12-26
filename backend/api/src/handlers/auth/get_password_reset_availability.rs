use crate::Arcadia;
use actix_web::{HttpResponse, web::Data};
use arcadia_storage::models::user::PasswordResetAvailability;

#[utoipa::path(
    get,
    operation_id = "Get password reset availability",
    tag = "Auth",
    path = "/api/auth/request-password-reset",
    responses(
        (status = 200, description = "Whether password reset links can be requested", body = PasswordResetAvailability),
    )
)]
pub async fn exec(arc: Data<Arcadia>) -> HttpResponse {
    HttpResponse::Ok().json(PasswordResetAvailability {
        enabled: arc.emails_enabled(),
    })
}
