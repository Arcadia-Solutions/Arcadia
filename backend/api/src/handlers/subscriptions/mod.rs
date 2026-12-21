pub mod create_subscription_artist_title_groups;
pub mod create_subscription_collages;
pub mod create_subscription_forum_sub_category_threads;
pub mod create_subscription_forum_thread_posts;
pub mod create_subscription_title_group_comments;
pub mod create_subscription_title_group_torrents;
pub mod create_subscription_torrent_request_comments;
pub mod get_subscription_artist_title_groups;
pub mod get_subscription_collages;
pub mod get_subscription_forum_sub_category_threads;
pub mod get_subscription_forum_thread_posts;
pub mod get_subscription_title_group_comments;
pub mod get_subscription_title_group_torrents;
pub mod get_subscription_torrent_request_comments;
pub mod remove_subscription_artist_title_groups;
pub mod remove_subscription_collages;
pub mod remove_subscription_forum_sub_category_threads;
pub mod remove_subscription_forum_thread_posts;
pub mod remove_subscription_title_group_comments;
pub mod remove_subscription_title_group_torrents;
pub mod remove_subscription_torrent_request_comments;
use actix_web::web::{ServiceConfig, delete, get, post, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("/forum-sub-category-threads")
            .route(get().to(self::get_subscription_forum_sub_category_threads::exec))
            .route(post().to(self::create_subscription_forum_sub_category_threads::exec))
            .route(delete().to(self::remove_subscription_forum_sub_category_threads::exec)),
    );
    cfg.service(
        resource("/forum-thread-posts")
            .route(get().to(self::get_subscription_forum_thread_posts::exec))
            .route(post().to(self::create_subscription_forum_thread_posts::exec))
            .route(delete().to(self::remove_subscription_forum_thread_posts::exec)),
    );
    cfg.service(
        resource("/title-group-torrents")
            .route(get().to(self::get_subscription_title_group_torrents::exec))
            .route(post().to(self::create_subscription_title_group_torrents::exec))
            .route(delete().to(self::remove_subscription_title_group_torrents::exec)),
    );
    cfg.service(
        resource("/title-group-comments")
            .route(get().to(self::get_subscription_title_group_comments::exec))
            .route(post().to(self::create_subscription_title_group_comments::exec))
            .route(delete().to(self::remove_subscription_title_group_comments::exec)),
    );
    cfg.service(
        resource("/artist-title-groups")
            .route(get().to(self::get_subscription_artist_title_groups::exec))
            .route(post().to(self::create_subscription_artist_title_groups::exec))
            .route(delete().to(self::remove_subscription_artist_title_groups::exec)),
    );
    cfg.service(
        resource("/collages")
            .route(get().to(self::get_subscription_collages::exec))
            .route(post().to(self::create_subscription_collages::exec))
            .route(delete().to(self::remove_subscription_collages::exec)),
    );
    cfg.service(
        resource("/torrent-request-comments")
            .route(get().to(self::get_subscription_torrent_request_comments::exec))
            .route(post().to(self::create_subscription_torrent_request_comments::exec))
            .route(delete().to(self::remove_subscription_torrent_request_comments::exec)),
    );
}
