pub mod create_wiki_article;
pub mod edit_wiki_article;
pub mod get_wiki_article;
pub mod link_similar_wiki_articles;
pub mod unlink_similar_wiki_articles;

use actix_web::web::{ServiceConfig, delete, get, post, put, resource};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("/articles")
            .route(post().to(self::create_wiki_article::exec))
            .route(put().to(self::edit_wiki_article::exec))
            .route(get().to(self::get_wiki_article::exec)),
    )
    .service(
        resource("/articles/similar")
            .route(post().to(self::link_similar_wiki_articles::exec))
            .route(delete().to(self::unlink_similar_wiki_articles::exec)),
    );
}
