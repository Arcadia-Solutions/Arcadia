use actix_web::{HttpResponse, web::Data};

use crate::Tracker;

pub async fn exec(arc: Data<Tracker>) -> HttpResponse {
    log::info!("Reloading the info hashes from the database");
    match arc.reload_info_hashes().await {
        Ok(()) => HttpResponse::Ok().finish(),
        Err(error) => {
            log::error!("Failed to reload the info hashes, the known ones are stale: {error}");
            HttpResponse::InternalServerError().finish()
        }
    }
}
