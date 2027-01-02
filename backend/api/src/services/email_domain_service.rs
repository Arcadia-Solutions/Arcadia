use std::{collections::HashSet, iter::successors, time::Duration};

use actix_web::web::Data;
use arcadia_common::error::{Error, Result};

use crate::Arcadia;

const EMAIL_BLACKLISTS_REFRESH_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

/// Refuses the emails whose domain is blacklisted, or not whitelisted when there is a whitelist.
/// A listed domain also covers its subdomains.
pub fn validate_email_domain(arc: &Arcadia, email: &str) -> Result<()> {
    let domain = email
        .rsplit_once('@')
        .ok_or(Error::InvalidEmailAddress)?
        .1
        .to_lowercase();
    // the domain itself, then each of its parents
    let mut domains = successors(Some(domain.as_str()), |domain| {
        domain.split_once('.').map(|(_, parent)| parent)
    });

    let allowed = if arc.email_whitelist.is_empty() {
        let provider_blacklists = arc.email_provider_blacklists.lock();
        !domains.any(|domain| {
            arc.email_blacklist
                .iter()
                .any(|listed| listed.eq_ignore_ascii_case(domain))
                || provider_blacklists
                    .values()
                    .any(|blacklist| blacklist.contains(domain))
        })
    } else {
        domains.any(|domain| {
            arc.email_whitelist
                .iter()
                .any(|listed| listed.eq_ignore_ascii_case(domain))
        })
    };
    if !allowed {
        return Err(Error::EmailDomainNotAllowed);
    }
    Ok(())
}

/// Fetches the list of every provider. The previous list of a provider is kept when the new one
/// can not be fetched.
pub async fn refresh_email_blacklists(arc: &Arcadia) {
    for provider_url in &arc.email_blacklist_providers {
        match fetch_email_blacklist(&arc.http_client, provider_url).await {
            Ok(blacklist) => {
                log::info!(
                    "Fetched {} blacklisted email domains from {provider_url}",
                    blacklist.len()
                );
                arc.email_provider_blacklists
                    .lock()
                    .insert(provider_url.clone(), blacklist);
            }
            Err(error) => log::warn!("Failed to fetch a blacklist of email domains: {error}"),
        }
    }
}

async fn fetch_email_blacklist(
    http_client: &reqwest::Client,
    provider_url: &str,
) -> reqwest::Result<HashSet<String>> {
    let response = http_client.get(provider_url).send().await?;
    let domains = response.error_for_status()?.text().await?;
    Ok(domains.lines().map(str::to_lowercase).collect())
}

/// Fetches the lists right away, then once a day.
pub fn spawn_email_blacklists_refresh(arc: Data<Arcadia>) {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(EMAIL_BLACKLISTS_REFRESH_INTERVAL);
        loop {
            ticker.tick().await;
            refresh_email_blacklists(&arc).await;
        }
    });
}
