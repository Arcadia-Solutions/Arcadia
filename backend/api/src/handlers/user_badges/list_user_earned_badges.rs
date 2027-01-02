use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user_badge::UserEarnedBadges;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct ListUserEarnedBadgesQuery {
    user_id: i32,
}

/// The user and every badge they earned, most recently earned first
#[api_path(
    get,
    operation_id = "List user earned badges",
    tag = "User Badge",
    path = "/api/user-badges/earned",
    params(ListUserEarnedBadgesQuery),
    security(("http" = ["Bearer"])),
)]
pub async fn exec(
    query: Query<ListUserEarnedBadgesQuery>,
    arc: Data<Arcadia>,
    _user: Authdata,
) -> Result<Reply<UserEarnedBadges>> {
    let user = arc.pool.find_user_lite(query.user_id).await?;
    let earned_badges = arc
        .pool
        .find_user_earned_badges(query.user_id, None)
        .await?;
    Ok(Reply(UserEarnedBadges {
        user,
        earned_badges,
    }))
}
