use arcadia_shared::config::DatabaseConfig;
use serde::Serialize;
use sqlx::{Connection, PgPool, migrate::MigrateError, postgres::PgPoolOptions};
use std::{borrow::Borrow, time::Duration};
use url::Url;

#[derive(Clone)]
pub struct TrackerConfig {
    pub url_internal: Url,
    pub api_key: String,
}

pub struct ConnectionPool {
    pub(crate) pool: PgPool,
    pub tracker_config: TrackerConfig,
    pub internal_http_client: reqwest::Client,
}

impl ConnectionPool {
    pub async fn try_new(
        database_config: &DatabaseConfig,
        tracker_config: TrackerConfig,
        internal_http_client: reqwest::Client,
    ) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .max_connections(database_config.max_connections)
            .acquire_timeout(Duration::from_secs(database_config.acquire_timeout_seconds))
            .connect_with(database_config.connect_options())
            .await?;

        Ok(Self {
            pool,
            tracker_config,
            internal_http_client,
        })
    }

    /// Applies the pending migrations.
    ///
    /// Until the first release, the initial migration was edited in place, so a database created
    /// before then has a checksum for it that no longer matches. Its schema is then kept as is, and
    /// only the migrations that came after it are applied.
    pub async fn run_migrations(&self) -> Result<(), MigrateError> {
        let mut migrator = sqlx::migrate!("./migrations");
        let initial_version = migrator.iter().next().map(|migration| migration.version);
        // a failed run returns without releasing its advisory lock, which is held by the session:
        // closing this connection at the end releases it instead of leaving it in the pool
        let mut connection = self.pool.acquire().await?.detach();
        let result = match migrator.run(&mut connection).await {
            Err(MigrateError::VersionMismatch(version)) if Some(version) == initial_version => {
                log::warn!(
                    "the initial migration ({version}) applied to the database differs from the \
                     released one, keeping the current schema and applying the migrations after it"
                );
                migrator.migrations = migrator.iter().skip(1).cloned().collect();
                migrator.set_ignore_missing(true).run(&mut connection).await
            }
            result => result,
        };
        let closed = connection.close().await;
        result.and(closed.map_err(MigrateError::from))
    }

    pub async fn ping(&self) -> Result<(), sqlx::Error> {
        sqlx::query!("SELECT 1 AS one")
            .fetch_one(&self.pool)
            .await?;
        Ok(())
    }

    /// Creates a ConnectionPool from an existing PgPool, with a placeholder tracker config.
    /// Used in tests.
    #[expect(
        clippy::unwrap_used,
        clippy::expect_used,
        reason = "only used in tests"
    )]
    pub fn with_pg_pool(pool: PgPool) -> Self {
        Self {
            pool,
            // notifications are still sent to this url, where no tracker is expected to answer:
            // they fail, which is only logged
            tracker_config: TrackerConfig {
                url_internal: Url::parse("http://localhost").unwrap(),
                api_key: String::new(),
            },
            internal_http_client: reqwest::Client::builder()
                .no_proxy()
                .build()
                .expect("Failed to build no-proxy HTTP client"),
        }
    }

    /// Sends a request to the tracker's internal api (`/api/<path_segments>`),
    /// only logging a warning on failure so the caller's operation still succeeds.
    pub async fn notify_tracker(
        &self,
        method: reqwest::Method,
        path_segments: &[&str],
        body: Option<&impl Serialize>,
        action_description: &str,
    ) {
        let mut url = self.tracker_config.url_internal.clone();
        #[expect(
            clippy::expect_used,
            reason = "url_internal is an http(s) url, which can always be a base"
        )]
        url.path_segments_mut()
            .expect("tracker.url_internal is not a base url")
            .push("api")
            .extend(path_segments);

        let mut request = self
            .internal_http_client
            .request(method, url)
            .header("x-api-key", self.tracker_config.api_key.clone());
        if let Some(body) = body {
            request = request.json(body);
        }

        let response = request.send().await;
        if let Err(error) = response.and_then(reqwest::Response::error_for_status) {
            log::warn!("Failed to {action_description} in tracker: {error}");
        }
    }
}

impl Borrow<PgPool> for ConnectionPool {
    fn borrow(&self) -> &PgPool {
        &self.pool
    }
}
