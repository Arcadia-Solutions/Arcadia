pub mod create_conversation;
pub mod create_conversation_message;
pub mod create_mass_conversation;
pub mod delete_conversations;
pub mod get_conversation;

use actix_web::web::{ServiceConfig, delete, get, post, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(post().to(self::create_conversation::exec))
            .route(get().to(self::get_conversation::exec))
            .route(delete().to(self::delete_conversations::exec)),
    );

    cfg.service(resource("/messages").route(post().to(self::create_conversation_message::exec)));

    cfg.service(resource("/mass").route(post().to(self::create_mass_conversation::exec)));
}
