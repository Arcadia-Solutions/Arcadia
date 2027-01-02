use crate::{Arcadia, extractors::QsQuery, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::top::{TopFilter, TopOfCustomPeriodQuery, TopTitleGroup},
    validation::Validate,
};

/// The title groups whose torrents were snatched the most between the two dates
#[api_path(
    get,
    operation_id = "Get top title groups of custom period",
    tag = "Torrent",
    path = "/api/torrents/top/custom-period",
    params(TopOfCustomPeriodQuery)
)]
pub async fn exec(
    query: QsQuery<TopOfCustomPeriodQuery>,
    arc: Data<Arcadia>,
) -> Result<Reply<Vec<TopTitleGroup>>> {
    query.validate()?;

    let most_snatched = arc
        .pool
        .find_most_snatched_title_groups(&TopFilter::from(&*query))
        .await?;

    Ok(Reply(arc.pool.find_top_title_groups(&most_snatched).await?))
}
