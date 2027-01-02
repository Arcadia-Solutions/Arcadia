use actix_web::{HttpRequest, error::ErrorInternalServerError, http::Method, web::Data};
use futures::future::LocalBoxFuture;
use serde::de::DeserializeOwned;
use std::{
    any::Any,
    collections::{BTreeMap, HashMap},
    sync::Arc,
};
use utoipa::openapi::{HttpMethod, OpenApi};

/// A plugin of the API, implemented by the `Plugin` type at the root of its crate.
pub trait ApiPlugin {
    /// Its section in the `plugins` one of `config.yml`, an empty mapping when it has none.
    type Config: DeserializeOwned;

    /// Called once when the API starts, to register the hooks.
    fn on_load(config: Self::Config, hooks: &mut Hooks);
}

/// Loads the plugins compiled in the binary. Panics on any mistake, as the API must not start
/// without the restrictions that its plugins put in place.
pub struct PluginLoader {
    configurations: BTreeMap<String, yaml_serde::Value>,
    hooks: Hooks,
}

impl PluginLoader {
    pub fn new(configurations: BTreeMap<String, yaml_serde::Value>) -> Self {
        Self {
            configurations,
            hooks: Hooks::default(),
        }
    }

    pub fn load<Plugin: ApiPlugin>(&mut self, name: &str) {
        let configuration = self
            .configurations
            .remove(name)
            .unwrap_or_else(|| yaml_serde::Value::Mapping(yaml_serde::Mapping::new()));
        let configuration = yaml_serde::from_value(configuration)
            .unwrap_or_else(|error| panic!("invalid configuration in plugins.{name}: {error}"));
        Plugin::on_load(configuration, &mut self.hooks);
        log::info!("Plugin loaded: {name}");
    }

    pub fn finish(self, openapi: &OpenApi) -> Hooks {
        let missing_plugins: Vec<_> = self.configurations.into_keys().collect();
        assert!(
            missing_plugins.is_empty(),
            "plugins configured but not compiled in this binary, see PLUGINS.md: {}",
            missing_plugins.join(", ")
        );
        let unknown_routes = self.hooks.unknown_routes(openapi);
        assert!(
            unknown_routes.is_empty(),
            "plugins hook routes that do not exist: {}",
            unknown_routes.join(", ")
        );
        self.hooks
    }
}

/// What a hook returns: `Err` answers the request with that error instead. The frontend only shows
/// the message of an `arcadia_common::error::Error`, such as `RefusedByPlugin`.
pub type HookResult = actix_web::Result<()>;

type ErasedHook = Box<
    dyn for<'a> Fn(&'a mut dyn Any, &'a HttpRequest) -> LocalBoxFuture<'a, HookResult>
        + Send
        + Sync,
>;

type RouteHooks = HashMap<(Method, String), Vec<ErasedHook>>;

/// The hooks registered by plugins, keyed by method and route pattern.
/// Looked up through `Data<Hooks>`: when it's not in the app data, no hook runs.
#[derive(Default)]
pub struct Hooks {
    bodies: RouteHooks,
    queries: RouteHooks,
    responses: RouteHooks,
}

/// A route that plugins can hook. `api_path` generates one, named `Route`, next to every handler, and
/// implements the traits below on it for what the handler receives and answers.
pub trait Route {
    const METHOD: Method;
    /// As declared in the router, such as `/api/torrents/{id}`.
    const PATTERN: &'static str;
}

/// A route whose handler deserializes a body, JSON or multipart.
pub trait HasBody: Route {
    type Body: 'static;
}

/// A route whose handler deserializes a query string.
pub trait HasQuery: Route {
    type Query: 'static;
}

/// A route whose handler answers a `Reply`.
pub trait HasResponse: Route {
    type Response: 'static;
}

impl Hooks {
    /// Runs `hook` on the deserialized body of the route `R`, before its handler.
    pub fn on_body<R: HasBody>(
        &mut self,
        hook: impl AsyncFn(&mut R::Body, &HttpRequest) -> HookResult + Send + Sync + 'static,
    ) {
        register::<R, R::Body>(&mut self.bodies, hook);
    }

    /// Runs `hook` on the deserialized query string of the route `R`, before its handler.
    pub fn on_query<R: HasQuery>(
        &mut self,
        hook: impl AsyncFn(&mut R::Query, &HttpRequest) -> HookResult + Send + Sync + 'static,
    ) {
        register::<R, R::Query>(&mut self.queries, hook);
    }

    /// Runs `hook` on the data returned by the route `R`, before it is serialized.
    pub fn on_response<R: HasResponse>(
        &mut self,
        hook: impl AsyncFn(&mut R::Response, &HttpRequest) -> HookResult + Send + Sync + 'static,
    ) {
        register::<R, R::Response>(&mut self.responses, hook);
    }

    /// The hooked routes that are not in `openapi`, whose hooks would never run.
    fn unknown_routes(&self, openapi: &OpenApi) -> Vec<String> {
        [&self.bodies, &self.queries, &self.responses]
            .into_iter()
            .flat_map(HashMap::keys)
            .filter(|(method, pattern)| {
                documented_method(method)
                    .and_then(|method| openapi.paths.get_path_operation(pattern, method))
                    .is_none()
            })
            .map(|(method, pattern)| format!("{method} {pattern}"))
            .collect()
    }
}

fn documented_method(method: &Method) -> Option<HttpMethod> {
    match *method {
        Method::GET => Some(HttpMethod::Get),
        Method::POST => Some(HttpMethod::Post),
        Method::PUT => Some(HttpMethod::Put),
        Method::PATCH => Some(HttpMethod::Patch),
        Method::DELETE => Some(HttpMethod::Delete),
        _ => None,
    }
}

/// A hook whose `T` is not the type of the route, which only a `Route` written by hand can cause,
/// answers a 500: skipping it would let through the requests it is there to refuse.
fn register<R: Route, T: 'static>(
    hooks: &mut RouteHooks,
    hook: impl AsyncFn(&mut T, &HttpRequest) -> HookResult + Send + Sync + 'static,
) {
    let hook = Arc::new(hook);
    hooks
        .entry((R::METHOD, R::PATTERN.to_owned()))
        .or_default()
        .push(Box::new(move |value, request| {
            let hook = Arc::clone(&hook);
            Box::pin(async move {
                let Some(value) = value.downcast_mut::<T>() else {
                    log::error!(
                        "plugin hook on {} {} failed: the route doesn't handle a {}",
                        request.method(),
                        request.path(),
                        std::any::type_name::<T>()
                    );
                    return Err(ErrorInternalServerError("a plugin is misconfigured"));
                };
                hook(value, request).await
            })
        }));
}

pub(crate) async fn run_body_hooks(request: &HttpRequest, body: &mut dyn Any) -> HookResult {
    run(request, |hooks| &hooks.bodies, body).await
}

pub(crate) async fn run_query_hooks(request: &HttpRequest, query: &mut dyn Any) -> HookResult {
    run(request, |hooks| &hooks.queries, query).await
}

pub(crate) async fn run_response_hooks(request: &HttpRequest, data: &mut dyn Any) -> HookResult {
    run(request, |hooks| &hooks.responses, data).await
}

async fn run(
    request: &HttpRequest,
    kind: fn(&Hooks) -> &RouteHooks,
    value: &mut dyn Any,
) -> HookResult {
    let Some(hooks) = request.app_data::<Data<Hooks>>() else {
        return Ok(());
    };
    let hooks = kind(hooks);
    // skips building the route pattern on every request when no plugin hooks anything
    if hooks.is_empty() {
        return Ok(());
    }
    let Some(pattern) = request.match_pattern() else {
        return Ok(());
    };
    let Some(route_hooks) = hooks.get(&(request.method().clone(), pattern)) else {
        return Ok(());
    };
    for hook in route_hooks {
        hook(value, request).await?;
    }
    Ok(())
}
