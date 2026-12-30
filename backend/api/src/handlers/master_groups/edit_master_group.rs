use crate::{
    Arcadia, middlewares::auth_middleware::Authdata,
    services::public_rating_service::fetch_public_ratings_of_links,
};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::{
        master_group::{EditedMasterGroup, MasterGroup},
        user::UserPermission,
        user_edit_change_log::NewUserEditChangeLog,
    },
    utils::compute_diff,
    validation::Validate,
};

#[utoipa::path(
    put,
    operation_id = "Edit master group",
    tag = "Master Group",
    path = "/api/master-groups",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully edited the master group", body=MasterGroup),
    )
)]
pub async fn exec(
    form: Json<EditedMasterGroup>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    form.validate()?;

    let master_group = arc.pool.find_master_group(form.id).await?;

    if master_group.created_by_id != user.sub {
        arc.pool
            .require_permission(user.sub, &UserPermission::EditTitleGroup, req.path())
            .await?;
    }

    let updated_master_group = arc.pool.update_master_group(&form).await?;
    // the public ratings of the title groups are shown in the latest uploads
    arc.home_page_cache.latest_uploads.invalidate();

    if let Some(edits) = compute_diff(&master_group, &form, &["id"]) {
        arc.pool
            .create_user_edit_change_log(&NewUserEditChangeLog {
                item_type: "master_group".to_string(),
                item_id: i64::from(master_group.id),
                edited_by_id: user.sub,
                edits,
            })
            .await?;
    }

    fetch_public_ratings_of_links(&arc, &updated_master_group.external_links).await;
    Ok(HttpResponse::Ok().json(updated_master_group))
}
