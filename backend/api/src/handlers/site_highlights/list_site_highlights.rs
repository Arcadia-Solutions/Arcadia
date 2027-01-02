use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{HttpRequest, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{site_highlight::SiteHighlight, user::UserPermission};

#[api_path(
    get,
    operation_id = "List site highlights",
    tag = "Site Highlights",
    path = "/api/site-highlights",
    security(
        ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<Vec<SiteHighlight>>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ManageSiteHighlights, req.path())
        .await?;

    let highlights = arc.pool.find_all_site_highlights().await?;
    Ok(Reply(highlights))
}
