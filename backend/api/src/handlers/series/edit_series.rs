use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::models::{
    series::{EditedSeries, Series},
    user::UserPermission,
    user_edit_change_log::NewUserEditChangeLog,
};
use arcadia_storage::utils::compute_diff;

#[utoipa::path(
    put,
    operation_id = "Edit series",
    tag = "Series",
    path = "/api/series",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully edited the series", body=Series),
    )
)]
pub async fn exec(
    form: Json<EditedSeries>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.validate_image_urls(form.covers.iter().chain(&form.banners))?;

    let series = arc.pool.find_series(&form.id).await?;

    if series.created_by_id != user.sub {
        arc.pool
            .require_permission(user.sub, &UserPermission::EditSeries, req.path())
            .await?;
    }

    let updated_series = arc.pool.update_series(&form).await?;

    if let Some(edits) = compute_diff(&series, &updated_series, &["updated_at"]) {
        arc.pool
            .create_user_edit_change_log(&NewUserEditChangeLog {
                item_type: "series".to_string(),
                item_id: series.id,
                edited_by_id: user.sub,
                edits,
            })
            .await?;
    }

    Ok(HttpResponse::Ok().json(updated_series))
}
