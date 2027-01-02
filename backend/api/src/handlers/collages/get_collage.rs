use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::collage::CollageEnriched;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct GetCollageQuery {
    pub id: i64,
}

#[api_path(
    get,
    operation_id = "Get collage",
    tag = "Collage",
    path = "/api/collages",
    params(GetCollageQuery),
    security(
        ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<GetCollageQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<CollageEnriched>> {
    let collage = arc.pool.find_collage_enriched(query.id, user.sub).await?;
    arc.pool
        .mark_notification_collage_as_read(query.id, user.sub)
        .await?;

    Ok(Reply(collage))
}
