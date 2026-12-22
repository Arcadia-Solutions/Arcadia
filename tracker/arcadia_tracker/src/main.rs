use actix_web::{
    App, HttpServer,
    web::{self, Data},
};
use arcadia_tracker::{
    Tracker, api_doc::ApiDoc, config::Config, handlers::health::health_check,
    middleware::RootSpanBuilderWithoutTarget, routes::init, scheduler,
};
use tracing_actix_web::TracingLogger;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

/// Name reported to the telemetry collector for this service.
const OTEL_SERVICE_NAME: &str = "arcadia-tracker";

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let config = Config::load();

    arcadia_shared::telemetry::init_telemetry(
        &config.telemetry,
        &config.tracker.log_level,
        OTEL_SERVICE_NAME,
    );

    if config.api.demo_mode {
        log::info!("api.demo_mode is enabled, the tracker does not run in demo mode");
        return Ok(());
    }

    let telemetry_enabled = config.telemetry.otlp_endpoint.is_some();
    let server_url = format!("{}:{}", config.tracker.host, config.tracker.port);
    log::info!(
        "{OTEL_SERVICE_NAME} {} running at http://{server_url}",
        env!("CARGO_PKG_VERSION")
    );

    let arc = Data::new(Tracker::new(config).await);

    if telemetry_enabled {
        arcadia_tracker::metrics::register(&arc, OTEL_SERVICE_NAME);
    } else {
        log::info!("telemetry.otlp_endpoint is not set, skipping metrics registration");
    }

    // Starts scheduler to automate flushing updates
    // to database and inactive peer removal.
    let (stop_scheduler, stop) = tokio::sync::oneshot::channel();
    let scheduler_handle = tokio::spawn({
        let arc = arc.clone();

        async move {
            scheduler::handle(&arc, stop).await;
        }
    });

    let arc2 = arc.clone();
    let server = HttpServer::new(move || {
        App::new()
            .app_data(arc2.clone())
            // outside the traced scope so the health check polling doesn't create a span each time,
            // and before the legacy `{passkey}` scope, which would match it otherwise
            .route("/health", web::get().to(health_check))
            .service(
                web::scope("")
                    .wrap(TracingLogger::<RootSpanBuilderWithoutTarget>::new())
                    // before the `/announce/{passkey}` and legacy `{passkey}` routes of `init`, which would match it otherwise
                    .service(
                        SwaggerUi::new("/announce/swagger-ui/{_:.*}")
                            .url("/announce/openapi.json", ApiDoc::openapi()),
                    )
                    .configure(init),
            )
    })
    .bind(server_url)?
    .run();

    server.await?;

    // Flush all remaining updates before shutting down.
    let max_flushes = 1000;
    let mut flushes = 0;

    // Not aborted: the updates that a running flush took out of the queues would be lost
    let _ = stop_scheduler.send(());
    if let Err(error) = scheduler_handle.await {
        log::error!("The scheduler did not stop properly: {error}");
    }

    while flushes < max_flushes
        && (!arc.peer_updates.lock().is_empty()
            || !arc.torrent_updates.lock().is_empty()
            || !arc.user_updates.lock().is_empty()
            || !arc.announce_error_updates.lock().is_empty())
    {
        scheduler::flush(&arc).await;
        flushes += 1;
    }

    if flushes == max_flushes {
        log::error!("Graceful shutdown failed");
    } else {
        log::info!("Graceful shutdown succeeded");
    }

    // Blocking flush, kept off the runtime workers that drive the gRPC exporters
    let _ = tokio::task::spawn_blocking(arcadia_shared::telemetry::shutdown_telemetry).await;

    Ok(())
}
