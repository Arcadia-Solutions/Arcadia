use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    common::PaginatedResults,
    conversation::{ConversationSearchQuery, ConversationSearchResult},
    user::UserPermission,
};

#[api_path(
    get,
    operation_id = "Search conversations",
    tag = "Search",
    path = "/api/search/conversations",
    params(ConversationSearchQuery),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    req: HttpRequest,
    query: Query<ConversationSearchQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<PaginatedResults<ConversationSearchResult>>> {
    let all_conversations = query.all_conversations;

    if all_conversations {
        arc.pool
            .require_permission(user.sub, &UserPermission::ReadAllConversations, req.path())
            .await?;
    }

    let results = arc
        .pool
        .search_conversations(user.sub, &query, all_conversations)
        .await?;

    Ok(Reply(results))
}
