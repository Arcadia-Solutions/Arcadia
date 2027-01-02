use actix_web::web::Data;
use arcadia_storage::models::title_group_bookmark::{EditedTitleGroupBookmark, TitleGroupBookmark};

use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use arcadia_common::error::Result;
use arcadia_macros::api_path;

#[api_path(
    put,
    operation_id = "Edit title group bookmark",
    tag = "Bookmark",
    path = "/api/title-group-bookmarks",
    security(
        ("http" = ["Bearer"])
    ),
)]

pub async fn exec(
    form: Json<EditedTitleGroupBookmark>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<TitleGroupBookmark>> {
    let bookmark = arc
        .pool
        .find_title_group_bookmark(form.id, user.sub)
        .await?;

    let updated_bookmark = arc
        .pool
        .update_title_group_bookmark(&form, bookmark.id, user.sub)
        .await?;

    Ok(Reply(updated_bookmark))
}
