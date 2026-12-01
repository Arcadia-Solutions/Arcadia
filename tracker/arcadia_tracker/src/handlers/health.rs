use actix_web::{HttpResponse, web::Data};

use crate::Tracker;

/// Unauthenticated readiness probe used by the Docker health check: answers 503 when Postgres is
/// unreachable, as the queued peer, torrent and user updates could not be flushed.
pub async fn health_check(arc: Data<Tracker>) -> HttpResponse {
    match sqlx::query!("SELECT 1 AS one").fetch_one(&arc.pool).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(error) => {
            log::warn!("database is not ready: {error}");
            HttpResponse::ServiceUnavailable().finish()
        }
    }
}
