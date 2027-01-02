pub mod edit_master_group;
pub mod link_title_groups;
pub mod remove_title_group;

use actix_web::web::{ServiceConfig, delete, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(resource("").route(put().to(self::edit_master_group::exec)));
    cfg.service(
        resource("/title-group")
            .route(post().to(self::link_title_groups::exec))
            .route(delete().to(self::remove_title_group::exec)),
    );
}
