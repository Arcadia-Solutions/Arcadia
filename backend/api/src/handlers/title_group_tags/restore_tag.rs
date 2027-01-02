use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    title_group_tag::{RestoreTitleGroupTagRequest, TitleGroupTag},
    user::UserPermission,
};

#[api_path(
    put,
    operation_id = "Restore title group tag",
    tag = "Title Group Tag",
    path = "/api/title-group-tags/restore",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    request: Json<RestoreTitleGroupTagRequest>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<TitleGroupTag>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ManageTitleGroupTags, req.path())
        .await?;

    let restored_tag = arc.pool.restore_title_group_tag(request.id).await?;

    Ok(Reply(restored_tag))
}
