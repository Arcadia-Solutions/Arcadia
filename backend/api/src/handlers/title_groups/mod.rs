pub mod create_title_group;
pub mod create_title_group_comment;
pub mod create_title_group_rating;
pub mod delete_title_group;
pub mod delete_title_group_comment;
pub mod delete_title_group_rating;
pub mod edit_title_group;
pub mod edit_title_group_comment;
pub mod edit_title_group_rating;
pub mod get_title_group;
pub mod get_title_group_info_lite;
pub mod link_similar_title_groups;
pub mod merge_title_groups;
pub mod refetch_title_group_public_ratings;
pub mod unlink_similar_title_groups;

use actix_web::web::{ServiceConfig, delete, get, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(post().to(self::create_title_group::exec))
            .route(get().to(self::get_title_group::exec))
            .route(put().to(self::edit_title_group::exec))
            .route(delete().to(self::delete_title_group::exec)),
    );
    cfg.service(resource("/lite").route(get().to(self::get_title_group_info_lite::exec)));
    cfg.service(resource("/merge").route(post().to(self::merge_title_groups::exec)));
    cfg.service(
        resource("/similar")
            .route(post().to(self::link_similar_title_groups::exec))
            .route(delete().to(self::unlink_similar_title_groups::exec)),
    );
    cfg.service(resource("/comments").route(post().to(self::create_title_group_comment::exec)));
    cfg.service(
        resource("/comments/{id}")
            .route(put().to(self::edit_title_group_comment::exec))
            .route(delete().to(self::delete_title_group_comment::exec)),
    );
    cfg.service(
        resource("/public-ratings/refetch")
            .route(post().to(self::refetch_title_group_public_ratings::exec)),
    );
    cfg.service(resource("/ratings").route(post().to(self::create_title_group_rating::exec)));
    cfg.service(
        resource("/ratings/{id}")
            .route(put().to(self::edit_title_group_rating::exec))
            .route(delete().to(self::delete_title_group_rating::exec)),
    );
}
