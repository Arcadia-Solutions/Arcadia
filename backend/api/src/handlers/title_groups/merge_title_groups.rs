use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::{Error, Result};
use arcadia_macros::api_path;
use arcadia_storage::{models::user::UserPermission, validation::Validate};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct MergeTitleGroupsQuery {
    pub source_title_group_id: i32,
    pub target_title_group_id: i32,
}

impl Validate for MergeTitleGroupsQuery {
    fn validate(&self) -> Result<()> {
        if self.source_title_group_id == self.target_title_group_id {
            return Err(Error::CannotMergeTitleGroupIntoItself);
        }
        Ok(())
    }
}

#[api_path(
    post,
    operation_id = "Merge title groups",
    tag = "Title Group",
    path = "/api/title-groups/merge",
    security(
        ("http" = ["Bearer"])
    ),
    params(MergeTitleGroupsQuery),
    responses(
        (status = 200, description = "Successfully merged the title groups"),
    )
)]
pub async fn exec(
    query: Query<MergeTitleGroupsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    query.validate()?;

    let source_title_group = arc
        .pool
        .find_title_group(query.source_title_group_id)
        .await?;

    if source_title_group.created_by_id != user.sub {
        arc.pool
            .require_permission(user.sub, &UserPermission::MergeTitleGroup, req.path())
            .await?;
    }

    arc.pool
        .merge_title_groups(query.source_title_group_id, query.target_title_group_id)
        .await?;

    arc.home_page_cache.invalidate_title_group_sections();

    Ok(HttpResponse::Ok().finish())
}
