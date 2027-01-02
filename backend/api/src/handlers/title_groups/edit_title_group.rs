use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_storage::utils::compute_diff;
use arcadia_storage::{
    models::{
        title_group::{EditedTitleGroup, TitleGroup},
        user::UserPermission,
        user_edit_change_log::NewUserEditChangeLog,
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
    put,
    operation_id = "Edit title group",
    tag = "Title Group",
    path = "/api/title-groups",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    form: Json<EditedTitleGroup>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<TitleGroup>> {
    form.validate()?;

    arc.validate_image_urls(form.covers.iter().chain(&form.screenshots))?;

    let title_group = arc.pool.find_title_group(form.id).await?;

    if title_group.created_by_id != user.sub {
        arc.pool
            .require_permission(user.sub, &UserPermission::EditTitleGroup, req.path())
            .await?;
    }

    // a title group of a disabled content type stays editable as long as it keeps it
    if form.content_type != title_group.content_type
        && !arc.content_types.contains(&form.content_type)
    {
        return Err(Error::ContentTypeNotEnabled);
    }

    let updated_title_group = arc.pool.update_title_group(&form, title_group.id).await?;
    // the name and covers of the title group are shown in each of these sections
    arc.home_page_cache.invalidate_title_group_sections();

    // the form is saved as is, the title group also holds values that others can change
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

    fetch_public_ratings_of_links(&arc, &updated_title_group.all_external_links()).await;
    Ok(Reply(updated_title_group))
}
