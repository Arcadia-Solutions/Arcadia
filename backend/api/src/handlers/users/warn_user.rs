use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_shared::tracker::models::user::UserDeletionReason;
use arcadia_storage::{
    models::user::{UserCreatedUserWarning, UserPermission, UserWarning},
    services::tracker_service::delete_users_from_tracker,
};

#[api_path(
    post,
    operation_id = "Warn user",
    tag = "User",
    path = "/api/users/warn",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    form: Json<UserCreatedUserWarning>,
    user: Authdata,
    arc: Data<Arcadia>,
    req: HttpRequest,
) -> Result<Reply<UserWarning, 201>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::WarnUser, req.path())
        .await?;

    if form.ban {
        arc.ensure_not_demo_mode()?;
        arc.pool
            .require_permission(user.sub, &UserPermission::BanUser, req.path())
            .await?;
    }
    let user_warning = arc.pool.create_user_warning(user.sub, &form).await?;
    if form.ban {
        delete_users_from_tracker(&arc.pool, &[form.user_id], UserDeletionReason::Banned).await;
        // after the ban is saved, or a login in between would get a valid token
        arc.auth
            .token_invalidations
            .invalidate(&[form.user_id])
            .await?;
    }

    Ok(Reply(user_warning))
}
