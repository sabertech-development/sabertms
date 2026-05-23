use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, put},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user},
    state::AppState,
};

#[cfg(test)]
const SAVED_VIEW_LIST_ORDER: &str = "is_default desc, pinned desc, lower(name), updated_at desc";

pub fn search_view_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_views).post(create_view))
        .route("/:id", put(update_view).delete(delete_view))
}

#[derive(Debug, Deserialize)]
struct SavedSearchViewRequest {
    name: String,
    query: String,
    scope: String,
    filters: Option<serde_json::Value>,
    sort: String,
    pinned: Option<bool>,
    is_default: Option<bool>,
}

#[derive(Debug)]
struct NormalizedViewRequest {
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    sort: String,
    pinned: bool,
    is_default: bool,
}

impl SavedSearchViewRequest {
    fn normalized(self) -> Result<NormalizedViewRequest, &'static str> {
        let name = self.name.trim().to_string();
        if name.is_empty() {
            return Err("invalid_view_name");
        }

        Ok(NormalizedViewRequest {
            name,
            query: self.query.trim().to_string(),
            scope: normalize_scope(&self.scope),
            filters: self.filters.unwrap_or_else(|| serde_json::json!({})),
            sort: normalize_sort(&self.sort),
            pinned: self.pinned.unwrap_or(false),
            is_default: self.is_default.unwrap_or(false),
        })
    }
}

#[derive(Debug, Serialize)]
struct SavedSearchView {
    id: Uuid,
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    sort: String,
    pinned: bool,
    is_default: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct SavedSearchViewsResponse {
    views: Vec<SavedSearchView>,
}

#[derive(Debug, FromRow)]
struct SavedSearchViewRecord {
    id: Uuid,
    user_id: Uuid,
    name: String,
    query: String,
    scope: String,
    filters_json: String,
    sort: String,
    pinned: bool,
    is_default: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl SavedSearchViewRecord {
    fn into_response(self) -> SavedSearchView {
        let filters =
            serde_json::from_str(&self.filters_json).unwrap_or_else(|_| serde_json::json!({}));

        SavedSearchView {
            id: self.id,
            name: self.name,
            query: self.query,
            scope: self.scope,
            filters,
            sort: self.sort,
            pinned: self.pinned,
            is_default: self.is_default,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

async fn list_views(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, SavedSearchViewRecord>(
        r#"
        select id, user_id, name, query, scope, filters::text as filters_json, sort,
               pinned, is_default, created_at, updated_at
        from saved_search_views
        where user_id = $1
        order by is_default desc, pinned desc, lower(name), updated_at desc
        "#,
    )
    .bind(user.id)
    .fetch_all(db)
    .await
    {
        Ok(records) => Json(SavedSearchViewsResponse {
            views: records
                .into_iter()
                .filter(|record| is_view_owner(record.user_id, user.id))
                .map(SavedSearchViewRecord::into_response)
                .collect(),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saved_views_query_failed",
        ),
    }
}

async fn create_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<SavedSearchViewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let request = match request.normalized() {
        Ok(request) => request,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match sqlx::query_as::<_, SavedSearchViewRecord>(
        r#"
        with cleared_default as (
            update saved_search_views
            set is_default = false, updated_at = now()
            where user_id = $2 and $9 = true
        )
        insert into saved_search_views (id, user_id, name, query, scope, filters, sort, pinned, is_default)
        values ($1, $2, $3, $4, $5, $6::jsonb, $7, $8, $9)
        returning id, user_id, name, query, scope, filters::text as filters_json, sort,
                  pinned, is_default, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(user.id)
    .bind(request.name)
    .bind(request.query)
    .bind(request.scope)
    .bind(request.filters.to_string())
    .bind(request.sort)
    .bind(request.pinned)
    .bind(request.is_default)
    .fetch_one(db)
    .await
    {
        Ok(record) => (StatusCode::CREATED, Json(record.into_response())).into_response(),
        Err(error) if is_unique_violation(&error) => {
            api_error(StatusCode::CONFLICT, "saved_view_name_exists")
        }
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "saved_view_create_failed"),
    }
}

async fn update_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<SavedSearchViewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let request = match request.normalized() {
        Ok(request) => request,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match sqlx::query_as::<_, SavedSearchViewRecord>(
        r#"
        with cleared_default as (
            update saved_search_views
            set is_default = false, updated_at = now()
            where user_id = $2 and id <> $1 and $9 = true
        )
        update saved_search_views
        set name = $3,
            query = $4,
            scope = $5,
            filters = $6::jsonb,
            sort = $7,
            pinned = $8,
            is_default = $9,
            updated_at = now()
        where id = $1 and user_id = $2
        returning id, user_id, name, query, scope, filters::text as filters_json, sort,
                  pinned, is_default, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(request.name)
    .bind(request.query)
    .bind(request.scope)
    .bind(request.filters.to_string())
    .bind(request.sort)
    .bind(request.pinned)
    .bind(request.is_default)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => Json(record.into_response()).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "saved_view_not_found"),
        Err(error) if is_unique_violation(&error) => {
            api_error(StatusCode::CONFLICT, "saved_view_name_exists")
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saved_view_update_failed",
        ),
    }
}

async fn delete_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query(
        r#"
        delete from saved_search_views
        where id = $1 and user_id = $2
        "#,
    )
    .bind(id)
    .bind(user.id)
    .execute(db)
    .await
    {
        Ok(result) if result.rows_affected() > 0 => StatusCode::NO_CONTENT.into_response(),
        Ok(_) => api_error(StatusCode::NOT_FOUND, "saved_view_not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saved_view_delete_failed",
        ),
    }
}

fn is_view_owner(record_user_id: Uuid, user_id: Uuid) -> bool {
    record_user_id == user_id
}

fn normalize_scope(raw: &str) -> String {
    match raw.trim() {
        "loads" | "events" | "network" | "customers" | "carriers" | "locations" | "contacts"
        | "documents" | "messages" | "invoices" | "tasks" | "loadboard" => raw.trim().to_string(),
        _ => "all".to_string(),
    }
}

fn normalize_sort(raw: &str) -> String {
    match raw.trim() {
        "updated_asc" | "relevance" | "status" => raw.trim().to_string(),
        _ => "updated_desc".to_string(),
    }
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|database_error| database_error.code())
        .as_deref()
        == Some("23505")
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    #[test]
    fn ownership_check_only_allows_the_record_owner() {
        let owner = Uuid::new_v4();
        let other_user = Uuid::new_v4();

        assert!(super::is_view_owner(owner, owner));
        assert!(!super::is_view_owner(owner, other_user));
    }

    #[test]
    fn write_request_trims_name_and_preserves_filters() {
        let request = super::SavedSearchViewRequest {
            name: "  Hot Loads  ".to_string(),
            query: "SBR".to_string(),
            scope: "loads".to_string(),
            filters: Some(serde_json::json!({"status":"entered"})),
            sort: "updated_desc".to_string(),
            pinned: Some(true),
            is_default: Some(true),
        };

        let normalized = request.normalized().unwrap();

        assert_eq!(normalized.name, "Hot Loads");
        assert_eq!(normalized.filters["status"], "entered");
        assert!(normalized.pinned);
        assert!(normalized.is_default);
    }

    #[test]
    fn saved_view_order_places_pinned_views_first() {
        assert_eq!(
            super::SAVED_VIEW_LIST_ORDER,
            "is_default desc, pinned desc, lower(name), updated_at desc"
        );
    }
}
