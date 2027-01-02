use crate::{Arcadia, reply::Reply, services::top_service::parse_top_query};
use actix_web::{HttpRequest, web::Data};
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
pub async fn exec(req: HttpRequest, arc: Data<Arcadia>) -> Result<Reply<Vec<TopTitleGroup>>> {
    let query: TopOfCustomPeriodQuery = parse_top_query(&req)?;
    query.validate()?;

    let most_snatched = arc
        .pool
        .find_most_snatched_title_groups(&TopFilter::from(&query))
        .await?;

    Ok(Reply(arc.pool.find_top_title_groups(&most_snatched).await?))
}
