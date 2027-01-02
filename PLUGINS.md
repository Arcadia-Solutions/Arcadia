# Plugins

Plugins let a site extend Arcadia without touching its source. They are Rust crates compiled into Arcadia at build time: there is no runtime loading, no network hop and no stable ABI to maintain. Nothing about a given plugin ever lives in this repository.

Only the API and the three hooks of [Request and response hooks](#request-and-response-hooks) are implemented. What is under [Planned](#planned) is the direction, not something to build on yet.

## Building with plugins

A site lists its plugins in `plugins.toml`, at the root of the repository, in the order they run:

```toml
[plugins]
my-plugin = { git = "ssh://git@example.com/my-plugin.git", tag = "v0.1.0" } # or a rev, or a branch
other-plugin = { path = "../other-plugin" }
```

then builds the API with `scripts/build_with_plugins.py` (it needs Python 3.11), which passes its arguments to cargo:

```sh
scripts/build_with_plugins.py                 # build --release, in target/with-plugins/target/release/arcadia-api
scripts/build_with_plugins.py run             # build and run in debug
scripts/build_with_plugins.py run -- openapi
```

- The script generates a small crate in `target/with-plugins`, whose binary calls `arcadia_api::server::run` and loads the plugins. The tracked files and `Cargo.lock` are never modified.
- `plugins.toml` is git ignored, and so is `plugins.lock`, where the script keeps the resolved versions so that the builds are reproducible. It starts again from the versions of Arcadia each time `Cargo.lock` changes.
- The Docker image is still built without plugins.

Each plugin reads its own section of `config.yml`, under the name it has in `plugins.toml`:

```yaml
plugins:
  my-plugin:
    some_key: some value
```

The API refuses to start when this configuration is invalid, or when it configures a plugin that is not part of the binary: a site never runs without the restrictions of its plugins because the wrong binary was deployed.

## Writing a plugin

A plugin is a library crate with a `Plugin` type at its root, which registers its hooks:

```rust
use arcadia_api::plugins::{ApiPlugin, Hooks};

#[derive(serde::Deserialize)]
pub struct Config {
    some_key: String,
}

pub struct Plugin;

impl ApiPlugin for Plugin {
    type Config = Config;

    fn on_load(config: Config, hooks: &mut Hooks) {
        // hooks.on_body(...), hooks.on_query(...), hooks.on_response(...)
    }
}
```

Its dependencies on Arcadia are paths to a sibling directory named `arcadia`. This is what the script sets up, wherever the plugin really is, and what makes the plugin compile on its own when it is cloned next to Arcadia:

```toml
[dependencies]
actix-web = { version = "4", default-features = false }
arcadia-api = { path = "../arcadia/backend/api" }
arcadia-storage = { path = "../arcadia/backend/storage" }

# only used when the plugin is compiled on its own
[patch.crates-io]
bip_metainfo = { path = "../arcadia/backend/api/vendored/bip_metainfo" }
```

| Registration | Behavior |
|---|---|
| `hooks.on_body::<T>(method, pattern, fn)` | Runs on the deserialized body `T` of a route, JSON or multipart, before its handler |
| `hooks.on_query::<T>(method, pattern, fn)` | Runs on the deserialized query string `T` of a route, before its handler |
| `hooks.on_response::<T>(method, pattern, fn)` | Runs on the data `T` returned by a route, before it is serialized |

Plugins run in the order of `plugins.toml`, and the hooks of one route run in their registration order.

### Request and response hooks

Hooks are attached to routes, but work on values Arcadia already has in memory: the request body after the handler's extractor deserialized it, and the response data before it gets serialized. A plugin never parses or serializes anything itself, and a response is serialized once, envelope included.

```rust
hooks.on_body::<UploadedTorrent>(Method::POST, "/api/torrents", async |torrent, req| {
    // modify `torrent` in place, or refuse the request without reaching the handler
    if torrent.description.is_none() {
        return Err(ErrorBadRequest("a description is required"));
    }
    Ok(())
});

hooks.on_response::<TitleGroupAndAssociatedData>(Method::GET, "/api/title-groups", async |data, req| {
    data.title_group.name.push_str(" (checked)");
    Ok(())
});
```

- The route is matched on the method and the route pattern as declared in Arcadia (`/api/torrents/{id}`, not `/api/torrents/42`), so a hook costs nothing on the routes it did not claim.
- At startup, every hooked method and pattern is checked against the OpenAPI document (so the undocumented `/api/oauth` routes can't be hooked): a route that was renamed or removed upstream stops the binary instead of silently never matching.
- `T` is the type the route's handler deserializes or returns. A hook registered with another type makes its route answer a 500 and logs an error, so that a hook refusing requests never lets them through silently.
- Returning `Err(error)` answers with that error: from a body or query hook the handler is never reached, from a response hook the handler's data is dropped.
- Body hooks run on `arcadia_api::extractors::{Json, MultipartForm}`, query hooks on `arcadia_api::extractors::{Query, QsQuery}`, response hooks on `arcadia_api::reply::Reply`. Handlers use these instead of `actix_web`'s `Json` and `Query`, `actix_multipart`'s `MultipartForm`, `serde_qs`'s `QsQuery` and `HttpResponse::Ok().json(...)`.
- The user is available through `req.extensions().get::<Authdata>()`, the application state, with the database pool and the configuration, through `req.app_data::<Data<Arcadia>>()`.

## Limits

- Plugins are trusted code running in-process: a panic or a blocking call affects the whole binary.
- Body and query hooks only see handlers using the extractors above.
- Response hooks only see handlers answering through `Reply`, on the routes with the side effects envelope: not `/api/oauth` nor `/api/auth/irc`. A handler answering another way (files, streams, empty bodies) can not be hooked.
- Upstream changes to internal types break plugins at compile time: rebuild and fix on each upgrade. A route switching to another type is only noticed at runtime, by the 500 of its hooks.

## Planned

Nothing below exists yet.

| Registration | Binary | Behavior |
|---|---|---|
| `wrap::<path::to::function::Hook>(fn)` | Both | Wraps a function marked `#[hook]`: handlers, services, storage methods, periodic tasks |
| `intercept(method, pattern, fn)` | Both | Raw middleware on the matching routes, for headers, non JSON bodies and streaming |
| `routes(\|cfg\| ...)` | API | Adds endpoints |
| `openapi(doc)` | API | Merges the plugin's endpoints into the OpenAPI document, so they are part of the generated client |
| `job(schedule, fn)` | Both | Adds a periodic task to the binary's scheduler, at an interval or on a cron expression |
| `on_reload(fn)` | Tracker | Called after the tracker reloads its state from the database |

The tracker gets its own `arcadia_tracker::plugins::TrackerPlugin` trait, and a plugin crate can implement both.

### Function hooks

For what doesn't go through a request (periodic tasks, emails, notifications) or happens in the middle of a handler, upstream marks functions with `#[hook]`. The attribute generates a `Hook` type next to the function, carrying its arguments and its output, and runs the plugins' wrappers around its body:

```rust
hooks.wrap::<notification_service::notify_users::Hook>(|args, next| {
    Box::pin(async move {
        // inspect or modify the arguments, call `next` or not, inspect or modify the output
        next.call(args).await
    })
});
```

- The hook is typed: a plugin wrapping a function that changed or disappeared upstream fails to compile.
- An unwrapped function costs one load of a static set at startup.

### State and storage

- A plugin keeping tables creates them in its own schema with its own migrations, so it never interferes with Arcadia's migration history.
- In-memory state in the tracker must be rebuilt in `on_reload`, since a reload replaces the tracker's maps.
- In the tracker, hooks sit on the announce hot path: they should do in-memory work only.

### Frontend

A plugin can ship a `frontend/` folder. The same build step generates `frontend/src/plugins/index.ts` (a tracked stub exporting an empty list) and `main.ts` calls `install(ctx)` on each plugin before mounting the app. The context exposes:

- `addRoute` / `replaceRoute`: new pages, or replacing an existing one
- `component`: global components
- `api.interceptors`: request and response interceptors on the API client
- `i18n`: additional translations
- `slot(routeName, 'before' | 'after' | 'replace', component)`: every page is rendered through a wrapper exposing these slots, so nothing is declared upstream page by page

The plugins' endpoints are part of the generated API client, through `openapi`.
