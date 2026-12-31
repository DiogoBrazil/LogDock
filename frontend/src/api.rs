//! REST client, ported from `lib/api.ts`. Containers and JSON keys arrive over
//! the WebSocket, so only login and the historical log query live here.

use gloo_net::http::Request;
use gloo_storage::{LocalStorage, Storage};
use logdock_shared::{LogEntry, LoginResponse};

use crate::util::BASE;

fn api_base() -> String {
    format!("{BASE}/api")
}

fn token() -> Option<String> {
    LocalStorage::get::<String>("token").ok()
}

/// Clear the stored session and hard-redirect to the login page.
fn handle_unauthorized() {
    LocalStorage::delete("token");
    LocalStorage::delete("username");
    LocalStorage::delete("role");
    if let Some(win) = web_sys::window() {
        let _ = win.location().set_href(&format!("{BASE}/login"));
    }
}

/// `POST /api/auth/login`
pub async fn login(username: &str, password: &str) -> Result<LoginResponse, String> {
    let body = serde_json::json!({ "username": username, "password": password });
    let resp = Request::post(&format!("{}/auth/login", api_base()))
        .json(&body)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.ok() {
        return Err("Login failed".to_string());
    }

    resp.json::<LoginResponse>().await.map_err(|e| e.to_string())
}

/// `GET /api/logs?since=...&limit=...` — historical window load.
pub async fn fetch_logs_since(since: &str, limit: usize) -> Result<Vec<LogEntry>, String> {
    let since_enc: String = js_sys::encode_uri_component(since).into();
    let url = format!("{}/logs?since={}&limit={}", api_base(), since_enc, limit);

    let mut req = Request::get(&url);
    if let Some(t) = token() {
        req = req.header("Authorization", &format!("Bearer {t}"));
    }

    let resp = req.send().await.map_err(|e| e.to_string())?;

    if resp.status() == 401 {
        handle_unauthorized();
        return Err("Unauthorized".to_string());
    }

    resp.json::<Vec<LogEntry>>().await.map_err(|e| e.to_string())
}
