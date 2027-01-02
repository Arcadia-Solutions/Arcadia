use crate::Arcadia;
use crate::extractors::Query;
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::wiki::WikiArticleHierarchy;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct GetWikiArticleQuery {
    id: i64,
}

#[api_path(
    get,
    operation_id = "Get wiki article",
    tag = "Wiki",
    path = "/api/wiki/articles",
    params(GetWikiArticleQuery),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully found the wiki article", body=WikiArticleHierarchy),
    )
)]
pub async fn exec(query: Query<GetWikiArticleQuery>, arc: Data<Arcadia>) -> Result<HttpResponse> {
    let article = arc.pool.find_wiki_article(query.id).await?;

    Ok(HttpResponse::Ok().json(article))
}
