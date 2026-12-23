use crate::{
    Arcadia, handlers::gifts::send_gift_notifications, middlewares::auth_middleware::Authdata,
};
use actix_web::{
    HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::gift::{Gift, UserCreatedGift},
    validation::Validate,
};

#[utoipa::path(
    post,
    operation_id = "Create gift",
    tag = "Gift",
    path = "/api/gifts",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully sent the gift", body=Gift),
    )
)]
pub async fn exec(
    gift: Json<UserCreatedGift>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    gift.validate()?;

    let sender = arc.pool.find_user_with_id(user.sub).await?;
    let gift = arc.pool.create_gift(&gift, user.sub).await?;

    send_gift_notifications(
        &arc,
        &sender,
        &[gift.receiver_id],
        &gift.message,
        gift.bonus_points,
        gift.freeleech_tokens,
    )
    .await;

    Ok(HttpResponse::Created().json(gift))
}
