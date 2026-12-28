use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{HttpRequest, HttpResponse, web::Data, web::Json};
use arcadia_common::error::Result;
use arcadia_storage::models::collage::{Collage, EditedCollage};
use arcadia_storage::models::user::UserPermission;
use arcadia_storage::models::user_edit_change_log::NewUserEditChangeLog;
use arcadia_storage::utils::compute_diff;

#[utoipa::path(
    put,
    operation_id = "Edit collage",
    tag = "Collage",
    path = "/api/collages",
    security(
        ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully edited the collage", body=Collage),
    )
)]
pub async fn exec(
    form: Json<EditedCollage>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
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

    Ok(HttpResponse::Ok().json(updated_collage))
}
