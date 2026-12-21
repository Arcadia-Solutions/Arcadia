pub mod buy_freeleech_tokens;
pub mod buy_promotion;
pub mod buy_upload;
pub mod get_pricing;

use actix_web::web::{ServiceConfig, get, post, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(resource("/pricing").route(get().to(self::get_pricing::exec)));
    cfg.service(resource("/buy-promotion").route(post().to(self::buy_promotion::exec)));
    cfg.service(resource("/buy-upload").route(post().to(self::buy_upload::exec)));
    cfg.service(
        resource("/buy-freeleech-tokens").route(post().to(self::buy_freeleech_tokens::exec)),
    );
}
