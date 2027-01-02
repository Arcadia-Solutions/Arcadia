use actix_web::{
    App,
    http::StatusCode,
    middleware::from_fn,
    test::{TestRequest, call_service, init_service, read_body_json},
    web,
};
use arcadia_api::{middlewares::side_effects::side_effects_middleware, reply::Reply};
use serde_json::{Value, json};

#[actix_web::test]
async fn test_reply_is_enveloped_only_under_the_side_effects_middleware() {
    let reply = || web::get().to(|| async { Reply::<_, 201>("data") });
    let service = init_service(
        App::new().route("/raw", reply()).service(
            web::scope("")
                .wrap(from_fn(side_effects_middleware))
                .route("/enveloped", reply())
                .route("/api/auth/irc", reply()),
        ),
    )
    .await;

    for (uri, expected) in [
        ("/raw", json!("data")),
        ("/enveloped", json!({ "side_effects": [], "data": "data" })),
        ("/api/auth/irc", json!("data")),
    ] {
        let response = call_service(&service, TestRequest::get().uri(uri).to_request()).await;
        assert_eq!(response.status(), StatusCode::CREATED, "{uri}");
        let body: Value = read_body_json(response).await;
        assert_eq!(body, expected, "{uri}");
    }
}
