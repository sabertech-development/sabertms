use axum::{routing::get, Router};

use crate::{
    api::{
        auth::auth_routes, loadboard::loadboard_routes, search::search_routes,
        search_views::search_view_routes,
    },
    state::AppState,
};

pub mod auth;
pub mod loadboard;
pub mod search;
pub mod search_types;
pub mod search_views;

pub fn api_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .nest("/auth", auth_routes())
        .nest("/loadboard", loadboard_routes())
        .nest("/search/views", search_view_routes())
        .nest("/search", search_routes())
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
