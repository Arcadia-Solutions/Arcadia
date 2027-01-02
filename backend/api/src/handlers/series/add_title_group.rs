use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct AddTitleGroupToSeriesRequest {
    pub series_id: i64,
    pub title_group_id: i32,
}

#[api_path(
    post,
    operation_id = "Add title group to series",
    tag = "Series",
    path = "/api/series/title-group",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully attached the title group to the series"),
    )
)]
pub async fn exec(
    form: Json<AddTitleGroupToSeriesRequest>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_title_groups_edit_rights(user.sub, &[form.title_group_id], req.path())
        .await?;

    arc.pool
        .assign_title_group_to_series(form.title_group_id, form.series_id)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
