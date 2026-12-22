use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data, web::Json};
use arcadia_common::error::Result;
use arcadia_storage::models::artist::Artist;
use arcadia_storage::models::artist::EditedArtist;
use arcadia_storage::models::user::UserPermission;
use arcadia_storage::models::user_edit_change_log::NewUserEditChangeLog;
use arcadia_storage::utils::compute_diff;

const GRACE_PERIOD_IN_DAYS: i64 = 7;

#[utoipa::path(
    put,
    operation_id = "Edit artist",
    tag = "Artist",
    path = "/api/artists",
    security(
        ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully edited the artist", body=Artist),
    )
)]
pub async fn exec(
    form: Json<EditedArtist>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.validate_image_urls(&form.pictures)?;

    let artist = arc.pool.find_artist_by_id(form.id).await?;

    // users can edit their own artist for a grace period of
    // 7 days after creation, to prevent e.g. hostile account takeovers.
    let grace_period = chrono::Utc::now() - chrono::Duration::days(GRACE_PERIOD_IN_DAYS);
    if artist.created_by_id != user.sub || artist.created_at < grace_period {
        arc.pool
            .require_permission(user.sub, &UserPermission::EditArtist, req.path())
            .await?;
    }

    let updated_artist = arc.pool.update_artist_data(&form).await?;

    // the form is saved as is, the artist also holds counters that change on their own
    if let Some(edits) = compute_diff(&artist, &form, &["id"]) {
        arc.pool
            .create_user_edit_change_log(&NewUserEditChangeLog {
                item_type: "artist".to_string(),
                item_id: artist.id,
                edited_by_id: user.sub,
                edits,
            })
            .await?;
    }

    Ok(HttpResponse::Ok().json(updated_artist))
}
