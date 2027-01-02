use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct ResetPasskeyResponse {
    pub passkey: String,
}

#[api_path(
    put,
    operation_id = "Reset passkey",
    tag = "User",
    path = "/api/users/passkey",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(user: Authdata, arc: Data<Arcadia>) -> Result<Reply<ResetPasskeyResponse>> {
    arc.ensure_not_demo_mode()?;

    let passkey = arc.pool.reset_passkey(user.sub).await?;

    Ok(Reply(ResetPasskeyResponse { passkey }))
}
