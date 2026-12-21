pub mod award_user_badge;
pub mod create_user_badge;
pub mod create_user_badge_category;
pub mod delete_user_badge;
pub mod delete_user_badge_category;
pub mod edit_user_badge;
pub mod edit_user_badge_category;
pub mod list_user_badge_categories;
pub mod list_user_badges;
pub mod list_user_earned_badges;
pub mod reorder_user_badges;
pub mod revoke_user_earned_badge;

use actix_web::web::{ServiceConfig, delete, get, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(get().to(self::list_user_badges::exec))
            .route(post().to(self::create_user_badge::exec))
            .route(put().to(self::edit_user_badge::exec)),
    );
    cfg.service(resource("/award").route(post().to(self::award_user_badge::exec)));
    cfg.service(resource("/earned").route(get().to(self::list_user_earned_badges::exec)));
    cfg.service(resource("/reorder").route(put().to(self::reorder_user_badges::exec)));
    cfg.service(resource("/award/{id}").route(delete().to(self::revoke_user_earned_badge::exec)));
    cfg.service(resource("/{id}").route(delete().to(self::delete_user_badge::exec)));
}

pub fn config_categories(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(get().to(self::list_user_badge_categories::exec))
            .route(post().to(self::create_user_badge_category::exec))
            .route(put().to(self::edit_user_badge_category::exec)),
    );
    cfg.service(resource("/{id}").route(delete().to(self::delete_user_badge_category::exec)));
}
