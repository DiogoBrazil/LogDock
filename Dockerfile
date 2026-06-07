# Stage 1: Build frontend (Leptos -> WebAssembly via Trunk)
FROM rust:1.88-bookworm AS frontend-build
# Optional sub-path (e.g. /logdock). Empty means served at root.
ARG APP_BASE_PATH=""
ENV APP_BASE_PATH=$APP_BASE_PATH
RUN rustup target add wasm32-unknown-unknown \
    && curl -fsSL https://github.com/trunk-rs/trunk/releases/latest/download/trunk-x86_64-unknown-linux-gnu.tar.gz \
       | tar -xz -C /usr/local/bin trunk
WORKDIR /app
COPY . .
WORKDIR /app/frontend
RUN if [ -n "$APP_BASE_PATH" ]; then \
        trunk build --release --public-url "${APP_BASE_PATH}/"; \
    else \
        trunk build --release; \
    fi

# Stage 2: Build backend (axum server, statically linked with musl)
FROM rust:1.88-bookworm AS backend-build
RUN apt-get update && apt-get install -y --no-install-recommends musl-tools && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-unknown-linux-musl
WORKDIR /app
COPY . .
RUN cargo build --release -p logdock --target x86_64-unknown-linux-musl \
    && strip target/x86_64-unknown-linux-musl/release/logdock

# Stage 3: Runtime
FROM alpine:3.21

RUN apk add --no-cache ca-certificates curl && mkdir -p /data

WORKDIR /app
COPY --from=backend-build /app/target/x86_64-unknown-linux-musl/release/logdock .
COPY --from=frontend-build /app/frontend/dist ./dist

ENV PORT=8080
ENV STATIC_DIR=/app/dist
ENV DB_PATH=/data/logdock.db
ENV RUST_LOG=logdock=info

EXPOSE 8080
VOLUME ["/data"]

HEALTHCHECK --interval=30s --timeout=3s --start-period=10s --retries=3 \
    CMD curl -sf http://localhost:8080/healthz || exit 1

LABEL org.opencontainers.image.title="LogDock"
LABEL org.opencontainers.image.description="Drop-in Docker log monitoring: auto-discovers containers, JSON-aware, real-time WebSocket + SQLite history, single container."
LABEL org.opencontainers.image.source="https://github.com/sgtribeiro/logdock"
LABEL org.opencontainers.image.licenses="MIT"
LABEL org.opencontainers.image.version="0.1.0"

ENTRYPOINT ["./logdock"]
