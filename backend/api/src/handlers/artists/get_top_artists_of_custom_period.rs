use crate::{Arcadia, extractors::QsQuery, reply::Reply};
use actix_web::web::Data;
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
pub async fn exec(
    query: QsQuery<TopOfCustomPeriodQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<Vec<TopArtist>>> {
    query.validate()?;

    let most_snatched = arc
        .pool
        .find_most_snatched_artists(&TopFilter::from(&*query))
        .await?;

    Ok(Reply(arc.pool.find_top_artists(&most_snatched).await?))
}
