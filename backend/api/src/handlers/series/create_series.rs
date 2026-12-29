use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::models::series::{Series, UserCreatedSeries};

#[utoipa::path(
    post,
    operation_id = "Create series",
    tag = "Series",
    path = "/api/series",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Successfully created the series", body=Series),
    )
)]
pub async fn exec(
    form: Json<UserCreatedSeries>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.validate_image_urls(form.covers.iter().chain(&form.banners))?;

    let series = arc.pool.create_series(&form, user.sub).await?;

    Ok(HttpResponse::Created().json(series))
}
