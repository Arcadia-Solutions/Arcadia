use actix_web::web::{self, scope};
use actix_web_httpauth::middleware::HttpAuthentication;

use crate::handlers::*;
use crate::middlewares::auth_middleware::authenticate_user;
use crate::middlewares::page_size_cap::cap_page_size_middleware;
use crate::middlewares::rate_limit::rate_limit_middleware;
use crate::middlewares::side_effects::side_effects_middleware;
use arcadia_common::error::Error;
use serde_qs::actix::QsQueryConfig;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.app_data(
        QsQueryConfig::default()
            .error_handler(|error, _| Error::InvalidQuery(error.to_string()).into()),
    );
    // registered before /api so its middlewares (JWT authentication, side effects envelope) don't
    // apply: these OAuth2 protocol endpoints authenticate the client or its opaque access token
    // themselves, and answer the raw JSON the OAuth2 spec defines. Still rate limited, keyed on the
    // client address since no request of this scope carries an Arcadia session
    cfg.service(
        scope("/api/oauth")
            .wrap(actix_web::middleware::from_fn(rate_limit_middleware))
            .configure(oauth::config),
    );
    cfg.service(
        web::scope("/api")
            .wrap(actix_web::middleware::from_fn(rate_limit_middleware))
            .wrap(actix_web::middleware::from_fn(side_effects_middleware))
            .wrap(actix_web::middleware::from_fn(cap_page_size_middleware))
            .wrap(HttpAuthentication::with_fn(authenticate_user))
            .service(scope("/css").configure(css_sheets::config_public))
            .service(scope("/auth").configure(auth::config))
            .service(scope("/users").configure(users::config))
            .service(scope("/user-applications").configure(user_applications::config))
            .service(scope("/user-classes").configure(user_classes::config))
            .service(scope("/user-badges").configure(user_badges::config))
            .service(scope("/user-badge-categories").configure(user_badges::config_categories))
            .service(scope("/title-group-bookmarks").configure(title_group_bookmarks::config))
            .service(scope("/title-groups").configure(title_groups::config))
            .service(scope("/title-group-tags").configure(title_group_tags::config))
            .service(scope("/edition-groups").configure(edition_groups::config))
            .service(scope("/emojis").configure(emojis::config))
            .service(scope("/search").configure(search::config))
            .service(scope("/torrents").configure(torrents::config))
            .service(scope("/torrent-requests").configure(torrent_requests::config))
            .service(scope("/unauthorized-access").configure(unauthorized_access::config))
            .service(scope("/user-edit-change-logs").configure(user_edit_change_logs::config))
            .service(scope("/artists").configure(artists::config))
            .service(scope("/affiliated-artists").configure(affiliated_artists::config))
            .service(scope("/conversations").configure(conversations::config))
            .service(scope("/subscriptions").configure(subscriptions::config))
            .service(scope("/notifications").configure(notifications::config))
            .service(scope("/series").configure(series::config))
            .service(scope("/external-sources").configure(external_db::config))
            .service(scope("/forum").configure(forum::config))
            .service(scope("/wiki").configure(wiki::config))
            .service(scope("/staff-pms").configure(staff_pms::config))
            .service(scope("/invitations").configure(invitations::config))
            .service(scope("/home").configure(home::config))
            .service(scope("/image-host").configure(image_host::config))
            .service(scope("/master-groups").configure(master_groups::config))
            .service(scope("/gifts").configure(gifts::config))
            .service(scope("/shop").configure(shop::config))
            .service(scope("/collages").configure(collages::config))
            .service(scope("/css-sheets").configure(css_sheets::config))
            .service(scope("/donations").configure(donations::config))
            .service(scope("/arcadia-settings").configure(arcadia_settings::config))
            .service(scope("/site-highlights").configure(site_highlights::config))
            .service(scope("/advent-calendars").configure(advent_calendars::config))
            .service(scope("/related-forum-threads").configure(related_forum_threads::config))
            .service(scope("/stats").configure(stats::config))
            .service(scope("/maintenance-tools").configure(maintenance_tools::config)),
    );
}
