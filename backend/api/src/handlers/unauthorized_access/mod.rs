pub mod search;

use actix_web::web::{ServiceConfig, get, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(resource("").route(get().to(self::search::exec)));
}
