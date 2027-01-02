use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Query},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::{
    common::PaginatedResults,
    invitation::{InvitationHierarchy, SearchSentInvitationsQuery},
    user::UserPermission,
};

#[api_path(
    get,
    operation_id = "Search sent invitations",
    tag = "Invitation",
    path = "/api/invitations",
    params(SearchSentInvitationsQuery),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    query: Query<SearchSentInvitationsQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<PaginatedResults<InvitationHierarchy>>> {
    if query.show_foreign_invitations {
        arc.pool
            .require_permission(
                user.sub,
                &UserPermission::ViewForeignInvitations,
                req.path(),
            )
            .await?;
    }

    let invitations = arc
        .pool
        .search_sent_invitations(&query, user.sub, query.show_foreign_invitations)
        .await?;

    Ok(Reply(invitations))
}
