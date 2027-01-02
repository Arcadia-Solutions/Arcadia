use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::web::Data;
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::torrent_request_vote::{
    TorrentRequestVote, UserCreatedTorrentRequestVote,
};

#[api_path(
    post,
    operation_id = "Create torrent request vote",
    tag = "Torrent Request",
    path = "/api/torrent-requests/vote",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    torrent_request_vote: Json<UserCreatedTorrentRequestVote>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<Reply<TorrentRequestVote, 201>> {
    let vote_currencies = arc.settings.lock().torrent_request_vote_currencies.clone();
    torrent_request_vote.validate(&vote_currencies)?;

    let vote = arc
        .pool
        .create_torrent_request_vote(&torrent_request_vote, user.sub, &vote_currencies)
        .await?;

    Ok(Reply(vote))
}
