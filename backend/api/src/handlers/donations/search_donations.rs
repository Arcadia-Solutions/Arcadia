use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    donation::{SearchDonationsQuery, SearchDonationsResponse},
    user::UserPermission,
};

#[api_path(
    get,
    operation_id = "Search donations",
    tag = "Donation",
    path = "/api/donations",
    security(
        ("http" = ["Bearer"])
    ),
    params(SearchDonationsQuery),
)]
pub async fn exec(
    query: Query<SearchDonationsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<SearchDonationsResponse>> {
    arc.pool
        .require_permission(user.sub, &UserPermission::SearchDonation, req.path())
        .await?;

    let donations = arc.pool.search_donations(&query).await?;

    Ok(Reply(donations))
}
