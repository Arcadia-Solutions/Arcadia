use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    user::UserPermission,
    wiki::{UserCreatedWikiArticle, WikiArticle},
};

#[api_path(
    post,
    operation_id = "Create wiki article",
    tag = "Wiki",
    path = "/api/wiki/articles",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    article: Json<UserCreatedWikiArticle>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<WikiArticle, 201>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::CreateWikiArticle, req.path())
        .await?;

    let article = arc.pool.create_wiki_article(&article, user.sub).await?;

    Ok(Reply(article))
}
