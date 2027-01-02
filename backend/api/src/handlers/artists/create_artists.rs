use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::artist::{Artist, UserCreatedArtist};

/// Returns the artists in the same order as the ones sent. An artist that already exists is returned
/// as it is, which can be seen with its `created_at` attribute.
#[api_path(
    post,
    operation_id = "Create artists",
    tag = "Artist",
    path = "/api/artists",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    artists: Json<Vec<UserCreatedArtist>>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<Vec<Artist>, 201>> {
    arc.validate_image_urls(artists.iter().flat_map(|artist| &artist.pictures))?;

    let artists = arc.pool.create_artists(&artists, user.sub).await?;

    Ok(Reply(artists))
}
