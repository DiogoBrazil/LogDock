use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use bollard::container::LogOutput;
use chrono::Utc;
use futures_util::StreamExt;
use tokio::sync::RwLock;

use crate::models::{LogEntry, WsMessage};
use crate::AppState;

pub async fn run(state: Arc<AppState>) {
    tracing::info!("Collector started");

    let tracked: Arc<RwLock<HashSet<String>>> = Arc::new(RwLock::new(HashSet::new()));

    loop {
        if let Err(e) = discovery_tick(&state, &tracked).await {
            tracing::error!(error = %e, "Discovery tick failed");
        }
        tokio::time::sleep(std::time::Duration::from_secs(10)).await;
    }
}

async fn discovery_tick(
    state: &Arc<AppState>,
    tracked: &Arc<RwLock<HashSet<String>>>,
) -> anyhow::Result<()> {
    let label_filter = state.config.container_label.as_deref();
    let containers = state.docker.list_containers(label_filter).await?;

    tracing::debug!(count = containers.len(), "Discovered containers");

    // Broadcast container list
    let _ = state.tx.send(WsMessage::Containers {
        containers: containers.clone(),
    });

    // Find which containers are new
    let active_ids: HashSet<String> = containers.iter().map(|c| c.id.clone()).collect();

    // Remove tracked containers that are no longer running
    {
        let mut tracked_w = tracked.write().await;
        tracked_w.retain(|id| active_ids.contains(id));
    }

    // Spawn tasks for new containers
    let container_map: HashMap<String, _> = containers
        .into_iter()
        .map(|c| (c.id.clone(), c))
        .collect();

    for (id, info) in container_map {
        let already_tracked = {
            let tracked_r = tracked.read().await;
            tracked_r.contains(&id)
        };

        if already_tracked {
            continue;
        }

        // Mark as tracked before spawning
        {
            let mut tracked_w = tracked.write().await;
            tracked_w.insert(id.clone());
        }

        tracing::info!(
            container_id = %id,
            container_name = %info.name,
            "Starting log collection"
        );

        let state = Arc::clone(state);
        let tracked = Arc::clone(tracked);

        tokio::spawn(async move {
            collect_container_logs(&state, &id, &info.name, &tracked).await;
        });
    }

    Ok(())
}

async fn collect_container_logs(
    state: &AppState,
    container_id: &str,
    container_name: &str,
    tracked: &Arc<RwLock<HashSet<String>>>,
) {
    // Start streaming from 1 hour ago
    let since = Utc::now().timestamp() - 3600;

    let mut stream = state.docker.stream_logs(container_id, since);

    tracing::info!(
        container_id = container_id,
        container_name = container_name,
        "Log stream attached"
    );

    while let Some(result) = stream.next().await {
        match result {
            Ok(output) => {
                process_log_line(state, container_id, container_name, &output).await;
            }
            Err(e) => {
                tracing::warn!(
                    container_id = container_id,
                    error = %e,
                    "Log stream error"
                );
                break;
            }
        }
    }

    tracing::warn!(
        container_id = container_id,
        container_name = container_name,
        "Log stream ended, removing from tracked"
    );

    // Remove from tracked so it gets re-discovered if container restarts
    let mut tracked_w = tracked.write().await;
    tracked_w.remove(container_id);
}

async fn process_log_line(
    state: &AppState,
    container_id: &str,
    container_name: &str,
    output: &LogOutput,
) {
    let (stream_name, raw) = match output {
        LogOutput::StdOut { message } => ("stdout", String::from_utf8_lossy(message)),
        LogOutput::StdErr { message } => ("stderr", String::from_utf8_lossy(message)),
        LogOutput::StdIn { message } => ("stdin", String::from_utf8_lossy(message)),
        LogOutput::Console { message } => ("console", String::from_utf8_lossy(message)),
    };

    let raw = strip_ansi(raw.trim());
    if raw.is_empty() {
        return;
    }

    // Parse timestamp from Docker's timestamp prefix (format: "2025-03-16T14:30:00.123456789Z rest")
    // Docker prepends timestamps when timestamps=true
    let (timestamp, log_text) = parse_docker_timestamp(&raw);

    // Try to parse as JSON
    let (data, is_json) = match serde_json::from_str::<serde_json::Value>(log_text) {
        Ok(val) if val.is_object() => (val, true),
        _ => (serde_json::Value::Null, false),
    };

    let entry = LogEntry {
        id: uuid::Uuid::new_v4().to_string(),
        container_id: container_id.to_string(),
        container_name: container_name.to_string(),
        timestamp,
        stream: stream_name.to_string(),
        data: data.clone(),
        raw: log_text.to_string(),
        is_json,
    };

    // Push to ring buffer
    {
        let mut buffer = state.buffer.write().await;
        buffer.push(entry.clone());
    }

    // Insert into SQLite
    if let Err(e) = state.db.insert_log(&entry) {
        tracing::error!(error = %e, "Failed to insert log into database");
    }

    // Broadcast log
    let _ = state.tx.send(WsMessage::Log(entry));

    // Discover new JSON keys
    if is_json {
        if let Some(obj) = data.as_object() {
            let new_keys: Vec<String> = obj.keys().cloned().collect();
            if !new_keys.is_empty() {
                update_known_keys(state, container_id, &new_keys).await;
            }
        }
    }
}

async fn update_known_keys(state: &AppState, container_id: &str, keys: &[String]) {
    let mut has_new = false;

    {
        let mut known = state.known_keys.write().await;
        let container_keys = known.entry(container_id.to_string()).or_default();

        for key in keys {
            if container_keys.insert(key.clone()) {
                has_new = true;
            }
        }
    }

    if has_new {
        // Persist to database
        if let Err(e) = state.db.upsert_keys(container_id, keys) {
            tracing::error!(
                container_id = container_id,
                error = %e,
                "Failed to persist keys to database"
            );
        }

        // Broadcast updated keys
        let all_keys = {
            let known = state.known_keys.read().await;
            known
                .get(container_id)
                .map(|ks| {
                    let mut sorted: Vec<String> = ks.iter().cloned().collect();
                    sorted.sort();
                    sorted
                })
                .unwrap_or_default()
        };

        let _ = state.tx.send(WsMessage::KeysUpdate {
            container_id: container_id.to_string(),
            keys: all_keys,
        });

        tracing::debug!(
            container_id = container_id,
            "Broadcast updated known keys"
        );
    }
}

/// Strip ANSI escape sequences (e.g. color codes) from a string.
fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // Consume '[' then digits/semicolons until a letter
            if let Some(next) = chars.next() {
                if next == '[' {
                    for c2 in chars.by_ref() {
                        if c2.is_ascii_alphabetic() {
                            break;
                        }
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn parse_docker_timestamp(raw: &str) -> (chrono::DateTime<Utc>, &str) {
    // Docker log format with timestamps: "2025-03-16T14:30:00.123456789Z actual log line"
    // The timestamp is always at the start, separated by a space
    if let Some(space_idx) = raw.find(' ') {
        let ts_str = &raw[..space_idx];
        if let Ok(ts) = ts_str.parse::<chrono::DateTime<Utc>>() {
            return (ts, raw[space_idx + 1..].trim_start());
        }
    }
    // Fallback: use current time and treat entire line as log text
    (Utc::now(), raw)
}
