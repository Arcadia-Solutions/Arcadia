use std::time::Duration;

use arcadia_common::error::{Error, Result};
use futures::future::join_all;
use reqwest::{Client, RequestBuilder, multipart};
use serde::{Deserialize, de::DeserializeOwned};

use crate::{
    config::Config,
    services::{image_service::is_public_url, ip_check::is_public},
};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Elysia, where images are uploaded on behalf of the user, authenticated with the OIDC client
/// credentials.
#[derive(Clone)]
pub struct ImageHost {
    url: String,
    client_id: String,
    client_secret: String,
}

/// Elysia, when `image_host.elysia_url` and `oidc` are both set. Warns when only `elysia_url` is.
pub fn configured_image_host(config: &Config) -> Option<ImageHost> {
    let url = config.image_host.elysia_url.as_ref()?;
    let Some(oidc) = &config.oidc else {
        log::warn!(
            "image_host.elysia_url is set but the oidc section is missing, Elysia uploads are disabled"
        );
        return None;
    };
    Some(ImageHost {
        url: url.trim_end_matches('/').to_string(),
        client_id: oidc.client_id.clone(),
        client_secret: oidc.client_secret.clone(),
    })
}

/// The Arcadia user an image is uploaded for.
pub struct Uploader {
    pub id: i32,
    pub username: String,
}

/// What to upload: the image itself with its file name, or a link to an image to rehost.
enum ImageSource<'a> {
    Bytes { data: &'a [u8], file_name: &'a str },
    Url(&'a str),
}

/// Elysia's upload response.
#[derive(Deserialize)]
struct UploadedImage {
    url: String,
}

fn build_client() -> Result<Client> {
    Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .no_proxy()
        .build()
        .map_err(|e| Error::ImageHostUploadFailed(e.to_string()))
}

async fn send<T: DeserializeOwned>(request: RequestBuilder) -> Result<T> {
    let response = request
        .send()
        .await
        .map_err(|e| Error::ImageHostUploadFailed(e.to_string()))?;
    if !response.status().is_success() {
        let status = response.status();
        let body = response
            .text()
            .await
            .unwrap_or_else(|_| "unknown".to_string());
        return Err(Error::ImageHostUploadFailed(format!(
            "status {status}: {body}"
        )));
    }
    response
        .json()
        .await
        .map_err(|e| Error::ImageHostUploadFailed(e.to_string()))
}

async fn upload_with_client(
    client: &Client,
    image_host: &ImageHost,
    uploader: &Uploader,
    source: ImageSource<'_>,
) -> Result<String> {
    let url = &image_host.url;
    let request = match source {
        ImageSource::Bytes { data, file_name } => client
            .post(format!("{url}/api/upload"))
            .multipart(multipart::Form::new().part(
                "file",
                multipart::Part::bytes(data.to_vec()).file_name(file_name.to_string()),
            )),
        ImageSource::Url(image_url) => client
            .post(format!("{url}/api/upload-url"))
            .json(&serde_json::json!({ "url": image_url })),
    };
    let request = request
        .basic_auth(&image_host.client_id, Some(&image_host.client_secret))
        .header("On-Behalf-Of-Sub", uploader.id.to_string())
        .header("On-Behalf-Of-Username", &uploader.username);
    Ok(send::<UploadedImage>(request).await?.url)
}

/// Uploads the image, returning its URL on the image host.
pub async fn upload_image(
    image_host: &ImageHost,
    uploader: &Uploader,
    image_bytes: &[u8],
    file_name: &str,
) -> Result<String> {
    upload_with_client(
        &build_client()?,
        image_host,
        uploader,
        ImageSource::Bytes {
            data: image_bytes,
            file_name,
        },
    )
    .await
}

/// The image host fetches the url itself, from inside the internal network, so it must only be
/// given urls of public addresses.
async fn can_be_rehosted(url: &str) -> bool {
    let Ok(url) = url::Url::parse(url) else {
        return false;
    };
    if !is_public_url(&url) {
        return false;
    }
    let (Some(host), Some(port)) = (url.host_str(), url.port_or_known_default()) else {
        return false;
    };
    // ponytail: the image host resolves the name again, a rebinding dns can still answer differently
    match tokio::net::lookup_host((host.trim_matches(['[', ']']), port)).await {
        Ok(mut addresses) => addresses.all(|address| is_public(address.ip())),
        Err(_) => false,
    }
}

/// Rehosts all non-empty URLs in the slice, in parallel.
/// Failures are logged and the original URL is kept.
pub async fn rehost_image_urls(image_host: &ImageHost, uploader: &Uploader, urls: &mut [String]) {
    let Ok(client) = build_client() else {
        return;
    };

    let client = &client;
    join_all(
        urls.iter_mut()
            .filter(|url| !url.is_empty())
            .map(|url| async move {
                if !can_be_rehosted(url).await {
                    log::warn!("Not rehosting image {url}: it does not point to a public address");
                    return;
                }
                match upload_with_client(client, image_host, uploader, ImageSource::Url(url)).await
                {
                    Ok(new_url) => *url = new_url,
                    Err(e) => log::warn!("Failed to rehost image {url}: {e}"),
                }
            }),
    )
    .await;
}
