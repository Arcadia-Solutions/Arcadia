pub mod create_css_sheet;
pub mod edit_css_sheet;
pub mod get_css_sheet;
pub mod get_css_sheet_content;
pub mod get_css_sheets;

use actix_web::web::{ServiceConfig, get, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(post().to(self::create_css_sheet::exec))
            .route(get().to(self::get_css_sheets::exec))
            .route(put().to(self::edit_css_sheet::exec)),
    );
    cfg.service(resource("/{name}").route(get().to(self::get_css_sheet::exec)));
}

pub fn config_public(cfg: &mut ServiceConfig) {
    cfg.service(resource("/{name}.css").route(get().to(self::get_css_sheet_content::exec)));
}
