use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::tracker::models::{Flushable, Mergeable, Queue, to_bigint};

// Fields must be in same order as database primary key
#[derive(Debug, Clone, Serialize, Deserialize, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub struct Index {
    pub user_id: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserUpdate {
    pub uploaded_delta: u64,
    pub downloaded_delta: u64,
    pub real_uploaded_delta: u64,
    pub real_downloaded_delta: u64,
}

impl Mergeable for UserUpdate {
    fn merge(&mut self, new: &Self) {
        self.uploaded_delta = self.uploaded_delta.saturating_add(new.uploaded_delta);
        self.downloaded_delta = self.downloaded_delta.saturating_add(new.downloaded_delta);
        self.real_uploaded_delta = self
            .real_uploaded_delta
            .saturating_add(new.real_uploaded_delta);
        self.real_downloaded_delta = self
            .real_downloaded_delta
            .saturating_add(new.real_downloaded_delta);
    }
}

impl Flushable<UserUpdate> for Mutex<Queue<Index, UserUpdate>> {
    async fn flush_to_database(&self, db: &PgPool) -> u64 {
        let amount_of_updates = self.lock().records.len();
        let updates = self
            .lock()
            .records
            .drain(0..amount_of_updates)
            .collect::<Vec<(Index, UserUpdate)>>();
        if updates.is_empty() {
            return 0;
        }

        let mut user_ids = Vec::new();
        let mut uploaded_deltas = Vec::new();
        let mut downloaded_deltas = Vec::new();
        let mut real_uploaded_deltas = Vec::new();
        let mut real_downloaded_deltas = Vec::new();

        for (index, update) in &updates {
            user_ids.push(index.user_id as i32);
            uploaded_deltas.push(to_bigint(update.uploaded_delta));
            downloaded_deltas.push(to_bigint(update.downloaded_delta));
            real_uploaded_deltas.push(to_bigint(update.real_uploaded_delta));
            real_downloaded_deltas.push(to_bigint(update.real_downloaded_delta));
        }

        // The totals are computed as numeric and capped to the highest bigint: an overflow is an error,
        // which would lose the updates of all the users of the flush
        let result = sqlx::query!(
                    r#"
                        UPDATE users
                        SET
                            uploaded = LEAST(uploaded::numeric + updates.uploaded_delta, 9223372036854775807),
                            downloaded = LEAST(downloaded::numeric + updates.downloaded_delta, 9223372036854775807),
                            real_uploaded = LEAST(real_uploaded::numeric + updates.real_uploaded_delta, 9223372036854775807),
                            real_downloaded = LEAST(real_downloaded::numeric + updates.real_downloaded_delta, 9223372036854775807)
                        FROM (
                            SELECT * FROM unnest($1::int[], $2::bigint[], $3::bigint[], $4::bigint[], $5::bigint[]) AS
                            t(user_id, uploaded_delta, downloaded_delta, real_uploaded_delta, real_downloaded_delta)
                        ) AS updates
                        WHERE users.id = updates.user_id
                    "#,
                    &user_ids,
                    &uploaded_deltas,
                    &downloaded_deltas,
                    &real_uploaded_deltas,
                    &real_downloaded_deltas
                )
                .execute(db)
                .await;

        match result {
            Ok(query_result) => {
                log::info!("Inserted {amount_of_updates} user updates");
                query_result.rows_affected()
            }
            Err(error) => {
                log::error!("failed inserting user updates: {error}");
                self.lock().requeue(updates, &error);
                0
            }
        }
    }
}
