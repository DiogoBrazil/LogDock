# LogDock

Drop-in Docker log monitoring in a single container. Auto-discovers running containers, parses JSON logs, keeps a SQLite history, and serves a real-time browser UI with WebSocket streaming — no external database, queue, or reverse proxy required.

A fully-Rust stack: an Axum + Bollard + SQLite backend and a [Leptos](https://leptos.dev) frontend (client-side rendered to WebAssembly), organized as a Cargo workspace (`backend/`, `frontend/`, `shared/`) and shipped together in one image (`linux/amd64`).

## Quick start

```bash
docker run -d --name logdock \
  -v /var/run/docker.sock:/var/run/docker.sock:ro \
  -v logdock-data:/data \
  -e ADMIN_PASSWORD=change-me \
  -p 8080:8080 \
  sgtribeiro/logdock:latest
```

Open <http://localhost:8080>, log in with `admin` / `change-me`, and start exploring the logs of every container on the host.

## Drop-in to an existing compose stack

```yaml
services:
  logdock:
    image: sgtribeiro/logdock:latest
    ports:
      - "8080:8080"
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock:ro
      - logdock-data:/data
    environment:
      - ADMIN_PASSWORD=${ADMIN_PASSWORD:?set ADMIN_PASSWORD before starting}

  my-api:
    image: my-api:latest
    # (no changes needed — logs are picked up automatically)

volumes:
  logdock-data:
```

To monitor only opt-in containers, set `CONTAINER_LABEL=logdock.enable=true` on the logdock service and add `labels: { logdock.enable: "true" }` to the containers you want to track.

## Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `ADMIN_PASSWORD` | *required* | Password for the built-in `admin` user. The process refuses to start if unset. |
| `ADMIN_USERNAME` | `admin` | Username for the built-in admin. |
| `JWT_SECRET` | *random per start* | HMAC secret for session tokens. If unset, a random one is generated and existing sessions are invalidated on restart. Set it explicitly to keep sessions across restarts. |
| `PORT` | `8080` | HTTP port. |
| `DOCKER_SOCKET` | `/var/run/docker.sock` | Path to the Docker socket inside the container. |
| `BUFFER_SIZE` | `10000` | Max entries in the in-memory ring buffer (used for the WS snapshot). |
| `MAX_DB_LOGS` | `100000` | Max rows kept in SQLite. `0` disables rotation. |
| `CONTAINER_LABEL` | *(none)* | Optional label filter, e.g. `logdock.enable=true`. |
| `RUST_LOG` | `logdock=info` | Tracing filter. |

## Security notes

- The Docker socket is mounted **read-only**; LogDock never starts, stops, or mutates containers.
- All data endpoints (`/api/containers`, `/api/logs`, `/api/keys`) and the WebSocket (`/ws?token=...`) require a valid JWT. Only `POST /api/auth/login` and `GET /healthz` are public.
- Default admin credentials **must** be set via `ADMIN_PASSWORD`. There is no insecure fallback.
- For production, set `JWT_SECRET` to a stable value (e.g. 64 hex characters) so sessions survive restarts.

## Health

`GET /healthz` returns `200 OK` without auth and is used by the bundled `HEALTHCHECK`.

## Building locally

Build and run the whole thing in Docker:

```bash
docker build -t logdock:dev .
docker run --rm -p 8080:8080 \
  -v /var/run/docker.sock:/var/run/docker.sock:ro \
  -e ADMIN_PASSWORD=dev logdock:dev
```

### Local development (without Docker)

Prerequisites: a Rust toolchain, the WASM target, and [Trunk](https://trunkrs.dev):

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
```

Run the backend and the frontend dev server in two terminals:

```bash
# Terminal 1 — backend on :8080
ADMIN_PASSWORD=dev cargo run -p logdock

# Terminal 2 — frontend with hot reload (proxies /api and /ws to :8080)
cd frontend && trunk serve --open
```

Validation:

```bash
cargo check -p logdock                                       # backend
cargo check -p logdock-frontend --target wasm32-unknown-unknown   # frontend
```

## Reverse-proxy sub-path

To serve LogDock under a sub-path such as `/logdock`, configure both the runtime router prefix and the frontend build base:

| Variable | When | Example | Notes |
|----------|------|---------|-------|
| `BASE_PATH` | runtime | `/logdock` | No trailing slash. Axum nests the app under this prefix. |
| `APP_BASE_PATH` | build-time | `/logdock` | No trailing slash. Baked into the WASM bundle: sets the Trunk asset `--public-url` and the Leptos router base. |

Example build:

```bash
docker build \
  --build-arg APP_BASE_PATH=/logdock \
  -t sgtribeiro/logdock:0.2.0-subpath .
```

Run the container with `BASE_PATH=/logdock` so the backend routes and WebSocket endpoint are exposed under the same prefix.

## Publishing (maintainer)

```bash
docker login
docker buildx build --platform linux/amd64 \
  -t sgtribeiro/logdock:0.1.0 \
  -t sgtribeiro/logdock:latest \
  --push .
```

## License

MIT.
