use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    bonus_points_log::{BonusPointsLog, SearchBonusPointsLogsQuery},
    common::PaginatedResults,
    user::UserPermission,
};

#[api_path(
    get,
    operation_id = "Search bonus points logs",
    tag = "User",
    path = "/api/users/bonus-points-logs",
    params(SearchBonusPointsLogsQuery),
    security(("http" = ["Bearer"])),
)]
pub async fn exec(
    req: HttpRequest,
    arc: Data<Arcadia>,
    user: Authdata,
    query: Query<SearchBonusPointsLogsQuery>,
) -> Result<Reply<PaginatedResults<BonusPointsLog>>> {
    if query.user_id != user.sub {
        arc.pool
            .require_permission(
                user.sub,
                &UserPermission::SeeForeignBonusPointsLogs,
                req.path(),
            )
            .await?;
    }

    let results = arc.pool.search_bonus_points_logs(&query).await?;

    Ok(Reply(results))
}
