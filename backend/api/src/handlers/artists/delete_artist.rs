use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserPermission;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct DeleteArtistQuery {
    pub artist_id: i64,
}

#[api_path(
    delete,
    operation_id = "Delete artist",
    tag = "Artist",
    path = "/api/artists",
    security(
        ("http" = ["Bearer"])
    ),
    params(DeleteArtistQuery),
    responses(
        (status = 200, description = "Successfully deleted the artist"),
    )
)]
pub async fn exec(
    query: Query<DeleteArtistQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::DeleteArtist, req.path())
        .await?;

    arc.pool.delete_artist(query.artist_id).await?;

    Ok(HttpResponse::Ok().finish())
}
