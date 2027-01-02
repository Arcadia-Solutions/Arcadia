use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{HttpRequest, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::collage::{Collage, EditedCollage};
use arcadia_storage::models::user::UserPermission;
use arcadia_storage::models::user_edit_change_log::NewUserEditChangeLog;
use arcadia_storage::utils::compute_diff;

#[api_path(
    put,
    operation_id = "Edit collage",
    tag = "Collage",
    path = "/api/collages",
    security(
        ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    form: Json<EditedCollage>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<Collage>> {
    arc.validate_image_urls(&form.cover)?;

    let collage = arc.pool.find_collage(form.id).await?;

    if collage.created_by_id != user.sub {
        arc.pool
            .require_permission(user.sub, &UserPermission::EditCollage, req.path())
            .await?;
    }

    let updated_collage = arc.pool.update_collage(&form).await?;

    if let Some(edits) = compute_diff(&collage, &updated_collage, &[]) {
        arc.pool
            .create_user_edit_change_log(&NewUserEditChangeLog {
                item_type: "collage".to_string(),
                item_id: collage.id,
                edited_by_id: user.sub,
                edits,
            })
            .await?;
    }

    Ok(Reply(updated_collage))
}
