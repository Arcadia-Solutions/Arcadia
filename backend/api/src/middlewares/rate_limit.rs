use crate::{
    Arcadia,
    config::RateLimitsConfig,
    middlewares::{
        auth_middleware::{Authdata, routed_path},
        client_ip, http_method,
    },
};
use actix_web::{
    HttpMessage as _,
    body::{BoxBody, MessageBody},
    dev::{ServiceRequest, ServiceResponse},
    middleware::Next,
    web::Data,
};
use arcadia_common::error::Error;
use arcadia_storage::{models::arcadia_settings::HttpMethod, redis::RedisPoolInterface};
use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter, clock::Clock};
use parking_lot::Mutex;
use std::{
    collections::HashMap,
    net::{IpAddr, Ipv6Addr},
    num::NonZeroU32,
    sync::Arc,
    time::{Duration, Instant},
};

/// What a rate limiting bucket is keyed on: the user when the request is authenticated, the
/// address of the client otherwise.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RateLimitSubject {
    User(i32),
    Ip(IpAddr),
}

/// Outcome of checking one request against the policy.
#[derive(Debug)]
pub enum RateLimitDecision<'a> {
    Allowed,
    Rejected {
        /// The `path_prefix` of the matched rule, or "default".
        rule: &'a str,
        retry_after_seconds: u64,
    },
}

/// The name reported for requests that no rule matched.
const DEFAULT_RULE_NAME: &str = "default";

/// Failed authentications are counted against the quota of this endpoint.
const LOGIN_PATH: &str = "/api/auth/login";

/// How often the limiters are swept. `retain_recent` only drops keys whose allowance is fully
/// replenished, so this is a memory against cpu trade rather than a correctness knob.
const SWEEP_INTERVAL: Duration = Duration::from_secs(60);

struct CompiledRule {
    path_prefix: String,
    method: Option<HttpMethod>,
    limiter: DefaultKeyedRateLimiter<RateLimitSubject>,
}

pub struct RateLimitPolicy {
    rules: Vec<CompiledRule>,
    default_limiter: DefaultKeyedRateLimiter<RateLimitSubject>,
    /// Addresses whose failed authentications exhausted the login quota, until it replenishes.
    /// `governor` cannot check a quota without consuming it, so this is what lets a blocked
    /// address be refused before its credentials are validated.
    authentication_blocked_until: Mutex<HashMap<IpAddr, Instant>>,
}

/// Builds a limiter allowing `requests` immediately, then replenishing the allowance smoothly
/// at `requests` per `per_seconds`.
fn keyed_limiter(
    requests: NonZeroU32,
    per_seconds: NonZeroU32,
) -> DefaultKeyedRateLimiter<RateLimitSubject> {
    let replenish_one_every = Duration::from_secs(u64::from(per_seconds.get())) / requests.get();
    #[expect(
        clippy::expect_used,
        reason = "the period is only zero when a quota allows more than one billion requests per \
                  second, which is a configuration error worth refusing to start on"
    )]
    let quota = Quota::with_period(replenish_one_every)
        .expect("a rate limit allows at most one billion requests per configured second")
        .allow_burst(requests);

    RateLimiter::keyed(quota)
}

fn whole_seconds_rounded_up(duration: Duration) -> u64 {
    duration.as_millis().div_ceil(1000).max(1) as u64
}

impl RateLimitPolicy {
    pub fn new(configuration: &RateLimitsConfig) -> Self {
        let rules = configuration
            .rules
            .iter()
            .map(|rule| CompiledRule {
                path_prefix: rule.path_prefix.clone(),
                method: rule.method,
                limiter: keyed_limiter(rule.requests, rule.per_seconds),
            })
            .collect();

        Self {
            rules,
            default_limiter: keyed_limiter(
                configuration.default.requests,
                configuration.default.per_seconds,
            ),
            authentication_blocked_until: Mutex::default(),
        }
    }

    /// The `path_prefix` of every configured rule that no endpoint of the API starts with. Such
    /// a rule can never match a request, so it is almost always a typo or a route that was
    /// renamed, and the operator believes an endpoint is protected while it is not.
    pub fn rules_matching_no_endpoint(&self, endpoint_paths: &[String]) -> Vec<&str> {
        self.rules
            .iter()
            .filter(|rule| {
                !endpoint_paths
                    .iter()
                    .any(|endpoint_path| endpoint_path.starts_with(&rule.path_prefix))
            })
            .map(|rule| rule.path_prefix.as_str())
            .collect()
    }

    /// The first rule whose prefix and method match, or the default limiter. `method` is `None`
    /// for a request whose method the rules cannot name (HEAD, OPTIONS, ...), which therefore
    /// only matches a rule applying to every method, and the default limiter otherwise.
    fn limiter_for(
        &self,
        path: &str,
        method: Option<HttpMethod>,
    ) -> (&str, &DefaultKeyedRateLimiter<RateLimitSubject>) {
        self.rules
            .iter()
            .find(|rule| {
                (rule.method.is_none() || rule.method == method)
                    && path.starts_with(&rule.path_prefix)
            })
            .map_or((DEFAULT_RULE_NAME, &self.default_limiter), |rule| {
                (rule.path_prefix.as_str(), &rule.limiter)
            })
    }

    pub fn check(
        &self,
        subject: &RateLimitSubject,
        path: &str,
        method: Option<HttpMethod>,
    ) -> RateLimitDecision<'_> {
        let (rule, limiter) = self.limiter_for(path, method);

        match limiter.check_key(subject) {
            Ok(()) => RateLimitDecision::Allowed,
            Err(not_until) => RateLimitDecision::Rejected {
                rule,
                retry_after_seconds: whole_seconds_rounded_up(
                    not_until.wait_time_from(limiter.clock().now()),
                ),
            },
        }
    }

    /// Seconds until `ip` may authenticate again, when its failed authentications exhausted the
    /// login quota.
    pub fn authentication_blocked(&self, ip: IpAddr) -> Option<u64> {
        let blocked_until = *self.authentication_blocked_until.lock().get(&ip)?;
        let wait = blocked_until.checked_duration_since(Instant::now())?;
        Some(whole_seconds_rounded_up(wait))
    }

    /// Counts a failed authentication of `ip` against the login quota, blocking its
    /// authentications once the quota is exhausted. Returns the seconds to wait in that case.
    pub fn record_failed_authentication(&self, ip: IpAddr) -> Option<u64> {
        let RateLimitDecision::Rejected {
            retry_after_seconds,
            ..
        } = self.check(
            &RateLimitSubject::Ip(ip),
            LOGIN_PATH,
            Some(HttpMethod::Post),
        )
        else {
            return None;
        };

        self.authentication_blocked_until.lock().insert(
            ip,
            Instant::now() + Duration::from_secs(retry_after_seconds),
        );
        Some(retry_after_seconds)
    }

    /// Periodically drops the keys whose allowance is fully replenished. `governor` keeps one
    /// entry per key forever otherwise, so this is what bounds the memory of the limiters.
    pub fn spawn_sweeper(self: Arc<Self>) {
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(SWEEP_INTERVAL);
            loop {
                ticker.tick().await;
                for rule in &self.rules {
                    rule.limiter.retain_recent();
                }
                self.default_limiter.retain_recent();
                let now = Instant::now();
                self.authentication_blocked_until
                    .lock()
                    .retain(|_, blocked_until| *blocked_until > now);
            }
        });
    }
}

/// Keys an IPv6 client on its /64 rather than its full address, leaving IPv4 unchanged: a
/// residential or mobile client routed a whole block would otherwise mint an unbounded number
/// of buckets by rotating the address inside it. Canonicalised first so an IPv4-mapped address
/// is not masked as though it were native IPv6.
pub fn mask_ipv6_client_address(address: IpAddr) -> IpAddr {
    let address = address.to_canonical();
    match address {
        IpAddr::V4(_) => address,
        IpAddr::V6(address) => {
            let [first, second, third, fourth, ..] = address.segments();
            IpAddr::V6(Ipv6Addr::new(first, second, third, fourth, 0, 0, 0, 0))
        }
    }
}

/// The masked address an anonymous request is counted against: [`client_ip`], falling back to
/// the connecting address when the configured header is missing or unusable. Falling back
/// over-limits the requests that skipped the reverse proxy, which beats exempting them from the
/// limiter entirely.
pub fn rate_limit_client_ip(
    request: &ServiceRequest,
    reverse_proxy_header: Option<&str>,
) -> Option<IpAddr> {
    client_ip(request.request(), reverse_proxy_header)
        .or_else(|| request.peer_addr().map(|address| address.ip()))
        .map(mask_ipv6_client_address)
}

/// Counts one request against the policy, answering 429 when the quota of its subject is
/// exhausted.
///
/// Wrapped as the innermost middleware of the `/api` scope so it runs after the authentication
/// and can key on the user id. Every request therefore pays the authentication work before being
/// throttled; failed authentications are limited by the authentication middleware itself.
pub async fn rate_limit_middleware<R: RedisPoolInterface + 'static>(
    req: ServiceRequest,
    next: Next<impl MessageBody + 'static>,
) -> Result<ServiceResponse<BoxBody>, actix_web::Error> {
    let Some(arc) = req.app_data::<Data<Arcadia<R>>>().cloned() else {
        return Ok(next.call(req).await?.map_into_boxed_body());
    };
    let Some(policy) = arc.rate_limit_policy.as_deref() else {
        return Ok(next.call(req).await?.map_into_boxed_body());
    };

    let ip = rate_limit_client_ip(&req, arc.api.reverse_proxy_client_ip_header_name.as_deref());
    let user_id = req.extensions().get::<Authdata>().map(|data| data.sub);

    let subject = match (user_id, ip) {
        (Some(user_id), _) => RateLimitSubject::User(user_id),
        (None, Some(ip)) => RateLimitSubject::Ip(ip),
        (None, None) => return Ok(next.call(req).await?.map_into_boxed_body()),
    };

    let decision = policy.check(&subject, routed_path(&req), http_method(req.method()));

    match decision {
        RateLimitDecision::Allowed => Ok(next.call(req).await?.map_into_boxed_body()),
        RateLimitDecision::Rejected {
            rule,
            retry_after_seconds,
        } => {
            tracing::warn!(
                rate_limit.user_id = ?user_id,
                rate_limit.ip = ?ip,
                rate_limit.method = %req.method(),
                rate_limit.path = %routed_path(&req),
                rate_limit.rule = %rule,
                "rate limit exceeded"
            );

            // `from_fn` middlewares do not get their `Err` turned into a response by the
            // framework, so the error is converted here.
            Ok(req
                .error_response(Error::RateLimitExceeded {
                    retry_after_seconds,
                })
                .map_into_boxed_body())
        }
    }
}
