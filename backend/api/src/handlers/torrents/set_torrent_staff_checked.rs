use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_macros::api_path;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use arcadia_common::error::Result;
use arcadia_storage::models::user::UserPermission;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SetTorrentStaffChecked {
    pub torrent_id: i32,
    pub staff_checked: bool,
}

#[api_path(
    put,
    operation_id = "Set torrent staff checked",
    tag = "Torrent",
    path = "/api/torrents/staff-checked",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Torrent staff_checked status updated"),
    )
)]
pub async fn exec(
    form: Json<SetTorrentStaffChecked>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(
            user.sub,
            &UserPermission::SetTorrentStaffChecked,
            req.path(),
        )
        .await?;

    arc.pool
        .set_torrent_staff_checked(form.torrent_id, form.staff_checked)
        .await?;

    arc.home_page_cache.latest_uploads.invalidate();

    Ok(HttpResponse::Ok().finish())
}
