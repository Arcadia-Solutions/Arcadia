use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::conversation::DeleteConversationsForm;

#[api_path(
    delete,
    operation_id = "Delete conversations",
    tag = "Conversation",
    path = "/api/conversations",
    security(
      ("http" = ["Bearer"])
    ),
    description = "Hides the conversations from the current user only, the other participants still see them but can't send messages in them anymore. \
                   Conversations that the user is not part of or already deleted are ignored.",
    responses(
        (status = 200, description = "Successfully deleted the conversations"),
    )
)]
pub async fn exec(
    form: Json<DeleteConversationsForm>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .delete_conversations(&form.conversation_ids, user.sub)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
