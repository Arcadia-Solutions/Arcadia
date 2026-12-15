use serde::Deserialize;

// The very loader of the services, so the configuration is found and overlaid with the
// environment variables exactly like at runtime
#[path = "../../shared/src/config.rs"]
#[expect(
    dead_code,
    unreachable_pub,
    reason = "only the loader of the shared configuration module is used"
)]
mod config;

#[derive(Default, Deserialize)]
struct Configuration {
    #[serde(default)]
    api: ApiConfiguration,
}

#[derive(Default, Deserialize)]
struct ApiConfiguration {
    #[serde(default)]
    demo_mode: bool,
}

/// Sets the `demo_mode` cfg when `api.demo_mode` is enabled, so the fixtures the demo database is
/// reset to are only embedded in the binaries of a demo.
fn main() {
    println!("cargo::rustc-check-cfg=cfg(demo_mode)");
    println!("cargo::rerun-if-env-changed=ARCADIA_CONFIG");
    println!("cargo::rerun-if-env-changed=ARCADIA_API__DEMO_MODE");
    if let Some(path) = config::find_configuration_file() {
        println!("cargo::rerun-if-changed={}", path.display());
    }

    // the rest of the `api` section is read by the backend itself, it is not unknown
    if config::load::<Configuration>(&["api"]).api.demo_mode {
        println!("cargo::rustc-cfg=demo_mode");
    }
}
