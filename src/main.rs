use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use opentelemetry::global;
use prometheus::{Counter, Histogram, Registry};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::trace::TraceLayer;
use tracing::{debug, error, info, warn};
use tracing_subscriber::prelude::*;
use uuid::Uuid;

mod observability;
use observability::{init_jaeger, setup_prometheus};

#[derive(Clone)]
struct AppState {
    registry: Arc<Registry>,
    request_count: Arc<Counter>,
    request_duration: Arc<Histogram>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    init_tracing()?;

    info!("Starting {{ project_name }} microservice");

    dotenv::dotenv().ok();

    // Initialize OpenTelemetry with Jaeger
    {% if jaeger_enabled %}
    let _tracer = init_jaeger("{{ project_name }}")?;
    info!("Jaeger tracing initialized");
    {% endif %}

    // Initialize Prometheus metrics
    {% if prometheus_enabled %}
    let (registry, request_count, request_duration) = setup_prometheus()?;
    info!("Prometheus metrics initialized");
    {% else %}
    let registry = Arc::new(prometheus::Registry::new());
    let request_count = Arc::new(prometheus::Counter::new("requests_total", "Total requests")
        .unwrap());
    let request_duration = Arc::new(
        prometheus::Histogram::new("request_duration_seconds", "Request duration in seconds")
            .unwrap(),
    );
    {% endif %}

    let state = AppState {
        registry,
        request_count,
        request_duration,
    };

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "{{ port }}".to_string())
        .parse()
        .unwrap_or(3000);

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))
        .route("/metrics", get(metrics))
        .route("/api/process", post(process_request))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port))
        .await?;

    info!("Server listening on 0.0.0.0:{}", port);

    axum::serve(listener, app).await?;

    // Shutdown tracing
    global::shutdown_tracer_provider();

    Ok(())
}

fn init_tracing() -> Result<(), Box<dyn std::error::Error>> {
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    // Console layer
    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_writer(std::io::stdout)
        .with_filter(env_filter.clone());

    // File layer
    let file_appender = tracing_appender::rolling::daily("./logs", "app.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    let file_layer = tracing_subscriber::fmt::layer()
        .json()
        .with_writer(non_blocking)
        .with_filter(env_filter);

    tracing_subscriber::registry()
        .with(fmt_layer)
        .with(file_layer)
        .init();

    Ok(())
}

#[derive(Serialize, Deserialize, Debug)]
struct HealthResponse {
    status: String,
    service: String,
    version: String,
    timestamp: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct ReadinessResponse {
    ready: bool,
    checks: serde_json::Value,
}

#[derive(Serialize, Deserialize, Debug)]
struct ProcessRequest {
    #[serde(default)]
    data: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct ProcessResponse {
    id: String,
    status: String,
    data: String,
    timestamp: String,
}

async fn health_check() -> Json<HealthResponse> {
    debug!("Health check endpoint called");
    Json(HealthResponse {
        status: "healthy".to_string(),
        service: "{{ project_name }}".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: chrono::Utc::now().to_rfc3339(),
    })
}

async fn readiness_check(State(state): State<AppState>) -> impl IntoResponse {
    debug!("Readiness check endpoint called");

    // Perform simple checks
    let checks = json!({
        "metrics": "ok",
        "database": "ok",
        "cache": "ok"
    });

    let ready = true;

    if ready {
        (
            StatusCode::OK,
            Json(ReadinessResponse {
                ready: true,
                checks,
            }),
        )
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ReadinessResponse {
                ready: false,
                checks,
            }),
        )
    }
}

async fn metrics(State(state): State<AppState>) -> impl IntoResponse {
    {% if prometheus_enabled %}
    match prometheus::TextEncoder::new().encode(&state.registry.gather(), &mut Vec::new()) {
        Ok(encoder) => {
            let output = String::from_utf8_lossy(&encoder);
            (StatusCode::OK, output.to_string())
        }
        Err(e) => {
            error!("Failed to encode metrics: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to encode metrics".to_string(),
            )
        }
    }
    {% else %}
    (StatusCode::OK, "No metrics configured".to_string())
    {% endif %}
}

async fn process_request(
    State(state): State<AppState>,
    Json(req): Json<ProcessRequest>,
) -> impl IntoResponse {
    let request_id = Uuid::new_v4();
    let timer = state.request_duration.start_timer();

    info!(
        request_id = %request_id,
        data = %req.data,
        "Processing request"
    );

    state.request_count.inc();

    if req.data.is_empty() {
        warn!(request_id = %request_id, "Empty data in request");
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "data cannot be empty"})),
        );
    }

    let response = ProcessResponse {
        id: request_id.to_string(),
        status: "completed".to_string(),
        data: format!("Processed: {}", req.data),
        timestamp: chrono::Utc::now().to_rfc3339(),
    };

    debug!(request_id = %request_id, "Request completed successfully");

    timer.observe_duration();

    (StatusCode::OK, Json(response))
}
