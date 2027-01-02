use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserPermission;

use super::get_series::GetSeriesQuery;

#[api_path(
    delete,
    operation_id = "Delete series",
    tag = "Series",
    path = "/api/series",
    security(
        ("http" = ["Bearer"])
    ),
    params(GetSeriesQuery),
    responses(
        (status = 200, description = "Successfully deleted the series"),
    )
)]
pub async fn exec(
    query: Query<GetSeriesQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::DeleteSeries, req.path())
        .await?;

    arc.pool.delete_series(query.id).await?;

    Ok(HttpResponse::Ok().finish())
}
