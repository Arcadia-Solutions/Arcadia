use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{
        site_highlight::{EditSiteHighlight, SiteHighlight},
        user::UserPermission,
    },
    validation::Validate,
};

#[api_path(
    put,
    operation_id = "Edit site highlight",
    tag = "Site Highlights",
    path = "/api/site-highlights/{id}",
    security(
        ("http" = ["Bearer"])
    ),
    params(("id" = i32, Path, description = "Site highlight id")),
    request_body = EditSiteHighlight,
)]
pub async fn exec(
    path: Path<i32>,
    payload: Json<EditSiteHighlight>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<SiteHighlight>> {
    payload.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::ManageSiteHighlights, req.path())
        .await?;

    let id = path.into_inner();
    let edited = arc.pool.edit_site_highlight(id, &payload, user.sub).await?;
    arc.home_page_cache.site_highlights.invalidate();
    Ok(Reply(edited))
}
