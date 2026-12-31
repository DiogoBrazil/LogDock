use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// Transport types (REST/WebSocket contracts) live in the shared crate so the
// backend and the Leptos frontend stay in sync. Re-exported here so the rest of
// the backend keeps importing them from `crate::models`.
pub use logdock_shared::{ContainerInfo, LogEntry, LoginResponse, UserRole, WsMessage};

#[derive(Debug, Clone, Default)]
pub struct LogQuery {
    pub container_id: Option<String>,
    pub search: Option<String>,
    pub since: Option<DateTime<Utc>>,
    pub until: Option<DateTime<Utc>>,
    pub filters: Option<serde_json::Value>,
    pub limit: usize,
    pub offset: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub role: UserRole,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}
