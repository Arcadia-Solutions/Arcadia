use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::forum::ForumThreadEnrichedHierarchy;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct GetForumThreadQueryId {
    pub id: i64,
}

#[api_path(
    get,
    operation_id = "Get forum thread",
    tag = "Forum",
    path = "/api/forum/thread",
    params(GetForumThreadQueryId)
)]
pub async fn exec(
    arc: Data<Arcadia>,
    query_id: Query<GetForumThreadQueryId>,
    user: Authdata,
) -> Result<Reply<ForumThreadEnrichedHierarchy>> {
    let thread = arc
        .pool
        .find_forum_thread_with_poll(query_id.0.id, user.sub)
        .await?;

    Ok(Reply(thread))
}
