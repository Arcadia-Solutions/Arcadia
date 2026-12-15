use crate::{
    connection_pool::ConnectionPool,
    models::edition_group::{
        EditedEditionGroup, EditionGroup, EditionGroupDetails, UserCreatedEditionGroup,
    },
};
use arcadia_common::error::{Error, Result};
use sqlx::types::Json;

impl ConnectionPool {
    pub async fn create_edition_group(
        &self,
        edition_group_form: &UserCreatedEditionGroup,
        current_user_id: i32,
    ) -> Result<EditionGroup> {
        let content_type =
            Self::find_title_group_content_type(&self.pool, edition_group_form.title_group_id)
                .await?;
        let attributes = edition_group_form
            .attributes
            .clone()
            .validated(&content_type)?;

        let created_edition_group = sqlx::query_as!(
            EditionGroup,
            r#"
            INSERT INTO edition_groups (
                title_group_id, name, release_date, release_date_only_year_known, created_by_id, description, distributor, covers, external_links, source,
                record_label, catalogue_number, location, isbn_13, book_format
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::source_enum, $11, $12, $13, $14, $15)
            RETURNING
                id, title_group_id, name, release_date, release_date_only_year_known,
                created_at, updated_at, created_by_id, description,
                distributor, covers AS "covers!: _", external_links AS "external_links!: _",
                source AS "source: _",
                edition_group_details(edition_groups) AS "details!: Json<EditionGroupDetails>";
            "#,
            edition_group_form.title_group_id,
            edition_group_form.name,
            edition_group_form.release_date,
            edition_group_form.release_date_only_year_known,
            current_user_id,
            edition_group_form.description,
            edition_group_form.distributor,
            edition_group_form.covers.as_slice(),
            edition_group_form.external_links.as_slice(),
            edition_group_form.source as _,
            attributes.record_label,
            attributes.catalogue_number,
            attributes.location,
            attributes.isbn_13,
            attributes.book_format as _
        )
            .fetch_one(&self.pool)
            .await
            .map_err(Error::CouldNotCreateEditionGroup)?;

        // Update edition_groups_amount for all affiliated artists of this title group
        sqlx::query!(
            r#"
            UPDATE artists
            SET edition_groups_amount = edition_groups_amount + 1
            WHERE id IN (
                SELECT DISTINCT artist_id
                FROM affiliated_artists
                WHERE title_group_id = $1
            )
            "#,
            edition_group_form.title_group_id
        )
        .execute(&self.pool)
        .await?;

        // Increment user's edition_groups counter
        sqlx::query!(
            r#"
            UPDATE users
            SET edition_groups = edition_groups + 1
            WHERE id = $1
            "#,
            current_user_id
        )
        .execute(&self.pool)
        .await?;

        Ok(created_edition_group)
    }

    pub async fn find_edition_group(&self, edition_group_id: i32) -> Result<EditionGroup> {
        let edition_group = sqlx::query_as!(
            EditionGroup,
            r#"
            SELECT
                id, title_group_id, name, release_date, release_date_only_year_known,
                created_at, updated_at, created_by_id, description,
                distributor, covers AS "covers!: _", external_links AS "external_links!: _",
                source AS "source: _",
                edition_group_details(edition_groups) AS "details!: Json<EditionGroupDetails>"
            FROM edition_groups
            WHERE id = $1
            "#,
            edition_group_id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::EditionGroupNotFound)?;

        Ok(edition_group)
    }

    pub async fn delete_edition_group(&self, edition_group_id: i32) -> Result<()> {
        // Check if there are any undeleted torrents linked to this edition group
        let has_undeleted_torrents: bool = sqlx::query_scalar!(
            r#"
            SELECT EXISTS(
                SELECT 1
                FROM torrents
                WHERE edition_group_id = $1 AND deleted_at IS NULL
            ) AS "exists!"
            "#,
            edition_group_id
        )
        .fetch_one(&self.pool)
        .await?;

        if has_undeleted_torrents {
            return Err(Error::EditionGroupHasUndeletedTorrents);
        }

        let edition_group = self.find_edition_group(edition_group_id).await?;

        // Decrement edition_groups_amount for all affiliated artists of this title group
        sqlx::query!(
            r#"
            UPDATE artists
            SET edition_groups_amount = edition_groups_amount - 1
            WHERE id IN (
                SELECT DISTINCT artist_id
                FROM affiliated_artists
                WHERE title_group_id = $1
            )
            "#,
            edition_group.title_group_id
        )
        .execute(&self.pool)
        .await?;

        // Decrement user's edition_groups counter
        sqlx::query!(
            r#"
            UPDATE users
            SET edition_groups = edition_groups - 1
            WHERE id = $1
            "#,
            edition_group.created_by_id
        )
        .execute(&self.pool)
        .await?;

        // Delete the edition group
        sqlx::query!(
            r#"
            DELETE FROM edition_groups WHERE id = $1
            "#,
            edition_group_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn update_edition_group(
        &self,
        edited_edition_group: &EditedEditionGroup,
        title_group_id: i32,
    ) -> Result<EditionGroup> {
        let content_type = Self::find_title_group_content_type(&self.pool, title_group_id).await?;
        let attributes = edited_edition_group
            .attributes
            .clone()
            .validated(&content_type)?;

        let updated_edition_group = sqlx::query_as!(
            EditionGroup,
            r#"
            UPDATE edition_groups
            SET
                name = $2,
                release_date = $3,
                release_date_only_year_known = $4,
                description = $5,
                distributor = $6,
                covers = $7,
                external_links = $8,
                source = $9::source_enum,
                record_label = $10,
                catalogue_number = $11,
                location = $12,
                isbn_13 = $13,
                book_format = $14,
                updated_at = NOW()
            WHERE id = $1
            RETURNING
                id, title_group_id, name, release_date, release_date_only_year_known,
                created_at, updated_at, created_by_id, description,
                distributor, covers AS "covers!: _", external_links AS "external_links!: _",
                source AS "source: _",
                edition_group_details(edition_groups) AS "details!: Json<EditionGroupDetails>"
            "#,
            edited_edition_group.id,
            edited_edition_group.name,
            edited_edition_group.release_date,
            edited_edition_group.release_date_only_year_known,
            edited_edition_group.description,
            edited_edition_group.distributor,
            edited_edition_group.covers.as_slice(),
            edited_edition_group.external_links.as_slice(),
            edited_edition_group.source as _,
            attributes.record_label,
            attributes.catalogue_number,
            attributes.location,
            attributes.isbn_13,
            attributes.book_format as _
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| Error::ErrorWhileUpdatingEditionGroup(e.to_string()))?;

        Ok(updated_edition_group)
    }
}
