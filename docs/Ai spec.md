# AI_SPEC.md

## 1. Project Identity

Project name: LogDock

Description:
LogDock is a drop-in log monitoring system for Docker containers.
It runs as a single container, automatically discovers running containers,
collects stdout/stderr logs, parses JSON logs when possible, stores history
in SQLite, keeps a real-time ring buffer in memory, and exposes both a REST API
and a WebSocket stream to a Leptos (WebAssembly) SPA served by the Rust backend itself.

Primary goal:
Provide a zero-config, single-container, browser-based log viewer for Docker
environments, with dynamic filters inferred from JSON log keys.

Target user:
Developers and operators who want a simple, self-hosted, low-dependency,
real-time log viewer for local or small production Docker setups.

Core product promise:
- Single `docker run`
- No external database
- No external queue
- No external reverse proxy required
- Automatic discovery of containers and JSON keys
- Good UX for real-time log exploration

Out of scope for MVP:
- Kubernetes support
- Distributed ingestion
- Multi-node clustering
- Heavy observability stack replacement (e.g. Loki/ELK competitor)
- Complex RBAC
- Advanced alerting engine

---

## 2. Product Principles

The project must follow these principles:

1. Single-container deployment
   - Backend and frontend must ship together.
   - The Rust binary must serve the frontend static build.

2. Zero-config first
   - Default behavior must work without requiring user setup.
   - Containers should be discovered automatically.
   - JSON keys should be discovered automatically.

3. Safe defaults
   - The application must not crash on malformed logs.
   - Non-JSON logs must still be stored and shown as raw text.
   - Docker and SQLite failures must degrade gracefully when possible.

4. Lightweight persistence
   - SQLite is the only persistence mechanism for MVP.
   - In-memory ring buffer is only for real-time responsiveness.

5. Good real-time UX
   - The interface should remain usable with thousands of log lines.
   - Virtualized rendering is mandatory.
   - WebSocket reconnect must be automatic.

6. Operational simplicity over feature bloat
   - Prefer simpler designs with fewer moving parts.
   - Avoid introducing Redis, PostgreSQL, Kafka, or extra services in MVP.

---

## 3. Tech Stack

### Backend
- Rust stable (edition 2021)
- axum 0.8 (with `ws` feature)
- tokio 1 (with `full` feature)
- bollard 0.18
- rusqlite 0.32 (with `bundled` feature)
- serde 1 + serde_json 1
- chrono 0.4 (with `serde` feature)
- uuid 1 (with `v4` feature)
- tracing 0.1 + tracing-subscriber 0.3
- tower-http 0.6 (with `fs`, `cors` features)
- futures-util 0.3
- tokio-stream 0.1

### Frontend
- Rust (stable), compiled to WebAssembly
- Leptos 0.8 (client-side rendering, `csr` feature)
- leptos_router 0.8
- Trunk (build tool and dev server)
- Tailwind CSS 4+ (compiled by Trunk)
- gloo-net (HTTP + WebSocket), gloo-storage, gloo-timers
- Manual list windowing (no JS virtualization library); inline SVG icons

### Workspace
- Cargo workspace at the repo root with members `backend/`, `frontend/`, `shared/`
- `shared/` (crate `logdock-shared`) holds the transport types (`LogEntry`,
  `ContainerInfo`, `WsMessage`, `LoginResponse`, `UserRole`) used by both sides

### Persistence
- SQLite stored in `/data/logdock.db`

### Runtime
- Docker
- Single image, multi-stage build
- Docker socket mounted read-only

---

## 4. Architecture Rules

The architecture is split into two top-level applications:

- `backend/`
- `frontend/`

The Rust backend is the runtime core and owns:
- configuration
- container discovery
- log collection
- parsing
- buffering
- persistence
- REST API
- WebSocket broadcast
- static file serving

The React frontend owns:
- presentation
- local UI state
- client-side filtering for real-time logs
- WebSocket consumption
- REST consumption for historical queries

### Backend module responsibilities

| File | Owns | Must NOT contain |
|------|------|------------------|
| `main.rs` | Bootstrap, shared state, route registration, graceful shutdown | Business logic, SQL, Docker API calls |
| `config.rs` | Env var parsing, validated defaults | Side effects beyond env parsing |
| `docker.rs` | All Docker API interactions via bollard | DB logic, HTTP handlers |
| `collector.rs` | Discovery loop, per-container tasks, parsing, buffer/DB/broadcast updates | Direct HTTP handling, route definitions |
| `buffer.rs` | In-memory bounded ring buffer | Docker logic, DB logic |
| `db.rs` | SQLite schema, inserts, queries, key registry | Docker logic, WebSocket logic |
| `ws.rs` | WebSocket lifecycle, snapshot, broadcast subscription | DB schema logic, Docker discovery |
| `api.rs` | REST handlers (thin) | Business logic beyond simple mapping |
| `models.rs` | Shared transport/domain structs | Implementation logic |

### Frontend module responsibilities (Leptos crate `frontend/src/`)

| File | Owns | Must NOT contain |
|------|------|------------------|
| `main.rs` | Mount the app to the DOM | Business logic |
| `app.rs` | Router, protected route, top-level composition | Business logic, data fetching |
| `ws.rs` | WS connection lifecycle, reconnect, message dispatch | Rendering, layout |
| `logs.rs` | Log/filter/view state (signals + memos), historical fetch, derived lists | DOM concerns, rendering |
| `auth.rs` | Auth state (signal + localStorage), login/logout | Rendering |
| `api.rs` | REST helpers (login, historical logs) | UI concerns |
| `components/dashboard.rs` | Toolbar + layout shell, top-level composition | Transport logic |
| `components/sidebar.rs` | Container selector, JSON key filters | Data fetching, WS logic |
| `components/log_table.rs` | Windowing (stream) + pagination, row orchestration | Data fetching, filter logic |
| `components/log_row.rs` | Row rendering, expand/collapse, copy, summary | Heavy data transformation |
| `components/search_bar.rs` | Search input | Data fetching |
| `util.rs` | Container colors, level badges, clipboard, export | UI/state orchestration |
| `icons.rs` | Inline SVG icons | Logic |

### Architecture boundaries

Must:
- Keep HTTP handlers thin
- Keep Docker logic isolated in `docker.rs`
- Keep SQLite logic isolated in `db.rs`
- Keep collector coordination isolated in `collector.rs`
- Keep React hooks responsible for state, not layout
- Keep components focused on rendering and user interaction

Must not:
- Put SQL in route handlers
- Put Docker API calls inside frontend assumptions
- Put heavy parsing logic in React components
- Mix WebSocket transport logic with table rendering
- Make `main.rs` a god file

---

## 5. Data Model Rules

### LogEntry

The canonical internal representation of one collected line.

```rust
pub struct LogEntry {
    pub id: String,              // UUID v4
    pub container_id: String,
    pub container_name: String,
    pub timestamp: DateTime<Utc>,
    pub stream: String,          // "stdout" | "stderr"
    pub data: serde_json::Value, // Parsed JSON or Value::Null
    pub raw: String,             // Original text, always preserved
    pub is_json: bool,
}
```

Rules:
- `raw` must preserve the original text seen by the collector
- `data` must contain parsed JSON only when valid JSON object parsing succeeds
- `is_json` must explicitly indicate whether JSON parsing succeeded
- if parsing fails, `data` must be `Value::Null`

### Known keys

Known keys are tracked per container.

Rules:
- keys are discovered only from valid JSON object logs
- keys must be deduplicated
- keys must be persisted in SQLite
- keys must also be cached in memory for fast broadcast and initial WS snapshot

### Historical logs

Historical logs live in SQLite.

Rules:
- ordering is by timestamp descending for queries
- storage rotation is optional and controlled by config
- query filters must be optional and composable

---

## 6. Data Contracts

### WebSocket Messages (server → client)

All WS messages are JSON with a `type` discriminator.

**Container list:**
```json
{
  "type": "containers",
  "containers": [
    {"id": "abc123...", "name": "minha-api", "image": "minha-api:latest", "status": "Up 2 hours"}
  ]
}
```

**Keys update:**
```json
{
  "type": "keys_update",
  "container_id": "abc123...",
  "keys": ["timestamp", "level", "service", "message", "user_id"]
}
```

**Log entry:**
```json
{
  "type": "log",
  "id": "uuid-here",
  "container_id": "abc123...",
  "container_name": "minha-api",
  "timestamp": "2025-03-16T14:30:00Z",
  "stream": "stdout",
  "data": {"level": "info", "message": "Request handled", "status": 200},
  "raw": "{\"level\":\"info\",\"message\":\"Request handled\",\"status\":200}",
  "is_json": true
}
```

### WebSocket Connection Handshake

On new client connection, server sends in this exact order:
1. One `containers` message with all active containers
2. One `keys_update` message per container with known keys
3. N `log` messages from the ring buffer (last 200 entries)
4. Then live stream via broadcast subscription

### REST Endpoints

**`GET /api/containers`**
```json
[
  {"id": "abc123...", "name": "minha-api", "image": "minha-api:latest", "status": "Up 2 hours"}
]
```

**`GET /api/logs?container_id=abc123&search=error&filters={"level":"error"}&limit=50&offset=0`**
```json
[
  {
    "id": "uuid",
    "container_id": "abc123...",
    "container_name": "minha-api",
    "timestamp": "2025-03-16T14:30:00Z",
    "stream": "stdout",
    "data": {"level": "error", "message": "DB connection failed"},
    "raw": "...",
    "is_json": true
  }
]
```

**`GET /api/keys?container_id=abc123`**
```json
["level", "message", "service", "status", "timestamp", "user_id"]
```

All query params are optional. Defaults: `limit=100`, `offset=0`.

---

## 7. Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `PORT` | `8080` | HTTP server port |
| `DOCKER_SOCKET` | `/var/run/docker.sock` | Path to Docker socket |
| `BUFFER_SIZE` | `10000` | Max entries in ring buffer |
| `MAX_DB_LOGS` | `100000` | Max rows in SQLite (0 = unlimited) |
| `STATIC_DIR` | `./dist` | Path to frontend build |
| `CONTAINER_LABEL` | _(none)_ | Optional label filter (e.g. `logdock.enable=true`) |
| `RUST_LOG` | `logdock=info` | Tracing filter directive |

---

## 8. Error Handling Rules

This project must be resilient.

### General rules
- Never `panic!` for expected runtime failures
- Use `anyhow::Result` for internal error propagation
- Invalid JSON log lines are not errors; they are valid raw log events
- Docker stream disconnects are expected and should be logged, not fatal
- SQLite write/query failures should be surfaced in logs and degrade gracefully
- API handlers must not return 500 for user input issues; use 400
- Unexpected errors should be logged with context via `tracing`

### Must log
- Collector startup and shutdown
- Container discovery (new/removed)
- Stream attach/detach per container
- Docker API errors
- DB initialization errors
- DB insert/query failures
- WebSocket connection open/close
- Graceful shutdown signal received

### Must not log
- Per-line debug spam at `info` level
- Full log content at `info` level (use `debug` or `trace`)
- Secrets or auth tokens (future concern)

---

## 9. API Conventions

### REST endpoints

- `GET /api/containers` — list active containers
- `GET /api/logs` — query historical logs with filters
- `GET /api/keys` — get known JSON keys per container

Rules:
- All return JSON
- Handlers must be thin (delegate to `db.rs`)
- Query params are optional
- Defaults are explicit
- Malformed filters must not crash; return 400 or ignore gracefully

### WebSocket

- `GET /ws` — upgrade to WebSocket

Rules:
- Follow the handshake sequence defined in section 6
- Broadcast via `tokio::sync::broadcast`
- Server tolerates disconnected clients without crashing
- Reconnect is a frontend concern

### JSON filtering
- Historical: `json_extract()` in SQLite queries
- Real-time: client-side filtering in React
- Malformed filter JSON in requests must not crash query execution

---

## 10. Frontend UX Rules

The UI should feel like a focused developer tool.

### Must have
- Dark-first interface
- Connection state indicator (connected/disconnected)
- Pause/resume real-time streaming
- Quick text search across log content
- Container selection dropdown
- Stream selection (all/stdout/stderr)
- Dynamic JSON key filters with value suggestions
- Expandable log rows with formatted JSON
- Virtualized rendering via `@tanstack/react-virtual`

### Auto-scroll behavior
- Auto-scroll stays enabled while user is near the bottom
- Scrolling up disables auto-scroll
- Clear "jump to latest" button appears when auto-scroll is off

### Must not
- Overcomplicate MVP with charts, dashboards, or multiple pages
- Render thousands of DOM nodes without virtualization
- Block UI on heavy filtering

---

## 11. Implementation Roadmap

Tasks must be implemented in this order. Each phase builds on the previous.

### Phase 1 — Backend Foundation
1. `config.rs` — env parsing with defaults
2. `models.rs` — all shared structs
3. `docker.rs` — list containers + stream logs
4. `buffer.rs` — ring buffer implementation
5. `db.rs` — SQLite schema + CRUD + key registry
6. Validate: `cargo check`, unit tests for buffer and db

### Phase 2 — Backend Integration
7. `collector.rs` — discovery loop + per-container tasks + broadcast
8. `ws.rs` — WebSocket handler with snapshot + live stream
9. `api.rs` — REST endpoints
10. `main.rs` — wire everything together
11. Validate: run backend, connect with `websocat`, test with `curl`

### Phase 3 — Frontend Core
12. Vite + React + Tailwind setup
13. `types/index.ts` — TypeScript types matching backend contracts
14. `hooks/useWebSocket.ts` — connection + reconnect
15. `hooks/useLogs.ts` — state + filtering
16. `lib/api.ts` — fetch helpers
17. Validate: `npm run type-check`, `npm run build`

### Phase 4 — Frontend UI
18. `App.tsx` — layout shell
19. `components/Sidebar.tsx` — container + filter panel
20. `components/LogTable.tsx` — virtualized table
21. `components/LogRow.tsx` — expandable rows
22. `components/SearchBar.tsx` — search input
23. Validate: full manual smoke test

### Phase 5 — Packaging
24. `Dockerfile` — multi-stage build
25. `docker-compose.yml` — dev setup
26. Validate: `docker build`, `docker run`, end-to-end test

---

## 12. Testing Strategy

### Backend

Unit tests (must have):
- `buffer.rs`: push respects capacity, `recent()` returns correct slice
- `db.rs`: insert + query round-trip, key dedup, JSON filter queries
- `models.rs`: serialization/deserialization of `WsMessage` variants
- `config.rs`: default values when env vars missing

Integration tests (should have):
- `collector.rs`: parse valid JSON, parse invalid JSON, handle stream error
- `api.rs`: endpoint returns correct shape with test data

### Frontend

Must validate:
- WS reconnect fires after disconnect
- Pause stops new logs from appearing
- Container filter excludes other containers
- Search filter matches substrings
- JSON key filters narrow results
- Auto-scroll disables on manual scroll up

### End-to-end smoke test

```bash
# 1. Start a test container that produces JSON logs
docker run -d --name test-logger alpine sh -c \
  'while true; do echo "{\"level\":\"info\",\"msg\":\"heartbeat\",\"ts\":\"$(date -Iseconds)\"}"; sleep 1; done'

# 2. Start LogDock
docker run -d --name logdock \
  -v /var/run/docker.sock:/var/run/docker.sock:ro \
  -p 8080:8080 logdock:dev

# 3. Verify
# - Open http://localhost:8080
# - "test-logger" appears in container list
# - Logs stream in real-time
# - Keys "level", "msg", "ts" appear as filters
# - Filtering by level=info works
# - Pause/resume works
# - Search for "heartbeat" works

# 4. Cleanup
docker rm -f test-logger logdock
```

---

## 13. Performance Rules

Must:
- Keep in-memory logs bounded (ring buffer + frontend limit)
- Virtualize log rendering
- Avoid blocking async runtime with sync work in hot paths
- Keep SQLite interactions simple and indexed
- Use indexes on `container_id`, `timestamp`, and the composite `(container_id, timestamp)`

Should:
- Avoid large full-table scans
- Keep WebSocket payloads compact
- Batch DB inserts if throughput becomes an issue (post-MVP)

Must not:
- Load unbounded logs in frontend memory
- Keep unbounded in-memory ring buffer
- Introduce heavyweight infra for MVP

---

## 14. Security and Operational Rules

MVP assumes trusted local/small-team usage.

Must:
- Mount Docker socket read-only (`:ro`)
- Persist SQLite in a named volume (`/data`)
- Be read-only regarding Docker — observe only, never mutate containers

Must not:
- Stop/start/restart user containers
- Mutate user container configuration
- Require privileged mode
- Expose container management actions

Future (post-MVP):
- Optional basic auth via `AUTH_USER` / `AUTH_PASS` env vars
- Rate limiting on REST endpoints

---

## 15. Docker and Packaging Rules

Must:
- Use multi-stage Docker build (frontend build → backend build → slim runtime)
- Produce a single final image under 80MB
- Embed built frontend static assets
- Expose port 8080 by default
- Persist DB in `/data` volume
- Include healthcheck
- Support `docker run` with minimal arguments

Runtime image base: `debian:bookworm-slim`
Required runtime packages: `ca-certificates`, `libsqlite3-0`

---

## 16. Code Conventions

### Rust
- Use `anyhow::Result` for fallible functions
- Use `tracing::{info, warn, error, debug}` for logging
- Prefer `Arc<AppState>` as Axum shared state
- Handlers return `impl IntoResponse` or `Json<T>`
- Use `tokio::sync::broadcast` for WS fan-out
- Use `tokio::sync::RwLock` for shared mutable state
- No `.unwrap()` in runtime code paths; use `?` or `.unwrap_or_default()`

### Rust/Leptos (frontend)
- `#[component]` functions; reactive state via signals (`RwSignal`, `Memo`)
- Keep components focused on rendering; keep app state in `logs.rs` / `auth.rs`
- Share transport types via the `shared` crate — never redefine them in the frontend
- Tailwind utility classes inside `view!`; no hand-written CSS files
- No `.unwrap()` in runtime paths; degrade gracefully (`ok()`, `unwrap_or_default()`)

### General
- No commented-out code in commits
- No `TODO` without a linked task or explanation
- English for code, comments, and git messages
- Portuguese for user-facing UI text

---

## 17. Anti-Patterns

Do NOT:
- Replace SQLite with a heavier DB in MVP
- Introduce Redis/Kafka/Postgres unless explicitly requested
- Add auth complexity before core product works
- Move business logic into route handlers
- Mix frontend presentation with transport logic
- Crash on malformed logs
- Assume every log is valid JSON
- Assume all containers should always be tracked forever without refresh
- Build charts/analytics before core streaming and filtering are stable
- Over-engineer abstractions that hide simple flows
- Add dependencies not in the tech stack without justification
- Use `.unwrap()` in async runtime paths

---

## 18. Definition of Done

A task is done only if:

1. The implementation matches this spec
2. The change is minimal and coherent
3. The impacted flow works end-to-end
4. Validation steps are described or executed
5. No architectural boundary was violated
6. `CHANGELOG_AGENT.md` was updated

For MVP completion, the project is considered functional when:

- User can `docker run` one container
- UI opens in browser at `:8080`
- Running containers appear in sidebar
- Logs stream in real time via WebSocket
- JSON logs produce dynamic filter keys
- Non-JSON logs appear safely as raw text
- Historical logs can be queried via REST
- Filters (container, search, stream, JSON keys) work
- Pause/resume works
- Auto-scroll behaves correctly
