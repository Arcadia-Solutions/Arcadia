use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{
        title_group_tag::{MergeTitleGroupTagsRequest, TitleGroupTag},
        user::UserPermission,
    },
    validation::Validate,
};

#[api_path(
    post,
    operation_id = "Merge title group tags",
    tag = "Title Group Tag",
    path = "/api/title-group-tags/merge",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    request: Json<MergeTitleGroupTagsRequest>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<TitleGroupTag>> {
    request.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::ManageTitleGroupTags, req.path())
        .await?;

    let target_tag = arc.pool.merge_title_group_tags(&request, user.sub).await?;

    Ok(Reply(target_tag))
}
