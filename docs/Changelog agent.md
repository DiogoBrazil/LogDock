# CHANGELOG_AGENT.md

This file records changes made by coding agents. It serves as memory between sessions.

The agent must append an entry here after completing each task.

---

## Format

```
## YYYY-MM-DD — [Task Title]
- [1-2 sentence summary of what was done]
- Files: [comma-separated list of created/modified files]
- Phase: [which roadmap phase from AI_SPEC.md]
- Status: [done | partial | blocked]
```

---

## 2026-03-16 — Initialize project structure
- Created full project scaffold: Rust backend with all modules (main, config, models, docker, buffer, db, collector, ws, api) and React+TS frontend with all modules (App, hooks, components, types, lib). All stubs compile with no logic. Added Dockerfile (multi-stage) and docker-compose.yml.
- Files: backend/Cargo.toml, backend/src/{main,config,models,docker,buffer,db,collector,ws,api}.rs, frontend/package.json, frontend/src/{App.tsx,main.tsx,index.css}, frontend/src/types/index.ts, frontend/src/hooks/{useWebSocket,useLogs}.ts, frontend/src/components/{Sidebar,LogTable,LogRow,SearchBar}.tsx, frontend/src/lib/api.ts, Dockerfile, docker-compose.yml
- Phase: Phase 1 — Backend Foundation (project init)
- Status: done

## 2026-03-16 — Implement docker.rs — container listing and log streaming
- Implemented DockerClient struct with `new()` (connects to socket via bollard), `list_containers()` (returns running containers with optional label filter), and `stream_logs()` (returns a Stream of LogOutput with since parameter and timestamps). Wrapped db.rs Connection in Mutex to make AppState Sync.
- Files: backend/src/docker.rs, backend/src/db.rs, backend/src/collector.rs
- Phase: Phase 1 — Backend Foundation
- Status: done

## 2026-03-16 — Implement db.rs — full CRUD with composable filters
- Implemented all Database methods: `insert_log` (with rotation when exceeding max_db_logs), `upsert_keys` (INSERT OR IGNORE dedup), `get_keys`, and `query_logs` (composable filters: container_id, since/until, search via LIKE on raw, JSON key/value via json_extract, limit/offset with defaults, ORDER BY timestamp DESC). Added `LogQuery` struct to models.rs. Includes 7 unit tests covering insert/query roundtrip, JSON filter, search, container filter, rotation, key dedup, and default limit.
- Files: backend/src/db.rs, backend/src/models.rs
- Phase: Phase 1 — Backend Foundation (Phase 1 complete)
- Status: done

## 2026-03-16 — Implement collector.rs — discovery loop and per-container log collection
- Implemented full collector: `run()` starts infinite discovery loop (10s interval), lists running containers, broadcasts container list, spawns per-container log collection tasks. Each task streams logs via DockerClient, parses Docker timestamps, attempts JSON parsing, creates LogEntry with UUID, pushes to ring buffer, inserts to SQLite, discovers new JSON keys (updates in-memory cache + DB), broadcasts WsMessage::Log and WsMessage::KeysUpdate. Tolerant to stream errors (logs warning, removes from tracked). Updated AppState in main.rs to include DockerClient and known_keys cache. Made DockerClient Clone. Collector is spawned before HTTP server.
- Files: backend/src/collector.rs, backend/src/main.rs, backend/src/docker.rs
- Phase: Phase 2 — Backend Integration
- Status: done

## 2026-03-16 — Implement ws.rs and api.rs — WebSocket handler and REST endpoints
- ws.rs: GET /ws with axum WebSocketUpgrade. On connect sends snapshot in spec order: containers list, keys_update per container, last 200 logs from ring buffer. Then subscribes to broadcast channel and forwards live messages. Uses tokio::select! to handle both broadcast recv and client messages (Close detection). Handles lagged clients gracefully.
- api.rs: GET /api/containers (lists running containers via DockerClient), GET /api/logs (accepts query params: container_id, search, filters as JSON string, limit, offset; delegates to db.query_logs), GET /api/keys?container_id=X (delegates to db.get_keys). Returns 400 for invalid filters JSON and missing container_id. All handlers are thin.
- main.rs: Updated to merge ws and api routers with ServeDir fallback for frontend static files.
- Files: backend/src/ws.rs, backend/src/api.rs, backend/src/main.rs
- Phase: Phase 2 — Backend Integration (Phase 2 complete)
- Status: done

## 2026-03-16 — Implement frontend types, hooks and fetch helpers
- types/index.ts: Aligned types with backend contracts (LogEntry, ContainerInfo, WsMessage discriminated union, ActiveFilters with containerId/search/stream/keyFilters). Changed stream field from literal union to string for backend compatibility.
- hooks/useWebSocket.ts: Full implementation with auto ws/wss protocol detection, onMessage callback via ref (no re-renders), 3s reconnect on disconnect, clean unmount with timer/socket cleanup, mountedRef guard.
- hooks/useLogs.ts: Full state management with 5000-entry cap, containers/knownKeys/filters state. handleMessage processes all 3 WsMessage types. filteredLogs via useMemo (container, stream, search, key_filters). keyValues derives unique values per JSON key for suggestions. pause/resume, clearLogs.
- lib/api.ts: Added filters param (JSON-stringified) and encodeURIComponent for container_id in fetchKeys.
- Files: frontend/src/types/index.ts, frontend/src/hooks/useWebSocket.ts, frontend/src/hooks/useLogs.ts, frontend/src/lib/api.ts
- Phase: Phase 3 — Frontend Core
- Status: done

## 2026-03-16 — Implement all frontend UI components and assemble App.tsx
- App.tsx: Full layout with toolbar (logo, SearchBar, log count, pause/play/clear buttons, connection indicator via Wifi/WifiOff icons), sidebar + main content flex layout. Wires useWebSocket + useLogs together.
- Sidebar.tsx: Container dropdown (Todos + discovered), stream toggle (all/stdout/stderr), dynamic JSON key filters with datalist suggestions from keyValues.
- LogTable.tsx: Virtualized with @tanstack/react-virtual (estimateSize 32px, overscan 20). Auto-scroll on new logs, detects manual scroll-up to disable auto-scroll, "Novos logs" button to jump back to bottom.
- LogRow.tsx: Compact row with timestamp, container_name, stream, JSON summary. Click to expand with formatted JSON. stderr highlighted with bg-red-950/20. Wrapped in React.memo.
- SearchBar.tsx: Input with Search icon from lucide-react, controlled via value/onChange.
- Also fixed lint issues in useWebSocket.ts (moved connect inside useEffect to avoid declared-before-use) and useLogs.ts (moved pausedRef sync to useEffect).
- Files: frontend/src/App.tsx, frontend/src/components/{Sidebar,LogTable,LogRow,SearchBar}.tsx, frontend/src/hooks/{useWebSocket,useLogs}.ts
- Phase: Phase 4 — Frontend UI (Phase 4 complete)
- Status: done

## 2026-03-16 — Dockerfile, docker-compose and packaging
- Optimized Dockerfile for size: switched to musl target (x86_64-unknown-linux-musl) for static linking, Alpine 3.21 runtime (instead of debian:bookworm-slim), stripped binary, replaced wget with curl for healthcheck. Final image: 29.9MB (target was <80MB). Validated end-to-end: container starts, API returns containers list, logs stream, UI serves correctly. docker-compose.yml and docker-compose.example.yml unchanged (already correct from Phase 1 scaffold).
- Files: Dockerfile
- Phase: Phase 5 — Packaging (Phase 5 complete)
- Status: done

## 2026-03-16 — Fix broken layout and ANSI codes in logs
- Tailwind CSS: Added @tailwindcss/postcss + postcss as dev deps and created postcss.config.js — Tailwind v4 with Vite 8 requires PostCSS plugin since @tailwindcss/vite doesn't support Vite 8 yet. The `@import "tailwindcss"` in index.css now generates actual utility classes.
- ANSI codes: Added strip_ansi() function in collector.rs to remove escape sequences from all incoming container logs. Configured tracing-subscriber with `.with_ansi(false)` so LogStreamer's own logs are also clean.
- Layout: Fixed sidebar width from w-56 to w-64 per spec. Layout was already correctly structured (flex-row body with sidebar + flex-1 log table) but CSS wasn't being applied due to missing Tailwind PostCSS plugin.
- Files: frontend/postcss.config.js (new), frontend/package.json, frontend/src/components/Sidebar.tsx, backend/src/main.rs, backend/src/collector.rs
- Phase: Phase 4 — Frontend UI (bugfix)
- Status: done

## 2026-03-17 — Fix expanded log row overlapping subsequent rows
- Added `data-index` and `ref={virtualizer.measureElement}` to each virtual row wrapper in LogTable.tsx. This enables dynamic height measurement so that when a LogRow expands to show JSON details, the virtualizer recalculates the row height and repositions rows below it correctly.
- Files: frontend/src/components/LogTable.tsx
- Phase: Phase 4 — Frontend UI (bugfix)
- Status: done

## 2026-03-17 — Add time window and refresh interval selectors
- Added TimeWindow (30m–48h) and RefreshInterval (realtime, 1m–30m) types. Time window selector loads historical logs via GET /api/logs?since=..., default 1h. Refresh interval selector pauses WS streaming and periodically re-fetches; "Tempo real" resumes live streaming. Countdown indicator shows next refresh time.
- Backend fix: wired `since` query param in api.rs (was defined in LogQuery model but not parsed from HTTP params).
- Structured effects to satisfy React Compiler lint: external doFetchHistorical function, refs for cross-effect state access, setCountdown(null) in cleanup instead of body.
- Files: frontend/src/types/index.ts, frontend/src/hooks/useLogs.ts, frontend/src/lib/api.ts, frontend/src/App.tsx, backend/src/api.rs
- Phase: Post-MVP
- Status: done

## 2026-03-17 — Reverse log order — newest on top
- useLogs.ts: New WS logs are prepended (unshift) instead of appended. Historical fetch no longer reverses (backend returns DESC). Trim keeps first MAX_LOGS instead of last.
- LogTable.tsx: Removed auto-scroll, scroll detection, userScrolledRef, and "Novos logs" jump button. Scroll starts at top where newest logs appear. Kept virtualizer with measureElement for dynamic row heights.
- Files: frontend/src/hooks/useLogs.ts, frontend/src/components/LogTable.tsx
- Phase: Post-MVP
- Status: done

## 2026-03-17 — Add stream/paginated view mode toggle
- Added ViewMode type ("stream" | "paginated"). Stream mode is default with virtualized scroll. Paginated mode shows 20 logs per page with full pagination bar (first/prev/next/last + "Página X de Y").
- useLogs.ts: Added viewMode, page, totalPages, paginatedLogs (sliced from filteredLogs), nextPage/prevPage helpers. Page resets to 1 on filter changes (in setters) and clamps to totalPages when results shrink.
- LogTable.tsx: Split into two branches — paginated renders a simple list + pagination footer, stream delegates to StreamView component with virtualizer. Kept measureElement for dynamic row heights in stream mode.
- App.tsx: Added LayoutList/TableProperties icon toggle in toolbar with active highlight.
- Files: frontend/src/types/index.ts, frontend/src/hooks/useLogs.ts, frontend/src/components/LogTable.tsx, frontend/src/App.tsx
- Phase: Post-MVP
- Status: done

## 2026-03-17 — Visual refinements on log rows
- LogRow.tsx: Increased padding (px-3→px-4, py-1→py-2), subtler separator (border-gray-800/30), hover with transition (hover:bg-gray-800/50 transition-colors duration-150), expanded state highlight (bg-gray-800/70 overrides hover), stderr hover preserved (hover:bg-red-950/30). Expanded JSON pre uses bg-gray-900/80 + px-4.
- LogTable.tsx: Bumped estimateSize from 32→36 to match increased row padding.
- Files: frontend/src/components/LogRow.tsx, frontend/src/components/LogTable.tsx
- Phase: Post-MVP
- Status: done

## 2026-03-17 — Add copy button, log level badges, container color coding and export logs
- Added 4 UX improvements: (1) Copy button on each log row with Check icon feedback for 2s, copies raw or formatted JSON. (2) Log level badges (ERROR/WARN/INFO/DEBUG) with color-coded backgrounds, shown only when log is JSON with a "level" field. (3) Container color coding via consistent hash — 3px colored left border on each LogRow + colored dots in Sidebar container list (replaced native select with button list). (4) Export dropdown in toolbar (Download icon) with TXT and JSON options, exports filtered logs with timestamp-based filename.
- Files: frontend/src/lib/utils.ts (new), frontend/src/components/LogRow.tsx, frontend/src/components/Sidebar.tsx, frontend/src/App.tsx
- Phase: Post-MVP
- Status: done

## 2026-03-17 — Fix JSON filters — show all values, add "Todos" option, highlight active
- Replaced input+datalist JSON key filters with button list. Each key now shows "Todos" at top + all unique values from logs (scoped to active container if set). Clicking a value applies the filter; clicking the active value or "Todos" clears it. Active item gets bg-gray-700 + green Check icon. keyValues already derived from all logs (not filteredLogs), so no hook change needed — only Sidebar UI was the issue.
- Files: frontend/src/components/Sidebar.tsx
- Phase: Post-MVP
- Status: done

## 2026-03-17 — Simplify JSON filters — remove msg/ts, convert to native select
- Excluded "msg" and "ts" keys from keyValues derivation in useLogs.ts (redundant with SearchBar and TimeWindow). Replaced button list with native `<select>` elements in Sidebar for a more compact UI. Each select has "Todos" (value="") as first option. Removed unused Check icon import from Sidebar.
- Files: frontend/src/hooks/useLogs.ts, frontend/src/components/Sidebar.tsx
- Phase: Post-MVP
- Status: done

## 2026-03-17 — Convert container list to native select
- Replaced button list container selector with native `<select>` matching JSON filter style. "Todos" (value="") as default. Removed colored dots (container color coding remains on LogRow left border). Removed unused getContainerColor import from Sidebar.
- Files: frontend/src/components/Sidebar.tsx
- Phase: Post-MVP
- Status: done

## 2026-03-17 — Remove stream filter — focus on structured JSON logs
- Removed stream filter (all/stdout/stderr) from ActiveFilters type, useLogs hook (state, setter, filter logic), Sidebar (entire stream section + onStreamChange prop), and App.tsx (prop wiring). stderr visual highlight on LogRow preserved (bg-red-950/20). Sidebar now has only Container select + JSON key filters.
- Files: frontend/src/types/index.ts, frontend/src/hooks/useLogs.ts, frontend/src/components/Sidebar.tsx, frontend/src/App.tsx
- Phase: Post-MVP
- Status: done

## 2026-03-17 — Backend authentication foundation
- Implemented full auth system: users table in SQLite (id, username, password_hash, role, created_at), auto-created admin user on startup via ADMIN_USERNAME/ADMIN_PASSWORD env vars, bcrypt password hashing, JWT tokens (24h expiry) with jsonwebtoken crate. New modules: auth.rs (hash/verify password, generate/verify JWT with Claims struct), middleware.rs (auth_middleware extracts Bearer token + validates JWT, admin_middleware checks role=Admin). API endpoints: POST /api/auth/login, GET/POST /api/users (admin only), DELETE /api/users/{id} (admin only), PUT /api/users/me/password (authenticated). Admin cannot be deleted (SQL WHERE clause). Config extended with admin_username, admin_password, jwt_secret. Added 4 new DB tests (admin creation idempotency, user CRUD, admin deletion protection, password update). All 11 tests pass, clippy clean.
- Files: backend/Cargo.toml, backend/src/auth.rs (new), backend/src/middleware.rs (new), backend/src/config.rs, backend/src/models.rs, backend/src/db.rs, backend/src/api.rs, backend/src/main.rs
- Phase: Post-MVP
- Status: done

## 2026-03-17 — Frontend login page and protected routes
- Added react-router-dom. Created login page (dark theme, responsive, error feedback, loading state) at /login. Moved dashboard content from App.tsx to DashboardPage.tsx with logout button (LogOut icon) + username display in toolbar. Created ProtectedRoute component that redirects to /login if not authenticated. App.tsx now contains only the router (AuthProvider → Routes → /login, / protected, * catch-all). main.tsx wrapped with BrowserRouter. AuthContext split into authContext.ts (createContext) + AuthProvider.tsx (provider component) + useAuth.ts (hook) to satisfy React Compiler lint rules. API functions (fetchContainers, fetchLogs, fetchKeys) now include Bearer token via getAuthHeaders(). Added auth types to types/index.ts (UserRole, User, LoginResponse, AuthContextType). JWT stored in localStorage, restored on page load via lazy useState initializer (no effect).
- Files: frontend/package.json, frontend/src/types/index.ts, frontend/src/lib/api.ts, frontend/src/contexts/authContext.ts (new), frontend/src/contexts/AuthProvider.tsx (new), frontend/src/hooks/useAuth.ts (new), frontend/src/pages/LoginPage.tsx (new), frontend/src/pages/DashboardPage.tsx (new), frontend/src/components/ProtectedRoute.tsx (new), frontend/src/App.tsx, frontend/src/main.tsx
- Phase: Post-MVP
- Status: done

## 2026-04-23 — Harden for Docker Hub release
- Enforced real auth on data endpoints and WS: moved /api/containers, /api/logs, /api/keys into the auth_middleware-protected group; ws.rs now validates `?token=` via verify_jwt before upgrading (401 if missing/invalid). Added public GET /healthz (returns 200) and repointed the Dockerfile HEALTHCHECK to it.
- Removed insecure defaults from config.rs: ADMIN_PASSWORD is now required (process exits with clear error if unset); JWT_SECRET, if unset, is generated per start (two concatenated UUID v4 → 256 bits) with a tracing::warn! informing that sessions won't persist across restarts. Config::from_env() signature changed to Result<Self>; main.rs uses `?`.
- Frontend: useWebSocket appends `?token=` (from localStorage); new apiFetch helper in lib/api.ts centralizes auth headers + 401 handling (clears localStorage and redirects to /login).
- Packaging: added OCI labels (title/description/source/licenses/version) to Dockerfile; docker-compose.yml and docker-compose.example.yml now require ADMIN_PASSWORD via `${ADMIN_PASSWORD:?}`; example compose uses `diogoifroads/logstreamer:latest`. README rewritten for Docker Hub: what it is, quick start, drop-in compose snippet, env var table, security notes, publish command.
- Validation: cargo check/clippy/test (11/11 pass), npm type-check/build/lint all green. No new deps; uuid crate reused for JWT secret generation.
- Files: backend/src/config.rs, backend/src/main.rs, backend/src/api.rs, backend/src/ws.rs, frontend/src/hooks/useWebSocket.ts, frontend/src/lib/api.ts, Dockerfile, docker-compose.yml, docker-compose.example.yml, README.md
- Phase: Post-MVP (release hardening)
- Status: done

## 2026-06-07 — Rename project LogStreamer → LogDock
- Renamed the project end-to-end while keeping it functional. Internal Rust identity changed (crate/binary `logstreamer` → `logdock`), which is coupled to the binary name in the Dockerfile (`strip`/`COPY`/`ENTRYPOINT`) and to the `RUST_LOG` target prefix (`logstreamer=info` → `logdock=info`). DB default path → `/data/logdock.db` and Compose volume → `logdock-data` (existing volumes start fresh — acceptable pre-release). Docker image repo → `sgtribeiro/logdock` and OCI source label → `github.com/sgtribeiro/logdock`. Visible branding updated in the frontend (login + dashboard headers, `index.html` title), backend startup log, README, and project docs (CLAUDE.md, AI_SPEC, AGENT_WORKFLOW, TASK_TEMPLATE). Historical changelog entries left untouched on purpose.
- Files: backend/Cargo.toml, backend/Cargo.lock, backend/src/config.rs, backend/src/main.rs, Dockerfile, docker-compose.yml, docker-compose.example.yml, frontend/index.html, frontend/src/pages/LoginPage.tsx, frontend/src/pages/DashboardPage.tsx, README.md, CLAUDE.md, docs/Ai spec.md, docs/Agent workflow.md, docs/Task template.md
- Phase: Post-MVP (rebrand)
- Status: done

## 2026-06-07 — Migrate frontend from React/TypeScript to Rust + Leptos
- Rewrote the frontend in Leptos (client-side rendering → WebAssembly, built with Trunk), making the project a fully-Rust Cargo workspace (`backend/`, `frontend/`, `shared/`). New `shared` crate (`logdock-shared`) holds the transport types (`LogEntry`, `ContainerInfo`, `WsMessage`, `LoginResponse`, `UserRole`); the backend re-exports them from `models.rs` so the rest of the server is untouched. Behavior preserved: JWT login + protected route + 401→/login redirect, WS auto-reconnect (`{base}/ws?token=`), historical window fetch (`/api/logs?since=`), realtime stream with pause + 5000 cap, client-side filters (container/search/JSON key) with value suggestions, time-window + refresh-interval + countdown, stream/paginated view modes, expandable rows, copy, level badges, container color-coding, TXT/JSON export, dark Tailwind UI, and `BASE_PATH`/sub-path support.
- Backend change kept minimal: `models.rs` now re-exports `logdock-shared` types; `main.rs` serves the SPA via `ServeDir.not_found_service(ServeFile(index.html))` so client-side deep links (e.g. `/login`) survive a refresh. Auth/WS/DB/Docker/config logic unchanged.
- Frontend stack: `leptos` (csr) + `leptos_router`, `gloo-net` (HTTP + WebSocket), `gloo-storage`, `gloo-timers`, `web-sys`/`js-sys`. Log list virtualization reimplemented as manual windowing (visible slice from scroll position + full-height spacer) since there is no `@tanstack/react-virtual` equivalent; `lucide-react` replaced by inline SVG icon components. Server `keys_update` is acknowledged but not stored — the sidebar derives keys+values from the loaded logs (equivalent to the old behavior). Deviation from plan: used `gloo-net` WebSocket + manual reconnect instead of `leptos-use` for predictability.
- Packaging: Dockerfile stage 1 switched from Node/npm to a Rust+Trunk+wasm toolchain (Trunk pulls Tailwind v4 + wasm-bindgen + wasm-opt); stage 2 builds `-p logdock` in the workspace (musl); runtime stage unchanged (serves `frontend/dist`). Build-time sub-path arg renamed `VITE_BASE_PATH` → `APP_BASE_PATH` (no trailing slash); runtime `BASE_PATH` and all other env vars unchanged. Added `.dockerignore`. Removed the entire React/TS tree (App/main/components/hooks/contexts/lib/pages/types, package.json, vite/tsconfig/eslint/postcss configs, node_modules) — replaced by the Leptos crate.
- Validation: `cargo check`/`clippy -D warnings` green for `logdock` (host) and `logdock-frontend` (wasm32-unknown-unknown); `logdock-shared` clean. Backend tests (11 in `db::tests`) unchanged — run with `cargo test -p logdock`. Docker build + end-to-end smoke test pending (run under authorization): `docker build -t logdock:dev .` then the AI_SPEC §12 flow.
- Files: Cargo.toml (workspace), shared/{Cargo.toml,src/lib.rs}, backend/{Cargo.toml,src/models.rs,src/main.rs}, frontend/{Cargo.toml,Trunk.toml,index.html,styles/tailwind.css,src/*.rs,src/components/*.rs}, Dockerfile, .dockerignore, .gitignore, frontend/.gitignore, README.md, CLAUDE.md, docs/Ai spec.md, docs/Agent workflow.md, docs/Task template.md; removed frontend/src/**/*.ts(x) and JS/TS config files.
- Phase: Post-MVP (frontend migration)
- Status: done
