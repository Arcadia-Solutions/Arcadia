use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::torrent_report::DeleteTorrentReportQuery;
use arcadia_storage::models::user::UserPermission;

#[api_path(
    delete,
    operation_id = "Delete torrent report",
    tag = "Torrent",
    path = "/api/torrents/reports",
    security(
        ("http" = ["Bearer"])
    ),
    params(DeleteTorrentReportQuery),
    responses(
        (status = 200, description = "Successfully deleted the torrent report"),
    )
)]
pub async fn exec(
    query: Query<DeleteTorrentReportQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::DeleteTorrentReport, req.path())
        .await?;

    arc.pool
        .delete_torrent_report(query.torrent_report_id)
        .await?;

    arc.home_page_cache.latest_uploads.invalidate();

    Ok(HttpResponse::Ok().finish())
}
