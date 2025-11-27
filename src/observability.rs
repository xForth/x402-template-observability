use opentelemetry::global;
use opentelemetry_jaeger::new_agent_pipeline;
use prometheus::{Counter, Histogram, Registry, Encoder, TextEncoder};
use std::sync::Arc;
use tracing_opentelemetry::OpenTelemetryLayer;
use tracing_subscriber::layer::SubscriberExt;

pub fn init_jaeger(service_name: &str) -> Result<opentelemetry::sdk::trace::Tracer, Box<dyn std::error::Error>> {
    let tracer = new_agent_pipeline()
        .install_simple()?;

    let telemetry_layer = OpenTelemetryLayer::new(tracer.clone());

    Ok(tracer)
}

pub fn setup_prometheus() -> Result<(Arc<Registry>, Arc<Counter>, Arc<Histogram>), Box<dyn std::error::Error>> {
    let registry = Arc::new(Registry::new());

    let request_count = Arc::new(
        Counter::new("requests_total", "Total number of HTTP requests")
            .map_err(|e| format!("Failed to create counter: {}", e))?
    );
    registry.register(request_count.clone() as Arc<dyn prometheus::core::Collector>)
        .map_err(|e| format!("Failed to register counter: {}", e).into())?;

    let request_duration = Arc::new(
        Histogram::new("request_duration_seconds", "HTTP request duration in seconds")
            .map_err(|e| format!("Failed to create histogram: {}", e))?
    );
    registry.register(request_duration.clone() as Arc<dyn prometheus::core::Collector>)
        .map_err(|e| format!("Failed to register histogram: {}", e).into())?;

    Ok((registry, request_count, request_duration))
}
