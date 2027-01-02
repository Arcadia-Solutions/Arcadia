use actix_web::{HttpResponse, web::Data};
use arcadia_macros::api_path;
use arcadia_storage::models::title_group::TitleGroupLite;

use crate::{
    Arcadia, extractors::Query, handlers::title_groups::get_title_group::GetTitleGroupQuery,
};
use arcadia_common::error::Result;

pub type GetTitleGroupLiteQuery = GetTitleGroupQuery;

#[api_path(
    get,
    operation_id = "Get title group info lite",
    tag = "Title Group",
    path = "/api/title-groups/lite",
    params(GetTitleGroupLiteQuery),
    responses(
        (status = 200, description = "Successfully got the title_group (lite info)", body=Vec<TitleGroupLite>),
    )
)]
pub async fn exec(
    arc: Data<Arcadia>,
    query: Query<GetTitleGroupLiteQuery>,
) -> Result<HttpResponse> {
    let title_group = arc
        .pool
        .find_title_group_info_lite(Some(query.id), None, &None, 1)
        .await?;

    Ok(HttpResponse::Ok().json(title_group))
}
