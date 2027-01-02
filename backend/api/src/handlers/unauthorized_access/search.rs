use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    common::PaginatedResults,
    unauthorized_access::{SearchUnauthorizedAccessQuery, UnauthorizedAccess},
    user::UserPermission,
};

#[api_path(
    get,
    operation_id = "Search unauthorized access logs",
    tag = "Unauthorized Access",
    path = "/api/unauthorized-access",
    params(SearchUnauthorizedAccessQuery),
    responses(
        (status = 403, description = "Forbidden"),
    ),
    security(
        ("bearer" = [])
    )
)]
pub async fn exec(
    arc: Data<Arcadia>,
    user: Authdata,
    query: Query<SearchUnauthorizedAccessQuery>,
    req: HttpRequest,
) -> Result<Reply<PaginatedResults<UnauthorizedAccess>>> {
    arc.pool
        .require_permission(
            user.sub,
            &UserPermission::SearchUnauthorizedAccess,
            req.path(),
        )
        .await?;

    let results = arc
        .pool
        .find_unauthorized_accesses(query.into_inner())
        .await?;

    Ok(Reply(results))
}
