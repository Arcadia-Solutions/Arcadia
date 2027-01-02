use actix_multipart::form::{MultipartForm as MultipartFormDerive, text::Text};
use actix_multipart_rfc7578::client::multipart;
use actix_web::{
    App, Error, HttpResponse,
    body::{BoxBody, to_bytes},
    dev::{Service, ServiceRequest, ServiceResponse},
    error::ErrorForbidden,
    http::{Method, StatusCode, header::CONTENT_TYPE},
    middleware::{Next, from_fn},
    test::{TestRequest, call_service, init_service, read_body, read_body_json},
    web::{self, Data},
};
use arcadia_api::{
    api_doc::ApiDoc,
    extractors::{Json, MultipartForm, QsQuery, Query},
    handlers::torrents::create_torrent,
    middlewares::side_effects::side_effects_middleware,
    plugins::{ApiPlugin, HasBody, HasQuery, HasResponse, Hooks, PluginLoader, Route},
    reply::Reply,
    routes::init,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use utoipa::OpenApi as _;

#[derive(Serialize, Deserialize)]
struct Item {
    name: String,
}

#[derive(Deserialize)]
struct Suffix {
    suffix: String,
}

#[derive(Deserialize)]
struct Tags {
    tags: Vec<String>,
}

#[derive(MultipartFormDerive)]
struct ItemForm {
    name: Text<String>,
}

/// Declares the route of a handler of `service`, like `api_path` does for the ones of Arcadia.
macro_rules! route {
    ($route:ident, $method:ident $pattern:literal $(, $has:ident { $kind:ident = $type:ty })*) => {
        struct $route;

        impl Route for $route {
            const METHOD: Method = Method::$method;
            const PATTERN: &'static str = $pattern;
        }

        $(impl $has for $route {
            type $kind = $type;
        })*
    };
}

route!(Items, POST "/items/{id}", HasBody { Body = Item }, HasResponse { Response = Item });
route!(Other, POST "/other", HasResponse { Response = Item });
route!(Suffixed, POST "/suffixed", HasBody { Body = Item }, HasQuery { Query = Suffix });
route!(Multipart, POST "/multipart", HasBody { Body = ItemForm });
route!(TagsRoute, GET "/tags", HasQuery { Query = Tags });
route!(ItemsWithWrongBody, POST "/items/{id}", HasBody { Body = Suffix });
route!(OtherWithWrongResponse, POST "/other", HasResponse { Response = Suffix });
route!(Unknown, PATCH "/api/torrents", HasQuery { Query = Item });

async fn service(
    hooks: Hooks,
) -> impl Service<actix_http::Request, Response = ServiceResponse<BoxBody>, Error = Error> {
    let echo = || web::post().to(|item: Json<Item>| async { Reply::<_, 201>(item.into_inner()) });
    init_service(
        App::new()
            .app_data(Data::new(hooks))
            .wrap(from_fn(side_effects_middleware))
            .route("/items/{id}", echo())
            .route("/other", echo())
            .route("/api/auth/irc", echo())
            .route(
                "/suffixed",
                web::post().to(|item: Json<Item>, query: Query<Suffix>| async move {
                    Reply::<_, 200>(format!("{}{}", item.name, query.suffix))
                }),
            )
            .route(
                "/tags",
                web::get()
                    .to(|query: QsQuery<Tags>| async { Reply::<_, 200>(query.into_inner().tags) }),
            )
            .route(
                "/multipart",
                web::post().to(|form: MultipartForm<ItemForm>| async {
                    Reply::<_, 200>(form.into_inner().name.into_inner())
                }),
            ),
    )
    .await
}

fn post(uri: &str, name: &str) -> actix_http::Request {
    TestRequest::post()
        .uri(uri)
        .set_json(json!({ "name": name }))
        .to_request()
}

#[actix_web::test]
async fn test_hooks_modify_the_request_and_response_of_their_route_only() {
    let mut hooks = Hooks::default();
    hooks.on_body::<Items>(async |item, _| {
        if item.name == "forbidden" {
            return Err(ErrorForbidden("refused by a plugin"));
        }
        item.name.push_str(" request");
        Ok(())
    });
    hooks.on_response::<Items>(async |item, _| {
        item.name.push_str(" response");
        Ok(())
    });
    let service = service(hooks).await;

    let response = call_service(&service, post("/items/1", "item")).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = read_body_json(response).await;
    assert_eq!(
        body,
        json!({ "side_effects": [], "data": { "name": "item request response" } })
    );

    let body: Value = read_body_json(call_service(&service, post("/other", "item")).await).await;
    assert_eq!(
        body,
        json!({ "side_effects": [], "data": { "name": "item" } })
    );

    let response = call_service(&service, post("/items/1", "forbidden")).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn test_body_and_query_hooks_of_one_route_each_get_their_own_value() {
    let mut hooks = Hooks::default();
    hooks.on_body::<Suffixed>(async |item, _| {
        item.name.push_str(" body");
        Ok(())
    });
    hooks.on_query::<Suffixed>(async |query, _| {
        query.suffix.push_str(" query");
        Ok(())
    });
    let service = service(hooks).await;

    let response = call_service(&service, post("/suffixed?suffix=!", "item")).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = read_body_json(response).await;
    assert_eq!(body["data"], "item body! query");
}

#[actix_web::test]
async fn test_body_hooks_run_on_multipart_forms() {
    let mut hooks = Hooks::default();
    hooks.on_body::<Multipart>(async |form, _| {
        form.name.push_str(" hooked");
        Ok(())
    });
    let service = service(hooks).await;

    let mut form = multipart::Form::default();
    form.add_text("name", "item");
    let content_type = form.content_type();
    let payload = to_bytes(multipart::Body::from(form)).await.unwrap();
    let request = TestRequest::post()
        .uri("/multipart")
        .insert_header((CONTENT_TYPE, content_type))
        .set_payload(payload)
        .to_request();

    let response = call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = read_body_json(response).await;
    assert_eq!(body["data"], "item hooked");
}

#[actix_web::test]
async fn test_a_hook_with_the_wrong_type_answers_an_error() {
    let mut hooks = Hooks::default();
    hooks.on_body::<ItemsWithWrongBody>(async |_, _| Ok(()));
    hooks.on_response::<OtherWithWrongResponse>(async |_, _| Ok(()));
    let service = service(hooks).await;

    for uri in ["/items/1", "/other"] {
        let response = call_service(&service, post(uri, "item")).await;
        assert_eq!(
            response.status(),
            StatusCode::INTERNAL_SERVER_ERROR,
            "{uri}"
        );
    }
}

#[actix_web::test]
async fn test_a_response_hook_can_answer_an_error() {
    let mut hooks = Hooks::default();
    hooks.on_response::<Other>(async |_, _| Err(ErrorForbidden("refused by a plugin")));
    let service = service(hooks).await;

    let response = call_service(&service, post("/other", "item")).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn test_a_reply_without_envelope_is_serialized_as_is() {
    let service = service(Hooks::default()).await;
    let response = call_service(&service, post("/api/auth/irc", "item")).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = read_body_json(response).await;
    assert_eq!(body, json!({ "name": "item" }));

    let service = init_service(App::new().route(
        "/",
        web::get().to(|| async { Reply::<_, 200>("without the middleware") }),
    ))
    .await;
    let response = call_service(&service, TestRequest::get().uri("/").to_request()).await;
    let body: Value = read_body_json(response).await;
    assert_eq!(body, "without the middleware");
}

struct SuffixPlugin;

impl ApiPlugin for SuffixPlugin {
    type Config = Suffix;

    fn on_load(config: Suffix, hooks: &mut Hooks) {
        hooks.on_body::<create_torrent::Route>(async move |torrent, _| {
            torrent.release_name.push_str(&config.suffix);
            Ok(())
        });
    }
}

struct UnknownRoutesPlugin;

impl ApiPlugin for UnknownRoutesPlugin {
    type Config = serde::de::IgnoredAny;

    fn on_load(_config: Self::Config, hooks: &mut Hooks) {
        hooks.on_query::<Unknown>(async |_, _| Ok(()));
    }
}

fn plugin_loader(configurations: &str) -> PluginLoader {
    PluginLoader::new(yaml_serde::from_str(configurations).unwrap())
}

#[test]
fn test_a_plugin_is_loaded_with_its_configuration() {
    let mut loader = plugin_loader("suffix: { suffix: '!' }");
    loader.load::<SuffixPlugin>("suffix");
    loader.finish(&ApiDoc::openapi());
}

#[test]
#[should_panic(expected = "invalid configuration in plugins.suffix: missing field `suffix`")]
fn test_an_invalid_plugin_configuration_is_refused() {
    plugin_loader("{}").load::<SuffixPlugin>("suffix");
}

#[test]
#[should_panic(expected = "not compiled in this binary, see PLUGINS.md: suffix")]
fn test_a_configured_plugin_missing_from_the_binary_is_refused() {
    plugin_loader("suffix: { suffix: '!' }").finish(&ApiDoc::openapi());
}

#[test]
#[should_panic(expected = "routes that do not exist: PATCH /api/torrents")]
fn test_a_hook_on_an_unknown_route_is_refused() {
    let mut loader = plugin_loader("{}");
    loader.load::<UnknownRoutesPlugin>("unknown");
    loader.finish(&ApiDoc::openapi());
}

/// Hooks are checked against the OpenAPI document, but looked up by the pattern of the router.
#[actix_web::test]
async fn test_documented_paths_are_the_patterns_of_the_router() {
    async fn answer_pattern(
        request: ServiceRequest,
        _next: Next<BoxBody>,
    ) -> Result<ServiceResponse<BoxBody>, Error> {
        let pattern = request.match_pattern().unwrap_or_default();
        Ok(request.into_response(HttpResponse::Ok().body(pattern)))
    }
    let service = init_service(App::new().wrap(from_fn(answer_pattern)).configure(init)).await;

    for path in ApiDoc::openapi().paths.paths.into_keys() {
        let uri = path.replace(['{', '}'], "");
        let response = call_service(&service, TestRequest::get().uri(&uri).to_request()).await;
        assert_eq!(read_body(response).await, path);
    }
}

#[actix_web::test]
async fn test_query_hooks_run_on_lists() {
    let mut hooks = Hooks::default();
    hooks.on_query::<TagsRoute>(async |query, _| {
        query.tags.push(String::from("hooked"));
        Ok(())
    });
    let service = service(hooks).await;

    let request = TestRequest::get().uri("/tags?tags[0]=rock").to_request();
    let body: Value = read_body_json(call_service(&service, request).await).await;
    assert_eq!(body["data"], json!(["rock", "hooked"]));
}
