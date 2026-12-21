use actix_web::{HttpResponse, web::Data};

use crate::Arcadia;

/// Unauthenticated readiness probe used by the Docker health check: answers 503 when Postgres is
/// unreachable.
pub async fn health_check(arc: Data<Arcadia>) -> HttpResponse {
    match arc.pool.ping().await {
        Ok(()) => HttpResponse::Ok().finish(),
        Err(error) => {
            tracing::warn!(%error, "database is not ready");
            HttpResponse::ServiceUnavailable().finish()
        }
    }
}
