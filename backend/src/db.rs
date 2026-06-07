use std::sync::Mutex;

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};

use crate::config::Config;
use crate::models::{LogEntry, LogQuery, User, UserRole};

pub struct Database {
    conn: Mutex<Connection>,
    max_db_logs: usize,
}

impl Database {
    pub fn init(config: &Config) -> Result<Self> {
        let conn = Connection::open(&config.db_path)
            .context("Failed to open SQLite database")?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS logs (
                id TEXT PRIMARY KEY,
                container_id TEXT NOT NULL,
                container_name TEXT NOT NULL,
                timestamp TEXT NOT NULL,
                stream TEXT NOT NULL,
                data TEXT,
                raw TEXT NOT NULL,
                is_json INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_logs_container_id ON logs(container_id);
            CREATE INDEX IF NOT EXISTS idx_logs_timestamp ON logs(timestamp);
            CREATE INDEX IF NOT EXISTS idx_logs_container_timestamp ON logs(container_id, timestamp);

            CREATE TABLE IF NOT EXISTS users (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                username TEXT NOT NULL UNIQUE,
                password_hash TEXT NOT NULL,
                role TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS known_keys (
                container_id TEXT NOT NULL,
                key TEXT NOT NULL,
                PRIMARY KEY (container_id, key)
            );",
        )?;
        tracing::info!("SQLite database initialized");
        Ok(Self {
            conn: Mutex::new(conn),
            max_db_logs: config.max_db_logs,
        })
    }

    pub fn insert_log(&self, entry: &LogEntry) -> Result<()> {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let data_str = if entry.is_json {
            Some(entry.data.to_string())
        } else {
            None
        };
        conn.execute(
            "INSERT OR REPLACE INTO logs (id, container_id, container_name, timestamp, stream, data, raw, is_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                entry.id,
                entry.container_id,
                entry.container_name,
                entry.timestamp.to_rfc3339(),
                entry.stream,
                data_str,
                entry.raw,
                entry.is_json,
            ],
        )
        .context("Failed to insert log entry")?;

        if self.max_db_logs > 0 {
            self.rotate_logs(&conn)?;
        }

        Ok(())
    }

    fn rotate_logs(&self, conn: &Connection) -> Result<()> {
        let count: usize = conn
            .query_row("SELECT COUNT(*) FROM logs", [], |row| row.get(0))
            .unwrap_or(0);

        if count > self.max_db_logs {
            let excess = count - self.max_db_logs;
            conn.execute(
                "DELETE FROM logs WHERE id IN (
                    SELECT id FROM logs ORDER BY timestamp ASC LIMIT ?1
                )",
                params![excess],
            )
            .context("Failed to rotate logs")?;
            tracing::debug!(deleted = excess, "Rotated old log entries");
        }

        Ok(())
    }

    pub fn upsert_keys(&self, container_id: &str, keys: &[String]) -> Result<()> {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn
            .prepare("INSERT OR IGNORE INTO known_keys (container_id, key) VALUES (?1, ?2)")
            .context("Failed to prepare upsert_keys statement")?;

        for key in keys {
            stmt.execute(params![container_id, key])
                .context("Failed to insert key")?;
        }

        Ok(())
    }

    pub fn get_keys(&self, container_id: &str) -> Result<Vec<String>> {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn
            .prepare("SELECT key FROM known_keys WHERE container_id = ?1 ORDER BY key")
            .context("Failed to prepare get_keys statement")?;

        let keys = stmt
            .query_map(params![container_id], |row| row.get(0))?
            .collect::<Result<Vec<String>, _>>()
            .context("Failed to read keys")?;

        Ok(keys)
    }

    pub fn query_logs(&self, query: &LogQuery) -> Result<Vec<LogEntry>> {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());

        let mut sql = String::from("SELECT id, container_id, container_name, timestamp, stream, data, raw, is_json FROM logs WHERE 1=1");
        let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
        let mut param_idx = 1;

        if let Some(ref cid) = query.container_id {
            sql.push_str(&format!(" AND container_id = ?{param_idx}"));
            param_values.push(Box::new(cid.clone()));
            param_idx += 1;
        }

        if let Some(ref since) = query.since {
            sql.push_str(&format!(" AND timestamp >= ?{param_idx}"));
            param_values.push(Box::new(since.to_rfc3339()));
            param_idx += 1;
        }

        if let Some(ref until) = query.until {
            sql.push_str(&format!(" AND timestamp <= ?{param_idx}"));
            param_values.push(Box::new(until.to_rfc3339()));
            param_idx += 1;
        }

        if let Some(ref search) = query.search {
            sql.push_str(&format!(" AND raw LIKE ?{param_idx}"));
            param_values.push(Box::new(format!("%{search}%")));
            param_idx += 1;
        }

        if let Some(ref filters) = query.filters {
            if let Some(obj) = filters.as_object() {
                for (key, value) in obj {
                    sql.push_str(&format!(
                        " AND json_extract(data, ?{}) = ?{}",
                        param_idx,
                        param_idx + 1
                    ));
                    param_values.push(Box::new(format!("$.{key}")));
                    let val_str = match value {
                        serde_json::Value::String(s) => s.clone(),
                        other => other.to_string(),
                    };
                    param_values.push(Box::new(val_str));
                    param_idx += 2;
                }
            }
        }

        let limit = if query.limit == 0 { 100 } else { query.limit };
        sql.push_str(&format!(
            " ORDER BY timestamp DESC LIMIT ?{} OFFSET ?{}",
            param_idx,
            param_idx + 1
        ));
        param_values.push(Box::new(limit as i64));
        param_values.push(Box::new(query.offset as i64));

        let params_ref: Vec<&dyn rusqlite::types::ToSql> =
            param_values.iter().map(|b| b.as_ref()).collect();

        let mut stmt = conn.prepare(&sql).context("Failed to prepare query_logs")?;
        let rows = stmt
            .query_map(params_ref.as_slice(), |row| {
                let timestamp_str: String = row.get(3)?;
                let data_str: Option<String> = row.get(5)?;
                let is_json: bool = row.get(7)?;

                Ok(LogEntry {
                    id: row.get(0)?,
                    container_id: row.get(1)?,
                    container_name: row.get(2)?,
                    timestamp: timestamp_str
                        .parse::<DateTime<Utc>>()
                        .unwrap_or_default(),
                    stream: row.get(4)?,
                    data: if is_json {
                        data_str
                            .and_then(|s| serde_json::from_str(&s).ok())
                            .unwrap_or(serde_json::Value::Null)
                    } else {
                        serde_json::Value::Null
                    },
                    raw: row.get(6)?,
                    is_json,
                })
            })
            .context("Failed to execute query_logs")?;

        let entries = rows
            .collect::<Result<Vec<_>, _>>()
            .context("Failed to read log rows")?;

        Ok(entries)
    }

    // --- User methods ---

    pub fn create_admin_user(&self, username: &str, password_hash: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        conn.execute(
            "INSERT OR IGNORE INTO users (username, password_hash, role, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                username,
                password_hash,
                "Admin",
                chrono::Utc::now().to_rfc3339(),
            ],
        )
        .context("Failed to create admin user")?;
        Ok(())
    }

    pub fn get_user_by_username(&self, username: &str) -> Result<Option<User>> {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn
            .prepare("SELECT id, username, password_hash, role, created_at FROM users WHERE username = ?1")
            .context("Failed to prepare get_user_by_username")?;

        let mut rows = stmt
            .query_map(params![username], |row| {
                let role_str: String = row.get(3)?;
                Ok(User {
                    id: row.get(0)?,
                    username: row.get(1)?,
                    password_hash: row.get(2)?,
                    role: role_str.parse().unwrap_or(UserRole::ReadOnly),
                    created_at: row.get(4)?,
                })
            })
            .context("Failed to execute get_user_by_username")?;

        match rows.next() {
            Some(Ok(user)) => Ok(Some(user)),
            Some(Err(e)) => Err(e.into()),
            None => Ok(None),
        }
    }

    pub fn create_user(&self, username: &str, password_hash: &str, role: &UserRole) -> Result<User> {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let created_at = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO users (username, password_hash, role, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![username, password_hash, role.to_string(), created_at],
        )
        .context("Failed to create user")?;

        let id = conn.last_insert_rowid();
        Ok(User {
            id,
            username: username.to_string(),
            password_hash: password_hash.to_string(),
            role: role.clone(),
            created_at,
        })
    }

    pub fn update_user_password(&self, user_id: i64, new_password_hash: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        conn.execute(
            "UPDATE users SET password_hash = ?1 WHERE id = ?2",
            params![new_password_hash, user_id],
        )
        .context("Failed to update user password")?;
        Ok(())
    }

    pub fn delete_user(&self, user_id: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        conn.execute("DELETE FROM users WHERE id = ?1 AND role != 'Admin'", params![user_id])
            .context("Failed to delete user")?;
        Ok(())
    }

    pub fn list_users(&self) -> Result<Vec<User>> {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn
            .prepare("SELECT id, username, password_hash, role, created_at FROM users WHERE role != 'Admin' ORDER BY username")
            .context("Failed to prepare list_users")?;

        let users = stmt
            .query_map([], |row| {
                let role_str: String = row.get(3)?;
                Ok(User {
                    id: row.get(0)?,
                    username: row.get(1)?,
                    password_hash: row.get(2)?,
                    role: role_str.parse().unwrap_or(UserRole::ReadOnly),
                    created_at: row.get(4)?,
                })
            })
            .context("Failed to execute list_users")?
            .collect::<Result<Vec<_>, _>>()
            .context("Failed to read user rows")?;

        Ok(users)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use chrono::Utc;

    fn test_config() -> Config {
        Config {
            port: 8080,
            docker_socket: "/var/run/docker.sock".into(),
            buffer_size: 100,
            max_db_logs: 10,
            static_dir: "./dist".into(),
            db_path: ":memory:".into(),
            base_path: String::new(),
            container_label: None,
            admin_username: "admin".into(),
            admin_password: "admin".into(),
            jwt_secret: "test-secret".into(),
        }
    }

    fn make_entry(id: &str, container: &str, raw: &str, is_json: bool) -> LogEntry {
        LogEntry {
            id: id.into(),
            container_id: container.into(),
            container_name: container.into(),
            timestamp: Utc::now(),
            stream: "stdout".into(),
            data: if is_json {
                serde_json::from_str(raw).unwrap_or(serde_json::Value::Null)
            } else {
                serde_json::Value::Null
            },
            raw: raw.into(),
            is_json,
        }
    }

    #[test]
    fn test_insert_and_query_roundtrip() {
        let db = Database::init(&test_config()).unwrap();

        let entry = make_entry("id-1", "my-app", "hello world", false);
        db.insert_log(&entry).unwrap();

        let results = db
            .query_logs(&LogQuery {
                limit: 10,
                ..Default::default()
            })
            .unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "id-1");
        assert_eq!(results[0].raw, "hello world");
        assert!(!results[0].is_json);
    }

    #[test]
    fn test_insert_json_and_filter() {
        let db = Database::init(&test_config()).unwrap();

        let json_raw = r#"{"level":"error","msg":"fail"}"#;
        let entry = make_entry("id-json", "api", json_raw, true);
        db.insert_log(&entry).unwrap();

        let entry2 = make_entry("id-plain", "api", "just a line", false);
        db.insert_log(&entry2).unwrap();

        // Filter by JSON key
        let filters: serde_json::Value =
            serde_json::json!({"level": "error"});
        let results = db
            .query_logs(&LogQuery {
                filters: Some(filters),
                limit: 10,
                ..Default::default()
            })
            .unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "id-json");
    }

    #[test]
    fn test_search_in_raw() {
        let db = Database::init(&test_config()).unwrap();

        db.insert_log(&make_entry("a", "app", "error: something broke", false))
            .unwrap();
        db.insert_log(&make_entry("b", "app", "info: all good", false))
            .unwrap();

        let results = db
            .query_logs(&LogQuery {
                search: Some("error".into()),
                limit: 10,
                ..Default::default()
            })
            .unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "a");
    }

    #[test]
    fn test_container_filter() {
        let db = Database::init(&test_config()).unwrap();

        db.insert_log(&make_entry("1", "api", "log from api", false))
            .unwrap();
        db.insert_log(&make_entry("2", "worker", "log from worker", false))
            .unwrap();

        let results = db
            .query_logs(&LogQuery {
                container_id: Some("worker".into()),
                limit: 10,
                ..Default::default()
            })
            .unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].container_id, "worker");
    }

    #[test]
    fn test_rotation() {
        let config = Config {
            max_db_logs: 3,
            ..test_config()
        };
        let db = Database::init(&config).unwrap();

        for i in 0..5 {
            let mut entry = make_entry(&format!("id-{i}"), "app", &format!("line {i}"), false);
            // Space timestamps so rotation deletes the oldest
            entry.timestamp = Utc::now() + chrono::Duration::seconds(i as i64);
            db.insert_log(&entry).unwrap();
        }

        let results = db
            .query_logs(&LogQuery {
                limit: 100,
                ..Default::default()
            })
            .unwrap();

        assert_eq!(results.len(), 3);
        // Should keep the 3 most recent (id-2, id-3, id-4)
        let ids: Vec<&str> = results.iter().map(|e| e.id.as_str()).collect();
        assert!(ids.contains(&"id-4"));
        assert!(ids.contains(&"id-3"));
        assert!(ids.contains(&"id-2"));
    }

    #[test]
    fn test_upsert_and_get_keys() {
        let db = Database::init(&test_config()).unwrap();

        db.upsert_keys("c1", &["level".into(), "msg".into()])
            .unwrap();
        db.upsert_keys("c1", &["level".into(), "service".into()])
            .unwrap();

        let keys = db.get_keys("c1").unwrap();
        assert_eq!(keys, vec!["level", "msg", "service"]);
    }

    #[test]
    fn test_query_default_limit() {
        let db = Database::init(&test_config()).unwrap();

        // limit=0 should default to 100
        let results = db
            .query_logs(&LogQuery::default())
            .unwrap();

        assert_eq!(results.len(), 0); // empty db, but no error
    }

    #[test]
    fn test_create_admin_and_get_user() {
        let db = Database::init(&test_config()).unwrap();
        db.create_admin_user("admin", "$2b$12$fakehash").unwrap();

        let user = db.get_user_by_username("admin").unwrap().unwrap();
        assert_eq!(user.username, "admin");
        assert_eq!(user.role, UserRole::Admin);

        // INSERT OR IGNORE — second call should not fail
        db.create_admin_user("admin", "$2b$12$otherhash").unwrap();
        let user2 = db.get_user_by_username("admin").unwrap().unwrap();
        assert_eq!(user2.password_hash, "$2b$12$fakehash"); // unchanged
    }

    #[test]
    fn test_create_and_list_users() {
        let db = Database::init(&test_config()).unwrap();
        db.create_admin_user("admin", "hash").unwrap();

        db.create_user("viewer1", "hash1", &UserRole::ReadOnly).unwrap();
        db.create_user("viewer2", "hash2", &UserRole::ReadOnly).unwrap();

        let users = db.list_users().unwrap();
        assert_eq!(users.len(), 2);
        // list_users excludes admin
        assert!(users.iter().all(|u| u.role == UserRole::ReadOnly));
    }

    #[test]
    fn test_delete_user_prevents_admin_deletion() {
        let db = Database::init(&test_config()).unwrap();
        db.create_admin_user("admin", "hash").unwrap();
        let admin = db.get_user_by_username("admin").unwrap().unwrap();

        // Attempt to delete admin — query has WHERE role != 'Admin'
        db.delete_user(admin.id).unwrap();
        let still_exists = db.get_user_by_username("admin").unwrap();
        assert!(still_exists.is_some());
    }

    #[test]
    fn test_update_user_password() {
        let db = Database::init(&test_config()).unwrap();
        let user = db.create_user("testuser", "oldhash", &UserRole::ReadOnly).unwrap();

        db.update_user_password(user.id, "newhash").unwrap();
        let updated = db.get_user_by_username("testuser").unwrap().unwrap();
        assert_eq!(updated.password_hash, "newhash");
    }
}
