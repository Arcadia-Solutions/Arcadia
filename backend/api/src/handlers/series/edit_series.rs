use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    series::{EditedSeries, Series},
    user::UserPermission,
    user_edit_change_log::NewUserEditChangeLog,
};
use arcadia_storage::utils::compute_diff;

#[api_path(
    put,
    operation_id = "Edit series",
    tag = "Series",
    path = "/api/series",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    form: Json<EditedSeries>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<Series>> {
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

    Ok(Reply(updated_series))
}
