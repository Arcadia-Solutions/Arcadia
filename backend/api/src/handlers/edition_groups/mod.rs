pub mod create_edition_group;
pub mod delete_edition_group;
pub mod edit_edition_group;
use actix_web::web::{ServiceConfig, delete, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(post().to(self::create_edition_group::exec))
            .route(put().to(self::edit_edition_group::exec))
            .route(delete().to(self::delete_edition_group::exec)),
    );
}
