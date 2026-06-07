//! WebSocket client, ported from `hooks/useWebSocket.ts`. Connects to
//! `{base}/ws?token=...`, parses `WsMessage`s into the log state, and
//! reconnects automatically after a delay.

use futures::StreamExt;
use gloo_net::websocket::{futures::WebSocket, Message};
use gloo_storage::{LocalStorage, Storage};
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;
use logdock_shared::WsMessage;

use crate::logs::LogsState;
use crate::util::BASE;

const RECONNECT_DELAY_MS: u32 = 3000;

/// Start the WebSocket connection loop and return a `connected` signal.
pub fn use_websocket(state: LogsState) -> ReadSignal<bool> {
    let (connected, set_connected) = signal(false);

    spawn_local(async move {
        loop {
            match connect_once(state, set_connected).await {
                Ok(()) => {}
                Err(_) => set_connected.set(false),
            }
            TimeoutFuture::new(RECONNECT_DELAY_MS).await;
        }
    });

    connected
}

async fn connect_once(state: LogsState, set_connected: WriteSignal<bool>) -> Result<(), ()> {
    let url = ws_url();
    let ws = WebSocket::open(&url).map_err(|_| ())?;
    set_connected.set(true);

    let (_write, mut read) = ws.split();
    while let Some(msg) = read.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                if let Ok(parsed) = serde_json::from_str::<WsMessage>(&text) {
                    state.handle_message(parsed);
                }
            }
            Ok(Message::Bytes(_)) => {}
            Err(_) => break,
        }
    }

    set_connected.set(false);
    Ok(())
}

fn ws_url() -> String {
    let token: String = LocalStorage::get("token").unwrap_or_default();
    let token_enc: String = js_sys::encode_uri_component(&token).into();

    let location = web_sys::window().map(|w| w.location());
    let protocol = location
        .as_ref()
        .and_then(|l| l.protocol().ok())
        .unwrap_or_else(|| "http:".to_string());
    let host = location
        .as_ref()
        .and_then(|l| l.host().ok())
        .unwrap_or_default();
    let ws_proto = if protocol == "https:" { "wss:" } else { "ws:" };

    format!("{ws_proto}//{host}{BASE}/ws?token={token_enc}")
}
