use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::artist::ArtistLite;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, ToSchema, IntoParams)]
pub struct GetArtistLiteQuery {
    name: String,
}

#[api_path(
    get,
    operation_id = "Search artists lite",
    tag = "Search",
    path = "/api/search/artists/lite",
    params(GetArtistLiteQuery),
    description = "Case insensitive, limited to 10 results"
)]
pub async fn exec(
    query: Query<GetArtistLiteQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<Vec<ArtistLite>>> {
    let artists = arc.pool.find_artists_lite(&query.name, 10).await?;

    Ok(Reply(artists))
}
