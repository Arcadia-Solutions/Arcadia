use actix_web::{HttpRequest, error::ErrorInternalServerError, http::Method, web::Data};
use futures::future::LocalBoxFuture;
use std::{any::Any, collections::HashMap, sync::Arc};
use utoipa::openapi::{HttpMethod, OpenApi};

/// What a hook returns: `Err` answers the request with that error instead.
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

impl Hooks {
    /// Runs `hook` on the deserialized body `T` of the route, JSON or multipart, before its handler.
    pub fn on_body<T: 'static>(
        &mut self,
        method: Method,
        pattern: &str,
        hook: impl AsyncFn(&mut T, &HttpRequest) -> HookResult + Send + Sync + 'static,
    ) {
        register(&mut self.bodies, method, pattern, hook);
    }

    /// Runs `hook` on the deserialized query string `T` of the route, before its handler.
    pub fn on_query<T: 'static>(
        &mut self,
        method: Method,
        pattern: &str,
        hook: impl AsyncFn(&mut T, &HttpRequest) -> HookResult + Send + Sync + 'static,
    ) {
        register(&mut self.queries, method, pattern, hook);
    }

    /// Runs `hook` on the data `T` returned by the route, before it is serialized.
    pub fn on_response<T: 'static>(
        &mut self,
        method: Method,
        pattern: &str,
        hook: impl AsyncFn(&mut T, &HttpRequest) -> HookResult + Send + Sync + 'static,
    ) {
        register(&mut self.responses, method, pattern, hook);
    }

    /// The hooked routes that are not in `openapi`, whose hooks would never run.
    pub fn unknown_routes(&self, openapi: &OpenApi) -> Vec<String> {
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

/// A hook whose `T` is not the type of the route answers a 500: skipping it would let through the
/// requests it is there to refuse.
fn register<T: 'static>(
    hooks: &mut RouteHooks,
    method: Method,
    pattern: &str,
    hook: impl AsyncFn(&mut T, &HttpRequest) -> HookResult + Send + Sync + 'static,
) {
    let hook = Arc::new(hook);
    hooks
        .entry((method, pattern.to_owned()))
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
