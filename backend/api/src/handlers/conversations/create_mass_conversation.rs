use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::models::{
    conversation::{MassMessageRequest, MassMessageResult},
    user::UserPermission,
};

#[utoipa::path(
    post,
    operation_id = "Create mass conversation",
    tag = "Conversation",
    path = "/api/conversations/mass",
    security(
      ("http" = ["Bearer"])
    ),
    description = "Sends a private message to every user matching the search filter (username, registration date range, permissions and/or banned status), across all pages. \
                   Filtering on permissions requires the set_and_view_user_permissions permission.",
    responses(
        (status = 200, description = "Successfully sent the message to every matching user", body=MassMessageResult),
    )
)]
pub async fn exec(
    payload: Json<MassMessageRequest>,
    current_user: Authdata,
    arc: Data<Arcadia>,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(current_user.sub, &UserPermission::SendMassPm, req.path())
        .await?;

    arc.pool
        .require_user_search_filter_permission(current_user.sub, &payload.filter, req.path())
        .await?;

    let result = arc
        .pool
        .create_mass_conversation(&payload, current_user.sub)
        .await?;

    Ok(HttpResponse::Ok().json(result))
}
