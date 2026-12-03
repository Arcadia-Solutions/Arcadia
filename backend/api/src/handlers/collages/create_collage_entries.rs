use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::{Error, Result};
use arcadia_storage::{
    models::{
        collage::{CollageCategory, CollageSearchResult, UserCreatedCollageEntry},
        user::UserPermission,
    },
    redis::RedisPoolInterface,
};

#[utoipa::path(
    post,
    operation_id = "Inserts entries into a collage",
    tag = "Collages",
    path = "/api/collages/entries",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Successfully created the collage entries, returns the collages they were added to", body=Vec<CollageSearchResult>),
    )
)]
pub async fn exec<R: RedisPoolInterface + 'static>(
    collage_entries: Json<Vec<UserCreatedCollageEntry>>,
    arc: Data<Arcadia<R>>,
    user: Authdata,
) -> Result<HttpResponse> {
    let mut collage_ids = collage_entries
        .iter()
        .map(|entry| entry.collage_id)
        .collect::<Vec<_>>();
    collage_ids.sort_unstable();
    collage_ids.dedup();

    // personal collages and staff picks are curated by their creator, other collages are open to everyone
    if !arc
        .pool
        .user_has_permission(user.sub, &UserPermission::EditCollage)
        .await?
    {
        for &collage_id in &collage_ids {
            let collage = arc.pool.find_collage(collage_id).await?;
            if matches!(
                collage.category,
                CollageCategory::Personal | CollageCategory::StaffPicks
            ) && collage.created_by_id != user.sub
            {
                return Err(Error::from(UserPermission::EditCollage));
            }
        }
    }

    arc.pool
        .create_collage_entries(&collage_entries, user.sub)
        .await?;
    let collages = arc
        .pool
        .find_collage_search_results(&collage_ids, None)
        .await?;

    Ok(HttpResponse::Created().json(collages))
}
