# LogStreamer

Drop-in Docker log monitoring in a single container. Auto-discovers running containers, parses JSON logs, keeps a SQLite history, and serves a real-time browser UI with WebSocket streaming — no external database, queue, or reverse proxy required.

Built in Rust (Axum + Bollard + SQLite) with a React + Vite frontend embedded in the same image. Final image is ~30 MB (`linux/amd64`).

## Quick start

```bash
docker run -d --name logstreamer \
  -v /var/run/docker.sock:/var/run/docker.sock:ro \
  -v logstreamer-data:/data \
  -e ADMIN_PASSWORD=change-me \
  -p 8080:8080 \
  sgtribeiro/logstreamer:latest
```

Open <http://localhost:8080>, log in with `admin` / `change-me`, and start exploring the logs of every container on the host.

## Drop-in to an existing compose stack

```yaml
services:
  logstreamer:
    image: sgtribeiro/logstreamer:latest
    ports:
      - "8080:8080"
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock:ro
      - logstreamer-data:/data
    environment:
      - ADMIN_PASSWORD=${ADMIN_PASSWORD:?set ADMIN_PASSWORD before starting}

  my-api:
    image: my-api:latest
    # (no changes needed — logs are picked up automatically)

volumes:
  logstreamer-data:
```

To monitor only opt-in containers, set `CONTAINER_LABEL=logstreamer.enable=true` on the logstreamer service and add `labels: { logstreamer.enable: "true" }` to the containers you want to track.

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
| `CONTAINER_LABEL` | *(none)* | Optional label filter, e.g. `logstreamer.enable=true`. |
| `RUST_LOG` | `logstreamer=info` | Tracing filter. |

## Security notes

- The Docker socket is mounted **read-only**; LogStreamer never starts, stops, or mutates containers.
- All data endpoints (`/api/containers`, `/api/logs`, `/api/keys`) and the WebSocket (`/ws?token=...`) require a valid JWT. Only `POST /api/auth/login` and `GET /healthz` are public.
- Default admin credentials **must** be set via `ADMIN_PASSWORD`. There is no insecure fallback.
- For production, set `JWT_SECRET` to a stable value (e.g. 64 hex characters) so sessions survive restarts.

## Health

`GET /healthz` returns `200 OK` without auth and is used by the bundled `HEALTHCHECK`.

## Building locally

```bash
docker build -t logstreamer:dev .
docker run --rm -p 8080:8080 \
  -v /var/run/docker.sock:/var/run/docker.sock:ro \
  -e ADMIN_PASSWORD=dev logstreamer:dev
```

## Reverse-proxy sub-path

To serve LogStreamer under a sub-path such as `/logstreamer`, configure both the runtime router prefix and the frontend build base:

| Variable | When | Example | Notes |
|----------|------|---------|-------|
| `BASE_PATH` | runtime | `/logstreamer` | No trailing slash. Axum nests the app under this prefix. |
| `VITE_BASE_PATH` | build-time | `/logstreamer/` | Must end with `/` because Vite uses it for asset URLs. |

Example build:

```bash
docker build \
  --build-arg VITE_BASE_PATH=/logstreamer/ \
  -t sgtribeiro/logstreamer:0.2.0-subpath .
```

Run the container with `BASE_PATH=/logstreamer` so the backend routes and WebSocket endpoint are exposed under the same prefix.

## Publishing (maintainer)

```bash
docker login
docker buildx build --platform linux/amd64 \
  -t sgtribeiro/logstreamer:0.1.0 \
  -t sgtribeiro/logstreamer:latest \
  --push .
```

## License

MIT.
