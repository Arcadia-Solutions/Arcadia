use actix_cors::Cors;
use actix_web::{
    App, HttpServer,
    web::{self, Data},
};
use arcadia_api::handlers::health::health_check;
use arcadia_api::routes::init;
use arcadia_api::services::demo_service::{DEMO_FIXTURES, DEMO_RESET_SCHEDULE, reset_demo};
use arcadia_api::services::public_rating_service::run_public_ratings_periodic_task;
use arcadia_api::{Arcadia, api_doc::ApiDoc, config::Config};
use arcadia_periodic_tasks::periodic_tasks::scheduler::{
    cron_job, repeated_job, run_periodic_tasks,
};
use arcadia_storage::connection_pool::ConnectionPool;
use arcadia_storage::redis::{RedisPool, RedisPoolInterface};
use std::io::Write;
use std::sync::Arc;
use tracing_actix_web::TracingLogger;
use utoipa::OpenApi;
use utoipa_swagger_ui::{Config as SwaggerConfig, SwaggerUi, Url};

/// Name reported to the telemetry collector for this service.
const OTEL_SERVICE_NAME: &str = "arcadia-api";

#[tokio::main]
#[expect(
    clippy::expect_used,
    reason = "startup can not go on without it, aborting surfaces the misconfiguration right away"
)]
async fn main() -> std::io::Result<()> {
    // `arcadia-api openapi` prints the spec without needing a config or database,
    // so CI can check the generated frontend client against it.
    if std::env::args().nth(1).as_deref() == Some("openapi") {
        writeln!(std::io::stdout(), "{}", ApiDoc::openapi().to_pretty_json()?)?;
        return Ok(());
    }
    let config = Config::load();

    arcadia_shared::telemetry::init_telemetry(
        &config.telemetry,
        &config.api.log_level,
        OTEL_SERVICE_NAME,
    );

    if config.telemetry.otlp_endpoint.is_some() {
        arcadia_common::metrics::register(OTEL_SERVICE_NAME);
    } else {
        log::info!("telemetry.otlp_endpoint is not set, skipping metrics registration");
    }

    let server_url = format!("{}:{}", config.api.host, config.api.port);

    if config.api.tmdb_api_key.is_none() {
        log::warn!("api.tmdb_api_key is not set. TMDB data fetching won't be available");
    }

    if config.api.demo_mode {
        log::info!(
            "Demo mode enabled, the database is reset to the fixtures on startup and every day at midnight UTC"
        );
    }

    if config.emails_enabled() {
        log::info!("Email service configured and enabled");
    } else {
        log::info!("Email service not configured - emails will be skipped");
    }

    if config.ergo.is_enabled() {
        log::info!("Ergo IRC integration configured and enabled");
    } else {
        log::info!(
            "Ergo IRC integration not configured - IRC account provisioning will be skipped"
        );
    }

    let tracker_config = arcadia_storage::connection_pool::TrackerConfig {
        url_internal: config.tracker.url_internal.clone(),
        api_key: config.tracker.api_key.clone(),
    };

    if config.api.http_proxy.is_some() {
        log::info!(
            "api.http_proxy configured, outgoing requests to external services will be proxied"
        );
    }

    let internal_http_client = arcadia_api::build_no_proxy_http_client();
    let pool = Arc::new(
        ConnectionPool::try_new(&config.database, tracker_config, internal_http_client)
            .await
            .expect("db connection"),
    );

    pool.run_migrations()
        .await
        .expect("failed to apply the database migrations");

    let redis_pool = Arc::new(RedisPool::new(
        &config.redis.host,
        &config.redis.password,
        config.redis.port,
    ));
    // Opening a connection authenticates, so wrong host or credentials fail here instead of at first request
    redis_pool
        .connection()
        .await
        .expect("failed to connect to redis, check the redis configuration");

    // Load settings from database on startup
    let settings = pool
        .get_arcadia_settings()
        .await
        .expect("failed to load arcadia settings from database");

    let arc = Data::new(
        Arcadia::new(Arc::clone(&pool), Arc::clone(&redis_pool), config, settings)
            .await
            .expect("failed to load the token invalidations from the database"),
    );

    // Before the periodic tasks start, so that none of them runs while the database is being reset
    let demo_fixtures = arc.api.demo_mode.then(|| {
        DEMO_FIXTURES.expect(
            "api.demo_mode is enabled but the API was built without it, rebuild it to embed the fixtures",
        )
    });
    if let Some(fixtures) = demo_fixtures {
        reset_demo(&arc, fixtures)
            .await
            .expect("Failed to reset the demo database to the fixtures");
    }

    // Initialize and start periodic tasks before starting the web server
    // This ensures that if periodic tasks fail to initialize (e.g., an invalid bonus formula),
    // the entire application fails to start
    let scheduler = run_periodic_tasks(
        Arc::clone(&pool),
        Arc::clone(&arc.auth.token_invalidations),
        arc.periodic_tasks.clone(),
    )
    .await
    .expect("Failed to initialize periodic tasks");

    // registered here as asking the providers needs the HTTP clients and the plugins of `Arcadia`
    let ratings_arc = arc.clone();
    scheduler
        .add(
            repeated_job(
                &pool,
                arc.periodic_tasks.public_ratings_fetch_seconds,
                "public_ratings_fetch",
                move |_pool| {
                    let arc = ratings_arc.clone();
                    async move { run_public_ratings_periodic_task(&arc).await }
                },
            )
            .expect("Failed to create the public ratings fetch task"),
        )
        .await
        .expect("Failed to schedule the public ratings fetch task");

    if let Some(fixtures) = demo_fixtures {
        let demo_arc = arc.clone();
        scheduler
            .add(
                cron_job(DEMO_RESET_SCHEDULE, "demo_reset", move || {
                    let arc = demo_arc.clone();
                    async move { reset_demo(&arc, fixtures).await }
                })
                .expect("Failed to create the demo reset task"),
            )
            .await
            .expect("Failed to schedule the demo reset task");
    }

    if let Some(rate_limit_policy) = arc.rate_limit_policy.clone() {
        let endpoint_paths: Vec<String> = ApiDoc::openapi().paths.paths.into_keys().collect();

        for path_prefix in rate_limit_policy.rules_matching_no_endpoint(&endpoint_paths) {
            log::warn!(
                "the rate limit rule '{path_prefix}' matches no endpoint of the API, so it \
                 can never apply"
            );
        }

        log::info!("Rate limiting enabled");
        rate_limit_policy.spawn_sweeper();
    } else {
        log::info!("Rate limiting not configured - no request is rate limited");
    }

    log::info!(
        "{OTEL_SERVICE_NAME} {} running at http://{server_url}",
        env!("CARGO_PKG_VERSION")
    );

    let server = HttpServer::new(move || {
        let cors = Cors::permissive();
        App::new()
            .wrap(cors)
            .app_data(arc.clone())
            // outside the traced scope so the health check polling doesn't create a span each time
            .route("/health", web::get().to(health_check::<RedisPool>))
            .service(
                web::scope("")
                    .wrap(TracingLogger::default())
                    // public, and registered before the /api scope so its JWT authentication doesn't apply.
                    // The tracker's spec is reached through the reverse proxy, see frontend/Caddyfile
                    .service(
                        SwaggerUi::new("/api/swagger-ui/{_:.*}")
                            .url("/api/openapi.json", ApiDoc::openapi())
                            .config(SwaggerConfig::new([
                                Url::new("backend", "/api/openapi.json"),
                                Url::new("tracker", "/announce/openapi.json"),
                            ])),
                    )
                    .configure(init::<RedisPool>),
            )
    })
    .bind(server_url)?
    .run();

    let result = server.await;
    // Blocking flush, kept off the runtime workers that drive the gRPC exporters
    let _ = tokio::task::spawn_blocking(arcadia_shared::telemetry::shutdown_telemetry).await;
    result
}
