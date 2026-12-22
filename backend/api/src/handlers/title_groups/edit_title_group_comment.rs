use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json, Path},
};
use arcadia_common::error::Result;
use arcadia_storage::models::{
    title_group_comment::{EditedTitleGroupComment, TitleGroupComment},
    user::UserPermission,
    user_edit_change_log::NewUserEditChangeLog,
};
use arcadia_storage::utils::compute_diff;

#[utoipa::path(
    put,
    operation_id = "Edit title group comment",
    tag = "Title Group",
    path = "/api/title-groups/comments/{id}",
    request_body = EditedTitleGroupComment,
    params(
        ("id" = i64, Path, description = "Comment id")
    ),
    security(
        ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully edited the comment", body = TitleGroupComment),
    )
)]
pub async fn exec(
    path: Path<i64>,
    form: Json<EditedTitleGroupComment>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    let comment_id = path.into_inner();

    let comment = arc.pool.find_title_group_comment(comment_id).await?;

    if comment.created_by_id != user.sub || comment.locked {
        arc.pool
            .require_permission(user.sub, &UserPermission::EditTitleGroupComment, req.path())
            .await?;
    }

    let updated_comment = arc
        .pool
        .update_title_group_comment(&form, comment_id)
        .await?;
    arc.home_page_cache.latest_title_group_comments.invalidate();

    if let Some(edits) = compute_diff(&comment, &updated_comment, &["updated_at"]) {
        arc.pool
            .create_user_edit_change_log(&NewUserEditChangeLog {
                item_type: "title_group_comment".to_string(),
                item_id: comment.id,
                edited_by_id: user.sub,
                edits,
            })
            .await?;
    }
    Ok(HttpResponse::Ok().json(updated_comment))
}
