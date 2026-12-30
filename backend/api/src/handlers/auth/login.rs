use crate::{
    Arcadia,
    middlewares::client_ip,
    services::{auth_service::verify_two_factor_authentication_code, email_service::EmailService},
};
use actix_web::{HttpRequest, HttpResponse, web};
use arcadia_common::error::{Error, Result};
use arcadia_storage::models::user::{Login, LoginResponse};
use chrono::prelude::Utc;
use std::net::IpAddr;

enum FailedLoginReason {
    WrongPassword,
    WrongTwoFactorAuthenticationCode,
}

#[utoipa::path(
    post,
    operation_id = "Login",
    tag = "Auth",
    path = "/api/auth/login",
    responses(
        (status = 200, description = "Successfully logged in", body=LoginResponse),
        (status = 403, description = "The user is banned, or has to confirm their email before their first login"),
        (status = 428, description = "The user enabled two factor authentication and no code was sent"),
    )
)]
pub async fn exec(
    arc: web::Data<Arcadia>,
    user_login: web::Json<Login>,
    req: HttpRequest,
) -> Result<HttpResponse> {
    let client_ip = client_ip(&req, arc.api.reverse_proxy_client_ip_header_name.as_deref());
    // taken before the checks, so a 2FA change invalidating the sessions while they run also
    // invalidates this one
    let issued_at = Utc::now();
    let user = arc
        .pool
        .find_user_with_password(&user_login)
        .await
        .inspect_err(|error| {
            if matches!(error, Error::WrongUsernameOrPassword) {
                spawn_failed_login_message(
                    &arc,
                    &user_login.username,
                    client_ip,
                    FailedLoginReason::WrongPassword,
                );
            }
        })?;

    if user.banned {
        log::info!("Banned user tried to log in: {}", user_login.username);
        return Err(Error::AccountBanned);
    }

    let is_first_login = user.never_logged_in();
    if is_first_login && !user.email_confirmed && arc.emails_enabled() {
        tokio::spawn(async move {
            if let Err(error) = EmailService::send_email_confirmation_link(&arc, user.id).await {
                log::warn!(
                    "No email confirmation link sent to user {}: {error}",
                    user.id
                );
            }
        });
        return Err(Error::EmailNotConfirmed);
    }

    if let Some(secret) = arc
        .pool
        .find_user_two_factor_authentication_secret(user.id)
        .await?
    {
        let code = user_login
            .two_factor_authentication
            .as_ref()
            .ok_or(Error::TwoFactorAuthenticationCodeRequired)?;
        verify_two_factor_authentication_code(&arc.pool, user.id, &secret, code)
            .await
            .inspect_err(|error| {
                if matches!(error, Error::InvalidTwoFactorAuthenticationCode) {
                    spawn_failed_login_message(
                        &arc,
                        &user.username,
                        client_ip,
                        FailedLoginReason::WrongTwoFactorAuthenticationCode,
                    );
                }
            })?;
    }

    // the user is only known as having logged in once this is saved
    arc.pool.update_last_seen_and_streak(user.id).await?;
    if is_first_login {
        // the tracker leaves out the users who never logged in if it starts before their email is
        // confirmed
        arc.pool
            .upsert_tracker_user(user.id, &user.passkey, user.max_snatches_per_day)
            .await;
    }

    let tokens = arc
        .auth
        .generate_login_tokens(
            user.id,
            &arc.api.jwt_secret,
            user_login.remember_me,
            issued_at,
        )
        .await?;

    Ok(HttpResponse::Ok().json(tokens))
}

/// Tells the user named `username`, if there is one, that a login to their account failed.
///
/// Runs in the background so the response time does not reveal whether the username exists.
fn spawn_failed_login_message(
    arc: &web::Data<Arcadia>,
    username: &str,
    client_ip: Option<IpAddr>,
    reason: FailedLoginReason,
) {
    let arc = arc.clone();
    let username = username.to_owned();
    tokio::spawn(async move {
        let Ok(user_id) = arc.pool.username_to_id(&username).await else {
            return;
        };

        let client_ip = client_ip.map_or("unknown".to_owned(), |ip| ip.to_string());
        let explanation = match reason {
            FailedLoginReason::WrongPassword => {
                "Someone tried to log in to your account with a wrong password.\n\n\
                 If this was not you, make sure that your password is strong and not used on any \
                 other site."
            }
            FailedLoginReason::WrongTwoFactorAuthenticationCode => {
                "Someone tried to log in to your account with the correct password, but a wrong \
                 two factor authentication code.\n\n\
                 If this was not you, your password is known to someone else: change it \
                 immediately."
            }
        };
        let content = format!("{explanation}\n\nIP address: {client_ip}");

        if let Err(error) = arc
            .pool
            .send_batch_messages(
                1,
                &[user_id],
                "Failed login to your account",
                &content,
                true,
            )
            .await
        {
            log::error!("Failed to send the failed login message to user {user_id}: {error}");
        }
    });
}
