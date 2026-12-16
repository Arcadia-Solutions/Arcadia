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
