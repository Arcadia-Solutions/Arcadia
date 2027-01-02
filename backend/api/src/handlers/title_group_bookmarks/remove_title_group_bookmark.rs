use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct RemoveTitleGroupBookmarkQuery {
    pub id: i64,
}

#[api_path(
    delete,
    operation_id = "Remove title group bookmark",
    tag = "Bookmark",
    path = "/api/title-group-bookmarks",
    params (RemoveTitleGroupBookmarkQuery),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully removed the bookmark"),
    )
)]
pub async fn exec(
    query: Query<RemoveTitleGroupBookmarkQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .delete_title_group_bookmark(query.id, user.sub)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
