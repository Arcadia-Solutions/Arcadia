use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    user::UserPermission,
    user_edit_change_log::NewUserEditChangeLog,
    wiki::{EditedWikiArticle, WikiArticle},
};
use arcadia_storage::utils::compute_diff;

#[api_path(
    put,
    operation_id = "Edit wiki article",
    tag = "Wiki",
    path = "/api/wiki/articles",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    article: Json<EditedWikiArticle>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<WikiArticle>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::EditWikiArticle, req.path())
        .await?;

    let original_article = arc.pool.find_wiki_article_raw(article.id).await?;

    if let Some(edits) = compute_diff(&original_article, &article, &["id"]) {
        arc.pool
            .create_user_edit_change_log(&NewUserEditChangeLog {
                item_type: "wiki_article".to_string(),
                item_id: original_article.id,
                edited_by_id: user.sub,
                edits,
            })
            .await?;
    }

    let article = arc.pool.edit_wiki_article(&article, user.sub).await?;

    Ok(Reply(article))
}
