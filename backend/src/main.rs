mod api;
mod auth;
mod buffer;
mod collector;
mod config;
mod db;
mod docker;
mod middleware;
mod models;
mod ws;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use axum::http::StatusCode;
use axum::routing::get;
use axum::Router;

use tokio::sync::{broadcast, RwLock};
use tower::ServiceBuilder;
use tower_http::services::{ServeDir, ServeFile};

use buffer::RingBuffer;
use config::Config;
use db::Database;
use docker::DockerClient;
use models::WsMessage;

pub struct AppState {
    pub config: Config,
    pub docker: DockerClient,
    pub db: Database,
    pub buffer: RwLock<RingBuffer>,
    pub tx: broadcast::Sender<WsMessage>,
    pub known_keys: RwLock<HashMap<String, HashSet<String>>>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_ansi(false)
        .init();

    let config = Config::from_env()?;
    let docker = DockerClient::new(&config.docker_socket)?;
    let db = Database::init(&config)?;

    // Create admin user on startup
    let admin_hash = auth::hash_password(&config.admin_password)?;
    db.create_admin_user(&config.admin_username, &admin_hash)?;
    tracing::info!(username = %config.admin_username, "Admin user ensured");

    let buffer = RwLock::new(RingBuffer::new(config.buffer_size));
    let (tx, _rx) = broadcast::channel::<WsMessage>(1024);

    let static_dir = config.static_dir.clone();

    let state = Arc::new(AppState {
        config,
        docker,
        db,
        buffer,
        tx,
        known_keys: RwLock::new(HashMap::new()),
    });

    // Spawn collector
    let collector_state = Arc::clone(&state);
    tokio::spawn(async move {
        collector::run(collector_state).await;
    });

    // Serve the SPA: static assets from STATIC_DIR, falling back to index.html
    // for unknown paths so client-side routes (e.g. /login) survive a refresh.
    // ServeDir serves index.html on a miss but tags it 404; remap that to 200 so
    // deep-link refreshes return a clean status (assets keep their real status).
    let index_html = format!("{static_dir}/index.html");
    let static_service = ServiceBuilder::new()
        .map_response(|mut res: axum::http::Response<_>| {
            if res.status() == StatusCode::NOT_FOUND {
                *res.status_mut() = StatusCode::OK;
            }
            res
        })
        .service(ServeDir::new(&static_dir).not_found_service(ServeFile::new(index_html)));
    let app_inner = api::router(state.clone())
        .merge(ws::router(state.clone()))
        .fallback_service(static_service);
    let base = state.config.base_path.clone();
    let app = if base.is_empty() {
        app_inner
    } else {
        let health = Router::new().route("/healthz", get(|| async { StatusCode::OK }));
        Router::new().nest(&base, app_inner).merge(health)
    };

    let addr = format!("0.0.0.0:{}", state.config.port);
    tracing::info!("Starting LogDock on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
