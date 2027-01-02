use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    common::PaginatedResults,
    user::UserPermission,
    user_edit_change_log::{SearchUserEditChangeLogsQuery, UserEditChangeLogResult},
};

#[api_path(
    get,
    operation_id = "Search user edit change logs",
    tag = "User Edit Change Logs",
    path = "/api/user-edit-change-logs",
    params(SearchUserEditChangeLogsQuery),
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
    query: Query<SearchUserEditChangeLogsQuery>,
    req: HttpRequest,
) -> Result<Reply<PaginatedResults<UserEditChangeLogResult>>> {
    arc.pool
        .require_permission(
            user.sub,
            &UserPermission::SearchUserEditChangeLogs,
            req.path(),
        )
        .await?;

    let results = arc
        .pool
        .search_user_edit_change_logs(query.into_inner())
        .await?;

    Ok(Reply(results))
}
