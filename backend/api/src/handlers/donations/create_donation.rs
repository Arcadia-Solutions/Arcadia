use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{
        donation::{Donation, UserCreatedDonation},
        user::UserPermission,
    },
    validation::Validate,
};

#[api_path(
    post,
    operation_id = "Create donation",
    tag = "Donation",
    path = "/api/donations",
    security(
        ("http" = ["Bearer"])
    ),
    request_body = UserCreatedDonation,
)]
pub async fn exec(
    request: Json<UserCreatedDonation>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<Donation, 201>> {
    request.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::CreateDonation, req.path())
        .await?;

    arc.pool.find_user_with_id(request.donated_by_id).await?;

    let donation = arc.pool.create_donation(&request, user.sub).await?;

    Ok(Reply(donation))
}
