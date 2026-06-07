use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::any;
use axum::Router;
use serde::Deserialize;

use crate::auth;
use crate::models::WsMessage;
use crate::AppState;

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/ws", any(ws_handler))
        .with_state(state)
}

#[derive(Debug, Deserialize)]
struct WsAuthParams {
    token: Option<String>,
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
    Query(params): Query<WsAuthParams>,
) -> Result<Response, StatusCode> {
    let token = params.token.as_deref().ok_or(StatusCode::UNAUTHORIZED)?;
    auth::verify_jwt(token, &state.config.jwt_secret)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    Ok(ws.on_upgrade(|socket| handle_socket(socket, state)))
}

async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    tracing::info!("WebSocket client connected");

    // Step 1: Send container list
    let label_filter = state.config.container_label.as_deref();
    let containers = state
        .docker
        .list_containers(label_filter)
        .await
        .unwrap_or_default();

    let msg = WsMessage::Containers {
        containers: containers.clone(),
    };
    if send_json(&mut socket, &msg).await.is_err() {
        return;
    }

    // Step 2: Send keys_update per container
    {
        let known_keys = state.known_keys.read().await;
        for container in &containers {
            let keys = known_keys
                .get(&container.id)
                .map(|ks| {
                    let mut sorted: Vec<String> = ks.iter().cloned().collect();
                    sorted.sort();
                    sorted
                })
                .unwrap_or_default();

            let msg = WsMessage::KeysUpdate {
                container_id: container.id.clone(),
                keys,
            };
            if send_json(&mut socket, &msg).await.is_err() {
                return;
            }
        }
    }

    // Step 3: Send last 200 log entries from ring buffer
    {
        let buffer = state.buffer.read().await;
        let recent = buffer.recent(200);
        for entry in recent {
            let msg = WsMessage::Log(entry);
            if send_json(&mut socket, &msg).await.is_err() {
                return;
            }
        }
    }

    // Step 4: Subscribe to broadcast and forward live messages
    let mut rx = state.tx.subscribe();

    loop {
        tokio::select! {
            result = rx.recv() => {
                match result {
                    Ok(ws_msg) => {
                        if send_json(&mut socket, &ws_msg).await.is_err() {
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                        tracing::warn!(skipped = n, "WebSocket client lagged, skipped messages");
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                        break;
                    }
                }
            }
            msg = socket.recv() => {
                match msg {
                    Some(Ok(Message::Close(_))) | None => {
                        break;
                    }
                    Some(Err(e)) => {
                        tracing::debug!(error = %e, "WebSocket receive error");
                        break;
                    }
                    _ => {
                        // Ignore other client messages (ping/pong handled automatically)
                    }
                }
            }
        }
    }

    tracing::info!("WebSocket client disconnected");
}

async fn send_json(socket: &mut WebSocket, msg: &WsMessage) -> Result<(), ()> {
    let json = serde_json::to_string(msg).unwrap_or_default();
    socket.send(Message::text(json)).await.map_err(|e| {
        tracing::debug!(error = %e, "Failed to send WebSocket message");
    })
}
