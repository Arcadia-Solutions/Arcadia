pub mod add_forum_sub_category_allowed_poster;
pub mod create_forum_category;
pub mod create_forum_poll;
pub mod create_forum_poll_vote;
pub mod create_forum_post;
pub mod create_forum_post_reaction;
pub mod create_forum_sub_category;
pub mod create_forum_thread;
pub mod delete_forum_category;
pub mod delete_forum_post;
pub mod delete_forum_post_reaction;
pub mod delete_forum_sub_category;
pub mod delete_forum_thread;
pub mod edit_forum_category;
pub mod edit_forum_post;
pub mod edit_forum_sub_category;
pub mod edit_forum_thread;
pub mod get_forum;
pub mod get_forum_category;
pub mod get_forum_post_reaction_users;
pub mod get_forum_sub_category_allowed_posters;
pub mod get_forum_sub_category_threads;
pub mod get_forum_thread;
pub mod get_forum_thread_posts;
pub mod pin_forum_thread;
pub mod remove_forum_sub_category_allowed_poster;
pub mod reorder_forum_category;
pub mod reorder_forum_sub_category;

use actix_web::web::{ServiceConfig, delete, get, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(resource("").route(get().to(self::get_forum::exec)));
    cfg.service(
        resource("/category")
            .route(get().to(self::get_forum_category::exec))
            .route(post().to(self::create_forum_category::exec))
            .route(put().to(self::edit_forum_category::exec))
            .route(delete().to(self::delete_forum_category::exec)),
    );
    cfg.service(resource("/category/reorder").route(put().to(self::reorder_forum_category::exec)));
    cfg.service(
        resource("/thread")
            .route(get().to(self::get_forum_thread::exec))
            .route(put().to(self::edit_forum_thread::exec))
            .route(post().to(self::create_forum_thread::exec))
            .route(delete().to(self::delete_forum_thread::exec)),
    );
    cfg.service(resource("/poll").route(post().to(self::create_forum_poll::exec)));
    cfg.service(resource("/poll/vote").route(post().to(self::create_forum_poll_vote::exec)));
    cfg.service(resource("/thread/pin").route(put().to(self::pin_forum_thread::exec)));
    cfg.service(resource("/thread/posts").route(get().to(self::get_forum_thread_posts::exec)));
    cfg.service(
        resource("/post")
            .route(post().to(self::create_forum_post::exec))
            .route(put().to(self::edit_forum_post::exec))
            .route(delete().to(self::delete_forum_post::exec)),
    );
    cfg.service(
        resource("/post/reaction")
            .route(post().to(self::create_forum_post_reaction::exec))
            .route(delete().to(self::delete_forum_post_reaction::exec)),
    );
    cfg.service(
        resource("/post/reaction/users").route(get().to(self::get_forum_post_reaction_users::exec)),
    );
    cfg.service(
        resource("/sub-category")
            .route(get().to(self::get_forum_sub_category_threads::exec))
            .route(post().to(self::create_forum_sub_category::exec))
            .route(put().to(self::edit_forum_sub_category::exec))
            .route(delete().to(self::delete_forum_sub_category::exec)),
    );
    cfg.service(
        resource("/sub-category/reorder").route(put().to(self::reorder_forum_sub_category::exec)),
    );
    cfg.service(
        resource("/sub-category/allowed-poster")
            .route(get().to(self::get_forum_sub_category_allowed_posters::exec))
            .route(post().to(self::add_forum_sub_category_allowed_poster::exec))
            .route(delete().to(self::remove_forum_sub_category_allowed_poster::exec)),
    );
}
