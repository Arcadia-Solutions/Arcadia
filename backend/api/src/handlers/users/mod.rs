pub mod change_user_class;
pub mod change_user_password;
pub mod check_user_registration_ip;
pub mod create_api_key;
pub mod create_irc_account;
pub mod create_password_reset_token;
pub mod create_two_factor_authentication_secret;
pub mod create_user_staff_note;
pub mod delete_api_key;
pub mod delete_user_staff_note;
pub mod disable_two_factor_authentication;
pub mod disable_user_two_factor_authentication;
pub mod download_user_torrents;
pub mod edit_user;
pub mod edit_user_permissions;
pub mod edit_user_staff_note;
pub mod enable_two_factor_authentication;
pub mod get_api_keys;
pub mod get_me;
pub mod get_user;
pub mod get_user_permissions;
pub mod get_user_registration_ip;
pub mod get_user_settings;
pub mod get_user_staff_notes;
pub mod get_user_torrent_activities;
pub mod get_user_torrent_activities_overview;
pub mod lock_user_class;
pub mod remove_user_warnings;
pub mod reset_irc_password;
pub mod reset_passkey;
pub mod search_bonus_points_logs;
pub mod send_email_confirmation_link;
pub mod set_user_custom_title;
pub mod set_user_registration_ip_check;
pub mod staff_edit_user;
pub mod update_uploaded_torrents_anonymity;
pub mod update_user_settings;
pub mod warn_user;

use actix_web::web::{ServiceConfig, delete, get, post, put, resource};

/// a profile only shows the most recently earned badges, the full list has its own endpoint
pub const PROFILE_EARNED_BADGES_AMOUNT: i64 = 8;

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(get().to(self::get_user::exec))
            .route(put().to(self::edit_user::exec)),
    );
    cfg.service(resource("/warn").route(post().to(self::warn_user::exec)));
    cfg.service(resource("/me").route(get().to(self::get_me::exec)));
    cfg.service(
        resource("/me/torrents-archive").route(get().to(self::download_user_torrents::exec)),
    );
    cfg.service(
        resource("/torrent-activities/overview")
            .route(get().to(self::get_user_torrent_activities_overview::exec)),
    );
    cfg.service(
        resource("/torrent-activities").route(get().to(self::get_user_torrent_activities::exec)),
    );
    cfg.service(
        resource("/bonus-points-logs").route(get().to(self::search_bonus_points_logs::exec)),
    );
    cfg.service(
        resource("/api-keys")
            .route(get().to(self::get_api_keys::exec))
            .route(post().to(self::create_api_key::exec)),
    );
    cfg.service(resource("/api-keys/{id}").route(delete().to(self::delete_api_key::exec)));
    cfg.service(
        resource("/irc")
            .route(post().to(self::create_irc_account::exec))
            .route(put().to(self::reset_irc_password::exec)),
    );
    cfg.service(
        resource("/settings")
            .route(get().to(self::get_user_settings::exec))
            .route(put().to(self::update_user_settings::exec)),
    );
    cfg.service(
        resource("/email-confirmation").route(post().to(self::send_email_confirmation_link::exec)),
    );
    cfg.service(resource("/passkey").route(put().to(self::reset_passkey::exec)));
    cfg.service(resource("/password").route(put().to(self::change_user_password::exec)));
    cfg.service(
        resource("/two-factor-authentication")
            .route(post().to(self::create_two_factor_authentication_secret::exec))
            .route(put().to(self::enable_two_factor_authentication::exec))
            .route(delete().to(self::disable_two_factor_authentication::exec)),
    );
    cfg.service(
        resource("/uploaded-torrents-anonymity")
            .route(put().to(self::update_uploaded_torrents_anonymity::exec)),
    );
    cfg.service(
        resource("/{id}/permissions")
            .route(get().to(self::get_user_permissions::exec))
            .route(put().to(self::edit_user_permissions::exec)),
    );
    cfg.service(resource("/{id}/lock-class").route(put().to(self::lock_user_class::exec)));
    cfg.service(resource("/{id}/class").route(put().to(self::change_user_class::exec)));
    cfg.service(
        resource("/{id}/password-reset-token")
            .route(post().to(self::create_password_reset_token::exec)),
    );
    cfg.service(
        resource("/{id}/two-factor-authentication")
            .route(delete().to(self::disable_user_two_factor_authentication::exec)),
    );
    cfg.service(resource("/{id}/profile").route(put().to(self::staff_edit_user::exec)));
    cfg.service(resource("/{id}/custom-title").route(put().to(self::set_user_custom_title::exec)));
    cfg.service(resource("/{id}/warnings").route(delete().to(self::remove_user_warnings::exec)));
    cfg.service(
        resource("/{id}/registration-ip")
            .route(get().to(self::get_user_registration_ip::exec))
            .route(put().to(self::set_user_registration_ip_check::exec)),
    );
    cfg.service(
        resource("/{id}/registration-ip/check")
            .route(get().to(self::check_user_registration_ip::exec)),
    );
    cfg.service(
        resource("/{id}/staff-notes")
            .route(get().to(self::get_user_staff_notes::exec))
            .route(post().to(self::create_user_staff_note::exec)),
    );
    cfg.service(
        resource("/{id}/staff-notes/{staff_note_id}")
            .route(put().to(self::edit_user_staff_note::exec))
            .route(delete().to(self::delete_user_staff_note::exec)),
    );
}
