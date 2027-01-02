use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_storage::{
    models::{
        title_group::{TitleGroup, UserCreatedTitleGroup},
        user::UserPermission,
    },
    validation::Validate,
};

use crate::{
    Arcadia, middlewares::auth_middleware::Authdata, reply::Reply,
    services::public_rating_service::fetch_public_ratings_of_links,
};
use arcadia_common::error::{Error, Result};
use arcadia_macros::api_path;

#[api_path(
    post,
    operation_id = "Create title group",
    tag = "Title Group",
    path = "/api/title-groups",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    mut form: Json<UserCreatedTitleGroup>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<TitleGroup, 201>> {
    form.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::UploadTorrent, req.path())
        .await?;

    if arc.settings.lock().uploads_disabled {
        return Err(Error::UploadsDisabled);
    }
    if !arc.content_types.contains(&form.content_type) {
        return Err(Error::ContentTypeNotEnabled);
    }
    arc.validate_image_urls(form.covers.iter().chain(&form.screenshots))?;

    let created_title_group = arc.pool.create_title_group(&form, user.sub).await?;

    fetch_public_ratings_of_links(&arc, &created_title_group.all_external_links()).await;

    // Subscribe the creator to the title group's comments
    arc.pool
        .create_subscription_title_group_comments(created_title_group.id, user.sub)
        .await?;

    if !form.affiliated_artists.is_empty() {
        for artist in &mut form.affiliated_artists {
            artist.title_group_id = created_title_group.id
        }

        let _ = arc
            .pool
            .create_artists_affiliation(&form.affiliated_artists, user.sub)
            .await?;
    }

    Ok(Reply(created_title_group))
}
