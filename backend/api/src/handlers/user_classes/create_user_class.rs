use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::user::{UserClass, UserCreatedUserClass, UserPermission},
    validation::Validate,
};

#[api_path(
    post,
    operation_id = "Create user class",
    tag = "User Class",
    path = "/api/user-classes",
    security(("http" = ["Bearer"])),
    responses(
        (status = 403, description = "Insufficient privileges"),
        (status = 400, description = "Invalid user class name"),
        (status = 409, description = "User class already exists"),
    )
)]
pub async fn exec(
    form: Json<UserCreatedUserClass>,
    user: Authdata,
    arc: Data<Arcadia>,
    req: HttpRequest,
) -> Result<Reply<UserClass, 201>> {
    form.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::CreateUserClass, req.path())
        .await?;

    let user_class = arc.pool.create_user_class(&form).await?;

    Ok(Reply(user_class))
}
