# AGENT_WORKFLOW.md

## Purpose

This file defines how coding agents must work on LogDock.

Read `AI_SPEC.md` first before modifying anything.
Re-read it at the start of every session, even if you think you already know the content.

---

## Core execution rules

1. Do not rewrite the whole project unless explicitly asked.
2. Work incrementally and keep diffs focused.
3. Preserve architecture boundaries from `AI_SPEC.md`.
4. Prefer simple solutions over abstract frameworks.
5. Explain what you will change before changing it.
6. After coding, validate the impacted path.
7. If you cannot validate by execution, provide exact manual validation steps.
8. If a requested change conflicts with `AI_SPEC.md`, call that out clearly and wait for confirmation.
9. Never add dependencies not listed in `AI_SPEC.md` without explicit justification and approval.
10. Never delete or overwrite files outside the scope of the current task.

---

## First run (new session bootstrap)

Before starting any task, always:

1. Read `AI_SPEC.md` and this file
2. Check `CHANGELOG_AGENT.md` for recent changes by previous sessions
3. Inspect the actual file structure: `find backend/src frontend/src -type f 2>/dev/null`
4. Run a quick health check:
   - `cargo check -p logdock 2>&1 | tail -5` (backend)
   - `cargo check -p logdock-frontend --target wasm32-unknown-unknown 2>&1 | tail -5` (frontend)
5. Report the current state briefly before proceeding

---

## Standard task flow

For each task:

### Step 1 — Understand
- Read relevant sections of `AI_SPEC.md`
- Inspect related files (read them, don't assume their content)
- Summarize current state in 2-3 sentences
- State what the task requires

### Step 2 — Plan
- Propose the smallest good solution
- List files that will be created or modified
- Identify risks, edge cases, or potential regressions
- If the plan touches more than 3 files, justify why

### Step 3 — Implement
- Apply minimal cohesive changes
- Keep code style consistent with existing repository code
- Avoid speculative future abstractions
- Write code that compiles and passes type checks

### Step 4 — Validate
Run the appropriate checks:

**Backend changed:**
```bash
cd backend && cargo check
cd backend && cargo clippy -- -D warnings
cd backend && cargo test
```

**Frontend changed (Leptos / WASM):**
```bash
cargo check -p logdock-frontend --target wasm32-unknown-unknown
cargo clippy -p logdock-frontend --target wasm32-unknown-unknown -- -D warnings
cd frontend && trunk build --release   # full build (produces frontend/dist)
```

**If validation fails:**
- Do not try to fix forward blindly
- Report the exact error
- Analyze root cause
- Fix the specific issue
- Re-validate

### Step 5 — Report

Always produce a report in this format:

```
## Task: [title]

### Changed
- `path/to/file.rs` — [what changed and why]
- `path/to/other.ts` — [what changed and why]

### Validation
- cargo check: ✅ passed
- cargo test: ✅ 4/4 passed
- (or: manual steps described below)

### Notes
- [any caveats, follow-up needed, or decisions made]
```

### Step 6 — Update changelog

Append a brief entry to `docs/CHANGELOG_AGENT.md`:

```
## [date] — [task title]
- [1-2 line summary of what was done]
- Files: [list of modified files]
```

---

## Priority order when making decisions

When there is a trade-off, prioritize in this order:

1. Correctness — it must work right
2. Product promise — it must match what the user expects
3. Operational simplicity — fewer moving parts
4. Maintainability — easy to understand and change
5. Performance — fast enough, not prematurely optimized
6. Feature expansion — nice to have, not at the cost of the above

---

## Backend-specific rules

- Keep `main.rs` small — bootstrap only
- Keep Docker concerns in `docker.rs` — no SQL, no HTTP
- Keep SQLite concerns in `db.rs` — no Docker, no WebSocket
- Keep collection orchestration in `collector.rs`
- Keep route handlers thin — delegate to db/docker
- Prefer explicit structs over dynamic hashmaps
- No `.unwrap()` in runtime paths — use `?` or `.unwrap_or_default()`
- Use `tracing` macros, not `println!`

---

## Frontend-specific rules

- Keep hooks focused on state and effects
- Keep components focused on rendering
- Keep virtualization intact — never remove it
- Avoid adding large UI dependencies without strong reason
- Preserve usability for long-running sessions with many logs
- Use Tailwind utilities; do not create CSS files
- Match TypeScript types exactly to backend contracts

---

## When adding features

Before implementing, state:
- Whether it is MVP or post-MVP (check `AI_SPEC.md` section 1)
- Which module in the architecture owns it (check `AI_SPEC.md` section 4)
- Whether it changes the data contract (check `AI_SPEC.md` section 6)
- Whether it adds a dependency not in the tech stack

If it is post-MVP, do not implement unless explicitly asked.
If it adds complexity to MVP core paths, call that out.

---

## When fixing bugs

Always state:
- Observed behavior
- Expected behavior
- Probable root cause (with evidence from code inspection)
- Exact fix (minimal)
- Validation path

Do not "fix" by rewriting surrounding unrelated code.

---

## When changing data contracts

If changing any of:
- REST response shapes
- WebSocket message format
- TypeScript type definitions
- SQLite schema
- Rust model structs

Then you must:
1. Update BOTH backend and frontend to match
2. Call out any migration implications for existing data
3. Update the contract examples in `AI_SPEC.md` section 6
4. Verify type-check passes on both sides

---

## Rollback rule

If a change causes validation to fail and you cannot fix it in 2 attempts:
1. Revert the change
2. Report exactly what went wrong
3. Suggest an alternative approach
4. Wait for guidance

Do not keep trying increasingly speculative fixes.
