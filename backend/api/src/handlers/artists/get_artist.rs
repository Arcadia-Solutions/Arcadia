use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::artist::ArtistEnriched;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, ToSchema, IntoParams)]
pub struct GetArtistQuery {
    id: i64,
}

#[api_path(
    get,
    operation_id = "Get artist",
    tag = "Artist",
    path = "/api/artists",
    params (GetArtistQuery),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<GetArtistQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<ArtistEnriched>> {
    let enriched = arc.pool.find_artist_enriched(query.id, user.sub).await?;

    Ok(Reply(enriched))
}
