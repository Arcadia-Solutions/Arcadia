use crate::models::advent_calendar::{
    AdventCalendar, AdventCalendarDoorForUser, AdventCalendarDoorOpening,
    AdventCalendarDoorOpeningResult, AdventCalendarDoorState, AdventCalendarLateOpeningPolicy,
    PublishedAdventCalendar,
};
use arcadia_common::error::{Error, Result};
use chrono::{DateTime, Duration, Utc};

/// Chains the door durations from the calendar start, returning the (start, end) window of each door
pub fn door_windows(
    starts_at: DateTime<Utc>,
    durations_minutes: impl IntoIterator<Item = i32>,
) -> Vec<(DateTime<Utc>, DateTime<Utc>)> {
    let mut door_start = starts_at;
    durations_minutes
        .into_iter()
        .map(|duration| {
            let door_end = door_start + Duration::minutes(duration as i64);
            let window = (door_start, door_end);
            door_start = door_end;
            window
        })
        .collect()
}

/// The last moment a door can be opened, depending on the calendar's late opening policy
pub fn door_openable_until(
    door_end: DateTime<Utc>,
    event_end: DateTime<Utc>,
    policy: AdventCalendarLateOpeningPolicy,
    grace_hours: i32,
) -> DateTime<Utc> {
    match policy {
        AdventCalendarLateOpeningPolicy::DuringDoorWindow => door_end,
        AdventCalendarLateOpeningPolicy::GracePeriod => {
            door_end + Duration::hours(grace_hours as i64)
        }
        AdventCalendarLateOpeningPolicy::UntilEventEnd => event_end,
    }
}

/// Builds the calendar as seen by a user: door windows, states, and the content of the doors they opened
pub fn build_published_advent_calendar(
    calendar: AdventCalendar,
    openings: &[AdventCalendarDoorOpening],
    now: DateTime<Utc>,
) -> PublishedAdventCalendar {
    let windows = door_windows(
        calendar.starts_at,
        calendar
            .doors
            .iter()
            .map(|door| door.settings.duration_minutes),
    );
    let ends_at = windows
        .last()
        .map_or(calendar.starts_at, |(_, door_end)| *door_end);

    let doors = calendar
        .doors
        .0
        .into_iter()
        .zip(windows)
        .map(|(door, (starts_at, door_end))| {
            let openable_until = door_openable_until(
                door_end,
                ends_at,
                calendar.late_opening_policy,
                calendar.late_opening_grace_hours,
            );
            let opening = openings
                .iter()
                .find(|opening| opening.door_id == door.id)
                .map(|opening| AdventCalendarDoorOpeningResult {
                    opening_message: door.settings.opening_message.clone(),
                    upload: opening.upload,
                    download_removed: opening.download_removed,
                    freeleech_tokens: opening.freeleech_tokens,
                    invitations: opening.invitations,
                    bonus_points: opening.bonus_points,
                });
            let state = if opening.is_some() {
                AdventCalendarDoorState::Opened
            } else if now < starts_at {
                AdventCalendarDoorState::Locked
            } else if now < openable_until {
                AdventCalendarDoorState::Openable
            } else {
                AdventCalendarDoorState::Missed
            };
            AdventCalendarDoorForUser {
                id: door.id,
                position: door.position,
                name: door.settings.name,
                image_url: door.settings.image_url,
                starts_at,
                ends_at: door_end,
                openable_until,
                requires_passphrase: door.settings.passphrase.is_some(),
                locked_message: door.settings.locked_message.filter(|_| {
                    door.settings.passphrase.is_some() && state == AdventCalendarDoorState::Openable
                }),
                state,
                opening,
            }
        })
        .collect();

    PublishedAdventCalendar {
        id: calendar.id,
        name: calendar.name,
        top_message: calendar.top_message,
        starts_at: calendar.starts_at,
        ends_at,
        doors,
    }
}

/// Checks that the door belongs to the calendar, can be opened right now, and that the passphrase is right
pub fn check_advent_calendar_door_openable(
    calendar: AdventCalendar,
    door_id: i32,
    given_passphrase: Option<&str>,
    now: DateTime<Utc>,
) -> Result<()> {
    let expected_passphrase = calendar
        .doors
        .iter()
        .find(|door| door.id == door_id)
        .ok_or(Error::AdventCalendarDoorNotFound)?
        .settings
        .passphrase
        .clone();
    // the openings are left out, opening the same door twice is prevented when inserting the opening
    let published_calendar = build_published_advent_calendar(calendar, &[], now);
    if published_calendar
        .doors
        .iter()
        .find(|door| door.id == door_id)
        .is_none_or(|door| door.state != AdventCalendarDoorState::Openable)
    {
        return Err(Error::AdventCalendarDoorNotOpenable);
    }
    // ignores case and surrounding whitespace
    if let Some(expected_passphrase) = expected_passphrase
        && expected_passphrase.trim().to_lowercase()
            != given_passphrase.unwrap_or_default().trim().to_lowercase()
    {
        return Err(Error::WrongAdventCalendarDoorPassphrase);
    }
    Ok(())
}
