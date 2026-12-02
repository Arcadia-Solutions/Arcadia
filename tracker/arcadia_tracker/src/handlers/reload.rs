use actix_web::{HttpResponse, web::Data};

use crate::Tracker;

pub async fn exec(arc: Data<Tracker>) -> HttpResponse {
    log::info!("Reloading the users and torrents from the database");
    match arc.reload().await {
        Ok(()) => HttpResponse::Ok().finish(),
        Err(error) => {
            log::error!(
                "Failed to reload the users and torrents, the tracker state is stale: {error}"
            );
            HttpResponse::InternalServerError().finish()
        }
    }
}
