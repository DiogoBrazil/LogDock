use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post, put};
use axum::{Extension, Json, Router};
use serde::Deserialize;

use crate::auth::{self, Claims};
use crate::middleware::{admin_middleware, auth_middleware};
use crate::models::{
    ChangePasswordRequest, ContainerInfo, CreateUserRequest, LogEntry, LogQuery, LoginRequest,
    LoginResponse, User, UserRole,
};
use crate::AppState;

pub fn router(state: Arc<AppState>) -> Router {
    let public = Router::new()
        .route("/api/auth/login", post(login))
        .route("/healthz", get(healthz))
        .with_state(state.clone());

    let admin_routes = Router::new()
        .route("/api/users", get(list_users).post(create_user))
        .route("/api/users/{id}", delete(delete_user))
        .layer(axum::middleware::from_fn(admin_middleware))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .with_state(state.clone());

    let authed_routes = Router::new()
        .route("/api/users/me/password", put(change_password))
        .route("/api/containers", get(get_containers))
        .route("/api/logs", get(get_logs))
        .route("/api/keys", get(get_keys))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .with_state(state);

    public.merge(admin_routes).merge(authed_routes)
}

async fn healthz() -> StatusCode {
    StatusCode::OK
}

// --- Auth endpoints ---

async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, String)> {
    let user = state
        .db
        .get_user_by_username(&req.username)
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to query user");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal error".to_string(),
            )
        })?
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "Invalid credentials".to_string()))?;

    let valid = auth::verify_password(&req.password, &user.password_hash).map_err(|e| {
        tracing::error!(error = %e, "Password verify error");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal error".to_string(),
        )
    })?;

    if !valid {
        return Err((StatusCode::UNAUTHORIZED, "Invalid credentials".to_string()));
    }

    let token = auth::generate_jwt(&user.username, &user.role, &state.config.jwt_secret)
        .map_err(|e| {
            tracing::error!(error = %e, "JWT generation error");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal error".to_string(),
            )
        })?;

    Ok(Json(LoginResponse {
        token,
        username: user.username,
        role: user.role,
    }))
}

// --- User management (admin only) ---

async fn list_users(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<User>>, (StatusCode, String)> {
    let users = state.db.list_users().map_err(|e| {
        tracing::error!(error = %e, "Failed to list users");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to list users".to_string(),
        )
    })?;
    Ok(Json(users))
}

async fn create_user(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<User>), (StatusCode, String)> {
    if req.username.is_empty() || req.password.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Username and password are required".to_string(),
        ));
    }

    let existing = state.db.get_user_by_username(&req.username).map_err(|e| {
        tracing::error!(error = %e, "Failed to check existing user");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal error".to_string(),
        )
    })?;

    if existing.is_some() {
        return Err((StatusCode::CONFLICT, "Username already exists".to_string()));
    }

    let hash = auth::hash_password(&req.password).map_err(|e| {
        tracing::error!(error = %e, "Hash error");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal error".to_string(),
        )
    })?;

    let user = state
        .db
        .create_user(&req.username, &hash, &UserRole::ReadOnly)
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to create user");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to create user".to_string(),
            )
        })?;

    Ok((StatusCode::CREATED, Json(user)))
}

async fn delete_user(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    state.db.delete_user(id).map_err(|e| {
        tracing::error!(error = %e, "Failed to delete user");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to delete user".to_string(),
        )
    })?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Authenticated user endpoints ---

async fn change_password(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<ChangePasswordRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let user = state
        .db
        .get_user_by_username(&claims.sub)
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to query user");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal error".to_string(),
            )
        })?
        .ok_or_else(|| (StatusCode::NOT_FOUND, "User not found".to_string()))?;

    let valid =
        auth::verify_password(&req.current_password, &user.password_hash).map_err(|e| {
            tracing::error!(error = %e, "Password verify error");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal error".to_string(),
            )
        })?;

    if !valid {
        return Err((
            StatusCode::UNAUTHORIZED,
            "Current password is incorrect".to_string(),
        ));
    }

    let new_hash = auth::hash_password(&req.new_password).map_err(|e| {
        tracing::error!(error = %e, "Hash error");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal error".to_string(),
        )
    })?;

    state.db.update_user_password(user.id, &new_hash).map_err(|e| {
        tracing::error!(error = %e, "Failed to update password");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to update password".to_string(),
        )
    })?;

    Ok(StatusCode::NO_CONTENT)
}

// --- Existing endpoints ---

async fn get_containers(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<ContainerInfo>>, (StatusCode, String)> {
    let label_filter = state.config.container_label.as_deref();
    let containers = state
        .docker
        .list_containers(label_filter)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to list containers");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to list containers".to_string(),
            )
        })?;

    Ok(Json(containers))
}

#[derive(Debug, Deserialize)]
struct LogQueryParams {
    container_id: Option<String>,
    search: Option<String>,
    since: Option<String>,
    filters: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
}

async fn get_logs(
    State(state): State<Arc<AppState>>,
    Query(params): Query<LogQueryParams>,
) -> Result<Json<Vec<LogEntry>>, (StatusCode, String)> {
    let filters = match params.filters {
        Some(ref s) => match serde_json::from_str(s) {
            Ok(v) => Some(v),
            Err(_) => {
                return Err((
                    StatusCode::BAD_REQUEST,
                    "Invalid filters JSON".to_string(),
                ));
            }
        },
        None => None,
    };

    let since = match params.since {
        Some(ref s) => match s.parse::<chrono::DateTime<chrono::Utc>>() {
            Ok(ts) => Some(ts),
            Err(_) => {
                return Err((
                    StatusCode::BAD_REQUEST,
                    "Invalid since timestamp".to_string(),
                ));
            }
        },
        None => None,
    };

    let query = LogQuery {
        container_id: params.container_id,
        search: params.search,
        since,
        filters,
        limit: params.limit.unwrap_or(100),
        offset: params.offset.unwrap_or(0),
        ..Default::default()
    };

    let logs = state.db.query_logs(&query).map_err(|e| {
        tracing::error!(error = %e, "Failed to query logs");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to query logs".to_string(),
        )
    })?;

    Ok(Json(logs))
}

#[derive(Debug, Deserialize)]
struct KeysQueryParams {
    container_id: Option<String>,
}

async fn get_keys(
    State(state): State<Arc<AppState>>,
    Query(params): Query<KeysQueryParams>,
) -> Result<Json<Vec<String>>, (StatusCode, String)> {
    let container_id = match params.container_id {
        Some(id) => id,
        None => {
            return Err((
                StatusCode::BAD_REQUEST,
                "container_id is required".to_string(),
            ));
        }
    };

    let keys = state.db.get_keys(&container_id).map_err(|e| {
        tracing::error!(error = %e, container_id = %container_id, "Failed to get keys");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to get keys".to_string(),
        )
    })?;

    Ok(Json(keys))
}
