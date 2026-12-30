pub mod create_artists;
pub mod delete_artist;
pub mod edit_artist;
pub mod get_artist;
pub mod get_top_artists;
pub mod get_top_artists_of_custom_period;

use actix_web::web::{ServiceConfig, delete, get, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(post().to(self::create_artists::exec))
            .route(get().to(self::get_artist::exec))
            .route(put().to(self::edit_artist::exec))
            .route(delete().to(self::delete_artist::exec)),
    );
    cfg.service(resource("/top").route(get().to(self::get_top_artists::exec)));
    cfg.service(
        resource("/top/custom-period")
            .route(get().to(self::get_top_artists_of_custom_period::exec)),
    );
}
