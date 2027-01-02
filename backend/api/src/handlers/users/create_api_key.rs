use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::{CreatedAPIKey, UserCreatedAPIKey};

#[api_path(
    post,
    operation_id = "Create API key",
    tag = "User",
    path = "/api/users/api-keys",
    request_body(content = UserCreatedAPIKey, content_type = "application/json"),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    body: Json<UserCreatedAPIKey>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<CreatedAPIKey, 201>> {
    let created_api_key = arc.pool.create_api_key(&body, user.sub).await?;

    Ok(Reply(created_api_key))
}
