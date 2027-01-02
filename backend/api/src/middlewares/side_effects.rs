use crate::Arcadia;
use crate::middlewares::{auth_middleware::Authdata, http_method};
use crate::plugins::run_response_hooks;
use crate::reply::{DeferReplySerialization, take_reply_data};
use actix_http::body::to_bytes;
use actix_web::{
    HttpMessage as _, HttpResponse,
    body::{BoxBody, MessageBody},
    dev::{ServiceRequest, ServiceResponse},
    middleware::Next,
    web::Data,
};
use arcadia_storage::models::arcadia_settings::HttpMethod;
use arcadia_storage::models::bonus_points_log::BonusPointsLogAction;
use rand::RngExt as _;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
#[serde(tag = "type")]
pub enum SideEffect {
    #[serde(rename = "bonus_points")]
    BonusPoints { amount: i64 },
    /// A text to show to the user. Any handler can send one by inserting it in the extensions of
    /// its response.
    #[serde(rename = "custom_message")]
    CustomMessage { message: String },
}

pub async fn side_effects_middleware(
    req: ServiceRequest,
    next: Next<impl MessageBody + 'static>,
) -> Result<ServiceResponse<BoxBody>, actix_web::Error> {
    if req.path() == "/api/auth/irc" {
        return Ok(next.call(req).await?.map_into_boxed_body());
    }

    let user_id = req.extensions().get::<Authdata>().map(|a| a.sub);
    let method = http_method(req.method());
    let path = req.path().to_owned();
    let arc = req.app_data::<Data<Arcadia>>().cloned();

    req.extensions_mut().insert(DeferReplySerialization);
    let mut response = next.call(req).await?;

    if let Some(mut data) = take_reply_data(response.response_mut()) {
        let request = response.request().clone();
        if let Err(error) = run_response_hooks(&request, &mut *data).await {
            // `from_fn` middlewares do not get their `Err` turned into a response by the framework
            return Ok(ServiceResponse::from_err(error, request));
        }
        let side_effects = collect_side_effects(
            user_id,
            method.as_ref(),
            &path,
            arc.as_deref().map(|v| &**v),
            response.response_mut(),
        )
        .await;
        let body = data
            .serialize_in_envelope(&side_effects)
            .map_err(actix_web::error::ErrorInternalServerError)?;
        return Ok(response.map_body(|_, _| BoxBody::new(body)));
    }

    let is_json = is_json_response(&response);
    let is_empty = response.response().body().size().is_eof();
    if !response.status().is_success() || !(is_json || is_empty) {
        return Ok(response.map_into_boxed_body());
    }

    let side_effects = collect_side_effects(
        user_id,
        method.as_ref(),
        &path,
        arc.as_deref().map(|v| &**v),
        response.response_mut(),
    )
    .await;

    // an empty response only gets the envelope, with null data, when it has side effects to list
    if is_empty && side_effects.is_empty() {
        return Ok(response.map_into_boxed_body());
    }

    let status = response.status();
    let response = response.map_into_boxed_body();
    let (request, res) = response.into_parts();
    let body_bytes = to_bytes(res.into_body())
        .await
        .map_err(|e| actix_web::error::ErrorInternalServerError(e.to_string()))?;

    let original: serde_json::Value =
        serde_json::from_slice(&body_bytes).unwrap_or(serde_json::Value::Null);

    let wrapped = serde_json::json!({
        "side_effects": side_effects,
        "data": original,
    });

    let new_response = HttpResponse::build(status).json(wrapped);

    Ok(ServiceResponse::new(request, new_response).map_into_boxed_body())
}

/// The side effects of the request, followed by the one the handler inserted in `response`.
async fn collect_side_effects<B>(
    user_id: Option<i32>,
    method: Option<&HttpMethod>,
    path: &str,
    arc: Option<&Arcadia>,
    response: &mut HttpResponse<B>,
) -> Vec<SideEffect> {
    let mut side_effects = compute_side_effects(user_id, method, path, arc).await;
    side_effects.extend(response.extensions_mut().remove::<SideEffect>());
    side_effects
}

fn is_json_response<B>(response: &ServiceResponse<B>) -> bool {
    response
        .headers()
        .get("content-type")
        .and_then(|content_type| content_type.to_str().ok())
        .is_some_and(|content_type| content_type.contains("application/json"))
}

async fn compute_side_effects(
    user_id: Option<i32>,
    method: Option<&HttpMethod>,
    path: &str,
    arc: Option<&Arcadia>,
) -> Vec<SideEffect> {
    let mut side_effects = Vec::new();

    let Some(user_id) = user_id else {
        return side_effects;
    };
    let Some(arc) = arc else {
        return side_effects;
    };

    let configs = {
        let settings = arc.settings.lock();
        settings.bonus_points_per_endpoint.clone()
    };

    let Some(method) = method else {
        return side_effects;
    };

    let Some(matched) = configs
        .0
        .iter()
        .find(|config| config.method == *method && path.starts_with(&config.path_prefix))
    else {
        return side_effects;
    };

    let roll: i16 = rand::rng().random_range(0..100);

    if roll < matched.probability {
        match arc
            .pool
            .award_bonus_points(
                user_id,
                BonusPointsLogAction::SideEffectReward,
                matched.amount,
                Some(path),
                None,
            )
            .await
        {
            Ok(()) => side_effects.push(SideEffect::BonusPoints {
                amount: matched.amount,
            }),
            Err(error) => log::error!(
                "Failed to award side-effect bonus points to user {}: {}",
                user_id,
                error
            ),
        }
    }

    side_effects
}
