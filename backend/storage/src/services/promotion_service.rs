use crate::models::user::{UserClass, UserWithStats};
use chrono::Utc;

/// Check if a user meets all the requirements for a specific user class.
pub fn meets_requirements(user: &UserWithStats, class: &UserClass) -> bool {
    let account_age_days = (Utc::now() - user.created_at).num_days();
    if account_age_days < class.required_account_age_in_days as i64 {
        return false;
    }

    if class.required_ratio > 0.0 {
        let ratio = user.uploaded as f64 / user.downloaded as f64;
        if ratio < class.required_ratio {
            return false;
        }
    }

    if user.uploaded < class.required_uploaded {
        return false;
    }

    if user.downloaded < class.required_downloaded {
        return false;
    }

    if user.snatched < class.required_torrent_snatched {
        return false;
    }

    if user.forum_posts < class.required_forum_posts {
        return false;
    }

    if user.seeding_size < class.required_seeding_size {
        return false;
    }

    if user.average_seeding_time < i64::from(class.required_average_seeding_time_in_hours) * 3600 {
        return false;
    }

    if user.torrent_uploads < class.required_torrent_uploads {
        return false;
    }

    if user.torrent_uploads_in_unique_title_groups
        < class.required_torrent_uploads_in_unique_title_groups
    {
        return false;
    }

    if user.title_group_comments < class.required_title_group_comments {
        return false;
    }

    if user.forum_posts_in_unique_threads < class.required_forum_posts_in_unique_threads {
        return false;
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    // every threshold is different, so comparing a stat with the threshold of another one fails
    fn class() -> UserClass {
        UserClass {
            name: "power_user".to_string(),
            new_permissions: vec![],
            max_snatches_per_day: None,
            automatic_promotion: true,
            automatic_demotion: true,
            promotion_allowed_while_warned: false,
            previous_user_class: Some("user".to_string()),
            required_account_age_in_days: 30,
            required_ratio: 0.0,
            required_torrent_uploads: 11,
            required_torrent_uploads_in_unique_title_groups: 7,
            required_uploaded: 5_000_000_000,
            required_torrent_snatched: 13,
            required_downloaded: 2_000_000_000,
            required_forum_posts: 19,
            required_forum_posts_in_unique_threads: 5,
            required_title_group_comments: 3,
            required_seeding_size: 10_000_000_000,
            required_average_seeding_time_in_hours: 72,
            promotion_cost_bonus_points: 500,
        }
    }

    fn user_exactly_at_the_thresholds() -> UserWithStats {
        UserWithStats {
            id: 1,
            class_name: "user".to_string(),
            class_locked: false,
            warned: false,
            bonus_points: 0,
            created_at: Utc::now() - Duration::days(30),
            uploaded: 5_000_000_000,
            downloaded: 2_000_000_000,
            snatched: 13,
            forum_posts: 19,
            seeding_size: 10_000_000_000,
            average_seeding_time: 72 * 3600,
            torrent_uploads: 11,
            torrent_uploads_in_unique_title_groups: 7,
            title_group_comments: 3,
            forum_posts_in_unique_threads: 5,
        }
    }

    #[test]
    fn test_every_requirement_is_met_at_its_threshold_and_not_just_below() {
        assert!(meets_requirements(
            &user_exactly_at_the_thresholds(),
            &class()
        ));

        type LowerStat = fn(&mut UserWithStats);
        let just_below: [(&str, LowerStat); 11] = [
            ("account age", |user| user.created_at += Duration::hours(1)),
            ("uploaded", |user| user.uploaded -= 1),
            ("downloaded", |user| user.downloaded -= 1),
            ("snatched", |user| user.snatched -= 1),
            ("forum posts", |user| user.forum_posts -= 1),
            ("seeding size", |user| user.seeding_size -= 1),
            ("average seeding time", |user| {
                user.average_seeding_time -= 1;
            }),
            ("torrent uploads", |user| user.torrent_uploads -= 1),
            ("torrent uploads in unique title groups", |user| {
                user.torrent_uploads_in_unique_title_groups -= 1;
            }),
            ("title group comments", |user| {
                user.title_group_comments -= 1;
            }),
            ("forum posts in unique threads", |user| {
                user.forum_posts_in_unique_threads -= 1;
            }),
        ];
        for (requirement, lower_stat) in just_below {
            let mut user = user_exactly_at_the_thresholds();
            lower_stat(&mut user);
            assert!(!meets_requirements(&user, &class()), "{requirement}");
        }
    }

    #[test]
    fn test_required_ratio() {
        for (uploaded, downloaded, required_ratio, expected) in [
            (1_500, 1_000, 1.5, true),
            (1_499, 1_000, 1.5, false),
            (2_000, 1_000, 1.5, true),
            (0, 1_000, 0.1, false),
            // nothing was downloaded, the ratio is infinite
            (1, 0, 1.5, true),
            // no ratio is required
            (0, 1_000, 0.0, true),
        ] {
            let user = UserWithStats {
                uploaded,
                downloaded,
                ..user_exactly_at_the_thresholds()
            };
            let class = UserClass {
                required_ratio,
                required_uploaded: 0,
                required_downloaded: 0,
                ..class()
            };
            assert_eq!(
                meets_requirements(&user, &class),
                expected,
                "{uploaded} / {downloaded}, {required_ratio} required"
            );
        }
    }
}
