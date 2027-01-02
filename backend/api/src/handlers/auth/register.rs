use crate::{
    Arcadia,
    services::{
        auth_service::hash_password, email_domain_service::validate_email_domain,
        email_service::EmailService, ip_check,
    },
};
use actix_web::{HttpRequest, HttpResponse, web};
use arcadia_common::error::{Error, Result};
use arcadia_storage::{
    models::user::{Register, RegisteredUser},
    validation::Validate,
};
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct RegisterQuery {
    invitation_key: Option<String>,
}

#[utoipa::path(
    post,
    operation_id = "Register",
    tag = "Auth",
    path = "/api/auth/register",
    responses(
        (status = 201, description = "Successfully registered the user", body = RegisteredUser),
    )
)]
pub async fn exec(
    new_user: web::Json<Register>,
    arc: web::Data<Arcadia>,
    req: HttpRequest,
    query: web::Query<RegisterQuery>,
) -> Result<HttpResponse> {
    new_user.validate()?;
    validate_email_domain(&arc, &new_user.email)?;

    let open_signups = arc.settings.lock().open_signups;
    let invitation = if open_signups {
        None
    } else {
        let invitation_key = query
            .invitation_key
            .as_ref()
            .ok_or(Error::InvitationKeyRequired)?;

        let invitation = arc
            .pool
            .does_unexpired_invitation_exist(invitation_key)
            .await?;

        // early rejection, single use is enforced when the invitation is consumed
        if invitation.receiver_id.is_some() {
            return Err(Error::InvitationKeyAlreadyUsed);
        }
        Some(invitation)
    };

    let password_hash = hash_password(&new_user.password).await;

    let client_ip = super::client_ip(
        &req,
        arc.config
            .api
            .reverse_proxy_client_ip_header_name
            .as_deref(),
    )?;

    let arcadia_settings = arc.settings.lock().clone();
    let user = arc
        .pool
        .create_user(
            &new_user,
            client_ip,
            &password_hash,
            &invitation,
            &arcadia_settings,
        )
        .await?;

    if arc.api.ip_check_providers.is_enabled() && ip_check::is_public(client_ip.ip()) {
        let ip_check_providers = arc.api.ip_check_providers.clone();
        let pool = arc.pool.clone();
        let http_client = arc.http_client.clone();
        let user_id = user.id;
        tokio::spawn(async move {
            let result = match ip_check_providers
                .check_ip(&http_client, client_ip.ip())
                .await
            {
                Ok(check) => {
                    pool.update_user_registration_ip_check(user_id, &check)
                        .await
                }
                Err(error) => Err(error),
            };
            if let Err(error) = result {
                log::warn!("Could not check the registration ip of user {user_id}: {error}");
            }
        });
    }

    // Mark existing announcements as read so they don't trigger notifications
    if let Err(e) = arc.pool.mark_all_announcements_as_read(user.id).await {
        log::warn!(
            "Failed to mark announcements as read for {}: {}",
            new_user.username,
            e
        );
    }

    // Inform tracker about the new user so it can accept announces immediately
    arc.pool
        .upsert_tracker_user(user.id, &user.passkey, user.max_snatches_per_day)
        .await;

    let email_confirmation_required = arc.emails_enabled();
    if email_confirmation_required {
        // Don't fail the registration if the email can't be sent, logging in sends another one
        if let Err(error) = EmailService::send_email_confirmation_link(&arc, user.id).await {
            log::warn!(
                "Failed to send the email confirmation link to {}: {error}",
                new_user.username
            );
        }
    }

    // Send automated signup message if configured
    if let (Some(message), Some(sender_id), Some(conversation_name)) = (
        &arcadia_settings.automated_message_on_signup,
        arcadia_settings.automated_message_on_signup_sender_id,
        &arcadia_settings.automated_message_on_signup_conversation_name,
    ) {
        let locked = arcadia_settings
            .automated_message_on_signup_locked
            .unwrap_or(false);
        #[expect(
            clippy::unwrap_used,
            reason = "frontend_url is an http(s) url, which can always be joined"
        )]
        let user_url = arc
            .api
            .frontend_url
            .join(&format!("/user/{}", user.id))
            .unwrap();
        let username_link = format!("[url={}]{}[/url]", user_url.as_str(), user.username);
        let rendered_message = message.replace("{username}", &username_link);
        if let Err(e) = arc
            .pool
            .send_batch_messages(
                sender_id,
                &[user.id],
                conversation_name,
                &rendered_message,
                locked,
            )
            .await
        {
            log::error!(
                "Failed to send automated signup message to {}: {}",
                new_user.username,
                e
            );
        }
    }

    Ok(HttpResponse::Created().json(RegisteredUser {
        id: user.id,
        username: user.username,
        email: user.email,
        email_confirmation_required,
    }))
}
