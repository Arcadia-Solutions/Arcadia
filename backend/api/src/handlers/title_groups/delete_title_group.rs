use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserPermission;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct DeleteTitleGroupQuery {
    pub title_group_id: i32,
}

#[api_path(
    delete,
    operation_id = "Delete title group",
    tag = "Title Group",
    path = "/api/title-groups",
    security(
        ("http" = ["Bearer"])
    ),
    params(DeleteTitleGroupQuery),
    responses(
        (status = 200, description = "Successfully deleted the title group"),
    )
)]
pub async fn exec(
    query: Query<DeleteTitleGroupQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::DeleteTitleGroup, req.path())
        .await?;

    arc.pool.delete_title_group(query.title_group_id).await?;
    arc.home_page_cache.invalidate_title_group_sections();

    Ok(HttpResponse::Ok().finish())
}
