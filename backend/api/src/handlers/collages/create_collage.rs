use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::models::collage::{Collage, UserCreatedCollage};

#[utoipa::path(
    post,
    operation_id = "Create collage",
    tag = "Collage",
    path = "/api/collages",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully created the collage", body=Collage),
    )
)]
pub async fn exec(
    collage: Json<UserCreatedCollage>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.validate_image_urls(&collage.cover)?;

    let collage = arc.pool.create_collage(&collage, user.sub).await?;

    Ok(HttpResponse::Created().json(collage))
}
