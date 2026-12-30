use crate::{
    connection_pool::ConnectionPool,
    models::{
        forum::RelatedForumThread,
        series::{
            EditedSeries, SearchSeriesQuery, Series, SeriesEnriched, SeriesLite,
            SeriesSearchResponse, SeriesSearchResult, UserCreatedSeries,
        },
        title_group_stats::CatalogKind,
    },
};
use arcadia_common::error::{Error, Result};
use sqlx::{query_as, query_scalar};
use std::collections::HashMap;

impl ConnectionPool {
    pub async fn create_series(&self, series: &UserCreatedSeries, user_id: i32) -> Result<Series> {
        let created_series = sqlx::query_as!(
            Series,
            r#"
                INSERT INTO series (name,description,created_by_id,covers,banners)
                VALUES ($1, $2, $3, $4, $5)
                RETURNING id, name, description, created_at, updated_at, created_by_id, covers, banners
            "#,
            series.name,
            series.description,
            user_id,
            &series.covers,
            &series.banners
        )
        .fetch_one(&self.pool)
        .await
        .map_err(Error::CouldNotCreateSeries)?;

        Ok(created_series)
    }

    pub async fn find_series(&self, series_id: &i64) -> Result<Series> {
        let series = sqlx::query_as!(
            Series,
            r#"
            SELECT id, name, description, created_at, updated_at, created_by_id, covers, banners FROM series
            WHERE series.id = $1
            "#,
            series_id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::SeriesWithIdNotFound(*series_id))?;

        Ok(series)
    }

    /// Finds the series a TMDB show corresponds to: the one already holding a season of this show,
    /// or else one with the same name, unless its seasons are linked to another TMDB show.
    pub async fn find_series_of_tmdb_show(
        &self,
        tmdb_show_id: u64,
        name: &str,
        original_name: &str,
    ) -> Result<Option<SeriesLite>> {
        let series = sqlx::query_as!(
            SeriesLite,
            r#"
            WITH series_with_tmdb_links AS (
                SELECT
                    tg.series_id,
                    bool_or(substring(link FROM 'themoviedb\.org/tv/(\d+)') = $1) AS holds_the_show
                FROM title_groups tg
                CROSS JOIN unnest(tg.external_links) AS link
                WHERE tg.series_id IS NOT NULL AND link ~ 'themoviedb\.org/tv/\d'
                GROUP BY tg.series_id
            )
            SELECT s.id, s.name
            FROM series s
            LEFT JOIN series_with_tmdb_links linked ON linked.series_id = s.id
            WHERE linked.holds_the_show
                OR (linked.series_id IS NULL AND LOWER(s.name) IN (LOWER($2), LOWER($3)))
            ORDER BY linked.holds_the_show DESC NULLS LAST, s.id
            LIMIT 1
            "#,
            tmdb_show_id.to_string(),
            name,
            original_name
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(series)
    }

    pub async fn find_series_enriched(
        &self,
        series_id: i64,
        user_id: i32,
    ) -> Result<SeriesEnriched> {
        let row = sqlx::query!(
            r#"
                SELECT
                    to_jsonb(s) AS "series!: sqlx::types::Json<Series>",
                    COALESCE((
                        SELECT jsonb_object_agg(tags.name, tags.cnt)
                        FROM (
                            SELECT tgt.name AS name, COUNT(*) AS cnt
                            FROM title_groups tg
                            JOIN title_group_applied_tags tgat ON tgat.title_group_id = tg.id
                            JOIN title_group_tags tgt ON tgt.id = tgat.tag_id
                            WHERE tg.series_id = s.id AND tgt.deleted_at IS NULL
                            GROUP BY tgt.name
                        ) tags
                    ), '{}'::jsonb) AS "tags!: sqlx::types::Json<HashMap<String, i64>>",
                    COALESCE((
                        SELECT jsonb_agg(
                            jsonb_build_object(
                                'forum_thread_id', srt.forum_thread_id,
                                'thread_name', ft.name,
                                'created_at', srt.created_at
                            )
                            ORDER BY srt.created_at DESC
                        )
                        FROM series_related_threads srt
                        JOIN forum_threads ft ON ft.id = srt.forum_thread_id
                        WHERE srt.series_id = s.id AND ft.forum_sub_category_id NOT IN (SELECT * FROM forum_hidden_sub_category_ids($2))
                    ), '[]'::jsonb) AS "related_threads!: sqlx::types::Json<Vec<RelatedForumThread>>"
                FROM series s
                WHERE s.id = $1
            "#,
            series_id,
            user_id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::SeriesWithIdNotFound(series_id))?;

        let title_group_stats = self
            .get_title_group_catalog_stats(CatalogKind::Series, series_id)
            .await?;
        Ok(SeriesEnriched {
            series: row.series.0,
            tags: row.tags.0,
            related_threads: row.related_threads.0,
            title_group_stats,
        })
    }

    pub async fn search_series(&self, form: &SearchSeriesQuery) -> Result<SeriesSearchResponse> {
        let offset = (form.page - 1) * form.page_size;
        let order_by_column = form.order_by_column.to_string();
        let order_by_direction = form.order_by_direction.to_string();

        let total_items: i64 = query_scalar!(
            r#"
            SELECT COUNT(*) AS "count!"
            FROM series s
            WHERE (s.name ILIKE '%' || $1 || '%')
            "#,
            form.name,
        )
        .fetch_one(&self.pool)
        .await?;

        let results = query_as!(
            SeriesSearchResult,
            r#"
            SELECT
                s.id,
                s.name,
                s.created_at,
                s.created_by_id,
                s.covers,
                s.banners,
                COALESCE(tg_count.cnt, 0) AS "title_groups_amount!"
            FROM series s
            LEFT JOIN (
                SELECT series_id, COUNT(*) AS cnt
                FROM title_groups
                WHERE series_id IS NOT NULL
                GROUP BY series_id
            ) tg_count ON tg_count.series_id = s.id
            WHERE (s.name ILIKE '%' || $1 || '%')
            ORDER BY
                CASE WHEN $4 = 'name' AND $5 = 'asc' THEN s.name END ASC,
                CASE WHEN $4 = 'name' AND $5 = 'desc' THEN s.name END DESC,
                CASE WHEN $4 = 'title_groups_amount' AND $5 = 'asc' THEN COALESCE(tg_count.cnt, 0) END ASC,
                CASE WHEN $4 = 'title_groups_amount' AND $5 = 'desc' THEN COALESCE(tg_count.cnt, 0) END DESC
            OFFSET $2
            LIMIT $3
            "#,
            form.name,
            offset as i64,
            form.page_size as i64,
            order_by_column,
            order_by_direction
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(SeriesSearchResponse {
            results,
            total_items,
        })
    }

    pub async fn search_series_lite(
        &self,
        name: &str,
        results_amount: u8,
    ) -> Result<Vec<SeriesLite>> {
        let results = sqlx::query_as!(
            SeriesLite,
            r#"
                SELECT
                    s.id,
                    s.name
                FROM series s
                WHERE (s.name ILIKE '%' || $1 || '%')
                LIMIT $2
                "#,
            name,
            results_amount as i64
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(results)
    }

    pub async fn update_series(&self, edited_series: &EditedSeries) -> Result<Series> {
        let series = sqlx::query_as!(
            Series,
            r#"
                UPDATE series
                SET
                    name = $2,
                    description = $3,
                    covers = $4,
                    banners = $5,
                    updated_at = NOW()
                WHERE id = $1
                RETURNING id, name, description, created_at, updated_at, created_by_id, covers, banners
            "#,
            edited_series.id,
            edited_series.name,
            edited_series.description,
            &edited_series.covers,
            &edited_series.banners
        )
        .fetch_one(&self.pool)
        .await
        .map_err(Error::CouldNotUpdateSeries)?;

        Ok(series)
    }

    pub async fn delete_series(&self, series_id: i64) -> Result<()> {
        let result = sqlx::query!(
            r#"
            DELETE FROM series
            WHERE id = $1
            "#,
            series_id
        )
        .execute(&self.pool)
        .await
        .map_err(Error::CouldNotDeleteSeries)?;

        if result.rows_affected() == 0 {
            return Err(Error::SeriesWithIdNotFound(series_id));
        }

        Ok(())
    }
}
