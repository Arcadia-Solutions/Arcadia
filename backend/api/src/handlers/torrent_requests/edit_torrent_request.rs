use actix_web::{
    HttpResponse,
    web::{Data, Json},
};
use arcadia_storage::utils::compute_diff;
use arcadia_storage::{
    models::{
        torrent_request::{EditedTorrentRequest, TorrentRequest},
        user::UserPermission,
        user_edit_change_log::NewUserEditChangeLog,
    },
    redis::RedisPoolInterface,
    validation::Validate,
};

use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use arcadia_common::error::{Error, Result};

#[utoipa::path(
    put,
    operation_id = "Edit torrent request",
    tag = "Torrent Request",
    path = "/api/torrent-requests",
    security(
        ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully edited the torrent request", body=TorrentRequest),
    )
)]

pub async fn exec<R: RedisPoolInterface + 'static>(
    form: Json<EditedTorrentRequest>,
    arc: Data<Arcadia<R>>,
    user: Authdata,
) -> Result<HttpResponse> {
    form.validate()?;
    let torrent_request = arc.pool.find_torrent_request(form.id).await?;

    if !arc
        .pool
        .user_has_permission(user.sub, &UserPermission::EditTorrentRequest)
        .await?
        && torrent_request.created_by_id != user.sub
    {
        return Err(Error::from(UserPermission::EditTorrentRequest));
    }

    let updated_torrent_request = arc
        .pool
        .update_torrent_request(&form, torrent_request.id)
        .await?;

    if let Some(edits) = compute_diff(
        &torrent_request,
        &updated_torrent_request,
        &[
            "updated_at",
            "filled_by_user_id",
            "filled_by_torrent_id",
            "filled_at",
        ],
    ) {
        arc.pool
            .create_user_edit_change_log(&NewUserEditChangeLog {
                item_type: "torrent_request".to_string(),
                item_id: torrent_request.id,
                edited_by_id: user.sub,
                edits,
            })
            .await?;
    }

    Ok(HttpResponse::Ok().json(updated_torrent_request))
}
