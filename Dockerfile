FROM rust:latest as builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/{{ project_name }} .

EXPOSE {{ port }}

ENV PORT={{ port }}
ENV RUST_LOG=info
ENV JAEGER_AGENT_HOST=jaeger
ENV JAEGER_AGENT_PORT=6831

HEALTHCHECK --interval=5s --timeout=3s --retries=3 \
    CMD curl -f http://localhost:{{ port }}/health || exit 1

CMD ["./{{ project_name }}"]
