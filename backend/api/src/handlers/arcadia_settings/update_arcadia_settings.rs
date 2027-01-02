use crate::{
    Arcadia, middlewares::auth_middleware::Authdata, reply::Reply,
    services::image_service::validate_image_url,
};
use actix_web::{
    HttpRequest,
    web::{Data, Json},
};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_shared::tracker::models::env::ArcadiaSettingsForTracker;
use arcadia_storage::{
    models::{arcadia_settings::ArcadiaSettings, user::UserPermission},
    validation::Validate,
};
use reqwest::Method;

#[api_path(
    put,
    operation_id = "Update Arcadia settings",
    tag = "Arcadia Settings",
    path = "/api/arcadia-settings",
    security(
        ("http" = ["Bearer"])
    ),
    request_body = ArcadiaSettings,
)]
pub async fn exec(
    settings: Json<ArcadiaSettings>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<ArcadiaSettings>> {
    settings.validate()?;

    arc.ensure_not_demo_mode()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::EditArcadiaSettings, req.path())
        .await?;

    // checked against the approved image hosts being saved, which may have just been changed
    for rating_icon in settings.rating_icons.iter() {
        validate_image_url(&rating_icon.icon_url, &settings.approved_image_hosts)?;
    }

    let updated_settings = arc.pool.update_arcadia_settings(&settings).await?;

    // Update the in-memory settings
    *arc.settings.lock() = updated_settings.clone();

    // Notify tracker of settings change
    let payload = ArcadiaSettingsForTracker {
        global_upload_factor: updated_settings.global_upload_factor,
        global_download_factor: updated_settings.global_download_factor,
        global_snatch_bonus_points_cost_factor: updated_settings
            .global_snatch_bonus_points_cost_factor,
        global_snatch_bonus_points_reward_factor: updated_settings
            .global_snatch_bonus_points_reward_factor,
        snatched_torrent_bonus_points_transferred_to: updated_settings
            .snatched_torrent_bonus_points_transferred_to
            .clone(),
        charge_bonus_points_on_resnatch: updated_settings.charge_bonus_points_on_resnatch,
    };

    arc.pool
        .notify_tracker(
            Method::PUT,
            &["settings"],
            Some(&payload),
            "update settings",
        )
        .await;

    Ok(Reply(updated_settings))
}
