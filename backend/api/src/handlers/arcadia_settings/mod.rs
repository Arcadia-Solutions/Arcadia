pub mod get_arcadia_settings;
pub mod get_public_arcadia_settings;
pub mod update_arcadia_settings;

use actix_web::web::{ServiceConfig, get, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(get().to(self::get_arcadia_settings::exec))
            .route(put().to(self::update_arcadia_settings::exec)),
    );
    cfg.service(resource("/public").route(get().to(self::get_public_arcadia_settings::exec)));
}
