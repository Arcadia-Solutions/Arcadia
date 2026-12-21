pub mod create_torrent_request;
pub mod create_torrent_request_comment;
pub mod create_torrent_request_vote;
pub mod delete_torrent_request;
pub mod delete_torrent_request_comment;
pub mod edit_torrent_request;
pub mod fill_torrent_request;
pub mod get_torrent_request;
pub mod unfill_torrent_request;

use actix_web::web::{ServiceConfig, delete, get, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(post().to(self::create_torrent_request::exec))
            .route(get().to(self::get_torrent_request::exec))
            .route(put().to(self::edit_torrent_request::exec))
            .route(delete().to(self::delete_torrent_request::exec)),
    );
    cfg.service(resource("/fill").route(post().to(self::fill_torrent_request::exec)));
    cfg.service(resource("/unfill").route(post().to(self::unfill_torrent_request::exec)));
    cfg.service(resource("/vote").route(post().to(self::create_torrent_request_vote::exec)));
    cfg.service(resource("/comment").route(post().to(self::create_torrent_request_comment::exec)));
    cfg.service(
        resource("/comment/{id}").route(delete().to(self::delete_torrent_request_comment::exec)),
    );
}
