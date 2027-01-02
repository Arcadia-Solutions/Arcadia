use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::conversation::{ConversationMessage, UserCreatedConversationMessage};

#[api_path(
    post,
    operation_id = "Create conversation message",
    tag = "Conversation",
    path = "/api/conversations/messages",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    message: Json<UserCreatedConversationMessage>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<ConversationMessage, 201>> {
    let message = arc
        .pool
        .create_conversation_message(&message, user.sub)
        .await?;

    Ok(Reply(message))
}
