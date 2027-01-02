use crate::{Arcadia, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::user_application::{UserApplication, UserCreatedUserApplication},
    validation::Validate,
};

#[api_path(
    post,
    operation_id = "Create user application",
    tag = "User Application",
    path = "/api/auth/apply",
    responses(
        (status = 400, description = "Empty application or invalid email address"),
    )
)]
pub async fn exec(
    arc: Data<Arcadia>,
    req: HttpRequest,
    application: Json<UserCreatedUserApplication>,
) -> Result<Reply<UserApplication, 201>> {
    application.validate()?;

    let client_ip = super::client_ip(
        &req,
        arc.config
            .api
            .reverse_proxy_client_ip_header_name
            .as_deref(),
    )?;

    let created_application = arc
        .pool
        .create_user_application(&application.into_inner(), client_ip)
        .await?;

    Ok(Reply(created_application))
}
