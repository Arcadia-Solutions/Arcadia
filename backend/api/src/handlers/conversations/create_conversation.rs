use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::conversation::{Conversation, UserCreatedConversation};

/// Creates the conversation with its first message
#[api_path(
    post,
    operation_id = "Create conversation",
    tag = "Conversation",
    path = "/api/conversations",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    mut conversation: Json<UserCreatedConversation>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<Conversation, 201>> {
    // creates a conversation and the first message, empty conversations should not be allowed
    let conversation = arc
        .pool
        .create_conversation(&mut conversation, user.sub)
        .await?;

    Ok(Reply(conversation))
}
