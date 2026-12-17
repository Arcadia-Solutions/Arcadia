use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpResponse,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_storage::redis::RedisPoolInterface;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct DeleteArchiveContainerQuery {
    pub id: i32,
}

#[utoipa::path(
    delete,
    operation_id = "Delete archive container",
    tag = "Archive",
    path = "/api/archive/containers",
    params (DeleteArchiveContainerQuery),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully deleted the archive container"),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    query: Query<DeleteArchiveContainerQuery>,
    arc: Data<Arcadia<R>>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .delete_archive_container(query.id, user.sub)
        .await?;

    Ok(HttpResponse::Ok().finish())
}
