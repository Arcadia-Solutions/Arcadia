pub mod create_user_class;
pub mod delete_user_class;
pub mod edit_user_class;
pub mod get_user_classes;

use actix_web::web::{ServiceConfig, delete, get, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(get().to(self::get_user_classes::exec))
            .route(post().to(self::create_user_class::exec)),
    );
    cfg.service(
        resource("/{name}")
            .route(put().to(self::edit_user_class::exec))
            .route(delete().to(self::delete_user_class::exec)),
    );
}
