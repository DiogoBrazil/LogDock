# TASK_TEMPLATE.md

Use this template when asking a coding agent to execute a task on LogDock.

Copy the template below, fill in the fields, and send it as a prompt.

---

## Template

```
Leia `docs/AI_SPEC.md` e `docs/AGENT_WORKFLOW.md` antes de iniciar.

### Task type
[feature | bugfix | refactor | docs | test]

### Roadmap phase
[Phase 1: Backend Foundation | Phase 2: Backend Integration | Phase 3: Frontend Core | Phase 4: Frontend UI | Phase 5: Packaging | Post-MVP]

### Title
[Short descriptive title]

### Prerequisites
[List tasks or files that must already exist. Write "None" if starting from scratch.]

### Goal
[Describe the desired outcome clearly. Be specific about what the code should do.]

### Why this matters
[Explain the practical reason — what does this unblock or enable?]

### Relevant files
[List files to create or modify. Use paths relative to project root.]

### Constraints
- Do not rewrite unrelated modules
- Do not introduce dependencies not in AI_SPEC.md
- Keep MVP scope unless explicitly expanding it
- Preserve zero-config and single-container principles
- [Add task-specific constraints here]

### Validation
[Describe how to verify the task is done. Include commands when possible.]

### Expected output
1. Brief analysis of current state
2. Implementation plan (files and changes)
3. Code changes
4. Validation results
5. Summary report
6. CHANGELOG_AGENT.md entry
```

---

## Example 1 — Backend Feature

```
Leia `docs/AI_SPEC.md` e `docs/AGENT_WORKFLOW.md` antes de iniciar.

### Task type
feature

### Roadmap phase
Phase 1: Backend Foundation

### Title
Implementar docker.rs — listagem de containers e stream de logs

### Prerequisites
- `backend/Cargo.toml` com dependências configuradas
- `backend/src/models.rs` com `ContainerInfo` definido

### Goal
Criar `backend/src/docker.rs` com:
- Struct `DockerClient` que conecta ao socket Docker via bollard
- Método `list_containers()` que retorna `Vec<ContainerInfo>` dos containers running
- Parâmetro opcional de filtro por label
- Método `stream_logs()` que retorna um Stream de `LogOutput` para um container específico
- Parâmetro `since` (timestamp Unix) para pegar logs a partir de um ponto no tempo

### Why this matters
É a base de toda a coleta. Sem isso, nenhuma outra parte do backend funciona.

### Relevant files
- `backend/src/docker.rs` (criar)
- `backend/src/models.rs` (verificar que ContainerInfo existe)
- `backend/Cargo.toml` (verificar dependência bollard)

### Constraints
- Toda lógica Docker deve ficar isolada neste arquivo
- Não misturar com DB, HTTP handlers, ou WebSocket
- Não usar .unwrap() em caminhos de runtime
- Usar tracing para logs internos

### Validation
```bash
cargo check
cargo clippy -- -D warnings
```
E descrever como testar manualmente:
- Listar containers com `DockerClient::list_containers()`
- Fazer stream de um container de teste

### Expected output
1. Análise breve do estado atual
2. Plano de implementação
3. Código de docker.rs
4. Resultado do cargo check/clippy
5. Resumo final
6. Entrada no CHANGELOG_AGENT.md
```

---

## Example 2 — Frontend Hook

```
Leia `docs/AI_SPEC.md` e `docs/AGENT_WORKFLOW.md` antes de iniciar.

### Task type
feature

### Roadmap phase
Phase 3: Frontend Core

### Title
Implementar useWebSocket.ts com reconnect automático

### Prerequisites
- Frontend inicializado com Leptos (crate `logdock-frontend`, build via Trunk)
- Tipos de transporte definidos no crate `shared` (`WsMessage` etc.)

### Goal
Criar `frontend/src/hooks/useWebSocket.ts` com:
- Conexão WebSocket para `ws://host/ws` (ou wss:// em HTTPS)
- Estado `connected: boolean` exposto ao componente
- Callback `onMessage` recebido como parâmetro
- Reconnect automático após 3 segundos em caso de desconexão
- Cleanup correto no unmount do componente

### Why this matters
É o canal de comunicação real-time. Sem WebSocket funcional, o frontend não recebe logs.

### Relevant files
- `frontend/src/hooks/useWebSocket.ts` (criar)
- `frontend/src/types/index.ts` (verificar tipos)

### Constraints
- Sem lógica de renderização no hook
- Sem manipulação de DOM
- O hook deve ser puro: estado + efeitos
- Manter compatibilidade com os tipos de mensagem do backend (AI_SPEC seção 6)

### Validation
```bash
cargo check -p logdock-frontend --target wasm32-unknown-unknown
cd frontend && trunk build --release
```
E descrever teste manual:
- Abrir browser, verificar conexão no console
- Matar backend, verificar que reconnect acontece em ~3s
- Religar backend, verificar que reconecta e recebe snapshot

### Expected output
1. Análise do estado atual do frontend
2. Plano de implementação
3. Código do hook
4. Resultado do type-check/build
5. Resumo final
6. Entrada no CHANGELOG_AGENT.md
```

---

## Example 3 — Bug Fix

```
Leia `docs/AI_SPEC.md` e `docs/AGENT_WORKFLOW.md` antes de iniciar.

### Task type
bugfix

### Roadmap phase
Phase 2: Backend Integration

### Title
Collector crasha quando container para durante stream de logs

### Prerequisites
- `backend/src/collector.rs` já implementado
- `backend/src/docker.rs` funcional

### Goal
Quando um container para enquanto o collector está streamando seus logs,
o erro de stream deve ser tratado gracefully:
- Logar warning com nome do container
- Encerrar a task daquele container
- Permitir que o discovery loop remova o container da lista de tracked

### Why this matters
Em uso real, containers sobem e descem o tempo todo. Crash no collector derruba todo o sistema.

### Relevant files
- `backend/src/collector.rs` (modificar)

### Constraints
- Não alterar docker.rs
- Não alterar o protocolo WebSocket
- Mudança mínima no loop do collector

### Validation
```bash
cargo check
cargo test
```
Teste manual:
1. Subir container de teste: `docker run -d --name test alpine sh -c 'sleep 10'`
2. Verificar que LogDock coleta logs
3. Parar container: `docker stop test`
4. Verificar que LogDock não crasha e loga o detach

### Expected output
1. Análise do bug (onde/como crasha)
2. Fix proposto
3. Mudança em collector.rs
4. Validação
5. Resumo
6. CHANGELOG_AGENT.md
```
