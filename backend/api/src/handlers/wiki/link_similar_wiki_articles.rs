use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::{user::UserPermission, wiki::SimilarWikiArticlesLink},
    validation::Validate,
};
use serde_json::json;

#[utoipa::path(
    post,
    operation_id = "Link similar wiki articles",
    tag = "Wiki",
    path = "/api/wiki/articles/similar",
    request_body = SimilarWikiArticlesLink,
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully linked the wiki articles"),
    )
)]
pub async fn exec(
    link: Json<SimilarWikiArticlesLink>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    link.validate()?;

    arc.pool
        .require_permission(
            user.sub,
            &UserPermission::LinkSimilarWikiArticles,
            req.path(),
        )
        .await?;

    arc.pool.link_similar_wiki_articles(&link, user.sub).await?;

    Ok(HttpResponse::Ok().json(json!({"result": "success"})))
}
