# Plugins

Plugins let a site extend Arcadia without touching its source. They are Rust crates compiled into Arcadia at build time: there is no runtime loading, no network hop and no stable ABI to maintain. Nothing about a given plugin ever lives in this repository.

Only the API and the three hooks of [Request and response hooks](#request-and-response-hooks) are implemented. What is under [Planned](#planned) is the direction, not something to build on yet.

## Using plugins

The plugins are compiled by a small crate of yours, in the `plugins` directory at the root of the repository. It is git ignored, so it can be a git repository of its own. Start from the example:

```sh
cp -r plugins.example plugins
cp Cargo.lock plugins/
git clone ssh://git@example.com/my-plugin.git plugins/my-plugin
```

Add the plugin to `plugins/Cargo.toml`:

```toml
my-plugin = { path = "my-plugin" }
```

load it in `plugins/src/main.rs`:

```rust
loader.load::<my_plugin::Plugin>("my-plugin");
```

and configure it in `config.yml`, under the name it is loaded with:

```yaml
plugins:
  my-plugin:
    some_key: some value
```

The API refuses to start when this configuration is invalid, or when it configures a plugin that is not part of the binary: a site never runs without the restrictions of its plugins because the wrong binary was deployed.

Then build the API:

- **Docker**: `docker compose up -d --build`, as usual. The image contains the plugins as soon as the `plugins` directory exists. They have to be really in it, a symbolic link to another directory is not followed.
- **Bare-metal**: `SQLX_OFFLINE=true cargo run --release` in `plugins`, instead of at the root.

When upgrading Arcadia, run `cp Cargo.lock plugins/` again to use the same dependencies as the new version, and compare `plugins/Cargo.toml` with the one of `plugins.example`.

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

It inherits its dependencies on Arcadia from `plugins/Cargo.toml`, so it always uses the crates of the Arcadia it is compiled with:

```toml
[dependencies]
actix-web.workspace = true
arcadia-api.workspace = true
arcadia-common.workspace = true
arcadia-storage.workspace = true
serde.workspace = true
```

It is therefore developed from the `plugins` directory, for example with `cargo test -p my-plugin`.

| Registration | Behavior |
|---|---|
| `hooks.on_body::<T>(method, pattern, fn)` | Runs on the deserialized body `T` of a route, JSON or multipart, before its handler |
| `hooks.on_query::<T>(method, pattern, fn)` | Runs on the deserialized query string `T` of a route, before its handler |
| `hooks.on_response::<T>(method, pattern, fn)` | Runs on the data `T` returned by a route, before it is serialized |

Plugins run in the order they are loaded, and the hooks of one route run in their registration order.

### Request and response hooks

Hooks are attached to routes, but work on values Arcadia already has in memory: the request body after the handler's extractor deserialized it, and the response data before it gets serialized. A plugin never parses or serializes anything itself, and a response is serialized once, envelope included.

```rust
hooks.on_body::<UploadedTorrent>(Method::POST, "/api/torrents", async |torrent, req| {
    // modify `torrent` in place, or refuse the request without reaching the handler
    if torrent.description.is_none() {
        return Err(Error::RefusedByPlugin("a description is required".to_owned()).into());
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
- Returning `Err(error)` answers with that error: from a body or query hook the handler is never reached, from a response hook the handler's data is dropped, but what the handler did is not undone.
- Return an `arcadia_common::error::Error`, such as `RefusedByPlugin(reason)` which answers a 400: the frontend shows its message. It can't read the one of actix's errors (`ErrorBadRequest`...), and shows a generic message instead.
- Body and query hooks run before the permission checks of the handler. Authentication is already done.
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

A plugin can ship a `frontend/` folder. The build generates `frontend/src/plugins/index.ts` (a tracked stub exporting an empty list) and `main.ts` calls `install(ctx)` on each plugin before mounting the app. The context exposes:

- `addRoute` / `replaceRoute`: new pages, or replacing an existing one
- `component`: global components
- `api.interceptors`: request and response interceptors on the API client
- `i18n`: additional translations
- `slot(routeName, 'before' | 'after' | 'replace', component)`: every page is rendered through a wrapper exposing these slots, so nothing is declared upstream page by page

The plugins' endpoints are part of the generated API client, through `openapi`.
