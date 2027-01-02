use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    css_sheet::{CssSheet, UserCreatedCssSheet},
    user::UserPermission,
};

#[api_path(
    post,
    operation_id = "Create CSS sheet",
    tag = "Css Sheet",
    path = "/api/css-sheets",
    security(
        ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    css_sheet: Json<UserCreatedCssSheet>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<CssSheet, 201>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::CreateCssSheet, req.path())
        .await?;

    let created = arc.pool.create_css_sheet(&css_sheet, user.sub).await?;
    Ok(Reply(created))
}
