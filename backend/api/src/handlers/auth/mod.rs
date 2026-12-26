pub mod create_user_application;
pub mod get_password_reset_availability;
pub mod irc_auth;
pub mod login;
pub mod logout;
pub mod oauth_authorize;
pub mod refresh_token;
pub mod register;
pub mod request_password_reset;
pub mod reset_password;

use actix_web::{
    HttpRequest,
    web::{ServiceConfig, get, post, resource},
};
use arcadia_common::error::{Error, Result};
use arcadia_storage::sqlx::types::ipnetwork::IpNetwork;

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(resource("/register").route(post().to(self::register::exec)));
    cfg.service(resource("/login").route(post().to(self::login::exec)));
    cfg.service(resource("/logout").route(post().to(self::logout::exec)));
    cfg.service(resource("/refresh-token").route(post().to(self::refresh_token::exec)));
    cfg.service(resource("/apply").route(post().to(self::create_user_application::exec)));
    cfg.service(resource("/oauth-authorize").route(post().to(self::oauth_authorize::exec)));
    cfg.service(resource("/irc").route(post().to(self::irc_auth::exec)));
    cfg.service(
        resource("/request-password-reset")
            .route(get().to(self::get_password_reset_availability::exec))
            .route(post().to(self::request_password_reset::exec)),
    );
    cfg.service(resource("/reset-password").route(post().to(self::reset_password::exec)));
}

pub(crate) fn client_ip(
    req: &HttpRequest,
    reverse_proxy_header: Option<&str>,
) -> Result<IpNetwork> {
    crate::middlewares::client_ip(req, reverse_proxy_header)
        .map(IpNetwork::from)
        .ok_or(Error::ClientIpNotFound)
}
