use serde::{Deserialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};

/// Name of the single configuration file of the project, located at the root of the repository.
const CONFIGURATION_FILE_NAME: &str = "config.yml";

/// Environment variable holding an explicit path to the configuration file. When it is not set,
/// the file is looked up in the current directory and its parents.
const CONFIGURATION_PATH_VARIABLE: &str = "ARCADIA_CONFIG";

/// Locates the configuration file: the path given by `ARCADIA_CONFIG` when it is set, otherwise
/// the first `config.yml` found walking up from the current directory.
pub fn find_configuration_file() -> Option<PathBuf> {
    if let Ok(path) = std::env::var(CONFIGURATION_PATH_VARIABLE) {
        return Some(PathBuf::from(path));
    }

    let current_directory = std::env::current_dir().ok()?;
    let mut directory: Option<&Path> = Some(current_directory.as_path());
    while let Some(candidate_directory) = directory {
        let candidate = candidate_directory.join(CONFIGURATION_FILE_NAME);
        if candidate.is_file() {
            return Some(candidate);
        }
        directory = candidate_directory.parent();
    }

    None
}

/// Sets `val` at the path of `segments` under `value`, turning every non-mapping value on that path
/// into a mapping. `val` stays a string when it replaces a string, otherwise it is parsed as YAML.
fn set_nested_value(value: &mut yaml_serde::Value, segments: &[String], val: String) {
    let Some((segment, rest)) = segments.split_first() else {
        *value = match value {
            yaml_serde::Value::String(_) => yaml_serde::Value::String(val),
            _ => yaml_serde::from_str(&val).unwrap_or(yaml_serde::Value::String(val)),
        };
        return;
    };
    let mut mapping = match std::mem::take(value) {
        yaml_serde::Value::Mapping(mapping) => mapping,
        _ => yaml_serde::Mapping::new(),
    };
    set_nested_value(
        mapping
            .entry(yaml_serde::Value::String(segment.clone()))
            .or_insert(yaml_serde::Value::Null),
        rest,
        val,
    );
    *value = yaml_serde::Value::Mapping(mapping);
}

/// Overlays environment variables onto a `yaml_serde::Value` configuration tree.
///
/// Precedence:
/// 1. `ARCADIA_<SECTION>__<KEY>`
/// 2. Underlying YAML values in `root`
pub fn merge_env_vars(
    root: &mut yaml_serde::Value,
    env_vars: impl IntoIterator<Item = (String, String)>,
) {
    for (key, val) in env_vars {
        if key == CONFIGURATION_PATH_VARIABLE {
            continue;
        }

        let Some(stripped) = key.strip_prefix("ARCADIA_") else {
            continue;
        };

        let segments: Vec<String> = stripped
            .split("__")
            .map(|s| s.to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();

        if segments.is_empty() {
            continue;
        }

        set_nested_value(root, &segments, val);
    }
}

/// Reads and parses the configuration file, overlaid with environment variables.
///
/// Every service deserializes only the sections it needs, see [`from_value`] for the keys it
/// reports as unknown.
pub fn load<T: DeserializeOwned>(other_services_keys: &[&str]) -> T {
    let mut root: yaml_serde::Value = match find_configuration_file() {
        Some(path) => {
            let contents = std::fs::read_to_string(&path).unwrap_or_else(|error| {
                panic!(
                    "cannot read the configuration file '{}': {error}",
                    path.display()
                )
            });
            yaml_serde::from_str(&contents).unwrap_or_else(|error| {
                panic!(
                    "cannot parse the configuration file '{}': {error}",
                    path.display()
                )
            })
        }
        None => yaml_serde::Value::Mapping(yaml_serde::Mapping::new()),
    };

    merge_env_vars(&mut root, std::env::vars());

    let (config, unknown_keys) = from_value(root, other_services_keys).unwrap_or_else(|error| {
        panic!(
            "cannot load configuration: {error}. \
             Ensure '{CONFIGURATION_FILE_NAME}' exists or provide required settings via \
             'ARCADIA_<SECTION>__<KEY>' environment variables."
        )
    });
    for key in unknown_keys {
        #[expect(
            clippy::print_stderr,
            reason = "the logger is configured by this very configuration, it is not set up yet"
        )]
        {
            eprintln!(
                "WARN unknown configuration key '{key}', it is ignored (renamed or removed?)"
            );
        }
    }
    config
}

/// Deserializes the configuration, returning it with the keys of the sections it reads that it
/// does not know, which are most likely misspelled or were renamed. The sections it does not read
/// at all belong to the other services, as do `other_services_keys`, sections or keys (with all
/// the keys below them) of the sections it shares with another service. Errors name the key they
/// come from.
pub fn from_value<T: DeserializeOwned>(
    root: yaml_serde::Value,
    other_services_keys: &[&str],
) -> Result<(T, Vec<String>), serde_path_to_error::Error<yaml_serde::Error>> {
    let mut unknown_keys = Vec::new();
    let mut collect_unknown_key = |path: serde_ignored::Path<'_>| {
        // `?` marks the inside of an Option
        let key = path.to_string().replace(".?", "");
        let read_by_another_service = other_services_keys.iter().any(|other_service_key| {
            key.strip_prefix(other_service_key)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        });
        if key.contains('.') && !read_by_another_service {
            unknown_keys.push(key);
        }
    };
    let config = serde_path_to_error::deserialize(serde_ignored::Deserializer::new(
        root,
        &mut collect_unknown_key,
    ))?;
    Ok((config, unknown_keys))
}

#[derive(Clone, Deserialize)]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub name: String,
    /// Size of the connection pool.
    pub max_connections: u32,
    /// Seconds a query waits for a free connection of the pool before failing.
    pub acquire_timeout_seconds: u64,
}

impl DatabaseConfig {
    /// Connection string given to sqlx.
    pub fn url(&self) -> String {
        format!(
            "postgresql://{}:{}@{}:{}/{}",
            self.user, self.password, self.host, self.port, self.name
        )
    }
}

/// Keeps the password out of any debug output.
impl std::fmt::Debug for DatabaseConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DatabaseConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("user", &self.user)
            .field("password", &"[redacted]")
            .field("name", &self.name)
            .field("max_connections", &self.max_connections)
            .field("acquire_timeout_seconds", &self.acquire_timeout_seconds)
            .finish()
    }
}

/// Refuses short secrets, which covers the empty placeholders of `config.example.yml`,
/// so that a deployment can not run with a guessable signing key or shared secret.
pub fn deserialize_secret<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<String, D::Error> {
    let secret = String::deserialize(deserializer)?;
    if secret.len() < 32 {
        return Err(serde::de::Error::custom(
            "secrets must be at least 32 characters long, generate one with `openssl rand -hex 32`",
        ));
    }
    Ok(secret)
}

/// Default of the `log_level` key of every service.
pub fn default_log_level() -> String {
    "info,sqlx=info".to_string()
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TelemetryConfig {
    /// OTLP gRPC endpoint. When it is not set, telemetry is only written to stdout.
    /// Shared by every service, the log level is configured per service.
    #[serde(default)]
    pub otlp_endpoint: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Deserialize)]
    struct TestConfig {
        database: DatabaseConfig,
        #[serde(default)]
        api: Option<TestApiConfig>,
    }

    #[derive(Debug, Deserialize)]
    struct TestApiConfig {
        port: u16,
        host: String,
        debug: bool,
    }

    #[test]
    fn test_merge_env_vars_overrides_yaml() {
        let yaml = r#"
database:
  host: localhost
  port: 5432
  user: arcadia
  password: old_password
  name: arcadia
  max_connections: 20
  acquire_timeout_seconds: 30
api:
  port: 8080
  host: 127.0.0.1
  debug: false
"#;
        let mut root: yaml_serde::Value = yaml_serde::from_str(yaml).unwrap();
        let envs = vec![
            ("ARCADIA_DATABASE__PASSWORD".into(), "new_secret".into()),
            ("ARCADIA_API__PORT".into(), "9090".into()),
            ("ARCADIA_API__DEBUG".into(), "true".into()),
        ];
        merge_env_vars(&mut root, envs);
        let parsed: TestConfig = yaml_serde::from_value(root).unwrap();

        assert_eq!(parsed.database.password, "new_secret");
        assert_eq!(parsed.database.port, 5432);
        assert_eq!(parsed.api.as_ref().unwrap().port, 9090);
        assert_eq!(parsed.api.as_ref().unwrap().host, "127.0.0.1");
        assert!(parsed.api.as_ref().unwrap().debug);
    }

    #[test]
    fn test_merge_env_vars_preserves_literal_strings() {
        let yaml = r#"
database:
  host: localhost
  port: 5432
  user: arcadia
  password: old_password
  name: arcadia
  max_connections: 20
  acquire_timeout_seconds: 30
api:
  port: 8080
  host: 127.0.0.1
  debug: false
"#;
        let mut root: yaml_serde::Value = yaml_serde::from_str(yaml).unwrap();
        let envs = vec![
            ("ARCADIA_DATABASE__PASSWORD".into(), "12345".into()),
            ("ARCADIA_DATABASE__USER".into(), "true".into()),
            ("ARCADIA_DATABASE__NAME".into(), "null".into()),
            ("ARCADIA_DATABASE__HOST".into(), "~".into()),
            ("ARCADIA_API__PORT".into(), "9090".into()),
            ("ARCADIA_API__DEBUG".into(), "true".into()),
        ];
        merge_env_vars(&mut root, envs);
        let parsed: TestConfig = yaml_serde::from_value(root).unwrap();

        assert_eq!(parsed.database.password, "12345");
        assert_eq!(parsed.database.user, "true");
        assert_eq!(parsed.database.name, "null");
        assert_eq!(parsed.database.host, "~");
        assert_eq!(parsed.api.as_ref().unwrap().port, 9090);
        assert!(parsed.api.as_ref().unwrap().debug);
    }

    #[test]
    fn test_load_panics_on_missing_or_dir_config() {
        let dir = std::env::temp_dir();
        let missing = dir.join("arcadia_nonexistent_config_file_test.yml");
        if missing.exists() {
            let _ = std::fs::remove_file(&missing);
        }

        // Missing file
        unsafe { std::env::set_var(CONFIGURATION_PATH_VARIABLE, &missing) };
        assert!(std::panic::catch_unwind(|| load::<TestConfig>(&[])).is_err());

        // Directory
        unsafe { std::env::set_var(CONFIGURATION_PATH_VARIABLE, &dir) };
        assert!(std::panic::catch_unwind(|| load::<TestConfig>(&[])).is_err());

        // Cleanup
        unsafe { std::env::remove_var(CONFIGURATION_PATH_VARIABLE) };
    }

    #[test]
    fn test_from_value_reports_the_unknown_keys_and_names_the_failing_one() {
        let yaml = r#"
database:
  host: localhost
  port: 5432
  user: arcadia
  password: password
  name: arcadia
  max_connections: 20
  acquire_timeout_seconds: 30
  max_connection: 10
api:
  port: 8080
  host: 127.0.0.1
  debug: false
  read_by_another_service: true
backup:
  mode: docker
"#;
        let root: yaml_serde::Value = yaml_serde::from_str(yaml).unwrap();
        let (_, unknown_keys) =
            from_value::<TestConfig>(root.clone(), &["api.read_by_another_service"]).unwrap();
        assert_eq!(unknown_keys, ["database.max_connection"]);
        let (_, unknown_keys) = from_value::<TestConfig>(root, &[]).unwrap();
        assert_eq!(
            unknown_keys,
            ["database.max_connection", "api.read_by_another_service"]
        );

        let root: yaml_serde::Value =
            yaml_serde::from_str(&yaml.replace("  port: 5432\n", "")).unwrap();
        let error = from_value::<TestConfig>(root, &[]).err().unwrap();
        assert_eq!(error.to_string(), "database: missing field `port`");
    }

    #[test]
    fn test_deserialize_secret_rejects_short_secrets() {
        #[derive(Deserialize)]
        struct SecretConfig {
            #[serde(deserialize_with = "deserialize_secret")]
            secret: String,
        }
        assert!(yaml_serde::from_str::<SecretConfig>("secret: sensitivejwtsecret").is_err());
        assert!(yaml_serde::from_str::<SecretConfig>("secret: \"\"").is_err());
        let valid_secret = "a".repeat(32);
        let parsed: SecretConfig =
            yaml_serde::from_str(&format!("secret: {valid_secret}")).unwrap();
        assert_eq!(parsed.secret, valid_secret);
    }
}
