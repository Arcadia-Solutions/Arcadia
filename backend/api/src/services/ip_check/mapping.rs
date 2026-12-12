//! How the JSON response of a provider is read into an `IpCheckResult`, as configured by the
//! `fields` of the provider.

use super::IP_PLACEHOLDER;
use arcadia_storage::models::ip_check::IpCheckResult;
use lazy_regex::Regex;
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};

/// Where each field of `IpCheckResult` is read from. The fields that are not mapped stay `None`.
#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FieldMapping {
    #[serde(default, deserialize_with = "deserialize_field")]
    country_code: Option<Field>,
    #[serde(default, deserialize_with = "deserialize_field")]
    country: Option<Field>,
    #[serde(default, deserialize_with = "deserialize_field")]
    region: Option<Field>,
    #[serde(default, deserialize_with = "deserialize_field")]
    city: Option<Field>,
    #[serde(default, deserialize_with = "deserialize_field")]
    latitude: Option<Field>,
    #[serde(default, deserialize_with = "deserialize_field")]
    longitude: Option<Field>,
    #[serde(default, deserialize_with = "deserialize_field")]
    asn: Option<Field>,
    #[serde(default, deserialize_with = "deserialize_field")]
    organization: Option<Field>,
    #[serde(default, deserialize_with = "deserialize_field")]
    is_vpn: Option<Field>,
    #[serde(default, deserialize_with = "deserialize_field")]
    is_proxy: Option<Field>,
    #[serde(default, deserialize_with = "deserialize_field")]
    is_tor: Option<Field>,
    #[serde(default, deserialize_with = "deserialize_field")]
    is_hosting: Option<Field>,
}

/// How the value of a field is read from the response. In the configuration, a field is either
/// only the path of the value, or the path with options (see `deserialize_field`).
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Field {
    path: Path,
    /// Values that mean the provider does not know (e.g. `0` or `"-"`), read as `None`.
    #[serde(default)]
    unknown_values: Vec<Value>,
    /// Text fields: prepended to the value when it does not start with it already, e.g. `AS`.
    prefix: Option<String>,
    /// Text fields: only the first capture group (or the whole match when there is none) of the
    /// value is kept, `None` when it does not match.
    #[serde(default, deserialize_with = "deserialize_pattern")]
    pattern: Option<Regex>,
    /// Boolean fields: the value is `true` when it is one of those, `false` otherwise, e.g.
    /// `["Data Center"]` for a connection type.
    #[serde(default)]
    true_values: Vec<Value>,
}

/// A plain string is the path of the field, anything else is read as the options of the field.
/// Going through a `Value` rather than an untagged enum keeps the error of
/// `deny_unknown_fields`, which names the key that is wrong.
fn deserialize_field<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Field>, D::Error> {
    Option::<Value>::deserialize(deserializer)?
        .map(|value| match value {
            path @ Value::String(_) => json!({ "path": path }),
            value => value,
        })
        .map(Field::deserialize)
        .transpose()
        .map_err(serde::de::Error::custom)
}

fn deserialize_pattern<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Regex>, D::Error> {
    Option::<String>::deserialize(deserializer)?
        .map(|pattern| Regex::new(&pattern))
        .transpose()
        .map_err(serde::de::Error::custom)
}

/// A dot separated path in the response, e.g. `location.country_code`. `{ip}` in a segment is
/// replaced by the checked ip address (some responses are keyed by it) and a number selects an
/// element of an array.
#[derive(Clone, Deserialize)]
#[serde(try_from = "String")]
pub(super) struct Path(Vec<String>);

impl TryFrom<String> for Path {
    type Error = String;

    fn try_from(path: String) -> Result<Self, Self::Error> {
        Path::parse(&path)
    }
}

impl Path {
    fn parse(path: &str) -> Result<Self, String> {
        let segments: Vec<String> = path.split('.').map(String::from).collect();
        if segments.iter().any(String::is_empty) {
            return Err(format!("invalid path in the ip check provider: '{path}'"));
        }
        Ok(Path(segments))
    }

    /// The value at the path, `None` when it is missing, `null` or an empty string (providers
    /// send those for what they do not know).
    pub(super) fn lookup<'a>(&self, response: &'a Value, ip: &str) -> Option<&'a Value> {
        let mut value = response;
        for segment in &self.0 {
            let segment = segment.replace(IP_PLACEHOLDER, ip);
            value = match value {
                Value::Object(object) => object.get(&segment)?,
                Value::Array(array) => array.get(segment.parse::<usize>().ok()?)?,
                _ => return None,
            };
        }
        match value {
            Value::Null => None,
            Value::String(text) if text.trim().is_empty() => None,
            _ => Some(value),
        }
    }
}

/// Numbers are compared as floats (`1` and `1.0` are the same), anything else as it is.
pub(super) fn same_value(value: &Value, expected: &Value) -> bool {
    match (value, expected) {
        (Value::Number(value), Value::Number(expected)) => value.as_f64() == expected.as_f64(),
        _ => value == expected,
    }
}

impl Field {
    fn value<'a>(&self, response: &'a Value, ip: &str) -> Option<&'a Value> {
        self.path.lookup(response, ip).filter(|value| {
            !self
                .unknown_values
                .iter()
                .any(|unknown| same_value(value, unknown))
        })
    }

    fn text(&self, response: &Value, ip: &str) -> Option<String> {
        let text = match self.value(response, ip)? {
            Value::String(text) => text.trim().to_string(),
            value @ (Value::Number(_) | Value::Bool(_)) => value.to_string(),
            _ => return None,
        };
        let text = match &self.pattern {
            Some(pattern) => {
                let captures = pattern.captures(&text)?;
                captures
                    .get(1)
                    .or_else(|| captures.get(0))?
                    .as_str()
                    .to_string()
            }
            None => text,
        };
        if text.is_empty() {
            return None;
        }
        Some(match &self.prefix {
            Some(prefix) if !text.starts_with(prefix.as_str()) => format!("{prefix}{text}"),
            _ => text,
        })
    }

    fn number(&self, response: &Value, ip: &str) -> Option<f64> {
        match self.value(response, ip)? {
            Value::Number(number) => number.as_f64(),
            // some providers send coordinates as strings
            Value::String(text) => text.trim().parse().ok(),
            _ => None,
        }
    }

    fn boolean(&self, response: &Value, ip: &str) -> Option<bool> {
        let value = self.value(response, ip)?;
        if !self.true_values.is_empty() {
            return Some(
                self.true_values
                    .iter()
                    .any(|expected| same_value(value, expected)),
            );
        }
        match value {
            Value::Bool(boolean) => Some(*boolean),
            Value::Number(number) => match number.as_f64() {
                Some(0.0) => Some(false),
                Some(1.0) => Some(true),
                _ => None,
            },
            Value::String(text) => match text.trim().to_ascii_lowercase().as_str() {
                "true" | "yes" | "1" => Some(true),
                "false" | "no" | "0" => Some(false),
                _ => None,
            },
            _ => None,
        }
    }
}

impl FieldMapping {
    pub(super) fn read(&self, response: &Value, ip: &str) -> IpCheckResult {
        let text = |field: &Option<Field>| field.as_ref()?.text(response, ip);
        let number = |field: &Option<Field>| field.as_ref()?.number(response, ip);
        let boolean = |field: &Option<Field>| field.as_ref()?.boolean(response, ip);
        IpCheckResult {
            country_code: text(&self.country_code),
            country: text(&self.country),
            region: text(&self.region),
            city: text(&self.city),
            latitude: number(&self.latitude),
            longitude: number(&self.longitude),
            asn: text(&self.asn),
            organization: text(&self.organization),
            is_vpn: boolean(&self.is_vpn),
            is_proxy: boolean(&self.is_proxy),
            is_tor: boolean(&self.is_tor),
            is_hosting: boolean(&self.is_hosting),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const IP: &str = "8.8.8.8";

    fn field(config: Value) -> Field {
        deserialize_field(config).unwrap().unwrap()
    }

    fn ip() -> &'static str {
        IP
    }

    #[test]
    fn paths_go_through_objects_arrays_and_the_ip() {
        let response = json!({"8.8.8.8": {"list": [{"name": "first"}, {"name": "second"}]}});
        let path = Path::parse("{ip}.list.1.name").unwrap();
        assert_eq!(path.lookup(&response, ip()), Some(&json!("second")));
        assert_eq!(Path::parse("list.5").unwrap().lookup(&response, ip()), None);
        assert!(Path::parse("a..b").is_err());
    }

    #[test]
    fn missing_null_and_empty_values_are_unknown() {
        let response = json!({"null": null, "empty": " ", "zero": 0, "dash": "-"});
        for path in ["missing", "null", "empty"] {
            assert_eq!(field(json!(path)).text(&response, ip()), None, "{path}");
        }
        assert_eq!(
            field(json!({"path": "zero", "unknown_values": [0]})).text(&response, ip()),
            None
        );
        assert_eq!(
            field(json!({"path": "dash", "unknown_values": ["-"]})).text(&response, ip()),
            None
        );
    }

    #[test]
    fn text_is_prefixed_and_matched() {
        let response = json!({"number": 15169, "prefixed": "AS15169", "as": "AS15169 Google LLC"});
        let asn = field(json!({"path": "number", "prefix": "AS"}));
        assert_eq!(asn.text(&response, ip()).as_deref(), Some("AS15169"));
        let asn = field(json!({"path": "prefixed", "prefix": "AS"}));
        assert_eq!(asn.text(&response, ip()).as_deref(), Some("AS15169"));
        let asn = field(json!({"path": "as", "pattern": "^(\\S+)"}));
        assert_eq!(asn.text(&response, ip()).as_deref(), Some("AS15169"));
        let asn = field(json!({"path": "as", "pattern": "^\\d+"}));
        assert_eq!(asn.text(&response, ip()), None);
    }

    #[test]
    fn numbers_are_read_from_strings_too() {
        let response = json!({"number": 37.5, "text": "-97.8220", "invalid": "north"});
        assert_eq!(field(json!("number")).number(&response, ip()), Some(37.5));
        assert_eq!(field(json!("text")).number(&response, ip()), Some(-97.822));
        assert_eq!(field(json!("invalid")).number(&response, ip()), None);
    }

    #[test]
    fn booleans_are_read_from_booleans_numbers_strings_or_true_values() {
        let response = json!({"bool": true, "one": 1, "no": "no", "type": "Data Center"});
        assert_eq!(field(json!("bool")).boolean(&response, ip()), Some(true));
        assert_eq!(field(json!("one")).boolean(&response, ip()), Some(true));
        assert_eq!(field(json!("no")).boolean(&response, ip()), Some(false));
        assert_eq!(field(json!("type")).boolean(&response, ip()), None);
        let hosting = field(json!({"path": "type", "true_values": ["Data Center", "hosting"]}));
        assert_eq!(hosting.boolean(&response, ip()), Some(true));
        let hosting = field(json!({"path": "type", "true_values": ["hosting"]}));
        assert_eq!(hosting.boolean(&response, ip()), Some(false));
        let hosting = field(json!({"path": "missing", "true_values": ["hosting"]}));
        assert_eq!(hosting.boolean(&response, ip()), None);
    }

    #[test]
    fn unknown_options_and_fields_are_refused() {
        let error = serde_json::from_value::<Field>(json!({"path": "a", "prefx": "AS"}))
            .err()
            .unwrap();
        assert!(
            error.to_string().contains("unknown field `prefx`"),
            "{error}"
        );
        assert!(serde_json::from_value::<Field>(json!({"path": "a", "pattern": "("})).is_err());
        assert!(serde_json::from_value::<FieldMapping>(json!({"county": "country"})).is_err());
    }
}
