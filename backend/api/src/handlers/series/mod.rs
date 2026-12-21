pub mod add_title_group;
pub mod create_series;
pub mod delete_series;
pub mod edit_series;
pub mod get_series;
pub mod remove_title_group;

use actix_web::web::{ServiceConfig, delete, get, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(post().to(self::create_series::exec))
            .route(get().to(self::get_series::exec))
            .route(put().to(self::edit_series::exec))
            .route(delete().to(self::delete_series::exec)),
    );
    cfg.service(
        resource("/title-group")
            .route(post().to(self::add_title_group::exec))
            .route(delete().to(self::remove_title_group::exec)),
    );
}
