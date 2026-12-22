use arcadia_common::error::{Error, Result};
use std::collections::HashSet;

use super::{Validate, require_not_blank};
use crate::models::user_badge::{
    EditedUserBadge, EditedUserBadgeCategory, ReorderUserBadges, UserBadgeCriteria, UserBadgeType,
    UserCreatedUserBadge, UserCreatedUserBadgeCategory,
};
use crate::utils::tag_expression::parse_tag_expression;

fn validate_badge_criteria_shape(
    badge_type: &UserBadgeType,
    criteria: Option<&serde_json::Value>,
) -> Result<()> {
    match (badge_type, criteria) {
        (UserBadgeType::Manual, None) => Ok(()),
        (UserBadgeType::Manual, Some(_)) | (_, None) => Err(Error::UserBadgeCriteriaMismatch),
        (badge_type, Some(value)) => {
            let parsed: UserBadgeCriteria = serde_json::from_value(value.clone())
                .map_err(|_| Error::UserBadgeCriteriaMismatch)?;
            let shapes_match = matches!(
                (badge_type, &parsed),
                (
                    UserBadgeType::TorrentsUploaded,
                    UserBadgeCriteria::TorrentsUploaded { .. }
                ) | (
                    UserBadgeType::ForumPosts,
                    UserBadgeCriteria::ForumPosts { .. }
                ) | (
                    UserBadgeType::ForumThreads,
                    UserBadgeCriteria::ForumThreads { .. }
                ) | (
                    UserBadgeType::AdventCalendarDoors,
                    UserBadgeCriteria::AdventCalendarDoors { .. }
                ) | (
                    UserBadgeType::AccountAge,
                    UserBadgeCriteria::AccountAge { .. }
                ) | (
                    UserBadgeType::TitleGroupRatings,
                    UserBadgeCriteria::TitleGroupRatings { .. }
                )
            );
            if !shapes_match {
                return Err(Error::UserBadgeCriteriaMismatch);
            }
            // an invalid tag expression would make the badge evaluation skip the badge
            if let UserBadgeCriteria::TorrentsUploaded { search, .. }
            | UserBadgeCriteria::TitleGroupRatings { search, .. } = &parsed
                && let Some(tags) = &search.title_group_tags
            {
                parse_tag_expression(tags).map_err(Error::InvalidTagExpression)?;
            }
            Ok(())
        }
    }
}

impl Validate for UserCreatedUserBadgeCategory {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::UserBadgeCategoryNameEmpty)
    }
}

impl Validate for EditedUserBadgeCategory {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::UserBadgeCategoryNameEmpty)
    }
}

impl Validate for UserCreatedUserBadge {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::UserBadgeNameEmpty)?;
        validate_badge_criteria_shape(&self.badge_type, self.criteria.as_ref())
    }
}

impl Validate for EditedUserBadge {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::UserBadgeNameEmpty)?;
        validate_badge_criteria_shape(&self.badge_type, self.criteria.as_ref())
    }
}

impl Validate for ReorderUserBadges {
    fn validate(&self) -> Result<()> {
        let mut ids = HashSet::new();
        if !self.badges.iter().all(|entry| ids.insert(entry.id)) {
            return Err(Error::DuplicateUserBadgeInReorder);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn torrents_uploaded_criteria() -> serde_json::Value {
        json!({
            "type": "torrents_uploaded",
            "search": {
                "title_group_include_empty_groups": false,
                "page": 1,
                "page_size": 1,
                "order_by_column": "torrent_created_at",
                "order_by_direction": "desc"
            },
            "minimum_title_group_amount": 2
        })
    }

    fn forum_posts_criteria() -> serde_json::Value {
        json!({
            "type": "forum_posts",
            "minimum_post_character_count": 30,
            "required_substring": null,
            "minimum_post_amount": 2
        })
    }

    fn forum_threads_criteria() -> serde_json::Value {
        json!({
            "type": "forum_threads",
            "minimum_thread_name_character_count": 10,
            "required_substring": null,
            "minimum_thread_amount": 1
        })
    }

    fn advent_calendar_doors_criteria() -> serde_json::Value {
        json!({
            "type": "advent_calendar_doors",
            "calendar_id": 1,
            "minimum_opened_door_amount": 24,
            "door_names": ["Day 24"]
        })
    }

    fn account_age_criteria() -> serde_json::Value {
        json!({
            "type": "account_age",
            "minimum_account_age_in_days": 365
        })
    }

    #[test]
    fn manual_without_criteria_is_ok() {
        assert!(validate_badge_criteria_shape(&UserBadgeType::Manual, None).is_ok());
    }

    #[test]
    fn manual_with_criteria_is_rejected() {
        let criteria = forum_posts_criteria();
        assert!(matches!(
            validate_badge_criteria_shape(&UserBadgeType::Manual, Some(&criteria)),
            Err(Error::UserBadgeCriteriaMismatch)
        ));
    }

    #[test]
    fn auto_badge_without_criteria_is_rejected() {
        assert!(matches!(
            validate_badge_criteria_shape(&UserBadgeType::ForumPosts, None),
            Err(Error::UserBadgeCriteriaMismatch)
        ));
    }

    #[test]
    fn matching_criteria_shape_is_ok() {
        let torrents = torrents_uploaded_criteria();
        let posts = forum_posts_criteria();
        let threads = forum_threads_criteria();
        let advent_calendar_doors = advent_calendar_doors_criteria();
        let account_age = account_age_criteria();
        assert!(
            validate_badge_criteria_shape(&UserBadgeType::TorrentsUploaded, Some(&torrents))
                .is_ok()
        );
        assert!(validate_badge_criteria_shape(&UserBadgeType::ForumPosts, Some(&posts)).is_ok());
        assert!(
            validate_badge_criteria_shape(&UserBadgeType::ForumThreads, Some(&threads)).is_ok()
        );
        assert!(
            validate_badge_criteria_shape(
                &UserBadgeType::AdventCalendarDoors,
                Some(&advent_calendar_doors)
            )
            .is_ok()
        );
        assert!(
            validate_badge_criteria_shape(&UserBadgeType::AccountAge, Some(&account_age)).is_ok()
        );
    }

    #[test]
    fn invalid_tag_expression_is_rejected() {
        let mut torrents = torrents_uploaded_criteria();
        torrents["search"]["title_group_tags"] = json!("(action");
        assert!(matches!(
            validate_badge_criteria_shape(&UserBadgeType::TorrentsUploaded, Some(&torrents)),
            Err(Error::InvalidTagExpression(_))
        ));
    }

    #[test]
    fn mismatched_tag_is_rejected() {
        let posts = forum_posts_criteria();
        assert!(matches!(
            validate_badge_criteria_shape(&UserBadgeType::TorrentsUploaded, Some(&posts)),
            Err(Error::UserBadgeCriteriaMismatch)
        ));

        let threads = forum_threads_criteria();
        assert!(matches!(
            validate_badge_criteria_shape(&UserBadgeType::ForumPosts, Some(&threads)),
            Err(Error::UserBadgeCriteriaMismatch)
        ));
    }

    #[test]
    fn malformed_criteria_is_rejected() {
        let garbage = json!({ "type": "unknown", "foo": 1 });
        assert!(matches!(
            validate_badge_criteria_shape(&UserBadgeType::ForumPosts, Some(&garbage)),
            Err(Error::UserBadgeCriteriaMismatch)
        ));
    }
}
