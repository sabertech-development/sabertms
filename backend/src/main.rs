#![recursion_limit = "256"]
#![allow(dead_code)]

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
    http::{header, HeaderMap, HeaderValue, Response, StatusCode, Uri},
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
    if let (Some(pool), Some(password)) = (&db, config.seeded_sabertech_admin_password()) {
        db::activate_seeded_sabertech_admin(pool, password)
            .await
            .expect("activate seeded Saber Tech admin account");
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

async fn spa_or_asset(headers: HeaderMap, uri: Uri) -> Response<Body> {
    let dist = Path::new("frontend/dist");
    let requested = uri.path().trim_start_matches('/');
    let file_path = if requested.is_empty() {
        dist.join("index.html")
    } else {
        dist.join(requested)
    };

    let accepts_gzip = accepts_gzip(&headers);
    if file_path.is_file() {
        file_response(file_path, accepts_gzip).await
    } else {
        file_response(dist.join("index.html"), accepts_gzip).await
    }
}

async fn file_response(path: PathBuf, accepts_gzip: bool) -> Response<Body> {
    let gzip_path = gzip_path(&path);
    let serve_gzip = should_serve_gzip(&path, accepts_gzip, gzip_path.is_file());
    let read_path = if serve_gzip { &gzip_path } else { &path };

    match tokio::fs::read(read_path).await {
        Ok(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, content_type(&path))
            .header(header::CACHE_CONTROL, cache_control(&path))
            .header(header::VARY, HeaderValue::from_static("Accept-Encoding"))
            .header(
                header::CONTENT_ENCODING,
                if serve_gzip {
                    HeaderValue::from_static("gzip")
                } else {
                    HeaderValue::from_static("identity")
                },
            )
            .body(Body::from(bytes))
            .expect("build file response"),
        Err(_) => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::from("not found"))
            .expect("build not found response"),
    }
}

fn accepts_gzip(headers: &HeaderMap) -> bool {
    headers
        .get(header::ACCEPT_ENCODING)
        .and_then(|value| value.to_str().ok())
        .map(|value| {
            value
                .split(',')
                .any(|encoding| encoding.trim().eq_ignore_ascii_case("gzip"))
        })
        .unwrap_or(false)
}

fn gzip_path(path: &Path) -> PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(".gz");
    PathBuf::from(value)
}

fn should_serve_gzip(path: &Path, accepts_gzip: bool, gzip_exists: bool) -> bool {
    gzip_exists && (accepts_gzip || is_wasm(path))
}

fn is_wasm(path: &Path) -> bool {
    path.extension().and_then(|extension| extension.to_str()) == Some("wasm")
}

fn cache_control(path: &Path) -> HeaderValue {
    if path.file_name().and_then(|name| name.to_str()) == Some("index.html") {
        HeaderValue::from_static("no-cache")
    } else {
        HeaderValue::from_static("public, max-age=31536000, immutable")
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

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn accepts_gzip_detects_browser_header() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::ACCEPT_ENCODING,
            HeaderValue::from_static("br, gzip, deflate"),
        );

        assert!(accepts_gzip(&headers));
    }

    #[test]
    fn gzip_path_appends_without_losing_asset_extension() {
        assert_eq!(
            gzip_path(Path::new("frontend/dist/app_bg.wasm")),
            PathBuf::from("frontend/dist/app_bg.wasm.gz")
        );
    }

    #[test]
    fn cache_control_keeps_index_fresh_and_assets_immutable() {
        assert_eq!(
            cache_control(Path::new("frontend/dist/index.html")),
            HeaderValue::from_static("no-cache")
        );
        assert_eq!(
            cache_control(Path::new("frontend/dist/app_bg.wasm")),
            HeaderValue::from_static("public, max-age=31536000, immutable")
        );
    }

    #[tokio::test]
    async fn wasm_response_uses_precompressed_asset_when_encoding_header_is_missing() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("broker-wasm-static-test-{unique}"));
        tokio::fs::create_dir_all(&dir)
            .await
            .expect("create static test directory");
        let wasm_path = dir.join("app_bg.wasm");
        let gzip_path = dir.join("app_bg.wasm.gz");
        tokio::fs::write(&wasm_path, b"uncompressed wasm")
            .await
            .expect("write wasm");
        tokio::fs::write(&gzip_path, b"precompressed wasm")
            .await
            .expect("write compressed wasm");

        let response = file_response(wasm_path, false).await;

        assert_eq!(
            response.headers().get(header::CONTENT_ENCODING),
            Some(&HeaderValue::from_static("gzip"))
        );
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("read static response body");
        assert_eq!(&body[..], b"precompressed wasm");

        tokio::fs::remove_dir_all(&dir)
            .await
            .expect("remove static test directory");
    }
}
