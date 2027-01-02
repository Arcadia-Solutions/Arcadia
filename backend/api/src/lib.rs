use arcadia_storage::{
    connection_pool::ConnectionPool, models::arcadia_settings::ArcadiaSettings,
    services::token_invalidation_service::TokenInvalidations,
};
use musicbrainz_rs::client::MusicBrainzClient;
use parking_lot::Mutex;
use std::{
    collections::{HashMap, HashSet},
    ops::Deref,
    sync::Arc,
    time::Duration,
};

use crate::{
    config::Config,
    handlers::external_db::get_musicbrainz_data::build_musicbrainz_client,
    middlewares::rate_limit::RateLimitPolicy,
    services::{
        auth::Auth,
        home_cache_service::HomePageCache,
        image_host_service::{ImageHost, configured_image_host},
        image_service::validate_image_url,
        oauth::{AuthorizationCode, ExpiringTokens},
        top_service::TopCache,
    },
};

pub mod api_doc;
pub mod config;
pub mod handlers;
pub mod middlewares;
pub mod routes;
pub mod services;

/// Bounds every outbound call, so a hung third party can not hold the user's request forever.
pub(crate) const OUTBOUND_REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
pub(crate) const OUTBOUND_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

fn outbound_client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .no_proxy()
        .timeout(OUTBOUND_REQUEST_TIMEOUT)
        .connect_timeout(OUTBOUND_CONNECT_TIMEOUT)
}

pub struct Arcadia {
    pub pool: Arc<ConnectionPool>,
    pub auth: Auth,
    pub home_page_cache: HomePageCache,
    pub top_title_groups_cache: TopCache<i32>,
    pub top_artists_cache: TopCache<i64>,
    pub oauth_authorization_codes: ExpiringTokens<AuthorizationCode>,
    /// user id the access token was issued to
    pub oauth_access_tokens: ExpiringTokens<i32>,
    pub settings: Arc<Mutex<ArcadiaSettings>>,
    /// domains listed by each of the `email_blacklist_providers`, by url of the provider
    pub email_provider_blacklists: Mutex<HashMap<String, HashSet<String>>>,
    /// HTTP client for external requests (scrapers, external APIs), optionally proxied.
    pub http_client: reqwest::Client,
    /// HTTP client for internal services (tracker, IRC, etc.), always bypasses proxy.
    pub internal_http_client: reqwest::Client,
    pub musicbrainz_client: MusicBrainzClient,
    /// Where images are uploaded, resolved once from `config.image_host` and `config.oidc`.
    pub image_host: Option<ImageHost>,
    /// Every section is reachable directly on `Arcadia`, through its `Deref`.
    pub config: Config,
    /// Rate limiting policy compiled from the configuration. `None` disables rate limiting.
    pub rate_limit_policy: Option<Arc<RateLimitPolicy>>,
}

impl Deref for Arcadia {
    type Target = Config;

    fn deref(&self) -> &Self::Target {
        &self.config
    }
}

/// Builds a reqwest::Client that bypasses the proxy (for internal services like the tracker).
#[expect(
    clippy::expect_used,
    reason = "startup can not go on without it, aborting surfaces the misconfiguration right away"
)]
pub fn build_no_proxy_http_client() -> reqwest::Client {
    outbound_client_builder()
        .build()
        .expect("Failed to build no-proxy HTTP client")
}

/// Builds the HTTP client used for external requests (scrapers, external APIs).
/// When a proxy is configured, all requests (HTTP and HTTPS) are routed through it.
#[expect(
    clippy::expect_used,
    reason = "startup can not go on without it, aborting surfaces the misconfiguration right away"
)]
pub fn build_http_client(http_proxy: Option<&str>) -> reqwest::Client {
    let mut builder = outbound_client_builder();

    if let Some(proxy_url) = http_proxy {
        let proxy =
            reqwest::Proxy::all(proxy_url).expect("HTTP_PROXY contains an invalid proxy URL");
        builder = builder.proxy(proxy);
    }

    builder.build().expect("Failed to build HTTP client")
}

impl Arcadia {
    pub async fn new(
        pool: Arc<ConnectionPool>,
        config: Config,
        settings: ArcadiaSettings,
    ) -> arcadia_common::error::Result<Self> {
        let http_client = build_http_client(config.api.http_proxy.as_deref());

        for plugin in &config.scrapers {
            log::info!("External source plugin registered: {}", plugin.id);
        }

        let internal_http_client = pool.internal_http_client.clone();
        let musicbrainz_client = build_musicbrainz_client(
            format!("{} ({})", config.tracker.name, config.api.frontend_url),
            config.api.http_proxy.as_deref(),
        );

        let rate_limit_policy = config
            .rate_limits
            .as_ref()
            .map(|rate_limits| Arc::new(RateLimitPolicy::new(rate_limits)));

        let token_invalidations = Arc::new(TokenInvalidations::load(Arc::clone(&pool)).await?);

        Ok(Self {
            auth: Auth::new(Arc::clone(&pool), token_invalidations),
            home_page_cache: HomePageCache::default(),
            top_title_groups_cache: TopCache::default(),
            top_artists_cache: TopCache::default(),
            oauth_authorization_codes: ExpiringTokens::default(),
            oauth_access_tokens: ExpiringTokens::default(),
            pool,
            settings: Arc::new(Mutex::new(settings)),
            email_provider_blacklists: Mutex::default(),
            http_client,
            internal_http_client,
            musicbrainz_client,
            image_host: configured_image_host(&config),
            config,
            rate_limit_policy,
        })
    }

    /// Where scraped images are rehosted, `None` when `image_host.rehost_external_images` is off.
    pub fn rehost_image_host(&self) -> Option<&ImageHost> {
        self.image_host
            .as_ref()
            .filter(|_| self.config.image_host.rehost_external_images)
    }

    /// Refuses the actions that would break the demo for the other visitors.
    pub fn ensure_not_demo_mode(&self) -> arcadia_common::error::Result<()> {
        if self.api.demo_mode {
            return Err(arcadia_common::error::Error::DisabledInDemoMode);
        }
        Ok(())
    }

    /// Rejects any url whose host is not in the `approved_image_hosts` setting.
    pub fn validate_image_urls<'a>(
        &self,
        image_urls: impl IntoIterator<Item = &'a String>,
    ) -> arcadia_common::error::Result<()> {
        let settings = self.settings.lock();
        image_urls
            .into_iter()
            .try_for_each(|url| validate_image_url(url, &settings.approved_image_hosts))
    }
}
