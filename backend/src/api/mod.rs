use axum::{routing::get, Router};

use crate::{
    api::{
        auth::auth_routes, carriers::carrier_routes, contacts::contact_routes,
        customers::customer_routes, documents::document_routes, invoices::invoice_routes,
        loadboard::loadboard_routes, locations::location_routes, messages::message_routes,
        recent_searches::recent_search_routes, search::search_routes,
        search_alerts::search_alert_routes, search_quality::search_quality_routes,
        search_views::search_view_routes, tasks::task_routes,
    },
    state::AppState,
};

pub mod auth;
pub mod carriers;
pub mod contacts;
pub mod customers;
pub mod documents;
pub mod invoices;
pub mod loadboard;
pub mod locations;
pub mod messages;
pub mod recent_searches;
pub mod search;
pub mod search_alerts;
pub mod search_quality;
pub mod search_types;
pub mod search_views;
pub mod tasks;

pub fn api_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .nest("/auth", auth_routes())
        .nest("/customers", customer_routes())
        .nest("/carriers", carrier_routes())
        .nest("/locations", location_routes())
        .nest("/contacts", contact_routes())
        .nest("/documents", document_routes())
        .nest("/messages", message_routes())
        .nest("/tasks", task_routes())
        .nest("/accounting/invoices", invoice_routes())
        .nest("/loadboard", loadboard_routes())
        .nest("/search/recent", recent_search_routes())
        .nest("/search/alerts", search_alert_routes())
        .nest("/search/quality", search_quality_routes())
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
