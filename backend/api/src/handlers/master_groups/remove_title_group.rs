use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserPermission;
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct RemoveTitleGroupFromMasterGroupRequest {
    pub title_group_id: i32,
}

#[api_path(
    delete,
    operation_id = "Remove title group from master group",
    tag = "Master Group",
    path = "/api/master-groups/title-group",
    description = "The master group is deleted, with its links, when it has no title group left",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully removed the title group from its master group"),
    )
)]
pub async fn exec(
    form: Json<RemoveTitleGroupFromMasterGroupRequest>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    let title_group = arc.pool.find_title_group(form.title_group_id).await?;

    if title_group.created_by_id != user.sub {
        arc.pool
            .require_permission(user.sub, &UserPermission::EditTitleGroup, req.path())
            .await?;
    }

    arc.pool
        .remove_title_group_from_master_group(form.title_group_id)
        .await?;
    // the public ratings of the title groups are shown in the latest uploads
    arc.home_page_cache.latest_uploads.invalidate();

    Ok(HttpResponse::Ok().finish())
}
