use crate::{
    Arcadia, extractors::Json, handlers::gifts::send_gift_notifications,
    middlewares::auth_middleware::Authdata, reply::Reply,
};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::gift::{Gift, UserCreatedGift},
    validation::Validate,
};

#[api_path(
    post,
    operation_id = "Create gift",
    tag = "Gift",
    path = "/api/gifts",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    gift: Json<UserCreatedGift>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<Gift, 201>> {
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

    Ok(Reply(gift))
}
