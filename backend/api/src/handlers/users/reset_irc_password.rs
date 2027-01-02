use crate::{
    Arcadia, middlewares::auth_middleware::Authdata, reply::Reply,
    services::irc_service::generate_irc_password,
};
use actix_web::web::Data;
use arcadia_common::error::{Error, Result};
use arcadia_macros::api_path;

use super::create_irc_account::IrcAccountResponse;

#[api_path(
    put,
    operation_id = "Reset IRC password",
    tag = "User",
    path = "/api/users/irc",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(user: Authdata, arc: Data<Arcadia>) -> Result<Reply<IrcAccountResponse>> {
    arc.ensure_not_demo_mode()?;

    if !arc.ergo.is_enabled() {
        return Err(Error::IrcNotEnabled);
    }

    let current_user = arc.pool.find_user_with_id(user.sub).await?;

    if current_user.irc_password.is_none() {
        return Err(Error::IrcAccountNotFound);
    }

    // no need to call the ergo api for password change, the auth-script
    // delegates authentication to arcadia's api, so updating the password
    // in the db is sufficient.
    let irc_password = generate_irc_password();

    arc.pool.set_irc_password(user.sub, &irc_password).await?;

    Ok(Reply(IrcAccountResponse { irc_password }))
}
