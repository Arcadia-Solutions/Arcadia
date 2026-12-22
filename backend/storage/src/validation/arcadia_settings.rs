use arcadia_common::error::{Error, Result};

use super::{Validate, title_group::validate_rating};
use crate::models::arcadia_settings::ArcadiaSettings;

/// The approved image hosts are checked by the handler, as it needs the image url rules of the api
impl Validate for ArcadiaSettings {
    fn validate(&self) -> Result<()> {
        let automated_message_fields = [
            self.automated_message_on_signup.is_some(),
            self.automated_message_on_signup_sender_id.is_some(),
            self.automated_message_on_signup_locked.is_some(),
            self.automated_message_on_signup_conversation_name.is_some(),
        ];
        let filled_field_count = automated_message_fields.iter().filter(|&&x| x).count();
        if filled_field_count > 0 && filled_field_count < 4 {
            return Err(Error::InvalidArcadiaSettings(
                "All automated message on signup fields (message, sender_id, locked, conversation_name) must be provided if any is set".to_string(),
            ));
        }

        if self.torrent_bonus_points_cost_min < 0 {
            return Err(Error::InvalidArcadiaSettings(
                "torrent_bonus_points_cost_min must be greater than or equal to 0".to_string(),
            ));
        }

        if self.torrent_bonus_points_cost_max < 0 {
            return Err(Error::InvalidArcadiaSettings(
                "torrent_bonus_points_cost_max must be greater than or equal to 0".to_string(),
            ));
        }

        if self.torrent_bonus_points_cost_min > self.torrent_bonus_points_cost_max {
            return Err(Error::InvalidArcadiaSettings(
                "torrent_bonus_points_cost_min must be less than or equal to torrent_bonus_points_cost_max".to_string(),
            ));
        }

        if let Some(days) = self.inactive_user_ban_after_days
            && days <= 0
        {
            return Err(Error::InvalidArcadiaSettings(
                "inactive_user_ban_after_days must be greater than 0".to_string(),
            ));
        }

        if self.invitation_expiration_days <= 0 {
            return Err(Error::InvalidArcadiaSettings(
                "invitation_expiration_days must be greater than 0".to_string(),
            ));
        }

        if self.reseed_requestable_after_hours < 1 {
            return Err(Error::InvalidArcadiaSettings(
                "reseed_requestable_after_hours must be at least 1".to_string(),
            ));
        }

        if self.global_snatch_bonus_points_cost_factor < 0 {
            return Err(Error::InvalidArcadiaSettings(
                "global_snatch_bonus_points_cost_factor must be greater than or equal to 0"
                    .to_string(),
            ));
        }

        if self.global_snatch_bonus_points_reward_factor < 0 {
            return Err(Error::InvalidArcadiaSettings(
                "global_snatch_bonus_points_reward_factor must be greater than or equal to 0"
                    .to_string(),
            ));
        }

        for (setting, value) in [
            (
                "seed_time_requirement_hours",
                self.seed_time_requirement_hours,
            ),
            (
                "hit_and_run_notification_after_hours",
                Some(self.hit_and_run_notification_after_hours),
            ),
            (
                "hit_and_run_confirmation_after_hours",
                Some(self.hit_and_run_confirmation_after_hours),
            ),
            (
                "hit_and_run_warning_threshold",
                self.hit_and_run_warning_threshold,
            ),
            (
                "hit_and_run_warning_duration_days",
                Some(self.hit_and_run_warning_duration_days),
            ),
        ] {
            if value.is_some_and(|value| value < 1) {
                return Err(Error::InvalidArcadiaSettings(format!(
                    "{setting} must be at least 1"
                )));
            }
        }

        if self.hit_and_run_warning_threshold.is_some()
            && self
                .hit_and_run_warning_message
                .as_deref()
                .is_none_or(|message| message.trim().is_empty())
        {
            return Err(Error::InvalidArcadiaSettings(
                "hit_and_run_warning_message must be set when there is a hit_and_run_warning_threshold"
                    .to_string(),
            ));
        }

        // every rating must get an icon, so the lowest threshold has to be 0
        let rating_icons = &self.rating_icons;
        if !rating_icons.is_empty()
            && (!rating_icons.iter().any(|icon| icon.minimum_rating == 0)
                || rating_icons
                    .iter()
                    .any(|icon| validate_rating(icon.minimum_rating).is_err()))
        {
            return Err(Error::InvalidArcadiaSettings(
                "rating_icons must have one icon with a minimum_rating of 0 and every minimum_rating must be between 0 and 100".to_string(),
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::arcadia_settings::RatingIcon;

    fn valid_settings() -> ArcadiaSettings {
        ArcadiaSettings {
            invitation_expiration_days: 1,
            reseed_requestable_after_hours: 1,
            hit_and_run_notification_after_hours: 1,
            hit_and_run_confirmation_after_hours: 1,
            hit_and_run_warning_duration_days: 1,
            ..Default::default()
        }
    }

    fn rating_icons(minimum_ratings: &[i16]) -> Vec<RatingIcon> {
        minimum_ratings
            .iter()
            .map(|minimum_rating| RatingIcon {
                minimum_rating: *minimum_rating,
                icon_url: "https://example.com/icon.png".to_string(),
            })
            .collect()
    }

    fn set_automated_message(settings: &mut ArcadiaSettings) {
        settings.automated_message_on_signup = Some("welcome".to_string());
        settings.automated_message_on_signup_sender_id = Some(1);
        settings.automated_message_on_signup_locked = Some(false);
        settings.automated_message_on_signup_conversation_name = Some("Welcome".to_string());
    }

    type Change = fn(&mut ArcadiaSettings);

    #[test]
    fn test_accepted_settings() {
        let accepted: [(&str, Change); 6] = [
            ("lowest values", |_| {}),
            ("complete automated message", set_automated_message),
            ("equal minimum and maximum costs", |settings| {
                settings.torrent_bonus_points_cost_min = 5;
                settings.torrent_bonus_points_cost_max = 5;
            }),
            ("inactive users banned after 1 day", |settings| {
                settings.inactive_user_ban_after_days = Some(1);
            }),
            ("hit and run warnings with a message", |settings| {
                settings.seed_time_requirement_hours = Some(1);
                settings.hit_and_run_warning_threshold = Some(1);
                settings.hit_and_run_warning_message = Some("seed".to_string());
            }),
            ("icons for 0 and 100", |settings| {
                settings.rating_icons = rating_icons(&[100, 0]);
            }),
        ];
        for (case, change) in accepted {
            let mut settings = valid_settings();
            change(&mut settings);
            assert!(settings.validate().is_ok(), "{case}");
        }
    }

    #[test]
    fn test_refused_settings() {
        // each refusal is told apart by the setting its message starts with
        let refused: [(&str, Change); 21] = [
            ("All automated message", |settings| {
                set_automated_message(settings);
                settings.automated_message_on_signup = None;
            }),
            ("All automated message", |settings| {
                set_automated_message(settings);
                settings.automated_message_on_signup_sender_id = None;
            }),
            ("All automated message", |settings| {
                set_automated_message(settings);
                settings.automated_message_on_signup_locked = None;
            }),
            ("All automated message", |settings| {
                set_automated_message(settings);
                settings.automated_message_on_signup_conversation_name = None;
            }),
            (
                "torrent_bonus_points_cost_min must be greater",
                |settings| {
                    settings.torrent_bonus_points_cost_min = -1;
                },
            ),
            (
                "torrent_bonus_points_cost_max must be greater",
                |settings| {
                    settings.torrent_bonus_points_cost_max = -1;
                },
            ),
            ("torrent_bonus_points_cost_min must be less", |settings| {
                settings.torrent_bonus_points_cost_min = 6;
                settings.torrent_bonus_points_cost_max = 5;
            }),
            ("inactive_user_ban_after_days", |settings| {
                settings.inactive_user_ban_after_days = Some(0);
            }),
            ("invitation_expiration_days", |settings| {
                settings.invitation_expiration_days = 0;
            }),
            ("reseed_requestable_after_hours", |settings| {
                settings.reseed_requestable_after_hours = 0;
            }),
            ("seed_time_requirement_hours", |settings| {
                settings.seed_time_requirement_hours = Some(0);
            }),
            ("hit_and_run_notification_after_hours", |settings| {
                settings.hit_and_run_notification_after_hours = 0;
            }),
            ("hit_and_run_confirmation_after_hours", |settings| {
                settings.hit_and_run_confirmation_after_hours = 0;
            }),
            ("hit_and_run_warning_threshold", |settings| {
                settings.hit_and_run_warning_threshold = Some(0);
            }),
            ("hit_and_run_warning_duration_days", |settings| {
                settings.hit_and_run_warning_duration_days = 0;
            }),
            ("hit_and_run_warning_message", |settings| {
                settings.hit_and_run_warning_threshold = Some(1);
                settings.hit_and_run_warning_message = Some(" ".to_string());
            }),
            ("global_snatch_bonus_points_cost_factor", |settings| {
                settings.global_snatch_bonus_points_cost_factor = -1;
            }),
            ("global_snatch_bonus_points_reward_factor", |settings| {
                settings.global_snatch_bonus_points_reward_factor = -1;
            }),
            ("rating_icons", |settings| {
                settings.rating_icons = rating_icons(&[1, 50]);
            }),
            ("rating_icons", |settings| {
                settings.rating_icons = rating_icons(&[0, 101]);
            }),
            ("rating_icons", |settings| {
                settings.rating_icons = rating_icons(&[0, -1]);
            }),
        ];
        for (index, (message_start, change)) in refused.into_iter().enumerate() {
            let mut settings = valid_settings();
            change(&mut settings);
            match settings.validate() {
                Err(Error::InvalidArcadiaSettings(message)) => {
                    assert!(
                        message.starts_with(message_start),
                        "case {index}: {message}"
                    );
                }
                result => panic!("case {index} ({message_start}): {result:?}"),
            }
        }
    }
}
