use std::collections::HashSet;

use crate::{
    connection_pool::ConnectionPool,
    models::{
        edition_group::{BookFormat, Source},
        title_group::{ContentType, TitleGroupCategory},
        torrent::{Language, TorrentSearch, VideoResolution},
        user_badge::{
            EditedUserBadge, EditedUserBadgeCategory, ReorderUserBadges, UserBadge,
            UserBadgeCategory, UserBadgeCriteria, UserBadgeListItem, UserBadgeType,
            UserCreatedUserBadge, UserCreatedUserBadgeCategory, UserEarnedBadge,
            UserEarnedBadgeWithDetails,
        },
    },
    utils::{tag_expression::parse_tag_expression, validate_badge_criteria_shape},
};
use arcadia_common::{
    error::{Error, Result},
    services::torrent_service::looks_like_url,
};

impl ConnectionPool {
    pub async fn create_user_badge_category(
        &self,
        category: &UserCreatedUserBadgeCategory,
        current_user_id: i32,
    ) -> Result<UserBadgeCategory> {
        if category.name.trim().is_empty() {
            return Err(Error::UserBadgeCategoryNameEmpty);
        }

        let created = sqlx::query_as!(
            UserBadgeCategory,
            r#"
                INSERT INTO user_badge_categories (name, created_by_id)
                VALUES ($1, $2)
                RETURNING id, name, created_at, created_by_id
            "#,
            category.name,
            current_user_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(Error::CouldNotCreateUserBadgeCategory)?;

        Ok(created)
    }

    pub async fn update_user_badge_category(
        &self,
        edited: &EditedUserBadgeCategory,
    ) -> Result<UserBadgeCategory> {
        if edited.name.trim().is_empty() {
            return Err(Error::UserBadgeCategoryNameEmpty);
        }

        let updated = sqlx::query_as!(
            UserBadgeCategory,
            r#"
                UPDATE user_badge_categories
                SET name = $1
                WHERE id = $2
                RETURNING id, name, created_at, created_by_id
            "#,
            edited.name,
            edited.id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => Error::UserBadgeCategoryNotFound,
            _ => Error::CouldNotUpdateUserBadgeCategory(e),
        })?;

        Ok(updated)
    }

    pub async fn delete_user_badge_category(&self, category_id: i32) -> Result<()> {
        let badge_count = sqlx::query_scalar!(
            r#"SELECT COUNT(*) AS "count!" FROM user_badges WHERE category_id = $1"#,
            category_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(Error::CouldNotDeleteUserBadgeCategory)?;

        if badge_count > 0 {
            return Err(Error::UserBadgeCategoryHasBadges);
        }

        let result = sqlx::query!(
            r#"DELETE FROM user_badge_categories WHERE id = $1"#,
            category_id
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotDeleteUserBadgeCategory)?;

        if result.rows_affected() == 0 {
            return Err(Error::UserBadgeCategoryNotFound);
        }

        Ok(())
    }

    pub async fn find_all_user_badge_categories(&self) -> Result<Vec<UserBadgeCategory>> {
        let categories = sqlx::query_as!(
            UserBadgeCategory,
            r#"
                SELECT id, name, created_at, created_by_id
                FROM user_badge_categories
                ORDER BY name ASC
            "#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::CouldNotFindUserBadgeCategories)?;

        Ok(categories)
    }

    pub async fn create_user_badge(
        &self,
        badge: &UserCreatedUserBadge,
        current_user_id: i32,
    ) -> Result<UserBadge> {
        if badge.name.trim().is_empty() {
            return Err(Error::UserBadgeNameEmpty);
        }
        if let Some(UserBadgeCriteria::AdventCalendarDoors { calendar_id, .. }) =
            validate_badge_criteria_shape(&badge.badge_type, badge.criteria.as_ref())?
        {
            self.find_advent_calendar(calendar_id).await?;
        }

        let created = sqlx::query_as!(
            UserBadge,
            r#"
                INSERT INTO user_badges (
                    name, description, image_url, category_id, badge_type,
                    is_secret, revoke_when_criteria_unmet, criteria, created_by_id, sort_order
                )
                -- a new badge is placed last in its category
                VALUES (
                    $1, $2, $3, $4, $5, $6, $7, $8, $9,
                    (SELECT COALESCE(MAX(sort_order) + 1, 0) FROM user_badges WHERE category_id = $4)
                )
                RETURNING
                    id, name, description, image_url, category_id,
                    badge_type AS "badge_type: UserBadgeType",
                    is_secret, revoke_when_criteria_unmet, criteria,
                    sort_order, created_at, created_by_id
            "#,
            badge.name,
            badge.description,
            badge.image_url,
            badge.category_id,
            &badge.badge_type as &UserBadgeType,
            badge.is_secret,
            badge.revoke_when_criteria_unmet,
            badge.criteria.as_ref(),
            current_user_id,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(Error::CouldNotCreateUserBadge)?;

        Ok(created)
    }

    pub async fn update_user_badge(&self, edited: &EditedUserBadge) -> Result<UserBadge> {
        if edited.name.trim().is_empty() {
            return Err(Error::UserBadgeNameEmpty);
        }
        if let Some(UserBadgeCriteria::AdventCalendarDoors { calendar_id, .. }) =
            validate_badge_criteria_shape(&edited.badge_type, edited.criteria.as_ref())?
        {
            self.find_advent_calendar(calendar_id).await?;
        }

        let updated = sqlx::query_as!(
            UserBadge,
            r#"
                UPDATE user_badges
                SET name = $1, description = $2, image_url = $3, category_id = $4,
                    badge_type = $5, is_secret = $6, revoke_when_criteria_unmet = $7,
                    criteria = $8
                WHERE id = $9
                RETURNING
                    id, name, description, image_url, category_id,
                    badge_type AS "badge_type: UserBadgeType",
                    is_secret, revoke_when_criteria_unmet, criteria,
                    sort_order, created_at, created_by_id
            "#,
            edited.name,
            edited.description,
            edited.image_url,
            edited.category_id,
            &edited.badge_type as &UserBadgeType,
            edited.is_secret,
            edited.revoke_when_criteria_unmet,
            edited.criteria.as_ref(),
            edited.id,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => Error::UserBadgeNotFound,
            _ => Error::CouldNotUpdateUserBadge(e),
        })?;

        Ok(updated)
    }

    pub async fn reorder_user_badges(&self, reorder: &ReorderUserBadges) -> Result<()> {
        let ids: Vec<i32> = reorder.badges.iter().map(|entry| entry.id).collect();
        let sort_orders: Vec<i16> = reorder
            .badges
            .iter()
            .map(|entry| entry.sort_order)
            .collect();

        if ids.iter().collect::<HashSet<_>>().len() != ids.len() {
            return Err(Error::DuplicateUserBadgeInReorder);
        }

        let mut tx = self.pool.begin().await?;

        let result = sqlx::query!(
            r#"
                UPDATE user_badges
                SET sort_order = new_values.sort_order
                FROM UNNEST($1::int[], $2::smallint[]) AS new_values(id, sort_order)
                WHERE user_badges.id = new_values.id
            "#,
            &ids,
            &sort_orders
        )
        .execute(&mut *tx)
        .await
        .map_err(Error::CouldNotUpdateUserBadge)?;

        if result.rows_affected() != ids.len() as u64 {
            // Dropping the transaction without committing rolls back the partial update.
            return Err(Error::UserBadgeNotFound);
        }

        tx.commit().await?;

        Ok(())
    }

    pub async fn delete_user_badge(&self, badge_id: i32) -> Result<()> {
        let result = sqlx::query!(r#"DELETE FROM user_badges WHERE id = $1"#, badge_id)
            .execute(&self.pool)
            .await
            .map_err(Error::CouldNotDeleteUserBadge)?;

        if result.rows_affected() == 0 {
            return Err(Error::UserBadgeNotFound);
        }

        Ok(())
    }

    pub async fn find_all_user_badges(
        &self,
        viewer_can_see_secret: bool,
    ) -> Result<Vec<UserBadgeListItem>> {
        let badges = sqlx::query_as!(
            UserBadge,
            r#"
                SELECT
                    id, name, description, image_url, category_id,
                    badge_type AS "badge_type: UserBadgeType",
                    is_secret, revoke_when_criteria_unmet, criteria,
                    sort_order, created_at, created_by_id
                FROM user_badges
                ORDER BY sort_order, id
            "#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::CouldNotFindUserBadges)?;

        let items = badges
            .into_iter()
            .map(|b| {
                if b.is_secret && !viewer_can_see_secret {
                    UserBadgeListItem::Hidden {
                        id: b.id,
                        is_secret: true,
                    }
                } else {
                    UserBadgeListItem::Visible(b)
                }
            })
            .collect();

        Ok(items)
    }

    pub async fn find_all_user_badges_full(&self) -> Result<Vec<UserBadge>> {
        let badges = sqlx::query_as!(
            UserBadge,
            r#"
                SELECT
                    id, name, description, image_url, category_id,
                    badge_type AS "badge_type: UserBadgeType",
                    is_secret, revoke_when_criteria_unmet, criteria,
                    sort_order, created_at, created_by_id
                FROM user_badges
                ORDER BY id ASC
            "#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::CouldNotFindUserBadges)?;

        Ok(badges)
    }

    /// Most recently earned first, every earned badge is returned when `limit` is None
    pub async fn find_user_earned_badges(
        &self,
        user_id: i32,
        limit: Option<i64>,
    ) -> Result<Vec<UserEarnedBadgeWithDetails>> {
        let rows = sqlx::query_as!(
            UserEarnedBadgeWithDetails,
            r#"
                SELECT
                    ueb.id, ueb.user_id, ueb.badge_id, ueb.awarded_at,
                    ueb.awarded_by_id, ueb.note,
                    ub.name AS badge_name,
                    ub.description AS badge_description,
                    ub.image_url AS badge_image_url,
                    ub.category_id AS badge_category_id,
                    ub.badge_type AS "badge_type: UserBadgeType",
                    ub.is_secret AS badge_is_secret
                FROM user_earned_badges ueb
                JOIN user_badges ub ON ub.id = ueb.badge_id
                WHERE ueb.user_id = $1
                ORDER BY ueb.awarded_at DESC
                LIMIT $2
            "#,
            user_id,
            limit
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::CouldNotFindUserBadges)?;

        Ok(rows)
    }

    pub async fn award_user_badge(
        &self,
        user_id: i32,
        badge_id: i32,
        awarded_by_id: Option<i32>,
        note: Option<&str>,
    ) -> Result<UserEarnedBadge> {
        let inserted = sqlx::query_as!(
            UserEarnedBadge,
            r#"
                INSERT INTO user_earned_badges (user_id, badge_id, awarded_by_id, note)
                VALUES ($1, $2, $3, $4)
                ON CONFLICT (user_id, badge_id) DO NOTHING
                RETURNING id, user_id, badge_id, awarded_at, awarded_by_id, note
            "#,
            user_id,
            badge_id,
            awarded_by_id,
            note,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::CouldNotAwardUserBadge)?;

        match inserted {
            Some(row) => Ok(row),
            None => Err(Error::UserAlreadyHasBadge),
        }
    }

    pub async fn revoke_user_earned_badge(&self, user_earned_badge_id: i32) -> Result<()> {
        let result = sqlx::query!(
            r#"DELETE FROM user_earned_badges WHERE id = $1"#,
            user_earned_badge_id
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotRevokeUserBadge)?;

        if result.rows_affected() == 0 {
            return Err(Error::UserEarnedBadgeNotFound);
        }

        Ok(())
    }

    pub async fn revoke_auto_earned_badge(&self, user_id: i32, badge_id: i32) -> Result<bool> {
        let result = sqlx::query!(
            r#"
                DELETE FROM user_earned_badges
                WHERE user_id = $1 AND badge_id = $2 AND awarded_by_id IS NULL
            "#,
            user_id,
            badge_id,
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotRevokeUserBadge)?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn find_user_ids_with_badge(&self, badge_id: i32) -> Result<Vec<(i32, Option<i32>)>> {
        let rows = sqlx::query!(
            r#"
                SELECT user_id, awarded_by_id
                FROM user_earned_badges
                WHERE badge_id = $1
            "#,
            badge_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::CouldNotFindUserBadges)?;

        Ok(rows
            .into_iter()
            .map(|row| (row.user_id, row.awarded_by_id))
            .collect())
    }

    /// Without a rating range, counts the matching title groups uploaded by each user.
    /// With one, counts the matching title groups each user rated within that range (inclusive).
    pub async fn find_qualifying_title_group_search_user_ids(
        &self,
        form: &TorrentSearch,
        minimum_title_group_amount: i64,
        rating_range: Option<(i16, i16)>,
    ) -> Result<Vec<i32>> {
        let (name_filter, external_link_filter) = match &form.title_group_name {
            Some(s) => {
                let input = s.trim();
                if input.is_empty() {
                    (None, None)
                } else if looks_like_url(input) {
                    (None, Some(input.trim_end_matches('/').to_string()))
                } else {
                    (Some(input.to_string()), None)
                }
            }
            None => (None, None),
        };

        let tag_filter_jsonb: Option<serde_json::Value> = match &form.title_group_tags {
            Some(s) => parse_tag_expression(s).map_err(Error::InvalidTagExpression)?,
            None => None,
        };

        let ids = sqlx::query_scalar!(
            r#"
            WITH matching AS (
              SELECT DISTINCT tg.id AS title_group_id, t.created_by_id AS torrent_created_by_id
              FROM title_groups tg
              LEFT JOIN series s ON s.id = tg.series_id
              LEFT JOIN edition_groups eg ON eg.title_group_id = tg.id
              LEFT JOIN torrents t ON t.edition_group_id = eg.id AND t.deleted_at IS NULL
              WHERE ($1::BOOLEAN IS NULL OR t.staff_checked = $1)
              AND ($2::BOOLEAN IS NULL OR EXISTS (SELECT 1 FROM torrent_reports tr WHERE tr.reported_torrent_id = t.id) = $2)
              AND ($17::BOOLEAN IS NULL OR (NULLIF(t.trumpable, '') IS NOT NULL) = $17)
              AND (
                $3::BIGINT IS NULL OR
                EXISTS (SELECT 1 FROM affiliated_artists aa WHERE aa.title_group_id = tg.id AND aa.artist_id = $3)
              )
              AND (
                $4::TEXT IS NULL OR
                tg.name ILIKE '%' || $4 || '%' ESCAPE '\' OR
                s.name ILIKE '%' || $4 || '%' ESCAPE '\' OR
                EXISTS (SELECT 1 FROM unnest(tg.name_aliases) alias WHERE alias ILIKE '%' || $4 || '%')
              )
              AND (
                $5::TEXT IS NULL
                OR EXISTS (
                    SELECT 1 FROM unnest(tg.external_links) link
                    WHERE rtrim(link, '/') = $5
                )
              )
              AND ($6::BOOLEAN IS TRUE OR t.id IS NOT NULL)
              AND ($7::BIGINT IS NULL OR tg.series_id = $7)
              AND ($8::INT IS NULL OR
                EXISTS (SELECT 1 FROM collage_entry ce WHERE ce.title_group_id = tg.id AND ce.collage_id = $8)
              )
              AND (CARDINALITY($9::content_type_enum[]) = 0 OR tg.content_type = ANY($9))
              AND (CARDINALITY($10::title_group_category_enum[]) = 0 OR tg.category = ANY($10))
              AND (CARDINALITY($11::source_enum[]) = 0 OR eg.source = ANY($11))
              AND (CARDINALITY($20::book_format_enum[]) = 0 OR eg.book_format = ANY($20))
              AND (CARDINALITY($12::video_resolution_enum[]) = 0 OR t.video_resolution = ANY($12))
              AND (CARDINALITY($13::language_enum[]) = 0 OR t.languages && $13)
              AND (
                $14::INT IS NULL OR
                EXISTS (
                    SELECT 1 FROM torrent_activities ta
                    WHERE ta.torrent_id = t.id
                      AND ta.user_id = $14
                      AND ta.completed_at IS NOT NULL
                )
              )
              AND (
                $15::JSONB IS NULL OR
                EXISTS (
                    SELECT 1
                    FROM jsonb_array_elements($15) AS clause, (
                        SELECT ARRAY(
                            SELECT tag.name FROM title_group_applied_tags tat
                            JOIN title_group_tags tag ON tag.id = tat.tag_id
                            WHERE tat.title_group_id = tg.id AND tag.deleted_at IS NULL
                        ) AS names
                    ) title_group_tag_names
                    WHERE COALESCE(ARRAY(SELECT jsonb_array_elements_text(clause->'include'))::varchar[], '{}') <@ title_group_tag_names.names
                    AND NOT title_group_tag_names.names && COALESCE(ARRAY(SELECT jsonb_array_elements_text(clause->'exclude'))::varchar[], '{}')
                )
              )
            ),
            contributions AS (
              SELECT torrent_created_by_id AS user_id, title_group_id
              FROM matching
              WHERE $18::SMALLINT IS NULL AND torrent_created_by_id IS NOT NULL
              UNION ALL
              SELECT ratings.user_id, ratings.title_group_id
              FROM title_group_ratings ratings
              WHERE ratings.rating BETWEEN $18 AND $19
                AND ratings.title_group_id IN (SELECT title_group_id FROM matching)
            )
            SELECT contributions.user_id AS "user_id!"
            FROM contributions
            JOIN users u ON u.id = contributions.user_id AND u.banned = FALSE
            GROUP BY contributions.user_id
            HAVING COUNT(DISTINCT contributions.title_group_id) >= $16
            "#,
            form.torrent_staff_checked,
            form.torrent_reported,
            form.artist_id,
            name_filter,
            external_link_filter,
            form.title_group_include_empty_groups,
            form.series_id,
            form.collage_id,
            form.title_group_content_type.as_slice() as &[ContentType],
            form.title_group_category.as_slice() as &[TitleGroupCategory],
            form.edition_group_source.as_slice() as &[Source],
            form.torrent_video_resolution.as_slice() as &[VideoResolution],
            form.torrent_language.as_slice() as &[Language],
            form.torrent_snatched_by_id,
            tag_filter_jsonb,
            minimum_title_group_amount,
            form.torrent_trumpable,
            rating_range.map(|(minimum_rating, _)| minimum_rating),
            rating_range.map(|(_, maximum_rating)| maximum_rating),
            form.edition_group_book_format.as_slice() as &[BookFormat],
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| Error::ErrorSearchingForTorrents(e.to_string()))?;

        Ok(ids)
    }

    pub async fn find_qualifying_forum_post_user_ids(
        &self,
        minimum_post_character_count: i32,
        required_substring: Option<&str>,
        minimum_post_amount: i32,
    ) -> Result<Vec<i32>> {
        let ids = sqlx::query_scalar!(
            r#"
                SELECT fp.created_by_id AS "user_id!"
                FROM forum_posts fp
                JOIN users u ON u.id = fp.created_by_id AND u.banned = FALSE
                WHERE char_length(fp.content) >= $1
                  AND ($2::TEXT IS NULL OR fp.content ILIKE '%' || $2 || '%')
                GROUP BY fp.created_by_id
                HAVING COUNT(*) >= $3
            "#,
            minimum_post_character_count as i64,
            required_substring,
            i64::from(minimum_post_amount),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::CouldNotFindUserBadges)?;

        Ok(ids)
    }

    pub async fn find_qualifying_forum_thread_user_ids(
        &self,
        minimum_thread_name_character_count: i32,
        required_substring: Option<&str>,
        minimum_thread_amount: i32,
    ) -> Result<Vec<i32>> {
        let ids = sqlx::query_scalar!(
            r#"
                SELECT ft.created_by_id AS "user_id!"
                FROM forum_threads ft
                JOIN users u ON u.id = ft.created_by_id AND u.banned = FALSE
                WHERE char_length(ft.name) >= $1
                  AND ($2::TEXT IS NULL OR ft.name ILIKE '%' || $2 || '%')
                GROUP BY ft.created_by_id
                HAVING COUNT(*) >= $3
            "#,
            minimum_thread_name_character_count as i64,
            required_substring,
            i64::from(minimum_thread_amount),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::CouldNotFindUserBadges)?;

        Ok(ids)
    }

    pub async fn find_qualifying_advent_calendar_door_user_ids(
        &self,
        calendar_id: i32,
        minimum_opened_door_amount: i32,
        door_names: &[String],
    ) -> Result<Vec<i32>> {
        let ids = sqlx::query_scalar!(
            r#"
                SELECT openings.user_id AS "user_id!"
                FROM advent_calendar_door_openings openings
                JOIN advent_calendar_doors doors ON doors.id = openings.door_id
                JOIN users u ON u.id = openings.user_id AND u.banned = FALSE
                WHERE doors.calendar_id = $1
                  AND (CARDINALITY($3::TEXT[]) = 0 OR doors.name = ANY($3))
                GROUP BY openings.user_id
                HAVING COUNT(*) >= $2
            "#,
            calendar_id,
            i64::from(minimum_opened_door_amount),
            door_names,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::CouldNotFindUserBadges)?;

        Ok(ids)
    }

    pub async fn find_qualifying_account_age_user_ids(
        &self,
        minimum_account_age_in_days: i32,
    ) -> Result<Vec<i32>> {
        let ids = sqlx::query_scalar!(
            r#"
                SELECT id AS "user_id!"
                FROM users
                WHERE banned = FALSE
                  AND created_at <= NOW() - make_interval(days => $1)
            "#,
            minimum_account_age_in_days,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Error::CouldNotFindUserBadges)?;

        Ok(ids)
    }
}
