use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::artist::{AffiliatedArtistHierarchy, UserCreatedAffiliatedArtist};

#[api_path(
    post,
    operation_id = "Create artist affiliation",
    tag = "Affiliated Artist",
    path = "/api/affiliated-artists",
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    artists: Json<Vec<UserCreatedAffiliatedArtist>>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<Vec<AffiliatedArtistHierarchy>, 201>> {
    let title_group_ids = artists
        .iter()
        .map(|artist| artist.title_group_id)
        .collect::<Vec<_>>();
    arc.pool
        .require_title_groups_edit_rights(user.sub, &title_group_ids, req.path())
        .await?;

    let affiliations = arc
        .pool
        .create_artists_affiliation(&artists, user.sub)
        .await?;

    Ok(Reply(affiliations))
}
