pub mod search;

use crate::middlewares::auth_middleware;
use actix_web::web::{ServiceConfig, get, resource};
use actix_web_httpauth::middleware::HttpAuthentication;

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(resource("").route(get().to(self::search::exec)).wrap(
        HttpAuthentication::with_fn(auth_middleware::authenticate_user),
    ));
}
