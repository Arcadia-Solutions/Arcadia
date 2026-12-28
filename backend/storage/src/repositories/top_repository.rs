use crate::{
    connection_pool::ConnectionPool,
    models::top::{MostSnatched, TopArtist, TopFilter, TopTitleGroup},
};
use arcadia_common::error::Result;
use std::collections::HashMap;

const TOP_SIZE: i64 = 10;

/// Runs `$select`, which ranks something by its snatches from the ones of each title group, in
/// `title_group_snatches`. In a period, only the first snatch of a torrent by each user counts, as
/// the date of the next ones is not kept.
macro_rules! find_most_snatched {
    ($pool:expr, $filter:expr, $select:literal) => {
        sqlx::query_as!(
            MostSnatched,
            r#"
            -- only one of the two parts returns rows, the first one matches nothing without a period
            WITH torrent_snatches AS (
                SELECT torrent_id, COUNT(*) AS snatches
                FROM torrent_activities
                WHERE completed_at >= $1 AND completed_at < $2
                GROUP BY torrent_id
                UNION ALL
                SELECT id, times_completed
                FROM torrents
                WHERE $1::TIMESTAMPTZ IS NULL AND times_completed > 0
            ),
            title_groups_matching_tags AS (
                SELECT applied_tag.title_group_id
                FROM title_group_applied_tags applied_tag
                JOIN title_group_tags tag ON tag.id = applied_tag.tag_id
                WHERE tag.name = ANY($3) AND tag.deleted_at IS NULL
                GROUP BY applied_tag.title_group_id
                HAVING COUNT(*) >= $4
            ),
            title_group_snatches AS (
                SELECT eg.title_group_id, SUM(torrent_snatches.snatches)::BIGINT AS snatches
                FROM torrent_snatches
                JOIN torrents t ON t.id = torrent_snatches.torrent_id AND t.deleted_at IS NULL
                JOIN edition_groups eg ON eg.id = t.edition_group_id
                -- joined rather than filtered with IN, which is slow when a tag is on many title groups
                LEFT JOIN title_groups_matching_tags matching ON matching.title_group_id = eg.title_group_id
                WHERE CARDINALITY($3::TEXT[]) = 0 OR matching.title_group_id IS NOT NULL
                GROUP BY eg.title_group_id
            )
            "# + $select,
            $filter.snatched_between.map(|period| period.start),
            $filter.snatched_between.map(|period| period.end),
            &$filter.tags,
            $filter.minimum_matching_tags,
            TOP_SIZE
        )
        .fetch_all($pool)
    };
}

impl ConnectionPool {
    pub async fn find_most_snatched_title_groups(
        &self,
        filter: &TopFilter,
    ) -> Result<Vec<MostSnatched<i32>>> {
        Ok(find_most_snatched!(
            &self.pool,
            filter,
            r#"
            SELECT title_group_id AS id, snatches AS "snatches!"
            FROM title_group_snatches
            ORDER BY snatches DESC, title_group_id
            LIMIT $5
            "#
        )
        .await?)
    }

    /// The snatches of an artist are the ones of all the title groups they are affiliated to.
    pub async fn find_most_snatched_artists(
        &self,
        filter: &TopFilter,
    ) -> Result<Vec<MostSnatched<i64>>> {
        Ok(find_most_snatched!(
            &self.pool,
            filter,
            r#"
            SELECT affiliated_artist.artist_id AS id, SUM(snatches)::BIGINT AS "snatches!"
            FROM title_group_snatches
            JOIN affiliated_artists affiliated_artist USING (title_group_id)
            GROUP BY affiliated_artist.artist_id
            ORDER BY 2 DESC, affiliated_artist.artist_id
            LIMIT $5
            "#
        )
        .await?)
    }

    /// Keeps the order of `most_snatched`, without the title groups deleted since it was computed.
    pub async fn find_top_title_groups(
        &self,
        most_snatched: &[MostSnatched<i32>],
    ) -> Result<Vec<TopTitleGroup>> {
        let title_group_ids: Vec<i32> = most_snatched
            .iter()
            .map(|most_snatched| most_snatched.id)
            .collect();

        let mut title_groups = self
            .find_title_group_hierarchy_lite_by_ids(&title_group_ids)
            .await?;
        self.enrich_title_groups_with_affiliated_artists(&mut title_groups)
            .await?;
        let mut title_groups: HashMap<i32, _> = title_groups
            .into_iter()
            .map(|title_group| (title_group.id, title_group))
            .collect();

        Ok(most_snatched
            .iter()
            .filter_map(|most_snatched| {
                Some(TopTitleGroup {
                    title_group: title_groups.remove(&most_snatched.id)?,
                    snatches: most_snatched.snatches,
                })
            })
            .collect())
    }

    /// Keeps the order of `most_snatched`, without the artists deleted since it was computed.
    pub async fn find_top_artists(
        &self,
        most_snatched: &[MostSnatched<i64>],
    ) -> Result<Vec<TopArtist>> {
        let (artist_ids, snatches): (Vec<i64>, Vec<i64>) = most_snatched
            .iter()
            .map(|most_snatched| (most_snatched.id, most_snatched.snatches))
            .unzip();

        Ok(sqlx::query_as!(
            TopArtist,
            r#"
            SELECT artist.id, artist.name, artist.pictures[1] AS picture, most_snatched.snatches AS "snatches!"
            FROM UNNEST($1::BIGINT[], $2::BIGINT[]) WITH ORDINALITY AS most_snatched(id, snatches, position)
            JOIN artists artist ON artist.id = most_snatched.id
            ORDER BY most_snatched.position
            "#,
            &artist_ids,
            &snatches
        )
        .fetch_all(&self.pool)
        .await?)
    }
}
