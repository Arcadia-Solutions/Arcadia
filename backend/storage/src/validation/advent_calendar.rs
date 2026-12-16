use arcadia_common::error::{Error, Result};

use super::Validate;
use crate::models::advent_calendar::{AdventCalendarRewardDistribution, UserCreatedAdventCalendar};

// keeps the event end far from the date limits, which would break the calendar for every user
const MAXIMUM_DOOR_DURATION_MINUTES: i32 = 365 * 24 * 60;
const MAXIMUM_GRACE_HOURS: i32 = 365 * 24;
// users.invitations is a SMALLINT, a large reward would overflow it and make the door fail to open
const MAXIMUM_INVITATIONS_REWARD: i64 = 100;
// same for the other rewards, keeps the user balances far from their column limits
const MAXIMUM_FREELEECH_TOKENS_REWARD: i64 = 1_000_000;
const MAXIMUM_BYTES_REWARD: i64 = 1 << 60;
const MAXIMUM_BONUS_POINTS_REWARD: i64 = 1 << 60;

impl Validate for UserCreatedAdventCalendar {
    fn validate(&self) -> Result<()> {
        let invalid = |message: String| Err(Error::InvalidAdventCalendar(message));

        if self.name.trim().is_empty() {
            return invalid("the name must not be empty".to_string());
        }
        if self.button_text.trim().is_empty() || self.button_text.chars().count() > 50 {
            return invalid("the button text must be between 1 and 50 characters".to_string());
        }
        if !(0..=MAXIMUM_GRACE_HOURS).contains(&self.late_opening_grace_hours) {
            return invalid(format!(
                "the grace period must be between 0 and {MAXIMUM_GRACE_HOURS} hours"
            ));
        }
        if self.doors.is_empty() {
            return invalid("the calendar must have at least one door".to_string());
        }

        for door in self.doors.iter().map(|door| &door.settings) {
            if door.name.trim().is_empty() {
                return invalid("every door must have a name".to_string());
            }
            if !(1..=MAXIMUM_DOOR_DURATION_MINUTES).contains(&door.duration_minutes) {
                return invalid(format!(
                    "the duration of {} must be between 1 minute and 1 year",
                    door.name
                ));
            }
            let rewards = [
                (
                    "upload",
                    door.upload_min,
                    door.upload_max,
                    door.upload_distribution,
                    MAXIMUM_BYTES_REWARD,
                ),
                (
                    "download removed",
                    door.download_removed_min,
                    door.download_removed_max,
                    door.download_removed_distribution,
                    MAXIMUM_BYTES_REWARD,
                ),
                (
                    "freeleech tokens",
                    door.freeleech_tokens_min,
                    door.freeleech_tokens_max,
                    door.freeleech_tokens_distribution,
                    MAXIMUM_FREELEECH_TOKENS_REWARD,
                ),
                (
                    "invitations",
                    door.invitations_min,
                    door.invitations_max,
                    door.invitations_distribution,
                    MAXIMUM_INVITATIONS_REWARD,
                ),
                (
                    "bonus points",
                    door.bonus_points_min,
                    door.bonus_points_max,
                    door.bonus_points_distribution,
                    MAXIMUM_BONUS_POINTS_REWARD,
                ),
            ];
            for (reward_name, min, max, distribution, maximum_allowed) in rewards {
                if min < 0 || max < min {
                    return invalid(format!(
                        "the {reward_name} bounds of {} must satisfy 0 <= min <= max",
                        door.name
                    ));
                }
                if distribution == AdventCalendarRewardDistribution::Logarithmic && min < 1 {
                    return invalid(format!(
                        "the logarithmic {reward_name} reward of {} must have a minimum of at least 1",
                        door.name
                    ));
                }
                if max > maximum_allowed {
                    return invalid(format!(
                        "the {reward_name} reward of {} is too large",
                        door.name
                    ));
                }
            }
        }
        Ok(())
    }
}
