use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    user::UserPermission,
    user_staff_note::{UserCreatedStaffNote, UserStaffNoteWithAuthor},
};

#[api_path(
    post,
    operation_id = "Create user staff note",
    tag = "User",
    path = "/api/users/{id}/staff-notes",
    security(("http" = ["Bearer"])),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    request_body = UserCreatedStaffNote,
    responses(
        (status = 403, description = "Insufficient permissions"),
    )
)]
pub async fn exec(
    user_id: Path<i32>,
    form: Json<UserCreatedStaffNote>,
    current_user: Authdata,
    arc: Data<Arcadia>,
    req: HttpRequest,
) -> Result<Reply<UserStaffNoteWithAuthor, 201>> {
    arc.pool
        .require_permission(
            current_user.sub,
            &UserPermission::WriteUserStaffNote,
            req.path(),
        )
        .await?;

    let staff_note = arc
        .pool
        .create_user_staff_note(*user_id, current_user.sub, &form.content)
        .await?;

    Ok(Reply(staff_note))
}
