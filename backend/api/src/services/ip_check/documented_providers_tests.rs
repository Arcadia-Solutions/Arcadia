//! The provider configurations given as examples in the documentation, read with sample
//! responses of each API.

use super::{IpCheckProvidersConfig, ProviderConfig};
use arcadia_storage::models::ip_check::IpCheckResult;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, net::IpAddr};

const DOCUMENTATION: &str = include_str!("../../../../../docs/src/ip-check-providers.md");

#[derive(Deserialize)]
struct Example {
    api: ExampleApi,
}

#[derive(Deserialize)]
struct ExampleApi {
    ip_check_providers: BTreeMap<String, ProviderConfig>,
}

/// The providers configured in the collapsible sections of the documentation.
fn documented_providers() -> BTreeMap<String, ProviderConfig> {
    let mut providers = BTreeMap::new();
    for section in DOCUMENTATION.split("<details>").skip(1) {
        let section = section.split("</details>").next().unwrap();
        let yaml = section
            .split("```yaml\n")
            .nth(1)
            .and_then(|block| block.split("```").next())
            .expect("every provider section has a yaml example");
        let example: Example = yaml_serde::from_str(yaml).unwrap();
        providers.extend(example.api.ip_check_providers);
    }
    providers
}

fn provider(name: &str) -> ProviderConfig {
    documented_providers()
        .remove(name)
        .unwrap_or_else(|| panic!("{name} is not documented"))
}

fn check(name: &str, ip: &str, response: &Value) -> IpCheckResult {
    let ip: IpAddr = ip.parse().unwrap();
    provider(name).read(response, ip).unwrap()
}

fn fails(name: &str, response: &Value) -> bool {
    provider(name)
        .read(response, "8.8.8.8".parse().unwrap())
        .is_err()
}

fn text(value: &str) -> Option<String> {
    Some(value.to_string())
}

#[test]
fn every_documented_provider_is_tested() {
    let names: Vec<String> = documented_providers().into_keys().collect();
    assert_eq!(
        names,
        [
            "ip2location_io",
            "ip_api",
            "ipapi_is",
            "ipqualityscore",
            "proxycheck",
            "vpnapi",
            "vpndetection"
        ]
    );
}

#[test]
fn documented_providers_are_a_valid_configuration() {
    let config = IpCheckProvidersConfig {
        providers: documented_providers(),
    };
    let names: Vec<&str> = config
        .providers_by_priority()
        .into_iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "proxycheck",
            "ipapi_is",
            "ipqualityscore",
            "vpnapi",
            "ip_api",
            "vpndetection",
            "ip2location_io"
        ]
    );
}

#[test]
fn proxycheck() {
    let result = check(
        "proxycheck",
        "8.8.8.8",
        &json!({"status":"ok","8.8.8.8":{"network":{"asn":"AS15169","provider":"Google LLC","type":"Business"},"location":{"country_name":"United States","country_code":"US","region_name":"California","city_name":"Mountain View","latitude":37.422,"longitude":-122.085},"detections":{"proxy":false,"vpn":true,"tor":false,"hosting":false}}}),
    );
    assert_eq!(
        result,
        IpCheckResult {
            country_code: text("US"),
            country: text("United States"),
            region: text("California"),
            city: text("Mountain View"),
            latitude: Some(37.422),
            longitude: Some(-122.085),
            asn: text("AS15169"),
            organization: text("Google LLC"),
            is_vpn: Some(true),
            is_proxy: Some(false),
            is_tor: Some(false),
            is_hosting: Some(false),
        }
    );

    let result = check(
        "proxycheck",
        "2001:4860:4860::8888",
        &json!({"status":"warning","message":"almost out of queries","2001:4860:4860::8888":{"network":{"asn":"AS15169","provider":"Google LLC"},"location":{"country_code":"US","region_name":"","city_name":""},"detections":{"proxy":false,"vpn":false,"tor":false,"hosting":true}}}),
    );
    assert_eq!(result.country_code.as_deref(), Some("US"));
    assert_eq!(result.city, None);
    assert_eq!(result.is_hosting, Some(true));

    assert!(fails(
        "proxycheck",
        &json!({"status":"denied","message":"limit reached"})
    ));
}

#[test]
fn ipapi_is() {
    let result = check(
        "ipapi_is",
        "8.8.8.8",
        &json!({"ip":"8.8.8.8","is_vpn":false,"is_proxy":false,"is_tor":false,"is_datacenter":true,"asn":{"asn":15169,"org":"Google LLC"},"location":{"country":"United States","country_code":"US","state":"California","city":"Mountain View","latitude":37.38605,"longitude":-122.08385}}),
    );
    assert_eq!(
        result,
        IpCheckResult {
            country_code: text("US"),
            country: text("United States"),
            region: text("California"),
            city: text("Mountain View"),
            latitude: Some(37.38605),
            longitude: Some(-122.08385),
            asn: text("AS15169"),
            organization: text("Google LLC"),
            is_vpn: Some(false),
            is_proxy: Some(false),
            is_tor: Some(false),
            is_hosting: Some(true),
        }
    );

    assert!(fails("ipapi_is", &json!({"error":"Invalid API key"})));
}

#[test]
fn ipqualityscore() {
    let result = check(
        "ipqualityscore",
        "8.8.8.8",
        &json!({"success":true,"message":"Success","fraud_score":0,"country_code":"US","region":"California","city":"Mountain View","ISP":"Google","ASN":15169,"latitude":37.39,"longitude":-122.07,"proxy":true,"vpn":false,"tor":false,"connection_type":"Data Center"}),
    );
    assert_eq!(
        result,
        IpCheckResult {
            country_code: text("US"),
            country: None,
            region: text("California"),
            city: text("Mountain View"),
            latitude: Some(37.39),
            longitude: Some(-122.07),
            asn: text("AS15169"),
            organization: text("Google"),
            is_vpn: Some(false),
            is_proxy: Some(true),
            is_tor: Some(false),
            is_hosting: Some(true),
        }
    );

    let result = check(
        "ipqualityscore",
        "8.8.8.8",
        &json!({"success":true,"country_code":"FR","ASN":3215,"connection_type":"Residential"}),
    );
    assert_eq!(result.is_hosting, Some(false));

    assert!(fails(
        "ipqualityscore",
        &json!({"success":false,"message":"You have insufficient credits to make this query."})
    ));
}

#[test]
fn vpnapi() {
    let result = check(
        "vpnapi",
        "8.8.8.8",
        &json!({"ip":"8.8.8.8","security":{"vpn":false,"proxy":false,"tor":false,"relay":false},"location":{"city":"","region":"","country":"United States","continent":"North America","region_code":"","country_code":"US","continent_code":"NA","latitude":"37.7510","longitude":"-97.8220","time_zone":"America/Chicago","is_in_european_union":false},"network":{"network":"8.8.8.0/24","autonomous_system_number":"AS15169","autonomous_system_organization":"GOOGLE"}}),
    );
    assert_eq!(
        result,
        IpCheckResult {
            country_code: text("US"),
            country: text("United States"),
            region: None,
            city: None,
            latitude: Some(37.751),
            longitude: Some(-97.822),
            asn: text("AS15169"),
            organization: text("GOOGLE"),
            is_vpn: Some(false),
            is_proxy: Some(false),
            is_tor: Some(false),
            is_hosting: None,
        }
    );

    assert!(fails(
        "vpnapi",
        &json!({"message":"Invalid API key. Get a free API key at https://vpnapi.io"})
    ));
}

#[test]
fn ip_api() {
    let result = check(
        "ip_api",
        "8.8.8.8",
        &json!({"status":"success","country":"United States","countryCode":"US","regionName":"Virginia","city":"Ashburn","lat":39.03,"lon":-77.5,"isp":"Google LLC","as":"AS15169 Google LLC","proxy":true,"hosting":true}),
    );
    assert_eq!(
        result,
        IpCheckResult {
            country_code: text("US"),
            country: text("United States"),
            region: text("Virginia"),
            city: text("Ashburn"),
            latitude: Some(39.03),
            longitude: Some(-77.5),
            asn: text("AS15169"),
            organization: text("Google LLC"),
            is_vpn: None,
            is_proxy: Some(true),
            is_tor: None,
            is_hosting: Some(true),
        }
    );

    assert!(fails(
        "ip_api",
        &json!({"status":"fail","message":"reserved range"})
    ));
}

#[test]
fn vpndetection() {
    let result = check(
        "vpndetection",
        "185.65.135.230",
        &json!({"ip":"185.65.135.230","is_bogon":false,"is_vpn":true,"is_relay":false,"is_tor":false,"relay":{},"tor":{},"location":{"continent":"EU","continent_name":"Europe","country":"SE","country_name":"Sweden","timezone":"Europe/Stockholm"},"asn":{"asn":39351,"name":"31173 Services AB","domain":"31173.se","type":"isp","prefix":"185.65.135.0/24"}}),
    );
    assert_eq!(
        result,
        IpCheckResult {
            country_code: text("SE"),
            country: text("Sweden"),
            region: None,
            city: None,
            latitude: None,
            longitude: None,
            asn: text("AS39351"),
            organization: text("31173 Services AB"),
            is_vpn: Some(true),
            is_proxy: Some(false),
            is_tor: Some(false),
            is_hosting: Some(false),
        }
    );

    let result = check(
        "vpndetection",
        "8.8.8.8",
        &json!({"ip":"8.8.8.8","is_bogon":false,"is_vpn":false,"is_relay":false,"is_tor":false,"relay":{},"tor":{},"location":{"country":"","country_name":""},"asn":{"asn":0,"name":"","domain":"","type":"","prefix":""}}),
    );
    assert_eq!(
        result,
        IpCheckResult {
            is_vpn: Some(false),
            is_proxy: Some(false),
            is_tor: Some(false),
            ..Default::default()
        }
    );

    assert!(fails("vpndetection", &json!({"detail":"Not found"})));
}

#[test]
fn vpndetection_request() {
    let provider = provider("vpndetection");
    let ip: IpAddr = "8.8.8.8".parse().unwrap();
    assert_eq!(
        provider.url(ip).unwrap().as_str(),
        "https://api.vpndetection.io/8.8.8.8"
    );
    let authorization = provider
        .request(&reqwest::Client::new(), ip)
        .unwrap()
        .build()
        .unwrap()
        .headers()
        .get("Authorization")
        .unwrap()
        .clone();
    assert_eq!(authorization, "Bearer your_vpndetection_api_key");
    assert!(authorization.is_sensitive());

    let keyless = ProviderConfig {
        api_key: None,
        ..provider
    };
    assert!(
        keyless
            .request(&reqwest::Client::new(), ip)
            .unwrap()
            .build()
            .unwrap()
            .headers()
            .get("Authorization")
            .is_none()
    );
}

#[test]
fn ip2location_io() {
    // free plan, without the proxy details
    let result = check(
        "ip2location_io",
        "8.8.8.8",
        &json!({"ip":"8.8.8.8","country_code":"US","country_name":"United States of America","region_name":"California","city_name":"Mountain View","latitude":37.38605,"longitude":-122.08385,"zip_code":"94043","time_zone":"-08:00","asn":"15169","as":"Google LLC","is_proxy":false}),
    );
    assert_eq!(
        result,
        IpCheckResult {
            country_code: text("US"),
            country: text("United States of America"),
            region: text("California"),
            city: text("Mountain View"),
            latitude: Some(37.38605),
            longitude: Some(-122.08385),
            asn: text("AS15169"),
            organization: text("Google LLC"),
            is_vpn: None,
            is_proxy: Some(false),
            is_tor: None,
            is_hosting: None,
        }
    );

    // paid plan, with the proxy details
    let result = check(
        "ip2location_io",
        "185.65.135.230",
        &json!({"ip":"185.65.135.230","country_code":"SE","country_name":"Sweden","region_name":"Stockholms lan","city_name":"Stockholm","latitude":59.33275,"longitude":18.06484,"asn":"39351","as":"31173 Services AB","is_proxy":true,"proxy":{"proxy_type":"VPN","threat":"-","provider":"Mullvad","is_vpn":true,"is_tor":false,"is_data_center":false,"is_public_proxy":false}}),
    );
    assert_eq!(
        result,
        IpCheckResult {
            country_code: text("SE"),
            country: text("Sweden"),
            region: text("Stockholms lan"),
            city: text("Stockholm"),
            latitude: Some(59.33275),
            longitude: Some(18.06484),
            asn: text("AS39351"),
            organization: text("31173 Services AB"),
            is_vpn: Some(true),
            is_proxy: Some(true),
            is_tor: Some(false),
            is_hosting: Some(false),
        }
    );

    let result = check(
        "ip2location_io",
        "8.8.8.8",
        &json!({"ip":"8.8.8.8","country_code":"US","country_name":"United States of America","region_name":"-","city_name":"-","latitude":0,"longitude":0,"asn":"-","as":"-","is_proxy":false}),
    );
    assert_eq!(result.region, None);
    assert_eq!(result.asn, None);
    assert_eq!(result.organization, None);

    assert!(fails(
        "ip2location_io",
        &json!({"error":{"error_code":10000,"error_message":"Invalid API key."}})
    ));
}

#[test]
fn ip2location_io_query() {
    let provider = provider("ip2location_io");
    let ip: IpAddr = "8.8.8.8".parse().unwrap();
    assert_eq!(
        provider.url(ip).unwrap().as_str(),
        "https://api.ip2location.io/?ip=8.8.8.8&key=your_ip2location_io_api_key"
    );
    let keyless = ProviderConfig {
        api_key: None,
        ..provider
    };
    assert_eq!(
        keyless.url(ip).unwrap().as_str(),
        "https://api.ip2location.io/?ip=8.8.8.8"
    );
}
