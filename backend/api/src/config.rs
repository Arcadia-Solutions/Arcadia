use arcadia_periodic_tasks::config::PeriodicTasksConfig;
use arcadia_shared::config::{
    DatabaseConfig, TelemetryConfig, default_log_level, deserialize_secret,
};
use arcadia_storage::models::arcadia_settings::HttpMethod;
use reqwest::Url;
use serde::Deserialize;
use std::num::NonZeroU32;

use std::collections::BTreeMap;

use arcadia_storage::models::title_group::ContentType;

use crate::{handlers::scrapers::ExternalSource, services::ip_check::IpCheckProvidersConfig};

/// Sections of the `config.yml` file used by the API. The other ones are ignored.
#[derive(Clone, Deserialize)]
pub struct Config {
    pub api: ApiConfig,
    pub database: DatabaseConfig,
    pub tracker: TrackerConfig,
    pub periodic_tasks: PeriodicTasksConfig,
    #[serde(default)]
    pub smtp: SmtpConfig,
    /// When set, only the emails of these domains are accepted.
    #[serde(default)]
    pub email_whitelist: Vec<String>,
    #[serde(default)]
    pub email_blacklist: Vec<String>,
    /// Urls of lists of domains to blacklist, with one domain per line.
    #[serde(default)]
    pub email_blacklist_providers: Vec<String>,
    #[serde(default)]
    pub image_host: ImageHostConfig,
    #[serde(default)]
    pub ergo: ErgoConfig,
    #[serde(default)]
    pub telemetry: TelemetryConfig,
    /// The content types title groups can be created with. Existing title groups of the other
    /// ones are still displayed and editable.
    #[serde(deserialize_with = "deserialize_content_types")]
    pub content_types: Vec<ContentType>,
    /// External sources provided by plugins, declared by the instance administrator.
    #[serde(default)]
    pub scrapers: Vec<ExternalSourcePlugin>,
    /// The service (Elysia) allowed to SSO its users via Arcadia's OpenID Connect provider.
    #[serde(default)]
    pub oidc: Option<OidcConfig>,
    #[serde(default)]
    pub frontend: FrontendConfig,
    /// Optional: per subject rate limiting. Absent = rate limiting is disabled.
    #[serde(default)]
    pub rate_limits: Option<RateLimitsConfig>,
}

impl Config {
    /// The tracker reads the rest of the `tracker` section, and vite the rest of the `frontend`
    /// and `scrapers` ones.
    pub const OTHER_SERVICES_KEYS: &[&str] = &["tracker", "frontend", "scrapers"];

    pub fn load() -> Self {
        let config: Self = arcadia_shared::config::load(Self::OTHER_SERVICES_KEYS);
        assert!(
            config.email_whitelist.is_empty()
                || (config.email_blacklist.is_empty()
                    && config.email_blacklist_providers.is_empty()),
            "email_whitelist can not be set together with email_blacklist or email_blacklist_providers"
        );
        config
    }

    /// Emails are not sent in demo mode, whatever the smtp section holds.
    pub fn emails_enabled(&self) -> bool {
        self.smtp.is_enabled() && !self.api.demo_mode
    }
}

fn deserialize_content_types<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<ContentType>, D::Error> {
    let content_types = Vec::<ContentType>::deserialize(deserializer)?;
    if content_types.is_empty() {
        return Err(serde::de::Error::custom(
            "content_types must list at least one content type",
        ));
    }
    if let Some((_, duplicate)) = content_types.iter().enumerate().find(|(i, content_type)| {
        content_types
            .iter()
            .take(*i)
            .any(|other| other == *content_type)
    }) {
        return Err(serde::de::Error::custom(format!(
            "content_types lists {duplicate:?} more than once"
        )));
    }
    Ok(content_types)
}

/// The only part of the frontend section the API needs.
#[derive(Clone, Default, Deserialize)]
pub struct FrontendConfig {
    /// Domains sent the site's origin as referrer, every other one gets none.
    #[serde(default)]
    pub referrer_allowed_domains: Vec<String>,
}

#[derive(Clone, Deserialize)]
pub struct OidcConfig {
    /// Public URL of `/api/oauth`, exactly as the client is configured with.
    pub issuer: Url,
    pub client_id: String,
    pub client_secret: String,
    /// The only redirect URI the client may use, matched exactly.
    #[serde(deserialize_with = "deserialize_redirect_uri")]
    pub redirect_uri: String,
}

/// Kept as the raw string for exact matching, but must be an absolute URL without a fragment,
/// since the authorization code is appended as query parameters (RFC 6749 §3.1.2).
fn deserialize_redirect_uri<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<String, D::Error> {
    let redirect_uri = String::deserialize(deserializer)?;
    let url = Url::parse(&redirect_uri).map_err(serde::de::Error::custom)?;
    if url.fragment().is_some() {
        return Err(serde::de::Error::custom(
            "oidc.redirect_uri must not contain a fragment",
        ));
    }
    Ok(redirect_uri)
}

fn default_host() -> String {
    "127.0.0.1".to_string()
}

fn default_api_port() -> u16 {
    8080
}

fn default_top_cache_seconds() -> u64 {
    900
}

#[derive(Clone, Deserialize)]
pub struct ApiConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_api_port")]
    pub port: u16,
    #[serde(deserialize_with = "deserialize_secret")]
    pub jwt_secret: String,
    pub frontend_url: Url,
    /// Overridden by the `RUST_LOG` environment variable when it is set.
    #[serde(default = "default_log_level")]
    pub log_level: String,
    #[serde(default)]
    pub tmdb_api_key: Option<String>,
    #[serde(default)]
    pub comic_vine_api_key: Option<String>,
    /// When set, outgoing requests to external services are routed through this proxy.
    /// Internal requests (tracker, irc, image host, etc.) are not affected.
    #[serde(default)]
    pub http_proxy: Option<String>,
    /// Biggest `page_size` accepted on the paginated endpoints. Bigger values are capped to it.
    pub max_page_size: u32,
    /// Biggest torrent accepted on upload, in bytes. The size is declared by the uploader in the
    /// .torrent file, and is used to compute the bonus points rewarded for seeding.
    pub max_torrent_size_bytes: u64,
    /// How long the top titles and artists of the default periods are cached, in seconds.
    #[serde(default = "default_top_cache_seconds")]
    pub top_cache_seconds: u64,
    #[serde(default)]
    pub ip_check_providers: IpCheckProvidersConfig,
    /// Header set by the reverse proxy holding the original ip address of the client.
    /// The last address of the comma separated list is selected. Leave unset to use the connecting
    /// ip address when there is no reverse proxy.
    #[serde(default)]
    pub reverse_proxy_client_ip_header_name: Option<String>,
    /// Demo mode: the database is reset to the fixtures on startup and every day, emails are not sent
    /// and the actions that would break the demo for the other visitors are refused.
    #[serde(default)]
    pub demo_mode: bool,
}

#[derive(Clone, Deserialize)]
pub struct TrackerConfig {
    pub name: String,
    pub url: Url,
    pub url_internal: Url,
    #[serde(deserialize_with = "deserialize_secret")]
    pub api_key: String,
    #[serde(default)]
    pub torrent_source_tag: Option<String>,
}

#[derive(Clone, Default, Deserialize)]
pub struct SmtpConfig {
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub from_email: Option<String>,
    #[serde(default)]
    pub from_name: Option<String>,
}

impl SmtpConfig {
    /// Emails are only sent when every key of the section is set.
    pub fn is_enabled(&self) -> bool {
        self.host.is_some()
            && self.port.is_some()
            && self.username.is_some()
            && self.password.is_some()
            && self.from_email.is_some()
            && self.from_name.is_some()
    }
}

#[derive(Clone, Default, Deserialize)]
pub struct ErgoConfig {
    #[serde(default)]
    pub api_url: Option<String>,
    #[serde(default)]
    pub api_bearer_token: Option<String>,
    /// Token that Ergo sends when calling the auth callback endpoint.
    #[serde(default)]
    pub auth_callback_token: Option<String>,
}

impl ErgoConfig {
    pub fn is_enabled(&self) -> bool {
        self.api_url.is_some() && self.api_bearer_token.is_some()
    }
}

#[derive(Clone, Default, Deserialize)]
pub struct ImageHostConfig {
    /// Base URL of Elysia, which also needs the `oidc` section: uploads are authenticated with
    /// its client credentials and kept under the uploading user's identity.
    #[serde(default)]
    pub elysia_url: Option<String>,
    /// Automatically rehost images coming from external database scrapers.
    #[serde(default)]
    pub rehost_external_images: bool,
}

fn default_timeout_seconds() -> u64 {
    30
}

/// An external source (scraper) provided by a plugin running as a separate service.
/// Declared by the instance administrator in the `scrapers` section of the configuration file.
#[derive(Debug, Clone, Deserialize)]
pub struct ExternalSourcePlugin {
    /// Used as the last segment of `/api/external-sources/{source_id}`.
    pub id: String,
    pub placeholder: String,
    /// The websites the plugin accepts links from, by name.
    /// A single plugin may serve several websites, dispatching on the link it is given.
    pub sources: BTreeMap<String, ExternalSourceWebsite>,
    /// Endpoint scraping a title, called with the `url` query parameter.
    pub title_url: String,
    /// Endpoint collecting the rating of a link, called with the `url` query parameter.
    /// `None` when the plugin does not collect ratings.
    pub ratings_url: Option<String>,
    #[serde(default = "default_timeout_seconds")]
    pub timeout_seconds: u64,
}

/// A website a plugin accepts links from.
#[derive(Debug, Clone, Deserialize)]
pub struct ExternalSourceWebsite {
    pub content_types: Vec<ContentType>,
    /// The links on this domain (or one of its subdomains) belong to the website, displayed with
    /// its name and icon. Both are added to the frontend at build time.
    pub domain: String,
    pub icon: String,
    /// Appended to the ratings, e.g. `/ 10` or `%`. Set only for the websites whose ratings the
    /// plugin collects, which needs `ratings_url`.
    pub rating_scale: Option<String>,
}

impl ExternalSourcePlugin {
    /// What the interface needs to display the source.
    pub fn external_source(&self) -> ExternalSource {
        ExternalSource {
            id: self.id.clone(),
            placeholder: self.placeholder.clone(),
            sources: self
                .sources
                .iter()
                .map(|(name, website)| (name.clone(), website.content_types.clone()))
                .collect(),
        }
    }

    /// Whether the plugin collects ratings and the link is on the domain (or a subdomain) of one of
    /// its websites with a `rating_scale`.
    pub fn collects_rating_of(&self, link: &str) -> bool {
        if self.ratings_url.is_none() {
            return false;
        }
        let Some(host) = Url::parse(link)
            .ok()
            .and_then(|url| url.host_str().map(str::to_owned))
        else {
            return false;
        };
        self.sources.values().any(|website| {
            website.rating_scale.is_some()
                && (host == website.domain || host.ends_with(&format!(".{}", website.domain)))
        })
    }
}

/// Quota applied to every request that no rule matches.
#[derive(Clone, Copy, Deserialize)]
pub struct RateLimitQuotaConfig {
    pub requests: NonZeroU32,
    pub per_seconds: NonZeroU32,
}

/// A single rule of the ordered list. `method` applies to every method when it is unset.
#[derive(Clone, Deserialize)]
pub struct RateLimitRuleConfig {
    pub path_prefix: String,
    #[serde(default)]
    pub method: Option<HttpMethod>,
    pub requests: NonZeroU32,
    pub per_seconds: NonZeroU32,
}

/// The rules are matched in the order they are written in the configuration file, and the
/// first match wins.
#[derive(Clone, Deserialize)]
pub struct RateLimitsConfig {
    pub default: RateLimitQuotaConfig,
    #[serde(default)]
    pub rules: Vec<RateLimitRuleConfig>,
}
