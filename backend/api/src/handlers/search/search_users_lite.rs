use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserLite;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, ToSchema, IntoParams)]
pub struct GetUserLiteQuery {
    username: String,
}

#[api_path(
    get,
    operation_id = "Search users lite",
    tag = "Search",
    path = "/api/search/users/lite",
    params(GetUserLiteQuery),
    description = "Case insensitive"
)]
pub async fn exec(
    query: Query<GetUserLiteQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<Vec<UserLite>>> {
    let users = arc.pool.find_users_lite(&query.username).await?;

    Ok(Reply(users))
}
