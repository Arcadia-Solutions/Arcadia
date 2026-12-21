pub mod get_forum_stats;
pub mod get_torrent_stats;
pub mod get_user_stats;

use actix_web::web::{ServiceConfig, get, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(resource("/torrents").route(get().to(self::get_torrent_stats::exec)))
        .service(resource("/forum").route(get().to(self::get_forum_stats::exec)))
        .service(resource("/users").route(get().to(self::get_user_stats::exec)));
}
