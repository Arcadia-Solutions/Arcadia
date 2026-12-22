use actix_web::{HttpRequest, http::Method};
use arcadia_storage::models::arcadia_settings::HttpMethod;
use std::net::IpAddr;

pub mod api_key_scopes;
pub mod auth_middleware;
pub mod page_size_cap;
pub mod rate_limit;
pub mod side_effects;

/// The methods the settings and the rate limiting rules can name. Any other method (HEAD,
/// OPTIONS, ...) is not matched by a rule.
pub fn http_method(method: &Method) -> Option<HttpMethod> {
    match *method {
        Method::GET => Some(HttpMethod::Get),
        Method::POST => Some(HttpMethod::Post),
        Method::PUT => Some(HttpMethod::Put),
        Method::PATCH => Some(HttpMethod::Patch),
        Method::DELETE => Some(HttpMethod::Delete),
        _ => None,
    }
}

/// Ip address of the client: the last address of the last reverse proxy header line when one is
/// configured (the ones before can come from the client), the connecting address otherwise.
/// Forwarding headers are only trusted when the reverse proxy header is configured, otherwise
/// anyone could pick the address used for them.
pub fn client_ip(request: &HttpRequest, reverse_proxy_header: Option<&str>) -> Option<IpAddr> {
    match reverse_proxy_header {
        Some(header_name) => request
            .headers()
            .get_all(header_name)
            .next_back()
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.rsplit(',').next())
            .and_then(|value| value.trim().parse().ok()),
        None => request.peer_addr().map(|address| address.ip()),
    }
}
