pub mod create_donation;
pub mod delete_donation;
pub mod edit_donation;
pub mod search_donations;

use actix_web::web::{ServiceConfig, delete, get, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(get().to(self::search_donations::exec))
            .route(post().to(self::create_donation::exec))
            .route(put().to(self::edit_donation::exec))
            .route(delete().to(self::delete_donation::exec)),
    );
}
