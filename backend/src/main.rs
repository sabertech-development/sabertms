mod domain;

use axum::{
    body::Body,
    http::{header, HeaderValue, Response, StatusCode, Uri},
    routing::get,
    Json, Router,
};
use std::{
    net::SocketAddr,
    path::{Path, PathBuf},
};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info,tower_http=info")
        .init();

    let app = Router::new()
        .route("/api/health", get(health))
        .fallback(spa_or_asset);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind local server");

    println!("Broker dashboard running at http://{addr}");
    axum::serve(listener, app).await.expect("run server");
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "broker-dashboard"
    }))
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
