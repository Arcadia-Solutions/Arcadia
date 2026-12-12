//! Checks of ip addresses with HTTP APIs returning JSON, each one configured by the instance
//! administrator: the url to call and where every field of `IpCheckResult` is in the response.

mod mapping;

use arcadia_common::error::{Error, Result};
use arcadia_storage::models::ip_check::{IpCheck, IpCheckResult};
use mapping::{FieldMapping, Path, same_value};
use reqwest::{
    Url,
    header::{HeaderName, HeaderValue},
};
use serde::{
    Deserialize, Deserializer,
    de::{self, MapAccess},
};
use serde_json::Value;
use std::{collections::BTreeMap, fmt, net::IpAddr, time::Duration};

/// A slow provider must not hold the next ones back for too long.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

const IP_PLACEHOLDER: &str = "{ip}";
const API_KEY_PLACEHOLDER: &str = "{api_key}";

type BoxError = Box<dyn std::error::Error + Send + Sync>;
type ProviderResult = std::result::Result<IpCheckResult, BoxError>;

/// The providers keyed by their name, which is stored with the checks they make. The
/// configuration is validated when it is read, so a mistake stops the startup.
#[derive(Clone, Default)]
pub struct IpCheckProvidersConfig {
    providers: BTreeMap<String, ProviderConfig>,
}

impl<'de> Deserialize<'de> for IpCheckProvidersConfig {
    /// Every provider is read on its own, so that its name is in the error of a mistake. An
    /// administrator upgrading from the built-in providers gets there first: their entries have
    /// no `url` nor `fields`.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        struct ProvidersVisitor;

        impl<'de> de::Visitor<'de> for ProvidersVisitor {
            type Value = IpCheckProvidersConfig;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a map of ip check providers keyed by name")
            }

            fn visit_map<A: MapAccess<'de>>(
                self,
                mut map: A,
            ) -> std::result::Result<Self::Value, A::Error> {
                let mut providers = BTreeMap::new();
                while let Some(name) = map.next_key::<String>()? {
                    let provider = map.next_value::<ProviderConfig>().map_err(|error| {
                        de::Error::custom(format!(
                            "ip check provider '{name}': {error}. The configuration of the providers is in docs/src/ip-check-providers.md, see \"Upgrading from the built-in providers\" for the former format"
                        ))
                    })?;
                    providers.insert(name, provider);
                }
                IpCheckProvidersConfig::try_from(providers).map_err(de::Error::custom)
            }
        }

        deserializer.deserialize_map(ProvidersVisitor)
    }
}

impl TryFrom<BTreeMap<String, ProviderConfig>> for IpCheckProvidersConfig {
    type Error = String;

    fn try_from(
        providers: BTreeMap<String, ProviderConfig>,
    ) -> std::result::Result<Self, Self::Error> {
        for (name, provider) in &providers {
            // the paths of the environment variables are lowercased
            if name.chars().any(|character| character.is_ascii_uppercase()) {
                return Err(format!(
                    "ip check provider '{name}': the name must be lowercase, to be set with environment variables"
                ));
            }
            if provider.url.contains(API_KEY_PLACEHOLDER) && provider.api_key.is_none() {
                return Err(format!(
                    "ip check provider '{name}': the url needs an api_key, which is not set"
                ));
            }
            // without it, every check would be of the address of the server, and succeed with
            // data that is wrong for the ip that is checked
            let uses_the_ip = provider.url.contains(IP_PLACEHOLDER)
                || provider
                    .query
                    .values()
                    .chain(provider.headers.values())
                    .any(|value| value.contains(IP_PLACEHOLDER));
            if !uses_the_ip {
                return Err(format!(
                    "ip check provider '{name}': none of the url, the query parameters and the headers has {IP_PLACEHOLDER}, so the ip checked would not be sent"
                ));
            }
        }
        Ok(Self { providers })
    }
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProviderConfig {
    /// The providers are tried from the lowest priority to the highest one.
    priority: u32,
    /// Called with a GET request, `{ip}` and `{api_key}` being replaced.
    url: String,
    /// Replaces `{api_key}` in the url, the query parameters and the headers.
    api_key: Option<String>,
    /// Added to the url, `{ip}` and `{api_key}` being replaced. A parameter using `{api_key}` is
    /// left out when there is no `api_key`, for the providers usable without one.
    #[serde(default)]
    query: BTreeMap<String, String>,
    /// Sent with the request, `{ip}` and `{api_key}` being replaced. A header using `{api_key}`
    /// is left out when there is no `api_key`.
    #[serde(default)]
    headers: BTreeMap<String, String>,
    /// For the providers sending their errors with a successful status code: the check fails
    /// when the response does not meet it.
    success: Option<SuccessCondition>,
    /// Path of the reason of a failure in the response, logged when the check fails.
    error_message: Option<Path>,
    fields: FieldMapping,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuccessCondition {
    path: Path,
    /// The value at `path` must be one of those. When empty, `path` only has to be in the
    /// response.
    #[serde(default)]
    equals: Vec<Value>,
}

impl SuccessCondition {
    fn is_met(&self, response: &Value, ip: &str) -> bool {
        self.path.lookup(response, ip).is_some_and(|value| {
            self.equals.is_empty()
                || self
                    .equals
                    .iter()
                    .any(|expected| same_value(value, expected))
        })
    }
}

/// `template` with `{ip}` and `{api_key}` replaced, `None` when it needs an api key and there is
/// none.
fn fill(template: &str, ip: &str, api_key: Option<&str>) -> Option<String> {
    let filled = template.replace(IP_PLACEHOLDER, ip);
    if filled.contains(API_KEY_PLACEHOLDER) {
        Some(filled.replace(API_KEY_PLACEHOLDER, api_key?))
    } else {
        Some(filled)
    }
}

impl ProviderConfig {
    fn url(&self, ip: IpAddr) -> std::result::Result<Url, BoxError> {
        let ip = ip.to_string();
        // form-urlencoded uses '+' for spaces, which is only meaningful in the query
        // string; in a path, '+' is a literal plus.
        let encoded_api_key: Option<String> = self.api_key.as_deref().map(|api_key| {
            url::form_urlencoded::byte_serialize(api_key.as_bytes())
                .collect::<String>()
                .replace('+', "%20")
        });
        // the api key is set when the url needs it, which is checked at startup
        let url = self.url.replace(IP_PLACEHOLDER, &ip).replace(
            API_KEY_PLACEHOLDER,
            encoded_api_key.as_deref().unwrap_or_default(),
        );
        let mut url = Url::parse(&url)?;
        let query: Vec<(&String, String)> = self
            .query
            .iter()
            .filter_map(|(name, value)| Some((name, fill(value, &ip, self.api_key.as_deref())?)))
            .collect();
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query);
        }
        Ok(url)
    }

    fn request(
        &self,
        client: &reqwest::Client,
        ip: IpAddr,
    ) -> std::result::Result<reqwest::RequestBuilder, BoxError> {
        let mut request = client.get(self.url(ip)?).timeout(REQUEST_TIMEOUT);
        let ip_text = ip.to_string();
        for (name, template) in &self.headers {
            let Some(value) = fill(template, &ip_text, self.api_key.as_deref()) else {
                continue;
            };
            let mut value = HeaderValue::from_str(&value)?;
            value.set_sensitive(template.contains(API_KEY_PLACEHOLDER));
            request = request.header(HeaderName::from_bytes(name.as_bytes())?, value);
        }
        Ok(request)
    }

    async fn check(&self, client: &reqwest::Client, ip: IpAddr) -> ProviderResult {
        let response: Value = self
            .request(client, ip)?
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        self.read(&response, ip)
    }

    fn read(&self, response: &Value, ip: IpAddr) -> ProviderResult {
        let ip = ip.to_string();
        let ip = ip.as_str();
        if let Some(success) = &self.success
            && !success.is_met(response, ip)
        {
            let message = self
                .error_message
                .as_ref()
                .and_then(|path| path.lookup(response, ip))
                .map(|message| match message {
                    Value::String(message) => message.clone(),
                    message => message.to_string(),
                })
                .unwrap_or_else(|| "the response is not a successful one".to_string());
            return Err(message.into());
        }
        let result = self.fields.read(response, ip);
        if result == IpCheckResult::default() {
            return Err("none of the mapped fields are in the response".into());
        }
        Ok(result)
    }
}

impl IpCheckProvidersConfig {
    pub fn is_enabled(&self) -> bool {
        !self.providers.is_empty()
    }

    fn providers_by_priority(&self) -> Vec<(&String, &ProviderConfig)> {
        let mut providers: Vec<(&String, &ProviderConfig)> = self.providers.iter().collect();
        providers.sort_by_key(|(_, provider)| provider.priority);
        providers
    }

    /// The result of the first provider that succeeds.
    pub async fn check_ip(&self, client: &reqwest::Client, ip: IpAddr) -> Result<IpCheck> {
        if !is_public(ip) {
            return Err(Error::IpNotPublic);
        }
        for (name, provider) in self.providers_by_priority() {
            match provider.check(client, ip).await {
                Ok(result) => {
                    return Ok(IpCheck {
                        provider: name.clone(),
                        result,
                    });
                }
                // the url of the request can hold the api key of the provider
                Err(error) => match error.downcast::<reqwest::Error>() {
                    Ok(error) => {
                        log::warn!("ip check with {name} failed: {}", error.without_url())
                    }
                    Err(error) => log::warn!("ip check with {name} failed: {error}"),
                },
            }
        }
        Err(Error::IpCheckFailed)
    }
}

/// Providers cannot tell anything about private, loopback, etc. addresses: checking them would
/// only use their quotas up.
pub fn is_public(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => {
            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_unspecified()
                || ip.is_broadcast()
                || ip.is_documentation()
                // shared address space (carrier-grade NAT), 100.64.0.0/10
                || (ip.octets()[0] == 100 && ip.octets()[1] & 0b1100_0000 == 64))
        }
        IpAddr::V6(ip) => {
            !(ip.is_loopback()
                || ip.is_unspecified()
                || ip.is_unique_local()
                || ip.is_unicast_link_local()
                || ip.is_multicast())
        }
    }
}

#[cfg(test)]
mod documented_providers_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn provider(config: &str) -> ProviderConfig {
        yaml_serde::from_str(config).unwrap()
    }

    #[test]
    fn providers_are_ordered_by_priority() {
        let config: IpCheckProvidersConfig = yaml_serde::from_str(
            r#"
            first: {priority: 3, url: "https://a.example/{ip}", fields: {city: city}}
            second: {priority: 1, url: "https://b.example/{ip}", fields: {city: city}}
            third: {priority: 2, url: "https://c.example/{ip}", fields: {city: city}}
            "#,
        )
        .unwrap();

        let names: Vec<&str> = config
            .providers_by_priority()
            .into_iter()
            .map(|(name, _)| name.as_str())
            .collect();

        assert_eq!(names, ["second", "third", "first"]);
    }

    #[test]
    fn placeholders_are_replaced_in_the_url_query_and_headers() {
        let provider = provider(
            r#"
            priority: 1
            url: "https://api.example/check/{api_key}/{ip}?fields=all"
            api_key: "a/b c"
            query: {ip: "{ip}", key: "{api_key}"}
            headers: {Authorization: "Bearer {api_key}"}
            fields: {city: city}
            "#,
        );
        let ip: IpAddr = "2001:db8::1".parse().unwrap();
        assert_eq!(
            provider.url(ip).unwrap().as_str(),
            "https://api.example/check/a%2Fb%20c/2001:db8::1?fields=all&ip=2001%3Adb8%3A%3A1&key=a%2Fb+c"
        );
        let request = provider
            .request(&reqwest::Client::new(), ip)
            .unwrap()
            .build()
            .unwrap();
        let authorization = request.headers().get("Authorization").unwrap();
        assert_eq!(authorization, "Bearer a/b c");
        assert!(authorization.is_sensitive());
    }

    #[test]
    fn parameters_needing_a_missing_api_key_are_left_out() {
        let provider = provider(
            r#"
            priority: 1
            url: "https://api.example/{ip}"
            query: {key: "{api_key}"}
            headers: {X-Key: "{api_key}"}
            fields: {city: city}
            "#,
        );
        let ip: IpAddr = "8.8.8.8".parse().unwrap();
        assert_eq!(
            provider.url(ip).unwrap().as_str(),
            "https://api.example/8.8.8.8"
        );
        let request = provider
            .request(&reqwest::Client::new(), ip)
            .unwrap()
            .build()
            .unwrap();
        assert!(request.headers().get("X-Key").is_none());
    }

    #[test]
    fn a_url_needing_a_missing_api_key_is_refused_at_startup() {
        let config =
            r#"{priority: 1, url: "https://api.example/{api_key}/{ip}", fields: {city: city}}"#;
        let error = yaml_serde::from_str::<IpCheckProvidersConfig>(&format!("acme: {config}"))
            .err()
            .unwrap();
        assert!(error.to_string().contains("'acme'"), "{error}");
        assert!(error.to_string().contains("api_key"), "{error}");

        let config = config.replace("fields", "api_key: secret, fields");
        assert!(yaml_serde::from_str::<IpCheckProvidersConfig>(&format!("acme: {config}")).is_ok());
    }

    #[test]
    fn a_provider_not_using_the_ip_is_refused_at_startup() {
        let error = yaml_serde::from_str::<IpCheckProvidersConfig>(
            r#"acme: {priority: 1, url: "https://api.example/check", fields: {city: city}}"#,
        )
        .err()
        .unwrap();
        assert!(error.to_string().contains("'acme'"), "{error}");
        assert!(error.to_string().contains("{ip}"), "{error}");

        for config in [
            r#"acme: {priority: 1, url: "https://api.example/{ip}", fields: {city: city}}"#,
            r#"acme: {priority: 1, url: "https://api.example/", query: {ip: "{ip}"}, fields: {city: city}}"#,
            r#"acme: {priority: 1, url: "https://api.example/", headers: {X-Ip: "{ip}"}, fields: {city: city}}"#,
        ] {
            assert!(
                yaml_serde::from_str::<IpCheckProvidersConfig>(config).is_ok(),
                "{config}"
            );
        }
    }

    #[test]
    fn the_former_format_is_refused_with_the_provider_and_the_documentation() {
        let error = yaml_serde::from_str::<IpCheckProvidersConfig>(
            "proxycheck: {priority: 1, api_key: secret}",
        )
        .err()
        .unwrap()
        .to_string();
        assert!(error.contains("'proxycheck'"), "{error}");
        assert!(error.contains("missing field `url`"), "{error}");
        assert!(error.contains("docs/src/ip-check-providers.md"), "{error}");
    }

    #[test]
    fn provider_names_must_be_lowercase() {
        let config = r#"{priority: 1, url: "https://api.example/{ip}", fields: {city: city}}"#;
        let error = yaml_serde::from_str::<IpCheckProvidersConfig>(&format!("Acme: {config}"))
            .err()
            .unwrap();
        assert!(error.to_string().contains("'Acme'"), "{error}");
        assert!(
            yaml_serde::from_str::<IpCheckProvidersConfig>(&format!("acme_2: {config}")).is_ok()
        );
    }

    #[test]
    fn unsuccessful_responses_are_errors_with_their_message() {
        let provider = provider(
            r#"
            priority: 1
            url: "https://api.example/{ip}"
            success: {path: status, equals: [ok, warning]}
            error_message: message
            fields: {city: city}
            "#,
        );
        let ip: IpAddr = "8.8.8.8".parse().unwrap();
        let error = provider
            .read(&json!({"status": "denied", "message": "limit reached"}), ip)
            .unwrap_err();
        assert_eq!(error.to_string(), "limit reached");
        assert!(provider.read(&json!({"city": "Paris"}), ip).is_err());
        let result = provider
            .read(&json!({"status": "warning", "city": "Paris"}), ip)
            .unwrap();
        assert_eq!(result.city.as_deref(), Some("Paris"));
    }

    #[test]
    fn responses_without_any_mapped_field_are_errors() {
        let provider =
            provider(r#"{priority: 1, url: "https://api.example/{ip}", fields: {city: city}}"#);
        let ip: IpAddr = "8.8.8.8".parse().unwrap();
        assert!(provider.read(&json!({"error": "invalid key"}), ip).is_err());
    }

    #[test]
    fn unknown_keys_are_refused() {
        assert!(
            yaml_serde::from_str::<ProviderConfig>(
                r#"{priority: 1, url: "https://api.example/{ip}", fields: {}, api_kye: key}"#
            )
            .is_err()
        );
    }

    #[test]
    fn only_public_ips_are_checked() {
        for ip in ["8.8.8.8", "2001:4860:4860::8888", "::ffff:8.8.8.8"] {
            assert!(is_public(ip.parse().unwrap()), "{ip}");
        }
        for ip in [
            "10.10.4.88",
            "172.18.0.2",
            "192.168.1.1",
            "127.0.0.1",
            "100.64.0.1",
            "169.254.1.1",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:10.0.0.1",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn no_provider_configured_is_disabled() {
        assert!(!IpCheckProvidersConfig::default().is_enabled());
    }
}
