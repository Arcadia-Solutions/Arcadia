use crate::{Arcadia, extractors::Json, middlewares::auth_middleware::Authdata};
use actix_web::{HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::models::user::UpdateUploadedTorrentsAnonymity;

#[api_path(
    put,
    operation_id = "Update uploaded torrents anonymity",
    tag = "User",
    path = "/api/users/uploaded-torrents-anonymity",
    security(
        ("http" = ["Bearer"])
    ),
    responses(
        (status = 200, description = "Successfully updated the anonymity of the uploaded torrents"),
    )
)]
pub async fn exec(
    form: Json<UpdateUploadedTorrentsAnonymity>,
    user: Authdata,
    arc: Data<Arcadia>,
) -> Result<HttpResponse> {
    arc.pool
        .update_all_uploaded_torrents_anonymity(user.sub, form.anonymous)
        .await?;

    arc.home_page_cache.latest_uploads.invalidate();

    Ok(HttpResponse::Ok().finish())
}
