use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::title_group_bookmark::{
    TitleGroupBookmark, UserCreatedTitleGroupBookmark,
};

#[api_path(
    post,
    operation_id = "Create title group bookmark",
    tag = "Bookmark",
    path = "/api/title-group-bookmarks",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    bookmark: Json<UserCreatedTitleGroupBookmark>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<TitleGroupBookmark, 201>> {
    let bookmark = arc
        .pool
        .create_title_group_bookmark(&bookmark, user.sub)
        .await?;

    Ok(Reply(bookmark))
}
