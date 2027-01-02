use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::APIKey;

/// The API keys of the current user
#[api_path(
    get,
    operation_id = "Get API keys",
    tag = "User",
    path = "/api/users/api-keys",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(arc: Data<Arcadia>, user: Authdata) -> Result<Reply<Vec<APIKey>>> {
    let api_keys = arc.pool.find_api_keys(user.sub).await?;

    Ok(Reply(api_keys))
}
