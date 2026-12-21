pub mod delete_all_user_edit_change_logs;
pub mod delete_user_edit_change_log;
pub mod search;

use actix_web::web::{ServiceConfig, delete, get, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(get().to(self::search::exec))
            .route(delete().to(self::delete_user_edit_change_log::exec)),
    )
    .service(resource("/all").route(delete().to(self::delete_all_user_edit_change_logs::exec)));
}
