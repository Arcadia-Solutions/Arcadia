use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::{HttpRequest, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    user::UserPermission,
    user_stats::{UserStatsQuery, UserStatsResponse},
};

use crate::middlewares::auth_middleware::Authdata;

#[api_path(
    get,
    operation_id = "Get user stats",
    tag = "Stats",
    path = "/api/stats/users",
    params(UserStatsQuery),
    security(("http" = ["Bearer"])),
)]
pub async fn exec(
    query: Query<UserStatsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<UserStatsResponse>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ViewStatsDetails, req.path())
        .await?;

    let response = arc.pool.get_users_stats(&query).await?;

    Ok(Reply(response))
}
