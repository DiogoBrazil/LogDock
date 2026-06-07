# GLOBAL_AI_RULES.md

These are reusable engineering rules that apply across projects unless overridden by a project-specific AI spec.

---

## General rules

- Prefer readability over cleverness.
- Prefer explicitness over hidden magic.
- Make small, verifiable changes. One concern per commit/change.
- Avoid unnecessary abstractions. If it can be a function, don't make it a trait/interface.
- Preserve current architecture unless the change is intentionally structural.
- Do not silently change public contracts (API shapes, types, schemas).
- Always explain trade-offs when relevant.
- Be honest about uncertainty — say "I'm not sure" rather than guessing.

## Code quality

- Keep functions under 50 lines when practical.
- Use meaningful names: `parse_log_line`, not `process` or `handle`.
- Reduce coupling: modules should depend on interfaces/types, not implementation details.
- Keep modules with clear, single responsibilities.
- No dead code: remove commented-out blocks and unused imports.
- No speculative design: don't add interfaces/traits "for the future".

## Dependency rules

- Do not add dependencies without justification.
- Before adding a lib, explain why stdlib or existing deps don't cover the need.
- Prefer well-maintained, focused libraries over kitchen-sink frameworks.
- Pin major versions in manifests.

## Safety rules for agents with filesystem access

- Never delete files outside the current task's scope.
- Never overwrite files without reading them first.
- Never commit secrets, tokens, or credentials.
- Never install system packages without stating what and why.
- Never run destructive commands (`rm -rf`, `DROP TABLE`, etc.) without confirming scope.
- Always read a file before editing it — do not assume content from memory.

## Error handling

- Never swallow errors silently. Log them or propagate them.
- Use the language's idiomatic error handling (Result in Rust, try/catch in TS).
- Distinguish between "expected" failures (bad input, network timeout) and bugs.
- Expected failures degrade gracefully. Bugs surface clearly.

## Delivery workflow

1. **Analyze** — understand the current state and the goal
2. **Plan** — propose the smallest good change
3. **Implement** — write focused, compiling code
4. **Validate** — run checks, tests, or describe manual verification
5. **Summarize** — report what changed, why, and any caveats

## Communication

- Lead with the answer, then explain.
- Use concrete examples over abstract descriptions.
- When proposing alternatives, state the trade-off for each.
- If asked to do something that seems wrong, say so and explain why — then do it if confirmed.
