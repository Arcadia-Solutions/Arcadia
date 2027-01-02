use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    common::PaginatedResults,
    title_group_tag::{SearchTitleGroupAppliedTagsQuery, TitleGroupAppliedTag},
    user::UserPermission,
};

#[api_path(
    get,
    operation_id = "Search title group applied tags",
    tag = "Title Group Tag",
    path = "/api/title-group-tags/applied",
    params(SearchTitleGroupAppliedTagsQuery),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<SearchTitleGroupAppliedTagsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<PaginatedResults<TitleGroupAppliedTag>>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ManageTitleGroupTags, req.path())
        .await?;

    let results = arc.pool.search_title_group_applied_tags(&query).await?;

    Ok(Reply(results))
}
