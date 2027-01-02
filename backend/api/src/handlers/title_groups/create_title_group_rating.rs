use crate::{Arcadia, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::{Error, Result};
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{
        title_group_rating::{TitleGroupRating, UserCreatedTitleGroupRating},
        user::UserPermission,
    },
    validation::Validate,
};

#[api_path(
    post,
    operation_id = "Create title group rating",
    tag = "Title Group",
    path = "/api/title-groups/ratings",
    request_body = UserCreatedTitleGroupRating,
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    rating: Json<UserCreatedTitleGroupRating>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<TitleGroupRating, 201>> {
    rating.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::RateTitleGroups, req.path())
        .await?;

    let requires_snatch_or_seeding = arc
        .settings
        .lock()
        .title_group_rating_requires_snatch_or_seeding;
    if requires_snatch_or_seeding
        && !arc
            .pool
            .has_snatched_or_seeded_title_group(user.sub, rating.title_group_id)
            .await?
    {
        return Err(Error::TitleGroupRatingRequiresSnatchOrSeeding);
    }

    let created_rating = arc
        .pool
        .create_title_group_rating(&rating, user.sub)
        .await?;
    arc.home_page_cache.latest_title_group_ratings.invalidate();

    Ok(Reply(created_rating))
}
