use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};

use crate::{
    connection_pool::ConnectionPool,
    models::{
        archive_container::{
            ArchiveContainer, ArchiveContainerWithTorrents, ArchivedTorrent,
            EditedArchiveContainer, UserCreatedArchiveContainer,
        },
        series::SeriesLite,
        title_group::{ContentType, Platform, TitleGroupHeader},
    },
};
use arcadia_common::error::{Error, Result};

struct ArchiveCandidate {
    id: i32,
    size: i64,
    created_at: DateTime<Utc>,
    keepers: i64,
    archivists: i64,
}

fn map_archive_container_write_error(error: sqlx::Error) -> Error {
    if let sqlx::Error::Database(database_error) = &error
        && database_error.code().as_deref() == Some("23505")
        && database_error.constraint() == Some("archive_containers_user_id_name_key")
    {
        return Error::ArchiveContainerNameAlreadyExists;
    }
    Error::from(error)
}

impl ConnectionPool {
    pub async fn create_archive_container(
        &self,
        container: &UserCreatedArchiveContainer,
        current_user_id: i32,
    ) -> Result<ArchiveContainer> {
        sqlx::query_as!(
            ArchiveContainer,
            r#"
            INSERT INTO archive_containers (user_id, name, max_size)
            VALUES ($1, $2, $3)
            RETURNING id, name, max_size, created_at
            "#,
            current_user_id,
            container.name,
            container.max_size,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_archive_container_write_error)
    }

    pub async fn update_archive_container(
        &self,
        container: &EditedArchiveContainer,
        current_user_id: i32,
    ) -> Result<ArchiveContainer> {
        sqlx::query_as!(
            ArchiveContainer,
            r#"
            UPDATE archive_containers
            SET name = $3, max_size = $4
            WHERE id = $1 AND user_id = $2
            RETURNING id, name, max_size, created_at
            "#,
            container.id,
            current_user_id,
            container.name,
            container.max_size,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_archive_container_write_error)?
        .ok_or(Error::ArchiveContainerNotFound)
    }

    /// The torrents of the container are released with it, so the archivist's agent removes them
    pub async fn delete_archive_container(
        &self,
        container_id: i32,
        current_user_id: i32,
    ) -> Result<()> {
        let result = sqlx::query!(
            "DELETE FROM archive_containers WHERE id = $1 AND user_id = $2",
            container_id,
            current_user_id,
        )
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(Error::ArchiveContainerNotFound);
        }
        Ok(())
    }

    pub async fn find_archive_containers_with_torrents(
        &self,
        current_user_id: i32,
    ) -> Result<Vec<ArchiveContainerWithTorrents>> {
        let containers = sqlx::query_as!(
            ArchiveContainer,
            r#"
            SELECT id, name, max_size, created_at
            FROM archive_containers
            WHERE user_id = $1
            ORDER BY id
            "#,
            current_user_id,
        )
        .fetch_all(&self.pool)
        .await?;

        let torrent_rows = sqlx::query!(
            r#"
            SELECT
                act.container_id,
                t.id AS torrent_id,
                tg.id AS title_group_id,
                tg.name AS title_group_name,
                tg.content_type AS "content_type: ContentType",
                tg.platform AS "platform: Platform",
                tg.original_release_date,
                s.id AS "series_id?",
                s.name AS "series_name?",
                encode(t.info_hash, 'hex') AS "info_hash!",
                t.size,
                t.seeders,
                EXISTS (
                    SELECT 1 FROM peers p
                    WHERE p.torrent_id = t.id
                      AND p.user_id = ac.user_id
                      AND p.seeder
                      AND p.active
                ) AS "seeding!",
                act.assigned_at
            FROM archive_container_torrents act
            JOIN archive_containers ac ON ac.id = act.container_id
            JOIN torrents t ON t.id = act.torrent_id
            JOIN edition_groups eg ON eg.id = t.edition_group_id
            JOIN title_groups tg ON tg.id = eg.title_group_id
            LEFT JOIN series s ON s.id = tg.series_id
            WHERE ac.user_id = $1
            ORDER BY act.assigned_at
            "#,
            current_user_id,
        )
        .fetch_all(&self.pool)
        .await?;

        let title_group_ids: Vec<i32> = torrent_rows.iter().map(|row| row.title_group_id).collect();
        let affiliated_artists_by_title_group_id = self
            .find_affiliated_artists_lite_by_title_group_ids(&title_group_ids)
            .await?;

        let mut torrents_by_container_id: HashMap<i32, Vec<ArchivedTorrent>> = HashMap::new();
        for row in torrent_rows {
            torrents_by_container_id
                .entry(row.container_id)
                .or_default()
                .push(ArchivedTorrent {
                    torrent_id: row.torrent_id,
                    affiliated_artists: affiliated_artists_by_title_group_id
                        .get(&row.title_group_id)
                        .cloned()
                        .unwrap_or_default(),
                    title_group: TitleGroupHeader {
                        id: row.title_group_id,
                        name: row.title_group_name,
                        content_type: row.content_type,
                        platform: row.platform,
                        original_release_date: row.original_release_date,
                    },
                    series: row
                        .series_id
                        .zip(row.series_name)
                        .map(|(id, name)| SeriesLite { id, name }),
                    info_hash: row.info_hash,
                    size: row.size,
                    seeders: row.seeders,
                    seeding: row.seeding,
                    assigned_at: row.assigned_at,
                });
        }

        Ok(containers
            .into_iter()
            .map(|container| ArchiveContainerWithTorrents {
                torrents: torrents_by_container_id
                    .remove(&container.id)
                    .unwrap_or_default(),
                container,
            })
            .collect())
    }

    /// Releases the deleted torrents, and the ones seeded by more than `release_seeders` users
    /// who don't archive them. The cached seeders count of the torrent only preselects them, as it
    /// still includes the peers that stopped announcing but aren't marked inactive yet, and a user
    /// whose ip changed shows up as several peers. So the seeders are counted again as distinct
    /// users who announced in the last `seeders_last_announce_seconds`. The archivists aren't
    /// counted, otherwise the torrent would be released as soon as they finished downloading it.
    /// Then the containers whose max size was lowered below what they hold release their most
    /// recently assigned torrents until they fit again.
    /// The archivists' agents then remove the released torrents.
    pub async fn release_archived_torrents(
        &self,
        release_seeders: i64,
        seeders_last_announce_seconds: i64,
    ) -> Result<u64> {
        let released = sqlx::query!(
            r#"
            DELETE FROM archive_container_torrents act
            USING torrents t
            WHERE t.id = act.torrent_id
              AND (
                t.deleted_at IS NOT NULL
                OR (
                    t.seeders > $1
                    AND (
                        SELECT COUNT(DISTINCT p.user_id) FROM peers p
                        WHERE p.torrent_id = t.id
                          AND p.seeder
                          AND p.active
                          -- peers.updated_at is stored in UTC without time zone
                          AND p.updated_at >= (NOW() AT TIME ZONE 'UTC') - $2 * INTERVAL '1 second'
                          AND NOT EXISTS (
                            SELECT 1 FROM archive_container_torrents archived
                            JOIN archive_containers ac ON ac.id = archived.container_id
                            WHERE archived.torrent_id = t.id AND ac.user_id = p.user_id
                          )
                    ) > $1
                )
              )
            "#,
            release_seeders,
            seeders_last_announce_seconds as f64,
        )
        .execute(&self.pool)
        .await?;

        let overflowing = sqlx::query!(
            r#"
            DELETE FROM archive_container_torrents act
            USING (
                SELECT
                    act.container_id,
                    act.torrent_id,
                    SUM(t.size) OVER (
                        PARTITION BY act.container_id
                        ORDER BY act.assigned_at, act.torrent_id
                    ) AS used_size
                FROM archive_container_torrents act
                JOIN torrents t ON t.id = act.torrent_id
            ) usage, archive_containers ac
            WHERE usage.container_id = act.container_id
              AND usage.torrent_id = act.torrent_id
              AND ac.id = act.container_id
              AND usage.used_size > ac.max_size
            "#,
        )
        .execute(&self.pool)
        .await?;

        Ok(released.rows_affected() + overflowing.rows_affected())
    }

    /// Fills every container, in the order they were created, with the torrents at risk that fit
    /// in its space left. A torrent is at risk when at most `maximum_seeders` users keep it: the
    /// distinct users seeding it who announced in the last `seeders_last_announce_seconds`, and its
    /// live archivists. An archivist is live while they announce the torrent, downloading or
    /// seeding it, or for a day after the assignment so their agent has time to add it. So the
    /// archivists whose agent stopped no longer count once the peer cleanup marks their peers
    /// inactive, and the torrent is handed to someone else. Each assignment counts right away, so
    /// a torrent isn't handed to every container with space left in a single run.
    /// The torrents nobody archives come first, then the ones with the fewest keepers, then the
    /// oldest. Torrents without any seeder are skipped since they can't be downloaded, and so are
    /// the ones the owner of the container already archives or seeded in the last 20 days, as they
    /// likely still have them.
    pub async fn assign_torrents_to_archive_containers(
        &self,
        maximum_seeders: i64,
        seeders_last_announce_seconds: i64,
    ) -> Result<u64> {
        let mut candidates = sqlx::query_as!(
            ArchiveCandidate,
            r#"
            WITH recent_peers AS (
                SELECT DISTINCT torrent_id, user_id, seeder
                FROM peers
                WHERE active
                  -- peers.updated_at is stored in UTC without time zone
                  AND updated_at >= (NOW() AT TIME ZONE 'UTC') - $2 * INTERVAL '1 second'
            ),
            keepers AS (
                SELECT torrent_id, user_id, TRUE AS seeder, FALSE AS archivist
                FROM recent_peers
                WHERE seeder
                UNION ALL
                SELECT act.torrent_id, ac.user_id, FALSE, TRUE
                FROM archive_container_torrents act
                JOIN archive_containers ac ON ac.id = act.container_id
                WHERE act.assigned_at > NOW() - INTERVAL '1 day'
                   OR EXISTS (
                    SELECT 1 FROM recent_peers rp
                    WHERE rp.torrent_id = act.torrent_id AND rp.user_id = ac.user_id
                   )
            )
            SELECT
                t.id,
                t.size,
                t.created_at,
                COUNT(DISTINCT k.user_id) AS "keepers!",
                COUNT(DISTINCT k.user_id) FILTER (WHERE k.archivist) AS "archivists!"
            FROM keepers k
            JOIN torrents t ON t.id = k.torrent_id
            WHERE t.deleted_at IS NULL
            GROUP BY t.id
            HAVING bool_or(k.seeder) AND COUNT(DISTINCT k.user_id) <= $1
            "#,
            maximum_seeders,
            seeders_last_announce_seconds as f64,
        )
        .fetch_all(&self.pool)
        .await?;

        let containers = sqlx::query!(
            r#"
            SELECT
                ac.id,
                ac.user_id,
                (ac.max_size - COALESCE(SUM(t.size), 0))::BIGINT AS "space_left!"
            FROM archive_containers ac
            LEFT JOIN archive_container_torrents act ON act.container_id = ac.id
            LEFT JOIN torrents t ON t.id = act.torrent_id
            GROUP BY ac.id
            ORDER BY ac.id
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let mut assigned_amount = 0;
        for container in containers {
            let excluded_torrent_ids: HashSet<i32> = sqlx::query_scalar!(
                r#"
                SELECT act.torrent_id AS "torrent_id!"
                FROM archive_container_torrents act
                JOIN archive_containers ac ON ac.id = act.container_id
                WHERE ac.user_id = $1
                UNION
                SELECT torrent_id
                FROM torrent_activities
                WHERE user_id = $1 AND last_seen_seeding_at > NOW() - INTERVAL '20 days'
                "#,
                container.user_id,
            )
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .collect();

            candidates.sort_by_key(|candidate| {
                (
                    candidate.archivists,
                    candidate.keepers,
                    candidate.created_at,
                )
            });
            let mut space_left = container.space_left;
            let mut assigned_torrent_ids = Vec::new();
            for candidate in &candidates {
                if candidate.size <= space_left && !excluded_torrent_ids.contains(&candidate.id) {
                    space_left -= candidate.size;
                    assigned_torrent_ids.push(candidate.id);
                }
            }
            if assigned_torrent_ids.is_empty() {
                continue;
            }

            let inserted = sqlx::query!(
                r#"
                INSERT INTO archive_container_torrents (container_id, torrent_id, assigned_at)
                -- a microsecond apart, so that shrinking the container releases the last ones first
                SELECT ac.id, assigned.torrent_id, NOW() + assigned.position * INTERVAL '1 microsecond'
                FROM archive_containers ac,
                    UNNEST($2::INT[]) WITH ORDINALITY AS assigned(torrent_id, position)
                -- the container may have been deleted since the run started
                WHERE ac.id = $1
                "#,
                container.id,
                &assigned_torrent_ids,
            )
            .execute(&self.pool)
            .await?;
            if inserted.rows_affected() == 0 {
                continue;
            }
            assigned_amount += inserted.rows_affected();
            // counted only once persisted, so the next containers see the new keepers
            let assigned_torrent_ids: HashSet<i32> = assigned_torrent_ids.into_iter().collect();
            for candidate in &mut candidates {
                if assigned_torrent_ids.contains(&candidate.id) {
                    candidate.keepers += 1;
                    candidate.archivists += 1;
                }
            }
            candidates.retain(|candidate| candidate.keepers <= maximum_seeders);
        }
        Ok(assigned_amount)
    }
}
