use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_storage::models::{
    collage::{CollageCategory, TitleGroupCollage, UserCreatedCollageEntry},
    user::UserPermission,
};

#[utoipa::path(
    post,
    operation_id = "Inserts entries into a collage",
    tag = "Collage",
    path = "/api/collages/entries",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Successfully created the collage entries, returns the collages they were added to", body=Vec<TitleGroupCollage>),
    )
)]
pub async fn exec(
    collage_entries: Json<Vec<UserCreatedCollageEntry>>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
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
                arc.pool
                    .require_permission(user.sub, &UserPermission::EditCollage, req.path())
                    .await?;
            }
        }
    }

    arc.pool
        .create_collage_entries(&collage_entries, user.sub)
        .await?;
    let mut title_group_ids = collage_entries
        .iter()
        .map(|entry| entry.title_group_id)
        .collect::<Vec<_>>();
    title_group_ids.sort_unstable();
    title_group_ids.dedup();
    let mut collages = Vec::new();
    for title_group_id in title_group_ids {
        let added_to_collage_ids = collage_entries
            .iter()
            .filter(|entry| entry.title_group_id == title_group_id)
            .map(|entry| entry.collage_id)
            .collect::<Vec<_>>();
        collages.extend(
            arc.pool
                .find_title_group_collages(title_group_id, Some(&added_to_collage_ids))
                .await?,
        );
    }

    Ok(HttpResponse::Created().json(collages))
}
