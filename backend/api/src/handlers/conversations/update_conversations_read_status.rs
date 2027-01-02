use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::conversation::UpdateConversationsReadStatusForm;

#[api_path(
    put,
    operation_id = "Update conversations read status",
    tag = "Conversation",
    path = "/api/conversations/read-status",
    security(
      ("http" = ["Bearer"])
    ),
    description = "Marks the conversations as read or unread for the current user only. Conversations that the user is not part of or deleted are ignored. \
                   A conversation whose last message was sent by the user always counts as read.",
    responses(
        (status = 200, description = "Successfully updated the read status of the conversations"),
    )
)]
pub async fn exec(
    form: Json<UpdateConversationsReadStatusForm>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .update_conversations_read_status(&form.conversation_ids, form.read, user.sub)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
