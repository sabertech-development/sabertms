use axum::{routing::get, Router};

use crate::{api::auth::auth_routes, state::AppState};

pub mod auth;

pub fn api_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .nest("/auth", auth_routes())
}

async fn health(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "status": "ok",
        "service": "broker-dashboard",
        "database": state.db.is_some()
    }))
}
