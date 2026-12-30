use arcadia_shared::tracker::models::{
    Queue,
    announce_error_update::{self, AnnounceErrorUpdate},
    env::ArcadiaSettingsForTracker,
    peer_update::{self, PeerUpdate},
    torrent_update::{self, TorrentUpdate},
    user_update::{self, UserUpdate},
};
use parking_lot::{Mutex, RwLock};
use sqlx::{PgPool, postgres::PgPoolOptions};

use crate::config::{Config, TrackerConfig};
use arcadia_shared::config::DatabaseConfig;
use std::{ops::Deref, sync::OnceLock, time::Duration};

pub mod announce;
pub mod api_doc;
pub mod config;
pub mod handlers;
pub mod metrics;
pub mod middleware;
pub mod routes;
pub mod scheduler;
pub mod services;

#[derive(Debug)]
pub struct Tracker {
    pub config: Config,

    pub pool: PgPool,

    pub settings: RwLock<ArcadiaSettingsForTracker>,

    pub metrics: OnceLock<metrics::Instruments>,

    pub users: RwLock<arcadia_shared::tracker::models::user::Map>,
    pub passkey2id: RwLock<arcadia_shared::tracker::models::passkey_2_id::Map>,
    pub infohash2id: RwLock<arcadia_shared::tracker::models::infohash_2_id::Map>,
    pub torrents: Mutex<arcadia_shared::tracker::models::torrent::Map>,
    pub user_updates: Mutex<Queue<user_update::Index, UserUpdate>>,
    pub torrent_updates: Mutex<Queue<torrent_update::Index, TorrentUpdate>>,
    pub peer_updates: Mutex<Queue<peer_update::Index, PeerUpdate>>,
    pub announce_error_updates: Mutex<Queue<announce_error_update::Index, AnnounceErrorUpdate>>,
}

impl Deref for Tracker {
    type Target = TrackerConfig;

    fn deref(&self) -> &Self::Target {
        &self.config.tracker
    }
}

impl Tracker {
    #[expect(
        clippy::expect_used,
        reason = "the tracker can not start without its state loaded from the database"
    )]
    pub async fn new(config: Config) -> Self {
        log::info!("[Setup] Connecting to database...");
        let pool = connect_to_database(&config.database).await;

        log::info!("[Setup] Getting shared settings from database...");
        let settings = ArcadiaSettingsForTracker::from_database(&pool).await;
        log::info!("[Setup] Got settings: {:?}", settings);

        log::info!("[Setup] Getting users...");
        let users = arcadia_shared::tracker::models::user::Map::from_database(&pool)
            .await
            .expect("could not load the tracker state");
        log::info!("[Setup] Got {:?} users", users.len());

        log::info!("[Setup] Getting passkey2id...");
        let passkey2id = arcadia_shared::tracker::models::passkey_2_id::Map::from_database(&pool)
            .await
            .expect("could not load the tracker state");
        log::info!("[Setup] Got {:?} passkey2ids", passkey2id.len());

        log::info!("[Setup] Getting infohash2id...");
        let infohash2id = arcadia_shared::tracker::models::infohash_2_id::Map::from_database(&pool)
            .await
            .expect("could not load the tracker state");
        log::info!("[Setup] Got {:?} infohash2ids", infohash2id.len());

        log::info!("[Setup] Getting torrents...");
        let torrents = arcadia_shared::tracker::models::torrent::Map::from_database(&pool)
            .await
            .expect("could not load the tracker state");
        log::info!("[Setup] Got {:?} torrents", torrents.len());

        Self {
            config,
            pool,
            settings: RwLock::new(settings),
            metrics: OnceLock::new(),
            users: RwLock::new(users),
            passkey2id: RwLock::new(passkey2id),
            infohash2id: RwLock::new(infohash2id),
            torrents: Mutex::new(torrents),
            user_updates: Mutex::new(Queue::<user_update::Index, UserUpdate>::default()),
            torrent_updates: Mutex::new(Queue::<torrent_update::Index, TorrentUpdate>::default()),
            peer_updates: Mutex::new(Queue::<peer_update::Index, PeerUpdate>::default()),
            announce_error_updates: Mutex::new(Queue::<
                announce_error_update::Index,
                AnnounceErrorUpdate,
            >::default()),
        }
    }

    /// Replaces the users and torrents with the ones of the database, dropping the updates not
    /// flushed yet, after the database was reset (demo mode).
    pub async fn reload(&self) -> sqlx::Result<()> {
        use arcadia_shared::tracker::models::{infohash_2_id, passkey_2_id, torrent, user};

        let users = user::Map::from_database(&self.pool).await?;
        let passkey2id = passkey_2_id::Map::from_database(&self.pool).await?;
        let infohash2id = infohash_2_id::Map::from_database(&self.pool).await?;
        let torrents = torrent::Map::from_database(&self.pool).await?;

        *self.users.write() = users;
        *self.passkey2id.write() = passkey2id;
        *self.infohash2id.write() = infohash2id;
        *self.torrents.lock() = torrents;
        *self.user_updates.lock() = Queue::default();
        *self.torrent_updates.lock() = Queue::default();
        *self.peer_updates.lock() = Queue::default();
        *self.announce_error_updates.lock() = Queue::default();
        Ok(())
    }

    /// Replaces the info hashes with the ones of the database after they were recomputed, keeping
    /// the peers and the updates not flushed yet.
    pub async fn reload_info_hashes(&self) -> sqlx::Result<()> {
        use arcadia_shared::tracker::models::infohash_2_id;

        let mut reloaded = infohash_2_id::Map::from_database(&self.pool).await?;
        let reloaded_ids: std::collections::HashSet<u32> = reloaded.values().copied().collect();

        let mut infohash2id = self.infohash2id.write();
        // Torrents uploaded since the query are missing from its result
        reloaded.extend(
            infohash2id
                .iter()
                .filter(|(_, id)| !reloaded_ids.contains(*id))
                .map(|(info_hash, id)| (*info_hash, *id)),
        );
        *infohash2id = reloaded;
        Ok(())
    }
}

#[expect(
    clippy::expect_used,
    reason = "the tracker can not start without its state loaded from the database"
)]
async fn connect_to_database(database_config: &DatabaseConfig) -> sqlx::Pool<sqlx::Postgres> {
    // Get pool of database connections.
    PgPoolOptions::new()
        .min_connections(0)
        .max_connections(database_config.max_connections)
        .max_lifetime(Duration::from_secs(30 * 60))
        .idle_timeout(Duration::from_secs(10 * 60))
        .acquire_timeout(Duration::from_secs(database_config.acquire_timeout_seconds))
        .connect_with(database_config.connect_options())
        .await
        .expect("Could not connect to the database using the 'database' section of the configuration file. Aborting.")
}
