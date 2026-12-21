pub mod create_site_highlight;
pub mod delete_site_highlight;
pub mod edit_site_highlight;
pub mod list_site_highlights;

use actix_web::web::{ServiceConfig, delete, get, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(get().to(self::list_site_highlights::exec))
            .route(post().to(self::create_site_highlight::exec)),
    );
    cfg.service(
        resource("/{id}")
            .route(put().to(self::edit_site_highlight::exec))
            .route(delete().to(self::delete_site_highlight::exec)),
    );
}
