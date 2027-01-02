use crate::{Arcadia, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::css_sheet::CssSheetsEnriched;

#[api_path(
    get,
    operation_id = "Get CSS sheets",
    tag = "Css Sheet",
    path = "/api/css-sheets",
    security(
        ("http" = ["Bearer"])
    ),
)]
pub async fn exec(arc: Data<Arcadia>) -> Result<Reply<CssSheetsEnriched>> {
    let sheets = arc.pool.find_css_sheets().await?;
    Ok(Reply(CssSheetsEnriched {
        css_sheets: sheets,
        default_sheet_name: arc.settings.lock().default_css_sheet_name.clone(),
    }))
}
