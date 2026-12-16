use crate::services::home_cache_service::{HomeCacheSection, invalidate_home_cache};
use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::{
        site_highlight::{CreateSiteHighlight, SiteHighlight},
        user::UserPermission,
    },
    redis::RedisPoolInterface,
    validation::Validate,
};

#[utoipa::path(
    post,
    operation_id = "Create site highlight",
    tag = "Site Highlights",
    path = "/api/site-highlights",
    security(
        ("http" = ["Bearer"])
    ),
    request_body = CreateSiteHighlight,
    responses(
        (status = 200, description = "Successfully created the site highlight", body=SiteHighlight),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    payload: Json<CreateSiteHighlight>,
    arc: Data<Arcadia<R>>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    payload.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::ManageSiteHighlights, req.path())
        .await?;

    arc.pool
        .ensure_forum_thread_visible(user.sub, payload.forum_thread_id)
        .await?;

    let created = arc.pool.create_site_highlight(&payload, user.sub).await?;
    invalidate_home_cache(&arc, &[HomeCacheSection::SiteHighlights]).await;

    Ok(HttpResponse::Ok().json(created))
}
