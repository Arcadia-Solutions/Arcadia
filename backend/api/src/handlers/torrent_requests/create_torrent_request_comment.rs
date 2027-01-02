use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::torrent_request_comment::{
    TorrentRequestComment, UserCreatedTorrentRequestComment,
};

#[api_path(
    post,
    operation_id = "Create torrent request comment",
    tag = "Torrent Request",
    path = "/api/torrent-requests/comment",
    security(
      ("http" = ["Bearer"])
    ),
    request_body = UserCreatedTorrentRequestComment,
)]
pub async fn exec(
    torrent_request_comment: Json<UserCreatedTorrentRequestComment>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<TorrentRequestComment, 201>> {
    let comment = arc
        .pool
        .create_torrent_request_comment(
            torrent_request_comment.torrent_request_id,
            user.sub,
            &torrent_request_comment.content,
        )
        .await?;

    Ok(Reply(comment))
}
