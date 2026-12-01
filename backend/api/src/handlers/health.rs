use actix_web::{HttpResponse, web::Data};
use arcadia_storage::redis::RedisPoolInterface;

use crate::Arcadia;

/// Unauthenticated readiness probe used by the Docker health check: answers 503 when Postgres or
/// Redis is unreachable. Getting a pooled Redis connection already pings it, as deadpool-redis
/// sends a PING when recycling one and connects when opening a new one.
pub async fn health_check<R: RedisPoolInterface>(arc: Data<Arcadia<R>>) -> HttpResponse {
    let db = arc
        .pool
        .ping()
        .await
        .inspect_err(|error| tracing::warn!(%error, "database is not ready"));
    let redis = arc
        .redis_pool
        .connection()
        .await
        .inspect_err(|error| tracing::warn!(%error, "redis is not ready"));

    if db.is_ok() && redis.is_ok() {
        HttpResponse::Ok().finish()
    } else {
        HttpResponse::ServiceUnavailable().finish()
    }
}
