use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::title_group_tag::{TitleGroupTag, UserCreatedTitleGroupTag};

#[api_path(
    post,
    operation_id = "Create title group tag",
    tag = "Title Group Tag",
    path = "/api/title-group-tags",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    tag: Json<UserCreatedTitleGroupTag>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<TitleGroupTag, 201>> {
    let created_tag = arc.pool.create_title_group_tag(&tag, user.sub).await?;

    Ok(Reply(created_tag))
}
