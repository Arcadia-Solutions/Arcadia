use crate::{Arcadia, reply::Reply};
use actix_web::{web::Data, web::Path};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::css_sheet::CssSheet;

#[api_path(
    get,
    operation_id = "Get CSS sheet",
    tag = "Css Sheet",
    path = "/api/css-sheets/{name}",
    security(
        ("http" = ["Bearer"])
    ),
)]
pub async fn exec(arc: Data<Arcadia>, name: Path<String>) -> Result<Reply<CssSheet>> {
    let sheet = arc.pool.find_css_sheet(&name).await?;
    Ok(Reply(sheet))
}
