pub mod create_staff_pm;
pub mod create_staff_pm_message;
pub mod get_staff_pm;
pub mod list_staff_pms;
pub mod resolve_staff_pm;
pub mod unresolve_staff_pm;

use actix_web::web::{ServiceConfig, get, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(post().to(self::create_staff_pm::exec))
            .route(get().to(self::list_staff_pms::exec)),
    );
    cfg.service(resource("/messages").route(post().to(self::create_staff_pm_message::exec)));
    cfg.service(resource("/{id}").route(get().to(self::get_staff_pm::exec)));
    cfg.service(resource("/{id}/resolve").route(put().to(self::resolve_staff_pm::exec)));
    cfg.service(resource("/{id}/unresolve").route(put().to(self::unresolve_staff_pm::exec)));
}
