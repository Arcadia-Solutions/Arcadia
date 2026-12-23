use crate::{
    Arcadia, handlers::gifts::send_gift_notifications, middlewares::auth_middleware::Authdata,
};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::{
        gift::{MassGiftRequest, MassGiftResult},
        user::UserPermission,
    },
    validation::Validate,
};

#[utoipa::path(
    post,
    operation_id = "Create mass gift",
    tag = "Gift",
    path = "/api/gifts/mass",
    security(
      ("http" = ["Bearer"])
    ),
    description = "Sends a gift to every user matching the search filter, across all pages. Each of them receives the given amounts, \
                   which are all taken from the balance of the sender. Requires the send_mass_pm permission, \
                   and the set_and_view_user_permissions one to filter on permissions.",
    responses(
        (status = 201, description = "Successfully sent the gift to every matching user", body=MassGiftResult),
    )
)]
pub async fn exec(
    mass_gift: Json<MassGiftRequest>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    mass_gift.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::SendMassPm, req.path())
        .await?;
    arc.pool
        .require_user_search_filter_permission(user.sub, &mass_gift.filter, req.path())
        .await?;

    let sender = arc.pool.find_user_with_id(user.sub).await?;
    let receiver_ids = arc.pool.create_mass_gift(&mass_gift, user.sub).await?;

    send_gift_notifications(
        &arc,
        &sender,
        &receiver_ids,
        &mass_gift.message,
        mass_gift.bonus_points,
        mass_gift.freeleech_tokens,
    )
    .await;

    Ok(HttpResponse::Created().json(MassGiftResult {
        gifts_sent: receiver_ids.len() as i64,
    }))
}
