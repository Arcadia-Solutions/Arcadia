use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::collage::{Collage, UserCreatedCollage};

#[api_path(
    post,
    operation_id = "Create collage",
    tag = "Collage",
    path = "/api/collages",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    collage: Json<UserCreatedCollage>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<Collage, 201>> {
    arc.validate_image_urls(&collage.cover)?;

    let collage = arc.pool.create_collage(&collage, user.sub).await?;

    Ok(Reply(collage))
}
