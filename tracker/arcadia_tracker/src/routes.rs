use actix_web::{
    HttpResponse,
    web::{self, delete, get, put, resource, scope},
};

use crate::{
    announce::handlers::announce::{
        config as AnnouncesConfig, legacy_config as LegacyAnnouncesConfig,
    },
    handlers::{
        settings::update_settings,
        torrents::{delete_torrent, update_torrent_factors, upsert_torrent},
        users::{update_user_max_snatches_per_day, upsert_user},
    },
    middleware::authenticate_backend,
};
use actix_web_httpauth::middleware::HttpAuthentication;

pub fn init(cfg: &mut web::ServiceConfig) {
    // before the legacy `{passkey}` scope, which would match it otherwise
    cfg.route("/health", get().to(HttpResponse::Ok));
    // TODO: protect by only allowing requests from backend's ip
    cfg.service(
        web::scope("/api")
            .wrap(HttpAuthentication::with_fn(authenticate_backend))
            .service(resource("/torrents").route(put().to(upsert_torrent::exec)))
            .service(resource("/torrents/{id}").route(delete().to(delete_torrent::exec)))
            .service(
                resource("/torrents/{id}/up-down-factors")
                    .route(put().to(update_torrent_factors::exec)),
            )
            .service(resource("/users").route(put().to(upsert_user::exec)))
            .service(
                resource("/users/{id}/max-snatches-per-day")
                    .route(put().to(update_user_max_snatches_per_day::exec)),
            )
            .service(resource("/settings").route(put().to(update_settings::exec))),
    );
    // Primary announce route: /announce/{passkey}
    cfg.service(scope("/announce").configure(AnnouncesConfig));
    // Legacy fallback announce route for existing torrents: /{passkey}/announce
    cfg.service(scope("{passkey}").configure(LegacyAnnouncesConfig));
}
