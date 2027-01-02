use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::{HttpRequest, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    forum_stats::{ForumStatsQuery, ForumStatsResponse},
    user::UserPermission,
};

use crate::middlewares::auth_middleware::Authdata;

#[api_path(
    get,
    operation_id = "Get forum stats",
    tag = "Stats",
    path = "/api/stats/forum",
    params(ForumStatsQuery),
    security(("http" = ["Bearer"])),
)]
pub async fn exec(
    query: Query<ForumStatsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<ForumStatsResponse>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ViewStatsDetails, req.path())
        .await?;

    let response = arc.pool.get_forum_stats(&query, user.sub).await?;

    Ok(Reply(response))
}
