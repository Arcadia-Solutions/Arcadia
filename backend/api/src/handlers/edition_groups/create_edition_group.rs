use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::{Error, Result};
use arcadia_macros::api_path;
use arcadia_storage::models::{
    edition_group::{EditionGroup, UserCreatedEditionGroup},
    user::UserPermission,
};

#[api_path(
    post,
    operation_id = "Create edition group",
    tag = "Edition Group",
    path = "/api/edition-groups",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    form: Json<UserCreatedEditionGroup>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<EditionGroup, 201>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::UploadTorrent, req.path())
        .await?;

    if arc.settings.lock().uploads_disabled {
        return Err(Error::UploadsDisabled);
    }
    arc.validate_image_urls(&form.covers)?;

    let edition_group = arc.pool.create_edition_group(&form, user.sub).await?;

    Ok(Reply(edition_group))
}
