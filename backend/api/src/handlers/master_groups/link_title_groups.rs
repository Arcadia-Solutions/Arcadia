use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::{Error, Result};
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserPermission;
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct LinkTitleGroupsInMasterGroupRequest {
    pub title_group_id: i32,
    pub other_title_group_id: i32,
}

#[api_path(
    post,
    operation_id = "Link title groups in master group",
    tag = "Master Group",
    path = "/api/master-groups/title-group",
    description = "Puts both title groups in the same master group: the one either of them already has, or a new one",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Both title groups are in the same master group"),
    )
)]
pub async fn exec(
    form: Json<LinkTitleGroupsInMasterGroupRequest>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    if form.title_group_id == form.other_title_group_id {
        return Err(Error::TitleGroupCannotBeLinkedToItself);
    }

    let title_group = arc.pool.find_title_group(form.title_group_id).await?;
    let other_title_group = arc.pool.find_title_group(form.other_title_group_id).await?;

    // the platforms of a software are often uploaded by different users, so creating one is enough
    if title_group.created_by_id != user.sub && other_title_group.created_by_id != user.sub {
        arc.pool
            .require_permission(user.sub, &UserPermission::EditTitleGroup, req.path())
            .await?;
    }

    arc.pool
        .link_title_groups_in_master_group(form.title_group_id, form.other_title_group_id, user.sub)
        .await?;
    // the public ratings of the title groups are shown in the latest uploads
    arc.home_page_cache.latest_uploads.invalidate();

    Ok(HttpResponse::Ok().finish())
}
