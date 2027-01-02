use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::collage::DeleteCollageQuery;
use arcadia_storage::models::user::UserPermission;

#[api_path(
    delete,
    operation_id = "Delete collage",
    tag = "Collage",
    path = "/api/collages",
    security(
        ("http" = ["Bearer"])
    ),
    params(DeleteCollageQuery),
    responses(
        (status = 200, description = "Successfully deleted the collage"),
    )
)]
pub async fn exec(
    query: Query<DeleteCollageQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::DeleteCollage, req.path())
        .await?;

    arc.pool.delete_collage(query.collage_id).await?;

    Ok(HttpResponse::Ok().finish())
}
