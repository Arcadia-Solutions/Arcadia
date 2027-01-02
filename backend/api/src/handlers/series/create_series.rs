use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::series::{Series, UserCreatedSeries};

#[api_path(
    post,
    operation_id = "Create series",
    tag = "Series",
    path = "/api/series",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    form: Json<UserCreatedSeries>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<Series, 201>> {
    arc.validate_image_urls(form.covers.iter().chain(&form.banners))?;

    let series = arc.pool.create_series(&form, user.sub).await?;

    Ok(Reply(series))
}
