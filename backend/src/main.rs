#![recursion_limit = "256"]

mod api;
mod config;
mod db;
mod domain;
mod loadboard;
mod middleware;
mod search;
mod state;

use axum::{
    body::Body,
    http::{header, HeaderValue, Response, StatusCode, Uri},
    Router,
};
use config::AppConfig;
use state::AppState;
use std::path::{Path, PathBuf};
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info,tower_http=info")
        .init();

    let config = AppConfig::from_env();
    if let Err(errors) = config.validate_operations_production_startup() {
        tracing::error!(
            "{}",
            AppConfig::operations_production_error_message(&errors)
        );
        std::process::exit(78);
    }

    let db = db::connect(
        config.database_url.as_deref(),
        config.database_schema.as_deref(),
    )
    .await
    .expect("connect to configured database");

    if config.run_migrations {
        if let Some(pool) = &db {
            db::run_migrations(pool)
                .await
                .expect("run configured database migrations");
        }
    }
    if let (Some(pool), Some(password)) = (&db, config.dev_admin_password.as_deref()) {
        db::activate_developer_admin(pool, password)
            .await
            .expect("activate developer admin account");
    }

    let state = AppState {
        config: config.clone(),
        db,
        search_rate_limiter: Default::default(),
        loadboard_client: loadboard::client::LoadboardClient::new(&config.loadboard_base_url, None),
    };

    let app = Router::new()
        .nest("/api", api::api_routes(state.clone()))
        .fallback(spa_or_asset)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = config.bind_addr;
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind local server");

    println!("Broker dashboard running at http://{addr}");
    axum::serve(listener, app).await.expect("run server");
}

async fn spa_or_asset(uri: Uri) -> Response<Body> {
    let dist = Path::new("frontend/dist");
    let requested = uri.path().trim_start_matches('/');
    let file_path = if requested.is_empty() {
        dist.join("index.html")
    } else {
        dist.join(requested)
    };

    if file_path.is_file() {
        file_response(file_path).await
    } else {
        file_response(dist.join("index.html")).await
    }
}

async fn file_response(path: PathBuf) -> Response<Body> {
    match tokio::fs::read(&path).await {
        Ok(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, content_type(&path))
            .body(Body::from(bytes))
            .expect("build file response"),
        Err(_) => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::from("not found"))
            .expect("build not found response"),
    }
}

fn content_type(path: &Path) -> HeaderValue {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("html") => HeaderValue::from_static("text/html; charset=utf-8"),
        Some("css") => HeaderValue::from_static("text/css; charset=utf-8"),
        Some("js") => HeaderValue::from_static("text/javascript; charset=utf-8"),
        Some("wasm") => HeaderValue::from_static("application/wasm"),
        Some("svg") => HeaderValue::from_static("image/svg+xml"),
        _ => HeaderValue::from_static("application/octet-stream"),
    }
}
