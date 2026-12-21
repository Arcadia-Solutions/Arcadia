pub mod create_title_group_bookmark;
pub mod edit_title_group_bookmark;
pub mod get_title_group_bookmark;
pub mod remove_title_group_bookmark;

use actix_web::web::{ServiceConfig, delete, get, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(post().to(self::create_title_group_bookmark::exec))
            .route(get().to(self::get_title_group_bookmark::exec))
            .route(put().to(self::edit_title_group_bookmark::exec))
            .route(delete().to(self::remove_title_group_bookmark::exec)),
    );
}
