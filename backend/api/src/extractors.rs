//! Replacements for the `Json`, `Query`, `QsQuery` and `MultipartForm` extractors that give the plugins' hooks the
//! values already in memory, so nothing is parsed twice.

use crate::plugins::{run_body_hooks, run_query_hooks};
use actix_multipart::form::{self, MultipartCollect};
use actix_web::{FromRequest, HttpRequest, dev::Payload, web};
use futures::future::LocalBoxFuture;
use serde::{Serialize, de::DeserializeOwned};
use std::ops::{Deref, DerefMut};

/// `actix_web::web::Json`, then the body hooks of the route.
#[derive(Serialize)]
#[serde(transparent)]
pub struct Json<T>(pub T);

/// `actix_web::web::Query`, then the query hooks of the route.
pub struct Query<T>(pub T);

/// `serde_qs::actix::QsQuery`, then the query hooks of the route. For the query strings that `Query`
/// can't read: lists and nested values.
pub struct QsQuery<T>(pub T);

/// `actix_multipart::form::MultipartForm`, then the body hooks of the route.
pub struct MultipartForm<T>(pub T);

macro_rules! hooked_extractor {
    ($extractor:ident, $actix_extractor:ty, $bound:path, $run_hooks:ident) => {
        impl<T> $extractor<T> {
            pub fn into_inner(self) -> T {
                self.0
            }
        }

        impl<T> Deref for $extractor<T> {
            type Target = T;

            fn deref(&self) -> &T {
                &self.0
            }
        }

        impl<T> DerefMut for $extractor<T> {
            fn deref_mut(&mut self) -> &mut T {
                &mut self.0
            }
        }

        impl<T: $bound + 'static> FromRequest for $extractor<T> {
            type Error = actix_web::Error;
            type Future = LocalBoxFuture<'static, Result<Self, Self::Error>>;

            fn from_request(request: &HttpRequest, payload: &mut Payload) -> Self::Future {
                let extracted = <$actix_extractor>::from_request(request, payload);
                let request = request.clone();
                Box::pin(async move {
                    let mut value = extracted.await?.into_inner();
                    $run_hooks(&request, &mut value).await?;
                    Ok($extractor(value))
                })
            }
        }
    };
}

hooked_extractor!(Json, web::Json<T>, DeserializeOwned, run_body_hooks);
hooked_extractor!(Query, web::Query<T>, DeserializeOwned, run_query_hooks);
hooked_extractor!(
    QsQuery,
    serde_qs::actix::QsQuery<T>,
    DeserializeOwned,
    run_query_hooks
);
hooked_extractor!(
    MultipartForm,
    form::MultipartForm<T>,
    MultipartCollect,
    run_body_hooks
);
