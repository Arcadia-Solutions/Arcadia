use crate::Arcadia;
use arcadia_common::error::{Error, Result};
use arcadia_storage::repositories::auth_repository::{
    EMAIL_CONFIRMATION_TOKEN_HOURS, REQUESTED_PASSWORD_RESET_TOKEN_HOURS,
};
use lettre::message::Mailbox;
use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};

pub struct EmailService {
    mailer: SmtpTransport,
    from_email: String,
    from_name: String,
    tracker_name: String,
    frontend_url: String,
}

impl EmailService {
    pub fn new(arcadia: &Arcadia) -> Result<Self> {
        if !arcadia.emails_enabled() {
            return Err(Error::EmailConfigurationError(
                "emails are disabled".to_string(),
            ));
        }

        // Check if all required SMTP configuration is present
        let smtp_host = arcadia.smtp.host.as_ref().ok_or_else(|| {
            Error::EmailConfigurationError("smtp.host not configured".to_string())
        })?;
        let smtp_port = arcadia.smtp.port.ok_or_else(|| {
            Error::EmailConfigurationError("smtp.port not configured".to_string())
        })?;
        let smtp_username = arcadia.smtp.username.as_ref().ok_or_else(|| {
            Error::EmailConfigurationError("smtp.username not configured".to_string())
        })?;
        let smtp_password = arcadia.smtp.password.as_ref().ok_or_else(|| {
            Error::EmailConfigurationError("smtp.password not configured".to_string())
        })?;
        let smtp_from_email = arcadia.smtp.from_email.as_ref().ok_or_else(|| {
            Error::EmailConfigurationError("smtp.from_email not configured".to_string())
        })?;
        let smtp_from_name = arcadia.smtp.from_name.as_ref().ok_or_else(|| {
            Error::EmailConfigurationError("smtp.from_name not configured".to_string())
        })?;

        let creds = Credentials::new(smtp_username.clone(), smtp_password.clone());

        let mailer = SmtpTransport::relay(smtp_host)
            .map_err(|e| Error::EmailConfigurationError(e.to_string()))?
            .port(smtp_port)
            .credentials(creds)
            .build();

        Ok(EmailService {
            mailer,
            from_email: smtp_from_email.clone(),
            from_name: smtp_from_name.clone(),
            tracker_name: arcadia.tracker.name.clone(),
            frontend_url: arcadia.api.frontend_url.to_string(),
        })
    }

    /// Sends the user a link confirming their email, unless it is already confirmed or another link
    /// was sent less than an hour ago.
    pub async fn send_email_confirmation_link(arcadia: &Arcadia, user_id: i32) -> Result<()> {
        let email_service = Self::new(arcadia)?;
        let confirmation = arcadia
            .pool
            .create_email_confirmation_token(user_id)
            .await?;

        let tracker_name = &email_service.tracker_name;
        let welcome = if confirmation.never_logged_in {
            format!("Welcome to {tracker_name}! Your account has been successfully created.\n\n")
        } else {
            String::new()
        };
        let subject = format!("Confirm your {tracker_name} email");
        let body = format!(
            "Hello {},\n\n\
            {welcome}To confirm your email, please click the link below:\n\
            {}/confirm-email?token={}\n\n\
            This link can only be used once and expires in {EMAIL_CONFIRMATION_TOKEN_HOURS} hours. \
            If you do not have an account, you can ignore this email.\n\n\
            Best regards,\n\
            The {tracker_name} Team",
            confirmation.username,
            email_service.frontend_url.trim_end_matches('/'),
            confirmation.token,
        );

        let result = email_service
            .send_email(&confirmation.email, &subject, &body)
            .await;
        if result.is_err() {
            arcadia
                .pool
                .revoke_undelivered_email_confirmation_token(&confirmation.token)
                .await?;
        }
        result
    }

    pub async fn send_invitation_email(
        &self,
        recipient_email: &str,
        sender_username: &str,
        invitation_key: &str,
        message: &str,
        expiration_days: i32,
    ) -> Result<()> {
        let subject = format!("You've been invited to join {}!", self.tracker_name);
        let invitation_url = format!(
            "{}/register?invitation_key={}",
            self.frontend_url.trim_end_matches('/'),
            invitation_key
        );
        let expiration_days_label = if expiration_days == 1 {
            "1 day".to_string()
        } else {
            format!("{expiration_days} days")
        };

        let body = format!(
            "Hello,\n\n\
            {} has invited you to join {}!\n\n\
            Personal message from {}:\n\
            {}\n\n\
            To accept this invitation and create your account, please click the link below:\n\
            {}\n\n\
            This invitation will expire in {}.\n\n\
            Best regards,\n\
            The {} Team",
            sender_username,
            self.tracker_name,
            sender_username,
            message,
            invitation_url,
            expiration_days_label,
            self.tracker_name
        );

        self.send_email(recipient_email, &subject, &body).await
    }

    pub async fn send_password_reset_email(&self, user_email: &str, token: &str) -> Result<()> {
        let subject = format!("Reset your {} password", self.tracker_name);
        let hours = REQUESTED_PASSWORD_RESET_TOKEN_HOURS;
        let unit = if hours == 1 { "hour" } else { "hours" };
        let body = format!(
            "Hello,\n\n\
            A password reset was requested for your {} account. \
            To choose a new password, please click the link below:\n\
            {}/reset-password?token={}\n\n\
            This link can only be used once and expires in {hours} {unit}. \
            If you did not request it, you can ignore this email.\n\n\
            Best regards,\n\
            The {} Team",
            self.tracker_name,
            self.frontend_url.trim_end_matches('/'),
            token,
            self.tracker_name
        );

        self.send_email(user_email, &subject, &body).await
    }

    async fn send_email(&self, to_email: &str, subject: &str, body: &str) -> Result<()> {
        let from_mailbox = Mailbox::new(
            Some(self.from_name.clone()),
            self.from_email
                .parse()
                .map_err(|e| Error::EmailConfigurationError(format!("Invalid from email: {e}")))?,
        );

        let to_mailbox = Mailbox::new(
            None,
            to_email
                .parse()
                .map_err(|e| Error::EmailSendError(format!("Invalid recipient email: {e}")))?,
        );

        let email = Message::builder()
            .from(from_mailbox)
            .to(to_mailbox)
            .subject(subject)
            .header(ContentType::TEXT_PLAIN)
            .body(body.to_string())
            .map_err(|e| Error::EmailSendError(format!("Failed to build email: {e}")))?;

        // Send the email in a blocking task to avoid blocking the async runtime
        let mailer = self.mailer.clone();
        tokio::task::spawn_blocking(move || mailer.send(&email))
            .await
            .map_err(|e| Error::EmailSendError(format!("Task join error: {e}")))?
            .map_err(|e| Error::EmailSendError(format!("Failed to send email: {e}")))?;

        Ok(())
    }
}
