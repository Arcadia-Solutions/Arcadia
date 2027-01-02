use crate::{Arcadia, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user_badge::UserBadgeCategory;

#[api_path(
    get,
    operation_id = "List user badge categories",
    tag = "User Badge Category",
    path = "/api/user-badge-categories",
    security(("http" = ["Bearer"])),
)]
pub async fn exec(arc: Data<Arcadia>) -> Result<Reply<Vec<UserBadgeCategory>>> {
    let categories = arc.pool.find_all_user_badge_categories().await?;
    Ok(Reply(categories))
}
