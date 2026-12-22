pub mod get_notification_counts;
pub mod get_notifications;
pub mod mark_all_as_read;
pub mod mark_hit_and_run_as_read;
pub mod mark_reseed_requests_as_read;
pub mod mark_torrent_deletions_as_read;

use actix_web::web::{ServiceConfig, get, post, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(resource("").route(get().to(self::get_notifications::exec)))
        .service(resource("/counts").route(get().to(self::get_notification_counts::exec)))
        .service(resource("/{kind}/read-all").route(post().to(self::mark_all_as_read::exec)))
        .service(
            resource("/torrent-deletions/read")
                .route(post().to(self::mark_torrent_deletions_as_read::exec)),
        )
        .service(
            resource("/reseed-requests/{torrent_id}/read")
                .route(post().to(self::mark_reseed_requests_as_read::exec)),
        )
        .service(
            resource("/hit-and-runs/{torrent_id}/read")
                .route(post().to(self::mark_hit_and_run_as_read::exec)),
        );
}
