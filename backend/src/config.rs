use std::env;

use anyhow::{bail, Result};

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub docker_socket: String,
    pub buffer_size: usize,
    pub max_db_logs: usize,
    pub static_dir: String,
    pub db_path: String,
    pub base_path: String,
    pub container_label: Option<String>,
    pub admin_username: String,
    pub admin_password: String,
    pub jwt_secret: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let admin_password = match env::var("ADMIN_PASSWORD") {
            Ok(v) if !v.is_empty() => v,
            _ => bail!("ADMIN_PASSWORD env var is required"),
        };

        let jwt_secret = match env::var("JWT_SECRET") {
            Ok(v) if !v.is_empty() => v,
            _ => {
                let generated = format!(
                    "{}{}",
                    uuid::Uuid::new_v4().simple(),
                    uuid::Uuid::new_v4().simple()
                );
                tracing::warn!(
                    "JWT_SECRET not set; generated ephemeral secret — existing tokens will be invalidated on restart"
                );
                generated
            }
        };

        let base_path = env::var("BASE_PATH")
            .unwrap_or_default()
            .trim()
            .trim_end_matches('/')
            .to_string();
        let base_path = if !base_path.is_empty() && !base_path.starts_with('/') {
            format!("/{base_path}")
        } else {
            base_path
        };

        Ok(Self {
            port: env::var("PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8080),
            docker_socket: env::var("DOCKER_SOCKET")
                .unwrap_or_else(|_| "/var/run/docker.sock".into()),
            buffer_size: env::var("BUFFER_SIZE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(10000),
            max_db_logs: env::var("MAX_DB_LOGS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(100000),
            static_dir: env::var("STATIC_DIR")
                .unwrap_or_else(|_| "./dist".into()),
            db_path: env::var("DB_PATH")
                .unwrap_or_else(|_| "/data/logdock.db".into()),
            base_path,
            container_label: env::var("CONTAINER_LABEL").ok(),
            admin_username: env::var("ADMIN_USERNAME")
                .unwrap_or_else(|_| "admin".into()),
            admin_password,
            jwt_secret,
        })
    }
}
