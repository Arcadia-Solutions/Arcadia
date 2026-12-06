# IP Check Providers

Arcadia can check where the registration ip of the users comes from (geolocation, vpn, proxy, tor, datacenter). The ip is checked in the background on registration (the result is stored), and on demand by the users with the `view_registration_ips` permission (the result is only stored if they choose to). The users whose ip was never checked can be checked with a maintenance tool.

The checks are made with external HTTP APIs returning JSON. None is hard-coded: each provider is declared under `api.ip_check_providers` in `config.yml` with the url to call and where each piece of information is in its response. Any service with such an API can be used, the [examples below](#providers) cover the ones known to work.

- A provider is enabled when its entry is present, and the checks are disabled when there is none.
- They are tried from the lowest `priority` number to the highest one, the next one being used when a provider fails (down, rate limited, quota exhausted, unexpected response, etc.).
- Their requests go through `api.http_proxy` when it is set.
- Private addresses (e.g. when the client ip is not forwarded by the reverse proxy) are not checked.
- The name of the provider (its key in the configuration) is stored with the result of the check and shown with it.

## Configuration

```yaml
api:
  ip_check_providers:
    # any name, shown with the results of its checks
    my_provider:
      priority: 1
      # called with a GET request, {ip} and {api_key} are replaced
      url: "https://api.example.com/v1/{ip}"
      # optional, replaces {api_key} in the url, the query parameters and the headers
      api_key: your_api_key
      # optional, added to the url ({ip} and {api_key} are replaced)
      query:
        key: "{api_key}"
      # optional, sent with the request ({ip} and {api_key} are replaced)
      headers:
        Authorization: "Bearer {api_key}"
      # optional, for the APIs sending their errors with a successful status code
      success:
        path: status
        equals: [ok]
      # optional, logged when the check fails
      error_message: message
      # where each field of the result is in the response, the ones left out stay unknown
      fields:
        country_code: location.country_code
        country: location.country
        region: location.region
        city: location.city
        latitude: location.latitude
        longitude: location.longitude
        asn: { path: network.asn, prefix: AS }
        organization: network.organization
        is_vpn: security.vpn
        is_proxy: security.proxy
        is_tor: security.tor
        is_hosting: { path: network.type, true_values: [hosting] }
```

| Key | Required | Description |
| :--- | :--- | :--- |
| `priority` | yes | Order in which the providers are tried, lowest first. |
| `url` | yes | Url called with a `GET` request. `{ip}` is replaced by the checked address, `{api_key}` by `api_key`. |
| `api_key` | no | The key of the account at the provider, see [Environment variables](#environment-variables) to keep it out of `config.yml`. |
| `query` | no | Query parameters added to the url. A parameter using `{api_key}` is left out when `api_key` is not set, for the APIs usable without a key. |
| `headers` | no | Headers sent with the request. Like the query parameters, a header using `{api_key}` is left out when `api_key` is not set. |
| `success` | no | The check fails when the value at `path` is not one of `equals`. Without `equals`, `path` only has to be in the response. |
| `error_message` | no | Path of the reason of a failure in the response, logged when the check fails. |
| `fields` | yes | Where each field is in the response, see below. |

Requests failing, responses with an error status code, responses that are not JSON, responses not meeting `success` and responses without any of the mapped fields are failures: the next provider is tried.

### Fields

The fields are those of the result stored for each check:

| Field | Type | Description |
| :--- | :--- | :--- |
| `country_code` | text | ISO 3166-1 alpha-2, e.g. `US` |
| `country` | text | |
| `region` | text | |
| `city` | text | |
| `latitude` | number | |
| `longitude` | number | |
| `asn` | text | e.g. `AS15169` |
| `organization` | text | The owner of the network or the ISP. |
| `is_vpn` | boolean | |
| `is_proxy` | boolean | |
| `is_tor` | boolean | |
| `is_hosting` | boolean | The address belongs to a datacenter or a hosting company. |

Each field is either the path of its value in the response, or the path with some options. A path is made of the keys leading to the value, separated by dots (e.g. `location.country_code`). A number selects an element of an array (e.g. `results.0.country`), and `{ip}` is replaced by the checked address, for the responses keyed by it.

Missing values, `null` and empty strings are read as unknown. The values are converted to the type of the field: numbers sent as strings (e.g. `"37.7510"`) are read as numbers, and `true`/`false`, `1`/`0`, `"true"`/`"false"` and `"yes"`/`"no"` as booleans.

| Option | Fields | Description |
| :--- | :--- | :--- |
| `path` | all | Path of the value in the response. |
| `unknown_values` | all | Values meaning the provider does not know, read as unknown, e.g. `[0]` or `["-"]`. |
| `prefix` | text | Prepended to the value when it does not start with it already, e.g. `AS` for the APIs sending the ASN as a number. |
| `pattern` | text | A regular expression, only the first capture group (or the whole match when there is no group) of the value is kept. The value is unknown when it does not match. |
| `true_values` | boolean | The field is `true` when the value is one of those, and `false` otherwise, e.g. `["Data Center"]` for a connection type. |

### Environment variables

Like any setting, the keys can be set with [environment variables](configuration.md#environment-variables), the name of the provider being part of the path. For example, the `api_key` of a provider named `proxycheck` can be set with `ARCADIA_API__IP_CHECK_PROVIDERS__PROXYCHECK__API_KEY`. The path is matched to the name in `config.yml` without regard to case, so a provider named `Acme` is also set with `ARCADIA_API__IP_CHECK_PROVIDERS__ACME__API_KEY`. The rest of the provider still has to be in `config.yml`.

## Providers

These configurations are tested against sample responses of each API. The limits of the free plans are the ones known at the time of writing, check the website of each provider for the current ones. Copy the entries you want under `api.ip_check_providers` and adjust the priorities.

<details>
<summary>proxycheck.io</summary>

100 requests per day without a key, 1000 with a free account's key.

```yaml
api:
  ip_check_providers:
    proxycheck:
      priority: 1
      url: "https://proxycheck.io/v3/{ip}"
      # optional
      api_key: your_proxycheck_api_key
      query:
        key: "{api_key}"
      # "warning" still comes with the information, "denied" and "error" do not
      success:
        path: status
        equals: [ok, warning]
      error_message: message
      # the response is keyed by the checked address
      fields:
        country_code: "{ip}.location.country_code"
        country: "{ip}.location.country_name"
        region: "{ip}.location.region_name"
        city: "{ip}.location.city_name"
        latitude: "{ip}.location.latitude"
        longitude: "{ip}.location.longitude"
        asn: "{ip}.network.asn"
        organization: "{ip}.network.provider"
        is_vpn: "{ip}.detections.vpn"
        is_proxy: "{ip}.detections.proxy"
        is_tor: "{ip}.detections.tor"
        is_hosting: "{ip}.detections.hosting"
```

</details>

<details>
<summary>ipapi.is</summary>

1000 requests per day with a free account's key (required).

```yaml
api:
  ip_check_providers:
    ipapi_is:
      priority: 2
      url: "https://api.ipapi.is/"
      api_key: your_ipapi_is_api_key
      query:
        q: "{ip}"
        key: "{api_key}"
      # errors (invalid key, exhausted quota, etc.) are sent as {"error": "..."}, possibly with
      # a 200 status code
      success:
        path: ip
      error_message: error
      fields:
        country_code: location.country_code
        country: location.country
        region: location.state
        city: location.city
        latitude: location.latitude
        longitude: location.longitude
        # sent as a number
        asn: { path: asn.asn, prefix: AS }
        organization: asn.org
        is_vpn: is_vpn
        is_proxy: is_proxy
        is_tor: is_tor
        is_hosting: is_datacenter
```

</details>

<details>
<summary>IPQualityScore</summary>

1000 requests per month with a free account's key (required). It does not return the name of the country.

```yaml
api:
  ip_check_providers:
    ipqualityscore:
      priority: 3
      url: "https://ipqualityscore.com/api/json/ip/{api_key}/{ip}"
      api_key: your_ipqualityscore_api_key
      # errors, including exhausted credits, are sent with a 200 status code
      success:
        path: success
        equals: [true]
      error_message: message
      fields:
        country_code: country_code
        region: region
        city: city
        latitude: latitude
        longitude: longitude
        # sent as a number
        asn: { path: ASN, prefix: AS }
        organization: ISP
        is_vpn: vpn
        is_proxy: proxy
        is_tor: tor
        # Residential, Mobile, Corporate, Education or Data Center
        is_hosting: { path: connection_type, true_values: [Data Center] }
```

</details>

<details>
<summary>vpnapi.io</summary>

1000 requests per day with a free account's key (required). No datacenter flag.

```yaml
api:
  ip_check_providers:
    vpnapi:
      priority: 4
      url: "https://vpnapi.io/api/{ip}"
      api_key: your_vpnapi_api_key
      query:
        key: "{api_key}"
      success:
        path: security
      error_message: message
      fields:
        country_code: location.country_code
        country: location.country
        region: location.region
        city: location.city
        # sent as strings, e.g. "37.7510"
        latitude: location.latitude
        longitude: location.longitude
        asn: network.autonomous_system_number
        organization: network.autonomous_system_organization
        is_vpn: security.vpn
        is_proxy: security.proxy
        is_tor: security.tor
```

</details>

<details>
<summary>ip-api.com</summary>

No key, 45 requests per minute, free for non-commercial use only. Its proxy flag also covers vpns and tor.

> [!WARNING]
> Its free tier is http only, the ips of the users are sent unencrypted.

```yaml
api:
  ip_check_providers:
    ip_api:
      priority: 5
      url: "http://ip-api.com/json/{ip}?fields=status,message,country,countryCode,regionName,city,lat,lon,isp,as,proxy,hosting"
      success:
        path: status
        equals: [success]
      error_message: message
      fields:
        country_code: countryCode
        country: country
        region: regionName
        city: city
        latitude: lat
        longitude: lon
        # e.g. "AS15169 Google LLC"
        asn: { path: as, pattern: '^(\S+)' }
        organization: isp
        is_proxy: proxy
        is_hosting: hosting
```

</details>

<details>
<summary>vpndetection.io</summary>

The key is optional; the vpn flag comes with a free account's key, and an answer without it fails the success condition, so the next provider is tried (terms: <https://vpndetection.io/terms>, privacy: <https://vpndetection.io/privacy>). Its datacenter flag comes from the network's type, which takes a paid key, its proxy flag covers relays like iCloud Private Relay, and it has no region or city.

```yaml
api:
  ip_check_providers:
    vpndetection:
      priority: 6
      url: "https://api.vpndetection.io/{ip}"
      # optional
      api_key: your_vpndetection_api_key
      headers:
        Authorization: "Bearer {api_key}"
      success:
        path: is_vpn
      fields:
        country_code: location.country
        country: location.country_name
        # unknown networks are sent as asn 0 with empty strings
        asn: { path: asn.asn, prefix: AS, unknown_values: [0] }
        organization: asn.name
        is_vpn: is_vpn
        is_proxy: is_relay
        is_tor: is_tor
        # isp, hosting, education, government or business
        is_hosting: { path: asn.type, true_values: [hosting] }
```

</details>

<details>
<summary>IP2Location.io</summary>

1000 requests per day without a key, 50,000 per month with a free account's key. On the free plan, `is_proxy` should only cover public proxies, and the vpn, tor and datacenter flags are only returned with the paid plans: they stay unknown otherwise. Documentation: <https://www.ip2location.io/ip2location-documentation>

```yaml
api:
  ip_check_providers:
    ip2location_io:
      priority: 7
      url: "https://api.ip2location.io/"
      # optional
      api_key: your_ip2location_io_api_key
      query:
        key: "{api_key}"
        ip: "{ip}"
      # errors are sent as {"error": {"error_message": "..."}}
      success:
        path: ip
      error_message: error.error_message
      # "-" is sent for what is not known
      fields:
        country_code: { path: country_code, unknown_values: ["-"] }
        country: { path: country_name, unknown_values: ["-"] }
        region: { path: region_name, unknown_values: ["-"] }
        city: { path: city_name, unknown_values: ["-"] }
        latitude: latitude
        longitude: longitude
        # sent without the AS prefix
        asn: { path: asn, prefix: AS, unknown_values: ["-"] }
        organization: { path: as, unknown_values: ["-"] }
        is_proxy: is_proxy
        # only returned with the paid plans
        is_vpn: proxy.is_vpn
        is_tor: proxy.is_tor
        is_hosting: proxy.is_data_center
```

</details>

## Upgrading from the built-in providers

Before, the providers were built into Arcadia and configured with only a `priority` and an `api_key`, e.g.:

```yaml
api:
  ip_check_providers:
    proxycheck:
      priority: 1
      api_key: your_proxycheck_api_key
```

Replace each entry with the matching configuration [above](#providers), keeping its name, `priority` and `api_key`. The names of the examples are the ones of the former built-in providers, so the checks stored before the upgrade keep being shown with the same provider names. Arcadia refuses to start with an entry of the former format, since it has no `url` nor `fields`.
