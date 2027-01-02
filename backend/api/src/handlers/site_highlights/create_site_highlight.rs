use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{
        site_highlight::{CreateSiteHighlight, SiteHighlight},
        user::UserPermission,
    },
    validation::Validate,
};

#[api_path(
    post,
    operation_id = "Create site highlight",
    tag = "Site Highlights",
    path = "/api/site-highlights",
    security(
        ("http" = ["Bearer"])
    ),
    request_body = CreateSiteHighlight,
)]
pub async fn exec(
    payload: Json<CreateSiteHighlight>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<SiteHighlight>> {
    payload.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::ManageSiteHighlights, req.path())
        .await?;

    arc.pool
        .ensure_forum_thread_visible(user.sub, payload.forum_thread_id)
        .await?;

    let created = arc.pool.create_site_highlight(&payload, user.sub).await?;
    arc.home_page_cache.site_highlights.invalidate();

    Ok(Reply(created))
}
