use crate::{Arcadia, extractors::Query, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    artist::{ArtistSearchResult, SearchArtistsQuery},
    common::PaginatedResults,
};

#[api_path(
    get,
    operation_id = "Search artists",
    tag = "Search",
    path = "/api/search/artists",
    params(SearchArtistsQuery),
    description = "Case insensitive"
)]
pub async fn exec(
    query: Query<SearchArtistsQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<PaginatedResults<ArtistSearchResult>>> {
    let artists = arc.pool.search_artists(&query).await?;
    Ok(Reply(artists))
}
