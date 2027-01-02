use crate::{
    connection_pool::ConnectionPool,
    models::{
        master_group::{EditedMasterGroup, MasterGroup},
        title_group::ContentType,
    },
};
use arcadia_common::error::{Error, Result};
use sqlx::PgConnection;

impl ConnectionPool {
    pub async fn find_master_group(&self, master_group_id: i32) -> Result<MasterGroup> {
        sqlx::query_as!(
            MasterGroup,
            r#"
            SELECT id, name, external_links, created_at, updated_at, created_by_id
            FROM master_groups
            WHERE id = $1
            "#,
            master_group_id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::MasterGroupNotFound)
    }

    pub async fn update_master_group(
        &self,
        edited_master_group: &EditedMasterGroup,
    ) -> Result<MasterGroup> {
        sqlx::query_as!(
            MasterGroup,
            r#"
            UPDATE master_groups
            SET name = $2, external_links = $3, updated_at = NOW()
            WHERE id = $1
            RETURNING id, name, external_links, created_at, updated_at, created_by_id
            "#,
            edited_master_group.id,
            edited_master_group.name,
            &edited_master_group.external_links
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::MasterGroupNotFound)
    }

    /// Puts both title groups in the master group either of them has, or in a new one named after
    /// the oldest one. Refused when they are in different ones.
    pub async fn link_title_groups_in_master_group(
        &self,
        title_group_id: i32,
        other_title_group_id: i32,
        current_user_id: i32,
    ) -> Result<()> {
        let title_group_ids = [title_group_id, other_title_group_id];
        let mut tx = self.pool.begin().await?;

        // locked in the order of their ids, so that concurrent links can't deadlock
        let title_groups = sqlx::query!(
            r#"
            SELECT name, master_group_id, content_type AS "content_type: ContentType"
            FROM title_groups
            WHERE id = ANY($1)
            ORDER BY id
            FOR UPDATE
            "#,
            &title_group_ids
        )
        .fetch_all(&mut *tx)
        .await?;
        let [first, second] = title_groups.as_slice() else {
            return Err(Error::TitleGroupNotFound);
        };
        if title_groups
            .iter()
            .any(|title_group| title_group.content_type != ContentType::Software)
        {
            return Err(Error::MasterGroupOnlyForSoftware);
        }

        let master_group_id = match (first.master_group_id, second.master_group_id) {
            (Some(first_id), Some(second_id)) if first_id != second_id => {
                return Err(Error::TitleGroupsInDifferentMasterGroups);
            }
            (Some(id), _) | (None, Some(id)) => id,
            (None, None) => sqlx::query_scalar!(
                "INSERT INTO master_groups (name, created_by_id) VALUES ($1, $2) RETURNING id",
                first.name,
                current_user_id
            )
            .fetch_one(&mut *tx)
            .await
            .map_err(Error::CouldNotCreateMasterGroup)?,
        };

        sqlx::query!(
            "UPDATE title_groups SET master_group_id = $1, updated_at = NOW() WHERE id = ANY($2)",
            master_group_id,
            &title_group_ids
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(())
    }

    pub async fn remove_title_group_from_master_group(&self, title_group_id: i32) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        let master_group_ids = Self::lock_master_groups_of(&mut tx, &[title_group_id]).await?;
        sqlx::query!(
            "UPDATE title_groups SET master_group_id = NULL, updated_at = NOW() WHERE id = $1",
            title_group_id
        )
        .execute(&mut *tx)
        .await?;
        Self::delete_empty_master_groups(&mut tx, &master_group_ids).await?;

        tx.commit().await?;

        Ok(())
    }

    /// Locks the title groups, then their master groups, whose ids are to be given to
    /// `delete_empty_master_groups` once the title groups are out of them. Without the lock,
    /// concurrent removals of the last title groups would each see the other one still in it.
    pub(crate) async fn lock_master_groups_of(
        tx: &mut PgConnection,
        title_group_ids: &[i32],
    ) -> Result<Vec<i32>> {
        let master_group_ids = sqlx::query_scalar!(
            r#"
            SELECT master_group_id AS "master_group_id!"
            FROM title_groups
            WHERE id = ANY($1) AND master_group_id IS NOT NULL
            ORDER BY id
            FOR UPDATE
            "#,
            title_group_ids
        )
        .fetch_all(&mut *tx)
        .await?;

        Ok(sqlx::query_scalar!(
            "SELECT id FROM master_groups WHERE id = ANY($1) ORDER BY id FOR UPDATE",
            &master_group_ids
        )
        .fetch_all(tx)
        .await?)
    }

    /// Deletes the given master groups that have no title group left.
    pub(crate) async fn delete_empty_master_groups(
        tx: &mut PgConnection,
        master_group_ids: &[i32],
    ) -> Result<()> {
        sqlx::query!(
            r#"
            DELETE FROM master_groups
            WHERE id = ANY($1)
              AND NOT EXISTS (
                  SELECT 1 FROM title_groups WHERE master_group_id = master_groups.id
              )
            "#,
            master_group_ids
        )
        .execute(tx)
        .await?;

        Ok(())
    }

    /// The id of the master group listing the link, created with this name when there is none.
    pub async fn find_or_create_master_group_with_link(
        &self,
        external_link: &str,
        name: &str,
        current_user_id: i32,
    ) -> Result<i32> {
        let existing_id = sqlx::query_scalar!(
            r#"
            SELECT id FROM master_groups
            WHERE external_links @> ARRAY[$1::TEXT]
            ORDER BY id
            LIMIT 1
            "#,
            external_link
        )
        .fetch_optional(&self.pool)
        .await?;
        if let Some(id) = existing_id {
            return Ok(id);
        }

        sqlx::query_scalar!(
            r#"
            INSERT INTO master_groups (name, external_links, created_by_id)
            VALUES ($1, ARRAY[$2::TEXT], $3)
            RETURNING id
            "#,
            name,
            external_link,
            current_user_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(Error::CouldNotCreateMasterGroup)
    }
}
