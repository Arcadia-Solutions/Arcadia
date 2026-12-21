pub mod create_related_forum_thread;
pub mod delete_related_forum_thread;

use actix_web::web::{ServiceConfig, delete, post, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(post().to(self::create_related_forum_thread::exec))
            .route(delete().to(self::delete_related_forum_thread::exec)),
    );
}
