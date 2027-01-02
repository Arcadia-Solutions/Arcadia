use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::user::{EditedUserClass, UserClass, UserPermission},
    validation::Validate,
};

#[api_path(
    put,
    operation_id = "Edit user class",
    tag = "User Class",
    path = "/api/user-classes/{name}",
    security(("http" = ["Bearer"])),
    params(
        ("name" = String, Path, description = "User class name")
    ),
    responses(
        (status = 403, description = "Insufficient privileges"),
        (status = 404, description = "User class not found"),
        (status = 400, description = "Invalid user class name"),
        (status = 409, description = "User class name already exists"),
    )
)]
pub async fn exec(
    name: Path<String>,
    form: Json<EditedUserClass>,
    user: Authdata,
    arc: Data<Arcadia>,
    req: HttpRequest,
) -> Result<Reply<UserClass>> {
    form.validate()?;

    arc.ensure_not_demo_mode()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::EditUserClass, req.path())
        .await?;

    let user_class = arc.pool.update_user_class(&name, &form).await?;

    // update the settings cache if the default class name has changed
    if *name != form.name && *name == arc.settings.lock().user_class_name_on_signup {
        let updated_settings = arc.pool.get_arcadia_settings().await?;
        *arc.settings.lock() = updated_settings;
    }

    Ok(Reply(user_class))
}
