use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::series::SeriesEnriched;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct GetSeriesQuery {
    pub id: i64,
}

#[api_path(
    get,
    operation_id = "Get series",
    tag = "Series",
    path = "/api/series",
    params(GetSeriesQuery)
)]
pub async fn exec(
    arc: Data<Arcadia>,
    query: Query<GetSeriesQuery>,
    user: Authdata,
) -> Result<Reply<SeriesEnriched>> {
    let enriched = arc.pool.find_series_enriched(query.id, user.sub).await?;

    Ok(Reply(enriched))
}
