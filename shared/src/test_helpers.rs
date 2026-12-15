use serde::de::DeserializeOwned;

use crate::config::{from_value, merge_env_vars};

/// The keys of `config.example.yml` that the service configuration `T` reports as unknown,
/// with the keys the example leaves empty or commented out filled in.
#[expect(clippy::unwrap_used, reason = "only called from tests")]
pub fn example_configuration_unknown_keys<T: DeserializeOwned>(
    other_services_keys: &[&str],
) -> Vec<String> {
    let mut root: yaml_serde::Value =
        yaml_serde::from_str(include_str!("../../config.example.yml")).unwrap();
    let secret = "a".repeat(32);
    merge_env_vars(
        &mut root,
        [
            ("ARCADIA_DATABASE__HOST", "localhost"),
            ("ARCADIA_DATABASE__PORT", "5432"),
            ("ARCADIA_DATABASE__USER", "arcadia"),
            ("ARCADIA_DATABASE__PASSWORD", "password"),
            ("ARCADIA_DATABASE__NAME", "arcadia"),
            ("ARCADIA_REDIS__PASSWORD", "password"),
            ("ARCADIA_API__JWT_SECRET", &secret),
            ("ARCADIA_TRACKER__API_KEY", &secret),
        ]
        .map(|(key, value)| (key.to_owned(), value.to_owned())),
    );
    from_value::<T>(root, other_services_keys).unwrap().1
}
