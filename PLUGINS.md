# Plugins

Plugins let a site extend Arcadia without touching its source. They are Rust crates (plus an optional frontend part) compiled into Arcadia at build time: there is no runtime loading, no network hop and no stable ABI to maintain. Nothing about a given plugin ever lives in this repository.

## Concept

- Each binary defines its plugin trait in its own library: `arcadia_api::plugins::ApiPlugin` and `arcadia_tracker::plugins::TrackerPlugin`. A plugin crate depends on the libraries it extends and implements one trait or both.
- Each binary (`main.rs`, never the library) depends on a generated stub crate whose `plugins()` returns an empty list upstream. Only the binary can depend on it: plugins depend on the library, so a library depending on the stub would be a dependency cycle.
- A site lists its plugins in a gitignored `plugins.toml`, in the order they run. The build step copies the source tree, generates the stubs from that file and builds. The tracked tree and `Cargo.lock` are never modified; the resolved versions of the plugin build are kept in a gitignored `plugins.lock` next to `plugins.toml`, so that builds are reproducible.

```toml
# plugins.toml
[plugins]
my-plugin = { git = "ssh://git@example.com/my-plugin.git", tag = "v0.1.0" }
other-plugin = { path = "../plugins/other-plugin" }
```

## Plugin API

A plugin implements a single method per binary and registers everything through a context:

```rust
pub trait ApiPlugin: Send + Sync + 'static {
    /// Its section of the `plugins:` key of `config.yml`, checked when the binary starts
    type Config: DeserializeOwned;

    fn on_load(&self, config: Self::Config, ctx: &mut ApiPluginContext);
}
```

| Registration | Binary | Behavior |
|---|---|---|
| `ctx.on_body::<T>(method, pattern, fn)` | API | Runs on the deserialized body `T` of a route, JSON or multipart, before its handler |
| `ctx.on_query::<T>(method, pattern, fn)` | API | Runs on the deserialized query string `T` of a route, before its handler |
| `ctx.on_response::<T>(method, pattern, fn)` | API | Runs on the data `T` returned by a route, before it is serialized |
| `ctx.wrap::<path::to::function::Hook>(fn)` | Both | Wraps a function marked `#[hook]`: handlers, services, storage methods, periodic tasks |
| `ctx.intercept(method, pattern, fn)` | Both | Raw middleware on the matching routes, for headers, non JSON bodies and streaming |
| `ctx.routes(\|cfg\| ...)` | API | Adds endpoints |
| `ctx.openapi(doc)` | API | Merges the plugin's endpoints into the OpenAPI document, so they are part of the generated client |
| `ctx.job(schedule, fn)` | Both | Adds a periodic task to the binary's scheduler |
| `ctx.on_reload(fn)` | Tracker | Called after the tracker reloads its state from the database |

`schedule` is either an interval or a cron expression, like the built-in periodic tasks.

Plugins run in the order of `plugins.toml`, and the hooks of one route run in their registration order.

### Request and response hooks

Hooks are attached to routes, but work on values Arcadia already has in memory: the request body after the handler's extractor deserialized it, and the response data before it gets serialized. A plugin never parses or serializes anything itself, and a response is serialized once, envelope included.

```rust
ctx.on_body::<UploadedTorrent>(Method::POST, "/api/torrents", async |torrent, req| {
    // modify `torrent` in place, or refuse the request without reaching the handler
    if torrent.description.is_none() {
        return Err(ErrorBadRequest("a description is required"));
    }
    Ok(())
});

ctx.on_response::<TitleGroupAndAssociatedData>(Method::GET, "/api/title-groups", async |data, req| {
    data.title_group.name.push_str(" (checked)");
    Ok(())
});
```

- The route is matched on the method and the route pattern as declared in Arcadia (`/api/torrents/{id}`, not `/api/torrents/42`), so a hook costs nothing on the routes it did not claim.
- At startup, every hooked method and pattern is checked against the OpenAPI document (so the undocumented `/api/oauth` routes can't be hooked): a route that was renamed or removed upstream stops the binary instead of silently never matching.
- `T` is the type the route's handler deserializes or returns. A hook registered with another type makes its route answer a 500 and logs an error, so that a hook refusing requests never lets them through silently.
- Returning `Err(error)` answers with that error: from a body or query hook the handler is never reached, from a response hook the handler's data is dropped.
- Body hooks run on `arcadia_api::extractors::{Json, MultipartForm}`, query hooks on `arcadia_api::extractors::Query`, response hooks on `arcadia_api::reply::Reply`. Handlers use these instead of actix's `Json`, `MultipartForm`, `Query` and `HttpResponse::Ok().json(...)`.
- The user is available through `req.extensions().get::<Authdata>()`, the application state through `req.app_data::<Data<Arcadia>>()`.

### Function hooks

For what doesn't go through a request (periodic tasks, emails, notifications) or happens in the middle of a handler, upstream marks functions with `#[hook]`. The attribute generates a `Hook` type next to the function, carrying its arguments and its output, and runs the plugins' wrappers around its body:

```rust
ctx.wrap::<notification_service::notify_users::Hook>(|args, next| {
    Box::pin(async move {
        // inspect or modify the arguments, call `next` or not, inspect or modify the output
        next.call(args).await
    })
});
```

- The hook is typed: a plugin wrapping a function that changed or disappeared upstream fails to compile.
- An unwrapped function costs one load of a static set at startup.

### State and storage

- Plugins get the full application state: database pool and configuration.
- A plugin keeping tables creates them in its own schema with its own migrations, so it never interferes with Arcadia's migration history.
- In-memory state in the tracker must be rebuilt in `on_reload`, since a reload replaces the tracker's maps.
- In the tracker, hooks sit on the announce hot path: they should do in-memory work only.

## Frontend

A plugin can ship a `frontend/` folder. The same build step generates `frontend/src/plugins/index.ts` (a tracked stub exporting an empty list) and `main.ts` calls `install(ctx)` on each plugin before mounting the app. The context exposes:

- `addRoute` / `replaceRoute`: new pages, or replacing an existing one
- `component`: global components
- `api.interceptors`: request and response interceptors on the API client
- `i18n`: additional translations
- `slot(routeName, 'before' | 'after' | 'replace', component)`: every page is rendered through a wrapper exposing these slots, so nothing is declared upstream page by page

The plugins' endpoints are part of the generated API client, through `ctx.openapi`.

## Limits

- Plugins are trusted code running in-process: a panic or a blocking call affects the whole binary.
- Body and query hooks only see handlers using the extractors above: the torrent search (`GET /api/search/torrents/lite`) and the top artists and title groups parse their query string themselves, so `on_query` never runs on them.
- Response hooks only see handlers answering through `Reply`, on the routes with the side effects envelope: not `/api/oauth` nor `/api/auth/irc`. A handler answering another way (files, streams, empty bodies) can only be reached with `intercept`.
- Upstream changes to internal types break plugins at compile time: rebuild and fix on each upgrade. A route switching to another type is only noticed at runtime, by the 500 of its hooks.
