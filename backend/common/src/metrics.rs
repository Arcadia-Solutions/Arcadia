use opentelemetry::KeyValue;
use opentelemetry::metrics::{Counter, Histogram};
use std::sync::OnceLock;

static INSTRUMENTS: OnceLock<Instruments> = OnceLock::new();

#[derive(Debug)]
pub struct Instruments {
    pub errors: Counter<u64>,
    pub public_ratings_rows: Histogram<u64>,
}

pub fn register(service_name: &str) {
    let scope = opentelemetry::InstrumentationScope::builder(service_name.to_string()).build();
    let meter = opentelemetry::global::meter_with_scope(scope);

    let instruments = Instruments {
        errors: meter
            .u64_counter("http.errors")
            .with_description("Total number of HTTP error responses")
            .build(),
        public_ratings_rows: meter
            .u64_histogram("public_ratings_fetch.rows")
            .with_description(
                "Number of public ratings handled by a run of the periodic fetch, by outcome",
            )
            .build(),
    };

    let _ = INSTRUMENTS.set(instruments);
}

pub fn record_error(error_variant: &str, status_code: u16) {
    if let Some(instruments) = INSTRUMENTS.get() {
        instruments.errors.add(
            1,
            &[
                KeyValue::new("error", error_variant.to_string()),
                KeyValue::new("status_code", i64::from(status_code)),
            ],
        );
    }
}

/// Records how many ratings a run of the `public_ratings_fetch` periodic task handled, by outcome.
pub fn record_public_ratings_rows(rows_by_outcome: &[(&'static str, u64)]) {
    if let Some(instruments) = INSTRUMENTS.get() {
        for (outcome, rows) in rows_by_outcome {
            instruments
                .public_ratings_rows
                .record(*rows, &[KeyValue::new("outcome", *outcome)]);
        }
    }
}
