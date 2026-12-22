use ringmap::RingMap;
use serde::{Serialize, de::DeserializeOwned};
use sqlx::PgPool;
use std::hash::Hash;

pub mod announce_error_update;
pub mod env;
pub mod infohash_2_id;
pub mod passkey_2_id;
pub mod peer;
pub mod peer_id;
pub mod peer_update;
pub mod torrent;
pub mod torrent_activity_update;
pub mod torrent_update;
pub mod user;
pub mod user_update;

#[derive(Debug, PartialEq, Eq)]
pub struct Queue<K, V>
where
    K: Serialize + DeserializeOwned + Eq + Hash,
    V: Serialize + DeserializeOwned,
{
    pub records: RingMap<K, V>,
}

pub trait Mergeable {
    /// Merge an existing record with a new record
    fn merge(&mut self, new: &Self);
}

#[expect(
    async_fn_in_trait,
    reason = "only implemented and awaited inside the workspace, Send bounds are not needed"
)]
pub trait Flushable<T> {
    /// Flushes updates to postgresql database, returning the number of rows
    /// affected (0 on failure).
    async fn flush_to_database(&self, db: &PgPool) -> u64;
}

impl<K, V> Queue<K, V>
where
    K: Hash + Eq + Ord + Serialize + DeserializeOwned,
    V: Clone + Mergeable + Serialize + DeserializeOwned,
{
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

impl<K, V> Default for Queue<K, V>
where
    K: Hash + Eq + Ord + Serialize + DeserializeOwned,
    V: Clone + Mergeable + Serialize + DeserializeOwned,
{
    fn default() -> Self {
        Self {
            records: RingMap::new(),
        }
    }
}

impl<K, V> Queue<K, V>
where
    K: Hash + Eq + Ord + Serialize + DeserializeOwned,
    V: Clone + Mergeable + Serialize + DeserializeOwned,
{
    /// Upsert a single update into the queue
    pub fn upsert(&mut self, key: K, value: V) {
        self.records
            .entry(key)
            .and_modify(|update| update.merge(&value))
            .or_push_back(value);
    }

    /// Puts back the updates of a failed flush, merged with the ones queued since, so that the
    /// next flush retries them. Only done when the error is transient: any other one would fail
    /// again and make every later flush fail.
    pub fn requeue(&mut self, updates: Vec<(K, V)>, error: &sqlx::Error) {
        let transient = match error {
            sqlx::Error::Io(_)
            | sqlx::Error::Tls(_)
            | sqlx::Error::Protocol(_)
            | sqlx::Error::PoolTimedOut
            | sqlx::Error::PoolClosed
            | sqlx::Error::WorkerCrashed
            | sqlx::Error::BeginFailed => true,
            // SQLSTATE classes of a lost connection, a deadlock or serialization failure, a lack
            // of resources and an administrator's intervention such as a restart
            sqlx::Error::Database(error) => error.code().is_some_and(|code| {
                ["08", "40", "53", "57"]
                    .iter()
                    .any(|class| code.starts_with(class))
            }),
            _ => false,
        };
        if !transient {
            return;
        }
        for (key, value) in updates {
            self.upsert(key, value);
        }
    }
}

/// Merged deltas may exceed what a bigint column can store
fn to_bigint(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use user_update::{Index, UserUpdate};

    fn update(uploaded_delta: u64) -> UserUpdate {
        UserUpdate {
            uploaded_delta,
            downloaded_delta: 0,
            real_uploaded_delta: 0,
            real_downloaded_delta: 0,
        }
    }

    #[test]
    fn requeue_merges_the_failed_updates_into_the_queued_ones() {
        let mut queue = Queue::default();
        queue.upsert(Index { user_id: 1 }, update(5));

        queue.requeue(
            vec![
                (Index { user_id: 1 }, update(10)),
                (Index { user_id: 2 }, update(3)),
            ],
            &sqlx::Error::PoolTimedOut,
        );
        assert_eq!(queue.records[&Index { user_id: 1 }].uploaded_delta, 15);
        assert_eq!(queue.records[&Index { user_id: 2 }].uploaded_delta, 3);
    }

    #[test]
    fn requeue_only_keeps_the_updates_of_a_transient_error() {
        let mut queue = Queue::default();
        queue.requeue(
            vec![(Index { user_id: 1 }, update(10))],
            &sqlx::Error::Protocol("unexpected message".to_owned()),
        );
        assert!(!queue.is_empty());

        let mut queue = Queue::default();
        queue.requeue(
            vec![(Index { user_id: 1 }, update(10))],
            &sqlx::Error::ColumnNotFound("uploaded".to_owned()),
        );
        assert!(queue.is_empty());
    }
}
