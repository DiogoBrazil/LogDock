# CLAUDE.md

You are working on **LogDock**, a drop-in Docker log monitoring system.

## Before doing anything

1. Read `docs/AI_SPEC.md` — this is the single source of truth for the project.
2. Read `docs/AGENT_WORKFLOW.md` — this defines how you must execute tasks.
3. Check `docs/CHANGELOG_AGENT.md` — this records what was done in previous sessions.

If you receive a task, follow the workflow in `AGENT_WORKFLOW.md` exactly.
If a task conflicts with `AI_SPEC.md`, call it out before proceeding.

## Quick reference

- Cargo workspace: `backend/` (axum server), `frontend/` (Leptos CSR app), `shared/` (transport types used by both)
- Backend: Rust (Axum + Bollard + Rusqlite) in `backend/` (crate `logdock`)
- Frontend: Rust + Leptos, client-side rendered to WebAssembly, built with Trunk, in `frontend/` (crate `logdock-frontend`)
- Single container deployment via Docker; the axum backend serves the built frontend (`dist/`)
- SQLite for persistence, ring buffer for real-time
- WebSocket for live streaming, REST for historical queries

## Validation commands

```bash
# Backend (host target)
cargo check -p logdock
cargo clippy -p logdock -- -D warnings
cargo test -p logdock

# Frontend (WASM target)
cargo check -p logdock-frontend --target wasm32-unknown-unknown
cargo clippy -p logdock-frontend --target wasm32-unknown-unknown -- -D warnings
cd frontend && trunk build --release   # produces frontend/dist

# Full build
docker build -t logdock:dev .
```

## Rules

- Do not add dependencies not listed in `AI_SPEC.md` without justification
- Do not rewrite files outside the scope of the current task
- Do not introduce external services (Redis, Postgres, Kafka, etc.)
- Do not skip validation steps
- Always update `docs/CHANGELOG_AGENT.md` after completing a task
