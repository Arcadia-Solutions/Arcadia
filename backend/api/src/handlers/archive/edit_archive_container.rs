use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::archive_container::{ArchiveContainer, EditedArchiveContainer},
    redis::RedisPoolInterface,
    validation::Validate,
};

#[utoipa::path(
    put,
    operation_id = "Edit archive container",
    tag = "Archive",
    path = "/api/archive/containers",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully edited the archive container", body=ArchiveContainer),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    container: Json<EditedArchiveContainer>,
    arc: Data<Arcadia<R>>,
    user: Authdata,
) -> Result<HttpResponse> {
    container.validate()?;

    let container = arc
        .pool
        .update_archive_container(&container, user.sub)
        .await?;

    Ok(HttpResponse::Ok().json(container))
}
