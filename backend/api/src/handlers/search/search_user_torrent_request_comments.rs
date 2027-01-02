use crate::{Arcadia, extractors::Query, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::{Error, Result};
use arcadia_macros::api_path;
use arcadia_storage::models::{
    common::PaginatedResults,
    torrent_request_comment::{
        TorrentRequestCommentWithLocation, UserTorrentRequestCommentSearchQuery,
    },
    user::{HideableUserList, ParanoiaHiddenInformation, UserPermission},
};

#[api_path(
    get,
    operation_id = "Search user torrent request comments",
    tag = "Search",
    path = "/api/search/torrent-request-comments/user",
    params(UserTorrentRequestCommentSearchQuery),
    description = "Every torrent request comment written by a user, most recent first"
)]
pub async fn exec(
    query: Query<UserTorrentRequestCommentSearchQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<PaginatedResults<TorrentRequestCommentWithLocation>>> {
    // the comments of another user are a list that their paranoia settings can hide
    if query.created_by_id != user.sub
        && !arc
            .pool
            .user_has_permission(user.sub, &UserPermission::SeeParanoiaHiddenUserInfo)
            .await?
        && arc
            .pool
            .find_user_paranoia_settings(query.created_by_id)
            .await?
            .is_list_hidden(HideableUserList::RequestComments)
    {
        return Err(Error::InsufficientPermissions(
            "this user hid this with their paranoia settings".to_string(),
        ));
    }

    let results = arc
        .pool
        .search_user_torrent_request_comments(&query)
        .await?;

    Ok(Reply(results))
}
