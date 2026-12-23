pub mod create_gift;
pub mod create_mass_gift;

use crate::Arcadia;
use actix_web::web::{ServiceConfig, post, resource};
use arcadia_storage::{models::user::User, services::bonus_points_service::format_bonus_points};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(resource("").route(post().to(self::create_gift::exec)));
    cfg.service(resource("/mass").route(post().to(self::create_mass_gift::exec)));
}

/// Tells the receivers what each of them was given, in a private message sent by the user ID 1.
/// The gifts are already sent at this point, so a failure to send the messages is only logged.
async fn send_gift_notifications(
    arc: &Arcadia,
    sender: &User,
    receiver_ids: &[i32],
    message: &str,
    bonus_points: i64,
    freeleech_tokens: i32,
) {
    #[expect(
        clippy::unwrap_used,
        reason = "frontend_url is an http(s) url, which can always be joined"
    )]
    let sender_url = arc
        .api
        .frontend_url
        .join(&format!("/user/{}", sender.id))
        .unwrap();

    let (bonus_points_decimal_places, bonus_points_alias) = {
        let settings = arc.settings.lock();
        (
            settings.bonus_points_decimal_places,
            settings.bonus_points_alias.clone(),
        )
    };

    let mut gift_items = Vec::new();
    if bonus_points > 0 {
        gift_items.push(format!(
            "{} {}",
            format_bonus_points(bonus_points, bonus_points_decimal_places),
            bonus_points_alias
        ));
    }
    if freeleech_tokens > 0 {
        gift_items.push(format!("{freeleech_tokens} freeleech tokens"));
    }
    let gift_description = gift_items.join(" and ");

    let mut message_content = format!(
        "[url={}]{}[/url] has sent you a gift of {}!",
        sender_url.as_str(),
        sender.username,
        gift_description
    );

    if !message.is_empty() {
        message_content.push_str(&format!(
            "\n\nThey also left a message with it:\n\n{message}"
        ));
    }

    if let Err(error) = arc
        .pool
        .send_batch_messages(
            1,
            receiver_ids,
            "You received a gift!",
            &message_content,
            true,
        )
        .await
    {
        log::error!(
            "Failed to send gift notifications to {} users: {error}",
            receiver_ids.len()
        );
    }
}
