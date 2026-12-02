use crate::connection_pool::ConnectionPool;
use crate::models::common::PaginatedResults;
use crate::models::subscription::{
    ArtistSubscription, CollageSubscription, ForumSubCategorySubscription, ForumThreadSubscription,
    SearchSubscriptionsQuery, TitleGroupSubscription,
};
use crate::models::title_group::TitleGroupHierarchyLite;
use arcadia_common::error::{Error, Result};
use chrono::{DateTime, Utc};
use sqlx::types::Json;
use std::collections::HashMap;

impl ConnectionPool {
    pub async fn find_subscription_forum_sub_category_threads(
        &self,
        current_user_id: i32,
        query: &SearchSubscriptionsQuery,
    ) -> Result<PaginatedResults<ForumSubCategorySubscription>> {
        let page_size = query.page_size as i64;
        let offset = (query.page as i64 - 1).max(0) * page_size;

        let total_items = sqlx::query_scalar!(
            r#"
                SELECT COUNT(*)::BIGINT AS "count!"
                FROM subscriptions_forum_sub_category_threads s
                WHERE s.user_id = $1 AND s.forum_sub_category_id NOT IN (SELECT * FROM forum_hidden_sub_category_ids($1))
            "#,
            current_user_id
        )
        .fetch_one(&self.pool)
        .await?;

        let order_by_column = query.order_by_column.to_string();
        let order_by_direction = query.order_by_direction.to_string();
        let results = sqlx::query_as!(
            ForumSubCategorySubscription,
            r#"
                SELECT fsc.id, fsc.name, s.created_at AS subscribed_at
                FROM subscriptions_forum_sub_category_threads s
                JOIN forum_sub_categories fsc ON fsc.id = s.forum_sub_category_id
                WHERE s.user_id = $1 AND fsc.id NOT IN (SELECT * FROM forum_hidden_sub_category_ids($1))
                ORDER BY
                    CASE WHEN $4 = 'name' AND $5 = 'asc' THEN fsc.name END ASC,
                    CASE WHEN $4 = 'name' AND $5 = 'desc' THEN fsc.name END DESC,
                    CASE WHEN $4 = 'subscribed_at' AND $5 = 'asc' THEN s.created_at END ASC,
                    CASE WHEN $4 = 'subscribed_at' AND $5 = 'desc' THEN s.created_at END DESC,
                    s.id DESC
                LIMIT $2 OFFSET $3
            "#,
            current_user_id,
            page_size,
            offset,
            order_by_column,
            order_by_direction
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(PaginatedResults {
            results,
            page: query.page,
            page_size: query.page_size,
            total_items,
        })
    }

    pub async fn create_subscription_forum_sub_category_threads(
        &self,
        forum_sub_category_id: i32,
        current_user_id: i32,
    ) -> Result<()> {
        sqlx::query!(
            r#"
                INSERT INTO subscriptions_forum_sub_category_threads (user_id, forum_sub_category_id)
                VALUES ($1, $2)
            "#,
            current_user_id,
            forum_sub_category_id
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotCreateSubscription)?;

        Ok(())
    }

    pub async fn delete_subscription_forum_sub_category_threads(
        &self,
        forum_sub_category_id: i32,
        current_user_id: i32,
    ) -> Result<()> {
        let _ = sqlx::query!(
            r#"
                DELETE FROM subscriptions_forum_sub_category_threads
                WHERE forum_sub_category_id = $1 AND user_id = $2;
            "#,
            forum_sub_category_id,
            current_user_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn find_subscription_forum_thread_posts(
        &self,
        current_user_id: i32,
        query: &SearchSubscriptionsQuery,
    ) -> Result<PaginatedResults<ForumThreadSubscription>> {
        let page_size = query.page_size as i64;
        let offset = (query.page as i64 - 1).max(0) * page_size;

        let total_items = sqlx::query_scalar!(
            r#"
                SELECT COUNT(*)::BIGINT AS "count!"
                FROM subscriptions_forum_thread_posts s
                JOIN forum_threads ft ON ft.id = s.forum_thread_id
                WHERE s.user_id = $1 AND ft.forum_sub_category_id NOT IN (SELECT * FROM forum_hidden_sub_category_ids($1))
            "#,
            current_user_id
        )
        .fetch_one(&self.pool)
        .await?;

        let order_by_column = query.order_by_column.to_string();
        let order_by_direction = query.order_by_direction.to_string();
        let results = sqlx::query_as!(
            ForumThreadSubscription,
            r#"
                SELECT ft.id, ft.forum_sub_category_id, ft.name, s.created_at AS subscribed_at
                FROM subscriptions_forum_thread_posts s
                JOIN forum_threads ft ON ft.id = s.forum_thread_id
                WHERE s.user_id = $1 AND ft.forum_sub_category_id NOT IN (SELECT * FROM forum_hidden_sub_category_ids($1))
                ORDER BY
                    CASE WHEN $4 = 'name' AND $5 = 'asc' THEN ft.name END ASC,
                    CASE WHEN $4 = 'name' AND $5 = 'desc' THEN ft.name END DESC,
                    CASE WHEN $4 = 'subscribed_at' AND $5 = 'asc' THEN s.created_at END ASC,
                    CASE WHEN $4 = 'subscribed_at' AND $5 = 'desc' THEN s.created_at END DESC,
                    s.id DESC
                LIMIT $2 OFFSET $3
            "#,
            current_user_id,
            page_size,
            offset,
            order_by_column,
            order_by_direction
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(PaginatedResults {
            results,
            page: query.page,
            page_size: query.page_size,
            total_items,
        })
    }

    pub async fn find_subscription_title_group_torrents(
        &self,
        current_user_id: i32,
        query: &SearchSubscriptionsQuery,
    ) -> Result<PaginatedResults<TitleGroupSubscription>> {
        let page_size = query.page_size as i64;
        let offset = (query.page as i64 - 1).max(0) * page_size;

        let total_items = sqlx::query_scalar!(
            r#"
                SELECT COUNT(*)::BIGINT AS "count!"
                FROM subscriptions_title_group_torrents s
                WHERE s.user_id = $1
            "#,
            current_user_id
        )
        .fetch_one(&self.pool)
        .await?;

        let subscriptions = sqlx::query!(
            r#"
                SELECT s.title_group_id, s.created_at
                FROM subscriptions_title_group_torrents s
                JOIN title_groups tg ON tg.id = s.title_group_id
                WHERE s.user_id = $1
                ORDER BY
                    CASE WHEN $4 = 'name' AND $5 = 'asc' THEN tg.name END ASC,
                    CASE WHEN $4 = 'name' AND $5 = 'desc' THEN tg.name END DESC,
                    CASE WHEN $4 = 'subscribed_at' AND $5 = 'asc' THEN s.created_at END ASC,
                    CASE WHEN $4 = 'subscribed_at' AND $5 = 'desc' THEN s.created_at END DESC,
                    s.id DESC
                LIMIT $2 OFFSET $3
            "#,
            current_user_id,
            page_size,
            offset,
            query.order_by_column.to_string(),
            query.order_by_direction.to_string()
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|row| (row.title_group_id, row.created_at))
        .collect();

        Ok(PaginatedResults {
            results: self.find_title_group_subscriptions(subscriptions).await?,
            page: query.page,
            page_size: query.page_size,
            total_items,
        })
    }

    pub async fn find_subscription_title_group_comments(
        &self,
        current_user_id: i32,
        query: &SearchSubscriptionsQuery,
    ) -> Result<PaginatedResults<TitleGroupSubscription>> {
        let page_size = query.page_size as i64;
        let offset = (query.page as i64 - 1).max(0) * page_size;

        let total_items = sqlx::query_scalar!(
            r#"
                SELECT COUNT(*)::BIGINT AS "count!"
                FROM subscriptions_title_group_comments s
                WHERE s.user_id = $1
            "#,
            current_user_id
        )
        .fetch_one(&self.pool)
        .await?;

        let subscriptions = sqlx::query!(
            r#"
                SELECT s.title_group_id, s.created_at
                FROM subscriptions_title_group_comments s
                JOIN title_groups tg ON tg.id = s.title_group_id
                WHERE s.user_id = $1
                ORDER BY
                    CASE WHEN $4 = 'name' AND $5 = 'asc' THEN tg.name END ASC,
                    CASE WHEN $4 = 'name' AND $5 = 'desc' THEN tg.name END DESC,
                    CASE WHEN $4 = 'subscribed_at' AND $5 = 'asc' THEN s.created_at END ASC,
                    CASE WHEN $4 = 'subscribed_at' AND $5 = 'desc' THEN s.created_at END DESC,
                    s.id DESC
                LIMIT $2 OFFSET $3
            "#,
            current_user_id,
            page_size,
            offset,
            query.order_by_column.to_string(),
            query.order_by_direction.to_string()
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|row| (row.title_group_id, row.created_at))
        .collect();

        Ok(PaginatedResults {
            results: self.find_title_group_subscriptions(subscriptions).await?,
            page: query.page,
            page_size: query.page_size,
            total_items,
        })
    }

    /// Loads the title groups of `(title_group_id, subscribed_at)` subscriptions, keeping their order
    async fn find_title_group_subscriptions(
        &self,
        subscriptions: Vec<(i32, DateTime<Utc>)>,
    ) -> Result<Vec<TitleGroupSubscription>> {
        let title_group_ids: Vec<i32> = subscriptions
            .iter()
            .map(|(title_group_id, _)| *title_group_id)
            .collect();

        let mut title_groups = sqlx::query_as!(
            TitleGroupHierarchyLite,
            r#"
                SELECT DISTINCT ON (tgh.title_group_id)
                    tgh.title_group_id AS "id!",
                    tgh.title_group_name AS "name!",
                    tgh.title_group_covers AS "covers!",
                    tgh.title_group_category AS "category!: _",
                    tgh.title_group_content_type AS "content_type!: _",
                    tgh.title_group_tag_names AS "tags!",
                    tgh.title_group_original_release_date AS "original_release_date",
                    tgh.title_group_original_release_date_only_year_known AS "original_release_date_only_year_known!",
                    tgh.title_group_platform AS "platform!: _",
                    '[]'::jsonb AS "edition_groups!: _",
                    '[]'::jsonb AS "affiliated_artists!: _",
                    CASE
                        WHEN tgh.title_group_series_id IS NOT NULL THEN jsonb_build_object('id', tgh.title_group_series_id, 'name', tgh.title_group_series_name)
                        ELSE NULL
                    END AS "series: _",
                    tg.user_rating_average,
                    tg.user_rating_count,
                    '[]'::jsonb AS "public_ratings!: _"
                FROM title_group_hierarchy_lite tgh
                JOIN title_groups tg ON tg.id = tgh.title_group_id
                WHERE tgh.title_group_id = ANY($1)
            "#,
            &title_group_ids
        )
        .fetch_all(&self.pool)
        .await?;

        self.enrich_title_groups_with_affiliated_artists(&mut title_groups)
            .await?;

        let mut title_groups_by_id: HashMap<i32, TitleGroupHierarchyLite> = title_groups
            .into_iter()
            .map(|title_group| (title_group.id, title_group))
            .collect();

        Ok(subscriptions
            .into_iter()
            .filter_map(|(title_group_id, subscribed_at)| {
                title_groups_by_id
                    .remove(&title_group_id)
                    .map(|title_group| TitleGroupSubscription {
                        title_group,
                        subscribed_at,
                    })
            })
            .collect())
    }

    pub(crate) async fn enrich_title_groups_with_affiliated_artists(
        &self,
        title_groups: &mut [TitleGroupHierarchyLite],
    ) -> Result<()> {
        let title_group_ids: Vec<i32> = title_groups.iter().map(|tg| tg.id).collect();
        let grouped_artists = self
            .find_affiliated_artists_lite_by_title_group_ids(&title_group_ids)
            .await?;

        for title_group in title_groups.iter_mut() {
            title_group.affiliated_artists = Json(
                grouped_artists
                    .get(&title_group.id)
                    .cloned()
                    .unwrap_or_default(),
            );
        }

        Ok(())
    }

    pub async fn create_subscription_forum_thread_posts(
        &self,
        thread_id: i64,
        current_user_id: i32,
    ) -> Result<()> {
        sqlx::query!(
            r#"
                INSERT INTO subscriptions_forum_thread_posts (user_id, forum_thread_id)
                VALUES ($1, $2)
            "#,
            current_user_id,
            thread_id
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotCreateSubscription)?;

        Ok(())
    }

    pub async fn delete_subscription_forum_thread_posts(
        &self,
        thread_id: i64,
        current_user_id: i32,
    ) -> Result<()> {
        let _ = sqlx::query!(
            r#"
                DELETE FROM subscriptions_forum_thread_posts
                WHERE forum_thread_id = $1 AND user_id = $2;
            "#,
            thread_id,
            current_user_id
        )
        .execute(&self.pool)
        .await?;

        // TODO: check result.rows_affected()
        Ok(())
    }

    pub async fn create_subscription_title_group_torrents(
        &self,
        title_group_id: i32,
        current_user_id: i32,
    ) -> Result<()> {
        sqlx::query!(
            r#"
                   INSERT INTO subscriptions_title_group_torrents (user_id, title_group_id)
                   VALUES ($1, $2)
               "#,
            current_user_id,
            title_group_id
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotCreateSubscription)?;

        Ok(())
    }

    pub async fn delete_subscription_title_group_torrents(
        &self,
        title_group_id: i32,
        current_user_id: i32,
    ) -> Result<()> {
        let _ = sqlx::query!(
            r#"
                DELETE FROM subscriptions_title_group_torrents
                WHERE title_group_id = $1 AND user_id = $2;
            "#,
            title_group_id,
            current_user_id
        )
        .execute(&self.pool)
        .await?;

        // TODO: check result.rows_affected()
        Ok(())
    }

    pub async fn create_subscription_title_group_comments(
        &self,
        title_group_id: i32,
        current_user_id: i32,
    ) -> Result<()> {
        sqlx::query!(
            r#"
                INSERT INTO subscriptions_title_group_comments (user_id, title_group_id)
                VALUES ($1, $2)
            "#,
            current_user_id,
            title_group_id
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotCreateSubscription)?;

        Ok(())
    }

    pub async fn delete_subscription_title_group_comments(
        &self,
        title_group_id: i32,
        current_user_id: i32,
    ) -> Result<()> {
        let _ = sqlx::query!(
            r#"
                DELETE FROM subscriptions_title_group_comments
                WHERE title_group_id = $1 AND user_id = $2;
            "#,
            title_group_id,
            current_user_id
        )
        .execute(&self.pool)
        .await?;

        // TODO: check result.rows_affected()
        Ok(())
    }

    pub async fn find_subscription_artist_title_groups(
        &self,
        current_user_id: i32,
        query: &SearchSubscriptionsQuery,
    ) -> Result<PaginatedResults<ArtistSubscription>> {
        let page_size = query.page_size as i64;
        let offset = (query.page as i64 - 1).max(0) * page_size;

        let total_items = sqlx::query_scalar!(
            r#"
                SELECT COUNT(*)::BIGINT AS "count!"
                FROM subscriptions_artist_title_groups s
                WHERE s.user_id = $1
            "#,
            current_user_id
        )
        .fetch_one(&self.pool)
        .await?;

        let order_by_column = query.order_by_column.to_string();
        let order_by_direction = query.order_by_direction.to_string();
        let results = sqlx::query_as!(
            ArtistSubscription,
            r#"
                SELECT a.id, a.name, a.aliases, a.pictures, s.created_at AS subscribed_at
                FROM subscriptions_artist_title_groups s
                JOIN artists a ON a.id = s.artist_id
                WHERE s.user_id = $1
                ORDER BY
                    CASE WHEN $4 = 'name' AND $5 = 'asc' THEN a.name END ASC,
                    CASE WHEN $4 = 'name' AND $5 = 'desc' THEN a.name END DESC,
                    CASE WHEN $4 = 'subscribed_at' AND $5 = 'asc' THEN s.created_at END ASC,
                    CASE WHEN $4 = 'subscribed_at' AND $5 = 'desc' THEN s.created_at END DESC,
                    s.id DESC
                LIMIT $2 OFFSET $3
            "#,
            current_user_id,
            page_size,
            offset,
            order_by_column,
            order_by_direction
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(PaginatedResults {
            results,
            page: query.page,
            page_size: query.page_size,
            total_items,
        })
    }

    pub async fn create_subscription_artist_title_groups(
        &self,
        artist_id: i64,
        current_user_id: i32,
    ) -> Result<()> {
        sqlx::query!(
            r#"
                INSERT INTO subscriptions_artist_title_groups (user_id, artist_id)
                VALUES ($1, $2)
            "#,
            current_user_id,
            artist_id
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotCreateSubscription)?;

        Ok(())
    }

    pub async fn delete_subscription_artist_title_groups(
        &self,
        artist_id: i64,
        current_user_id: i32,
    ) -> Result<()> {
        let _ = sqlx::query!(
            r#"
                DELETE FROM subscriptions_artist_title_groups
                WHERE artist_id = $1 AND user_id = $2;
            "#,
            artist_id,
            current_user_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn find_subscription_collages(
        &self,
        current_user_id: i32,
        query: &SearchSubscriptionsQuery,
    ) -> Result<PaginatedResults<CollageSubscription>> {
        let page_size = query.page_size as i64;
        let offset = (query.page as i64 - 1).max(0) * page_size;
        let total_items = sqlx::query_scalar!(
            r#"
                SELECT COUNT(*)::BIGINT AS "count!"
                FROM subscriptions_collages s
                WHERE s.user_id = $1
            "#,
            current_user_id
        )
        .fetch_one(&self.pool)
        .await?;
        let order_by_column = query.order_by_column.to_string();
        let order_by_direction = query.order_by_direction.to_string();
        let results = sqlx::query_as!(
            CollageSubscription,
            r#"
                SELECT c.id, c.name, c.cover, s.created_at AS subscribed_at
                FROM subscriptions_collages s
                JOIN collage c ON c.id = s.collage_id
                WHERE s.user_id = $1
                ORDER BY
                    CASE WHEN $4 = 'name' AND $5 = 'asc' THEN c.name END ASC,
                    CASE WHEN $4 = 'name' AND $5 = 'desc' THEN c.name END DESC,
                    CASE WHEN $4 = 'subscribed_at' AND $5 = 'asc' THEN s.created_at END ASC,
                    CASE WHEN $4 = 'subscribed_at' AND $5 = 'desc' THEN s.created_at END DESC,
                    s.id DESC
                LIMIT $2 OFFSET $3
            "#,
            current_user_id,
            page_size,
            offset,
            order_by_column,
            order_by_direction
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(PaginatedResults {
            results,
            page: query.page,
            page_size: query.page_size,
            total_items,
        })
    }
    pub async fn create_subscription_collages(
        &self,
        collage_id: i64,
        current_user_id: i32,
    ) -> Result<()> {
        sqlx::query!(
            r#"
                INSERT INTO subscriptions_collages (user_id, collage_id)
                VALUES ($1, $2)
            "#,
            current_user_id,
            collage_id
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotCreateSubscription)?;
        Ok(())
    }
    pub async fn delete_subscription_collages(
        &self,
        collage_id: i64,
        current_user_id: i32,
    ) -> Result<()> {
        let _ = sqlx::query!(
            r#"
                DELETE FROM subscriptions_collages
                WHERE collage_id = $1 AND user_id = $2;
            "#,
            collage_id,
            current_user_id
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
    pub async fn create_subscription_torrent_request_comments(
        &self,
        torrent_request_id: i64,
        current_user_id: i32,
    ) -> Result<()> {
        sqlx::query!(
            r#"
                INSERT INTO subscriptions_torrent_request_comments (user_id, torrent_request_id)
                VALUES ($1, $2)
            "#,
            current_user_id,
            torrent_request_id
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotCreateSubscription)?;

        Ok(())
    }

    pub async fn delete_subscription_torrent_request_comments(
        &self,
        torrent_request_id: i64,
        current_user_id: i32,
    ) -> Result<()> {
        let _ = sqlx::query!(
            r#"
                DELETE FROM subscriptions_torrent_request_comments
                WHERE torrent_request_id = $1 AND user_id = $2;
            "#,
            torrent_request_id,
            current_user_id
        )
        .execute(&self.pool)
        .await?;

        // TODO: check result.rows_affected()
        Ok(())
    }
}
