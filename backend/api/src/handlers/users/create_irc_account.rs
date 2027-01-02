use crate::{
    Arcadia,
    middlewares::auth_middleware::Authdata,
    reply::Reply,
    services::irc_service::{IrcService, generate_irc_password},
};
use actix_web::web::Data;
use arcadia_common::error::{Error, Result};
use arcadia_macros::api_path;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct IrcAccountResponse {
    pub irc_password: String,
}

#[api_path(
    post,
    operation_id = "Create IRC account",
    tag = "User",
    path = "/api/users/irc",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(user: Authdata, arc: Data<Arcadia>) -> Result<Reply<IrcAccountResponse, 201>> {
    arc.ensure_not_demo_mode()?;

    if !arc.ergo.is_enabled() {
        return Err(Error::IrcNotEnabled);
    }

    let current_user = arc.pool.find_user_with_id(user.sub).await?;

    if current_user.irc_password.is_some() {
        return Err(Error::IrcAccountAlreadyExists);
    }

    let irc_password = generate_irc_password();

    let irc_service = IrcService::new(&arc)?;
    irc_service
        .create_account(&current_user.username, &irc_password)
        .await?;

    arc.pool.set_irc_password(user.sub, &irc_password).await?;

    Ok(Reply(IrcAccountResponse { irc_password }))
}
