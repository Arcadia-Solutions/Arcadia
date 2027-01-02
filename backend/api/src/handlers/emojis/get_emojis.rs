use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::emoji::Emoji;

#[api_path(
    get,
    operation_id = "Get emojis",
    tag = "Emojis",
    path = "/api/emojis",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(arc: Data<Arcadia>, _user: Authdata) -> Result<Reply<Vec<Emoji>>> {
    let emojis = arc.pool.find_emojis().await?;

    Ok(Reply(emojis))
}
