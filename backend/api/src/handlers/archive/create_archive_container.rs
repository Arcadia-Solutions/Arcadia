use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::{
        archive_container::{ArchiveContainer, UserCreatedArchiveContainer},
        user::UserPermission,
    },
    redis::RedisPoolInterface,
    validation::Validate,
};

#[utoipa::path(
    post,
    operation_id = "Create archive container",
    tag = "Archive",
    path = "/api/archive/containers",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Successfully created the archive container", body=ArchiveContainer),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    container: Json<UserCreatedArchiveContainer>,
    arc: Data<Arcadia<R>>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    container.validate()?;
    arc.pool
        .require_permission(user.sub, &UserPermission::DownloadTorrent, req.path())
        .await?;

    let container = arc
        .pool
        .create_archive_container(&container, user.sub)
        .await?;

    Ok(HttpResponse::Created().json(container))
}
