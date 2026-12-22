use actix_web::{
    HttpResponse,
    web::{Data, Json, Path},
};
use arcadia_shared::tracker::models::user::APIDeleteUser;
use log::info;

use crate::Tracker;

/// Makes the user's announces refused. The entry in `users` is kept, so that a user inserted
/// again (unbanned) still has the torrents leeched in the past 24h counted in the daily limit.
pub async fn exec(
    arc: Data<Tracker>,
    path: Path<u32>,
    payload: Json<APIDeleteUser>,
) -> HttpResponse {
    let user_id = path.into_inner();

    info!(
        "Removing the passkey of user {user_id}, reason: {:?}.",
        payload.reason
    );

    arc.passkey2id.write().retain(|_, id| *id != user_id);

    HttpResponse::Ok().finish()
}
