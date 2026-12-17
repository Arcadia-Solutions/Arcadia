pub mod create_archive_container;
pub mod delete_archive_container;
pub mod edit_archive_container;
pub mod get_archive_containers;

use actix_web::web::{ServiceConfig, delete, get, post, put, resource};
use arcadia_storage::redis::RedisPoolInterface;

pub fn config<R: RedisPoolInterface + 'static>(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("/containers")
            .route(post().to(self::create_archive_container::exec::<R>))
            .route(get().to(self::get_archive_containers::exec::<R>))
            .route(put().to(self::edit_archive_container::exec::<R>))
            .route(delete().to(self::delete_archive_container::exec::<R>)),
    );
}
