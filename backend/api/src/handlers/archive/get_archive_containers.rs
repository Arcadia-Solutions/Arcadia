use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::archive_container::ArchiveContainerWithTorrents, redis::RedisPoolInterface,
};

#[utoipa::path(
    get,
    operation_id = "Get archive containers",
    tag = "Archive",
    path = "/api/archive/containers",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "The archive containers of the current user, with the torrents they hold", body=Vec<ArchiveContainerWithTorrents>),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    arc: Data<Arcadia<R>>,
    user: Authdata,
) -> Result<HttpResponse> {
    let containers = arc
        .pool
        .find_archive_containers_with_torrents(user.sub)
        .await?;

    Ok(HttpResponse::Ok().json(containers))
}
