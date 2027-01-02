use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::title_group_comment::{
    TitleGroupComment, UserCreatedTitleGroupComment,
};

#[api_path(
    post,
    operation_id = "Create title group comment",
    tag = "Title Group",
    path = "/api/title-groups/comments",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    comment: Json<UserCreatedTitleGroupComment>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<TitleGroupComment, 201>> {
    let title_group_comment = arc
        .pool
        .create_title_group_comment(&comment, user.sub)
        .await?;
    arc.home_page_cache.latest_title_group_comments.invalidate();

    Ok(Reply(title_group_comment))
}
