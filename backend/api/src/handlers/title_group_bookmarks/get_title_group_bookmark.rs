use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::title_group_bookmark::TitleGroupBookmark;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct GetTitleGroupBookmarkQuery {
    id: i64,
}

#[api_path(
    get,
    operation_id = "Get title group bookmark",
    tag = "Bookmark",
    params(GetTitleGroupBookmarkQuery),
    path = "/api/title-group-bookmarks",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<GetTitleGroupBookmarkQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<TitleGroupBookmark>> {
    let bookmark = arc
        .pool
        .find_title_group_bookmark(query.id, user.sub)
        .await?;

    Ok(Reply(bookmark))
}
