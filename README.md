# {{ project_name }} - Observability-Focused Microservice

A production-ready Rust microservice template with comprehensive observability: **structured logging**, **distributed tracing** (Jaeger), and **metrics** (Prometheus).

## Features

- **Structured Logging**: JSON-formatted logs with request tracing
- **Distributed Tracing**: OpenTelemetry + Jaeger integration
- **Prometheus Metrics**: Request count, latency histograms, and custom metrics
- **Health Checks**: Liveness (`/health`) and readiness (`/ready`) endpoints
- **Metrics Endpoint**: Prometheus-compatible `/metrics` endpoint
- **Request IDs**: Automatic UUID correlation across logs and traces
- **Error Handling**: Comprehensive error tracking and reporting
- **Docker Ready**: Production-optimized multi-stage Dockerfile

## Prerequisites

- Rust 1.70+ ([Install](https://rustup.rs/))
- Cargo
- (Optional) Docker & Docker Compose for observability stack

## Quick Start

### Local Development

1. **Setup**:
   ```bash
   cp .env.example .env
   mkdir -p logs
   ```

2. **Run the service**:
   ```bash
   RUST_LOG=debug cargo run
   ```
   Server runs on `http://localhost:{{ port }}`

3. **Test endpoints**:
   ```bash
   # Health check
   curl http://localhost:{{ port }}/health

   # Readiness check
   curl http://localhost:{{ port }}/ready

   # Metrics (Prometheus format)
   curl http://localhost:{{ port }}/metrics

   # Process request
   curl -X POST http://localhost:{{ port }}/api/process \
     -H "Content-Type: application/json" \
     -d '{"data": "test"}'
   ```

### With Observability Stack

Start Jaeger and Prometheus with Docker Compose:

```bash
docker-compose up
```

Access:
- **Application**: http://localhost:{{ port }}
- **Jaeger UI**: http://localhost:6831
- **Prometheus**: http://localhost:9090

## API Endpoints

### Health Check (Liveness)
```bash
GET /health
```
Returns service health status. Use for Kubernetes liveness probes.

Response:
```json
{
  "status": "healthy",
  "service": "{{ project_name }}",
  "version": "0.1.0",
  "timestamp": "2024-01-15T10:30:00Z"
}
```

### Readiness Check
```bash
GET /ready
```
Returns service readiness. Use for Kubernetes readiness probes.

Response:
```json
{
  "ready": true,
  "checks": {
    "metrics": "ok",
    "database": "ok",
    "cache": "ok"
  }
}
```

### Metrics (Prometheus Format)
```bash
GET /metrics
```
Returns Prometheus-compatible metrics in text format.

### Process Request
```bash
POST /api/process
Content-Type: application/json

{
  "data": "your data here"
}
```

Response:
```json
{
  "id": "uuid",
  "status": "completed",
  "data": "Processed: your data here",
  "timestamp": "2024-01-15T10:30:00Z"
}
```

## Observability

### Structured Logging

All logs include:
- **Timestamp**: ISO 8601 format
- **Level**: trace, debug, info, warn, error
- **Request ID**: Unique identifier for request tracing
- **Message**: Human-readable event description
- **Context Fields**: request_id, data, status, etc.

Log files are written to `./logs/` directory in JSON format.

### Distributed Tracing (Jaeger)

When `{% if jaeger_enabled %}` is true, all requests are traced:

1. Access Jaeger UI: http://localhost:16686
2. Search by service: "{{ project_name }}"
3. View traces for each request with timing and span details

### Metrics (Prometheus)

Available metrics:
- `requests_total`: Counter of total requests
- `request_duration_seconds`: Histogram of request latencies

Query examples in Prometheus:
```
rate(requests_total[5m])  # Requests per second
histogram_quantile(0.95, request_duration_seconds)  # P95 latency
```

## Configuration

### Environment Variables

```env
# Server
PORT={{ port }}

# Logging
RUST_LOG=info,{{ project_name }}=debug

# Jaeger
JAEGER_AGENT_HOST=localhost
JAEGER_AGENT_PORT=6831

# Prometheus
PROMETHEUS_PUSHGATEWAY_URL=http://localhost:9091
```

### Feature Flags

Enable/disable observability during project creation:
- `jaeger_enabled`: Enable Jaeger tracing (default: true)
- `prometheus_enabled`: Enable Prometheus metrics (default: true)

## Project Structure

```
{{ project_name }}/
├── src/
│   ├── main.rs              # Application entry point
│   └── observability.rs     # Tracing and metrics setup
├── Cargo.toml               # Dependencies
├── .env.example             # Environment template
├── .gitignore              # Git ignore rules
├── Dockerfile              # Container image
├── docker-compose.yml      # Full observability stack
└── README.md               # This file
```

## Development

### Building

```bash
# Debug build
cargo build

# Release build with optimizations
cargo build --release
```

### Testing

```bash
# Run tests
cargo test

# Run with verbose logging
RUST_LOG=debug cargo test -- --nocapture
```

### Formatting & Linting

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Lint with clippy
cargo clippy -- -D warnings
```

## Deployment

### Docker Image

Build the image:
```bash
docker build -t {{ project_name }}:latest .
```

Run the container:
```bash
docker run -p {{ port }}:{{ port }} \
  -e RUST_LOG=info \
  {{ project_name }}:latest
```

### Kubernetes Deployment

Example deployment manifest:

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: {{ project_name }}
spec:
  replicas: 3
  selector:
    matchLabels:
      app: {{ project_name }}
  template:
    metadata:
      labels:
        app: {{ project_name }}
    spec:
      containers:
      - name: {{ project_name }}
        image: {{ project_name }}:latest
        ports:
        - containerPort: {{ port }}
        env:
        - name: RUST_LOG
          value: "info"
        - name: JAEGER_AGENT_HOST
          value: "jaeger-agent"
        livenessProbe:
          httpGet:
            path: /health
            port: {{ port }}
          initialDelaySeconds: 5
          periodSeconds: 10
        readinessProbe:
          httpGet:
            path: /ready
            port: {{ port }}
          initialDelaySeconds: 2
          periodSeconds: 5
        resources:
          requests:
            memory: "256Mi"
            cpu: "250m"
          limits:
            memory: "512Mi"
            cpu: "500m"
```

## Monitoring & Alerting

### Prometheus Alerts

Example alert rule (rules.yml):

```yaml
groups:
- name: {{ project_name }}
  rules:
  - alert: HighErrorRate
    expr: rate(requests_total{status=~"5.."}[5m]) > 0.05
    for: 5m
    annotations:
      summary: "High error rate on {{ project_name }}"
```

### Grafana Dashboards

Import Prometheus datasource and create dashboards for:
- Request rate (requests/sec)
- Error rate percentage
- P50, P95, P99 latencies
- Service availability

## Troubleshooting

### Jaeger connection failed
- Ensure Jaeger agent is running: `docker run -d -p 6831:6831/udp jaegertracing/jaeger`
- Check `JAEGER_AGENT_HOST` and `JAEGER_AGENT_PORT` settings

### No metrics showing up
- Verify Prometheus is scraping `/metrics` endpoint
- Check `PROMETHEUS_PUSHGATEWAY_URL` configuration
- Review application logs for errors

### High memory usage
- Check request queue sizes and timeout settings
- Review log rotation policy in `logs/` directory
- Consider sampling high-volume traces in Jaeger

## Performance Considerations

- **Structured Logging**: JSON serialization has minimal overhead
- **Distributed Tracing**: Uses async batching for performance
- **Metrics**: Counter and histogram operations are very cheap
- **Production**: Consider sampling traces to reduce overhead

## Security Considerations

⚠️ **Before deploying to production**:

1. **Authentication**: Add API key or OAuth2 authentication
2. **HTTPS**: Enforce TLS for all connections
3. **Rate Limiting**: Implement request rate limits
4. **Input Validation**: Validate all request data
5. **CORS**: Restrict Cross-Origin requests appropriately
6. **Secrets**: Use environment secrets management for sensitive data
7. **Logs**: Ensure logs don't contain sensitive information
8. **Metrics**: Redact PII from metric labels

## Next Steps

1. **Add Authentication**: Integrate JWT or API keys
2. **Database**: Add PostgreSQL for data persistence
3. **Caching**: Integrate Redis for caching
4. **Circuit Breaker**: Add resilience patterns
5. **Load Testing**: Performance test with observability
6. **Custom Metrics**: Add business-specific metrics
7. **Alerting**: Set up alerts in Prometheus/Alertmanager
8. **Documentation**: Generate API docs with OpenAPI

## Resources

- [Axum Framework](https://github.com/tokio-rs/axum)
- [OpenTelemetry Rust](https://docs.rs/opentelemetry/)
- [Jaeger](https://www.jaegertracing.io/)
- [Prometheus](https://prometheus.io/)
- [Tracing Documentation](https://docs.rs/tracing/)

## License

MIT

## Support

For issues:
1. Check logs in `./logs/` directory
2. Enable debug logging: `RUST_LOG=debug`
3. Review traces in Jaeger UI
4. Check metrics in Prometheus UI

---

Created with ❤️ by [{{ author }}](https://github.com/{{ author_github }})
