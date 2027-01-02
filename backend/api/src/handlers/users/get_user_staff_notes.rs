use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{user::UserPermission, user_staff_note::UserStaffNoteWithAuthor};

#[api_path(
    get,
    operation_id = "Get user staff notes",
    tag = "User",
    path = "/api/users/{id}/staff-notes",
    security(("http" = ["Bearer"])),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 403, description = "Insufficient permissions"),
    )
)]
pub async fn exec(
    user_id: Path<i32>,
    current_user: Authdata,
    arc: Data<Arcadia>,
    req: HttpRequest,
) -> Result<Reply<Vec<UserStaffNoteWithAuthor>>> {
    arc.pool
        .require_permission(
            current_user.sub,
            &UserPermission::WriteUserStaffNote,
            req.path(),
        )
        .await?;

    // only the users with the permission can read the notes of the other members of the staff,
    // the other ones only get the notes they wrote themselves
    let can_view_foreign_notes = arc
        .pool
        .user_has_permission(current_user.sub, &UserPermission::ViewForeignUserStaffNotes)
        .await?;

    let staff_notes = arc
        .pool
        .find_user_staff_notes(*user_id, can_view_foreign_notes, current_user.sub)
        .await?;

    Ok(Reply(staff_notes))
}
