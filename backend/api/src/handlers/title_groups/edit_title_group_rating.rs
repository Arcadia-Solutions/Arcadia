use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata, reply::Reply};
use actix_web::{
    HttpRequest,
    web::{Data, Path},
};
use arcadia_common::error::{Error, Result};
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{
        title_group_rating::{EditedTitleGroupRating, TitleGroupRating},
        user::UserPermission,
    },
    validation::Validate,
};

#[api_path(
    put,
    operation_id = "Edit title group rating",
    tag = "Title Group",
    path = "/api/title-groups/ratings/{id}",
    request_body = EditedTitleGroupRating,
    params(
        ("id" = i64, Path, description = "Rating id")
    ),
    security(
        ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    path: Path<i64>,
    form: Json<EditedTitleGroupRating>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<TitleGroupRating>> {
    form.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::RateTitleGroups, req.path())
        .await?;

    let rating_id = path.into_inner();
    if arc.pool.find_title_group_rating(rating_id).await?.user_id != user.sub {
        return Err(Error::InsufficientPermissions(
            "you can only edit your own rating".to_string(),
        ));
    }

    let updated_rating = arc.pool.update_title_group_rating(&form, rating_id).await?;
    arc.home_page_cache.latest_title_group_ratings.invalidate();

    Ok(Reply(updated_rating))
}
