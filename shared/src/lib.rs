//! Transport types shared between the LogDock backend (axum) and the
//! Leptos frontend. These define the REST/WebSocket contracts in one place
//! so both sides stay in sync.

use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// One collected log line, as sent over REST and WebSocket.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: String,
    pub container_id: String,
    pub container_name: String,
    pub timestamp: DateTime<Utc>,
    pub stream: String,
    pub data: serde_json::Value,
    pub raw: String,
    pub is_json: bool,
}

/// A running container as listed for the sidebar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContainerInfo {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
}

/// Server → client WebSocket messages, discriminated by a `type` tag.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WsMessage {
    #[serde(rename = "containers")]
    Containers { containers: Vec<ContainerInfo> },
    #[serde(rename = "keys_update")]
    KeysUpdate {
        container_id: String,
        keys: Vec<String>,
    },
    #[serde(rename = "log")]
    Log(LogEntry),
}

/// User role. Serializes as `"Admin"` / `"ReadOnly"`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum UserRole {
    Admin,
    ReadOnly,
}

impl fmt::Display for UserRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UserRole::Admin => write!(f, "Admin"),
            UserRole::ReadOnly => write!(f, "ReadOnly"),
        }
    }
}

/// Error returned when a string does not match a known [`UserRole`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseUserRoleError(pub String);

impl fmt::Display for ParseUserRoleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown role: {}", self.0)
    }
}

impl std::error::Error for ParseUserRoleError {}

impl FromStr for UserRole {
    type Err = ParseUserRoleError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Admin" => Ok(UserRole::Admin),
            "ReadOnly" => Ok(UserRole::ReadOnly),
            _ => Err(ParseUserRoleError(s.to_string())),
        }
    }
}

/// Response body for `POST /api/auth/login`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub username: String,
    pub role: UserRole,
}
