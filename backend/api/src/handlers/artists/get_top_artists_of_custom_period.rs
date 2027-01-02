use crate::{Arcadia, reply::Reply, services::top_service::parse_top_query};
use actix_web::{HttpRequest, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::top::{TopArtist, TopFilter, TopOfCustomPeriodQuery},
    validation::Validate,
};

/// The artists whose title groups were snatched the most between the two dates
#[api_path(
    get,
    operation_id = "Get top artists of custom period",
    tag = "Artist",
    path = "/api/artists/top/custom-period",
    params(TopOfCustomPeriodQuery)
)]
pub async fn exec(req: HttpRequest, arc: Data<Arcadia>) -> Result<Reply<Vec<TopArtist>>> {
    let query: TopOfCustomPeriodQuery = parse_top_query(&req)?;
    query.validate()?;

    let most_snatched = arc
        .pool
        .find_most_snatched_artists(&TopFilter::from(&query))
        .await?;

    Ok(Reply(arc.pool.find_top_artists(&most_snatched).await?))
}
