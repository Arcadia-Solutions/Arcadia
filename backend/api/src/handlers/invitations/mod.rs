pub mod create_invitation;
pub mod search_sent_invitations;

use actix_web::web::{ServiceConfig, get, post, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(get().to(self::search_sent_invitations::exec))
            .route(post().to(self::create_invitation::exec)),
    );
}
