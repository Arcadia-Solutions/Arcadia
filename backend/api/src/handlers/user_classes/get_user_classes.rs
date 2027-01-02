use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UserClass;

#[api_path(
    get,
    operation_id = "Get all user classes",
    tag = "User Class",
    path = "/api/user-classes",
    security(("http" = ["Bearer"])),
)]
pub async fn exec(_user: Authdata, arc: Data<Arcadia>) -> Result<Reply<Vec<UserClass>>> {
    let user_classes = arc.pool.get_all_user_classes().await?;

    Ok(Reply(user_classes))
}
