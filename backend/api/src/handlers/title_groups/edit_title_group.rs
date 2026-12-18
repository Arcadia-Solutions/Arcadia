use crate::services::home_cache_service::{HomeCacheSection, invalidate_home_cache};
use actix_web::{
    HttpResponse,
    web::{Data, Json},
};
use arcadia_storage::utils::compute_diff;
use arcadia_storage::{
    models::{
        title_group::{EditedTitleGroup, TitleGroup},
        user::UserPermission,
        user_edit_change_log::NewUserEditChangeLog,
    },
    redis::RedisPoolInterface,
    validation::Validate,
};

use crate::{
    Arcadia, middlewares::auth_middleware::Authdata,
    services::public_rating_service::fetch_title_group_public_ratings,
};
use arcadia_common::error::{Error, Result};

#[utoipa::path(
    put,
    operation_id = "Edit title group",
    tag = "Title Group",
    path = "/api/title-groups",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully edited the title group", body=TitleGroup),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    form: Json<EditedTitleGroup>,
    arc: Data<Arcadia<R>>,
    user: Authdata,
) -> Result<HttpResponse> {
    form.validate()?;

    arc.validate_image_urls(form.covers.iter().chain(&form.screenshots))?;

    let title_group = arc.pool.find_title_group(form.id).await?;

    if !arc
        .pool
        .user_has_permission(user.sub, &UserPermission::EditTitleGroup)
        .await?
        && title_group.created_by_id != user.sub
    {
        return Err(Error::from(UserPermission::EditTitleGroup));
    }

    // a title group of a disabled content type stays editable as long as it keeps it
    if form.content_type != title_group.content_type
        && !arc.content_types.contains(&form.content_type)
    {
        return Err(Error::ContentTypeNotEnabled);
    }

    if let Some(edits) = compute_diff(&title_group, &form, &["id"]) {
        arc.pool
            .create_user_edit_change_log(&NewUserEditChangeLog {
                item_type: "title_group".to_string(),
                item_id: title_group.id as i64,
                edited_by_id: user.sub,
                edits,
            })
            .await?;
    }

    let updated_title_group = arc.pool.update_title_group(&form, title_group.id).await?;
    // the name and covers of the title group are shown in each of these sections
    invalidate_home_cache(&arc, &HomeCacheSection::TITLE_GROUP_SECTIONS).await;

    fetch_title_group_public_ratings(
        &arc,
        updated_title_group.id,
        &updated_title_group.external_links,
    )
    .await;
    Ok(HttpResponse::Ok().json(updated_title_group))
}
