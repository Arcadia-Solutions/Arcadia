use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::collage::DeleteCollageEntriesQuery;
use arcadia_storage::models::user::UserPermission;

#[api_path(
    delete,
    operation_id = "Delete collage entry",
    tag = "Collage",
    path = "/api/collages/entries",
    security(
        ("http" = ["Bearer"])
    ),
    params(DeleteCollageEntriesQuery),
    responses(
        (status = 200, description = "Successfully deleted the collage entry"),
    )
)]
pub async fn exec(
    query: Query<DeleteCollageEntriesQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::DeleteCollageEntry, req.path())
        .await?;

    arc.pool
        .delete_collage_entry(query.collage_id, query.title_group_id)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
