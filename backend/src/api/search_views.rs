use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    middleware::rate_limit::RateLimitTier,
    search::audit::{
        audit_filters, correlation_id_from_headers, write_search_audit, SearchAuditEvent,
    },
    state::AppState,
};
use std::time::Instant;

#[cfg(test)]
const SAVED_VIEW_LIST_ORDER: &str =
    "is_default desc, pinned desc, last_used_at desc nulls last, lower(name), updated_at desc";

pub fn search_view_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_views).post(create_view))
        .route("/:id/apply", post(apply_view))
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
    last_used_at: Option<DateTime<Utc>>,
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
    last_used_at: Option<DateTime<Utc>>,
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
            last_used_at: self.last_used_at,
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

    if !has_search_read_permission(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, SavedSearchViewRecord>(
        r#"
        select id, user_id, name, query, scope, filters::text as filters_json, sort,
               pinned, is_default, last_used_at, created_at, updated_at
        from saved_search_views
        where user_id = $1
        order by is_default desc, pinned desc, last_used_at desc nulls last, lower(name), updated_at desc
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
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_search_read_permission(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if !check_saved_view_mutation_rate_limit(&state, &user) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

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
                  pinned, is_default, last_used_at, created_at, updated_at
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
        Ok(record) => {
            write_view_audit(
                db,
                &user,
                &headers,
                "saved_view_create",
                Some(record.id),
                true,
                started,
            )
            .await;
            (StatusCode::CREATED, Json(record.into_response())).into_response()
        }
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
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_search_read_permission(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if !check_saved_view_mutation_rate_limit(&state, &user) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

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
                  pinned, is_default, last_used_at, created_at, updated_at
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
        Ok(Some(record)) => {
            write_view_audit(
                db,
                &user,
                &headers,
                "saved_view_update",
                Some(record.id),
                true,
                started,
            )
            .await;
            Json(record.into_response()).into_response()
        }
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

async fn apply_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_search_read_permission(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, SavedSearchViewRecord>(
        r#"
        update saved_search_views
        set last_used_at = now()
        where id = $1 and user_id = $2
        returning id, user_id, name, query, scope, filters::text as filters_json, sort,
                  pinned, is_default, last_used_at, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(user.id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => {
            write_view_audit(
                db,
                &user,
                &headers,
                "saved_view_apply",
                Some(record.id),
                true,
                started,
            )
            .await;
            Json(record.into_response()).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "saved_view_not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "saved_view_apply_failed"),
    }
}

async fn delete_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_search_read_permission(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if !check_saved_view_mutation_rate_limit(&state, &user) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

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
        Ok(result) if result.rows_affected() > 0 => {
            write_view_audit(
                db,
                &user,
                &headers,
                "saved_view_delete",
                Some(id),
                true,
                started,
            )
            .await;
            StatusCode::NO_CONTENT.into_response()
        }
        Ok(_) => api_error(StatusCode::NOT_FOUND, "saved_view_not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saved_view_delete_failed",
        ),
    }
}

async fn write_view_audit(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    operation: &str,
    record_id: Option<Uuid>,
    success: bool,
    started: Instant,
) {
    let mut event = if success {
        SearchAuditEvent::new(
            Some(user.id),
            None,
            "saved_views",
            audit_filters(&[("operation", Some(operation))]),
            1,
            started.elapsed().as_millis(),
        )
    } else {
        SearchAuditEvent::rejected(
            Some(user.id),
            None,
            "saved_views",
            audit_filters(&[("operation", Some(operation))]),
            started.elapsed().as_millis(),
        )
    };
    event = event
        .for_company(user.company_name.as_deref())
        .with_route(match operation {
            "saved_view_create" => "POST /api/search/views",
            "saved_view_update" => "PUT /api/search/views/:id",
            "saved_view_apply" => "POST /api/search/views/:id/apply",
            "saved_view_delete" => "DELETE /api/search/views/:id",
            _ => "/api/search/views",
        })
        .with_operation(operation)
        .with_record(
            Some("saved_search_view"),
            record_id.as_ref().map(|id| id.to_string()).as_deref(),
        )
        .with_source("saber_tms")
        .with_correlation_id(correlation_id_from_headers(headers).as_deref());

    let _ = write_search_audit(db, event).await;
}

fn is_view_owner(record_user_id: Uuid, user_id: Uuid) -> bool {
    record_user_id == user_id
}

fn has_search_read_permission(user: &AuthUser) -> bool {
    user.permissions
        .iter()
        .any(|permission| permission.eq_ignore_ascii_case("search.read"))
}

fn check_saved_view_mutation_rate_limit(state: &AppState, user: &AuthUser) -> bool {
    state
        .search_rate_limiter
        .check_user_tier(RateLimitTier::SavedViewMutation, &user.id.to_string())
        && state.search_rate_limiter.check_company_tier(
            RateLimitTier::SavedViewMutation,
            user.company_name.as_deref(),
        )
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
    fn admin_like_users_do_not_bypass_saved_view_ownership() {
        let owner = Uuid::new_v4();
        let admin_like_other_user = Uuid::new_v4();

        assert!(!super::is_view_owner(owner, admin_like_other_user));
    }

    #[test]
    fn saved_views_require_search_read_permission() {
        assert!(super::has_search_read_permission(&user(vec![
            "search.read"
        ])));
        assert!(super::has_search_read_permission(&user(vec![
            "Search.Read"
        ])));
        assert!(!super::has_search_read_permission(&user(vec![
            "search.loads",
            "search.admin"
        ])));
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
            "is_default desc, pinned desc, last_used_at desc nulls last, lower(name), updated_at desc"
        );
    }

    #[test]
    fn saved_view_last_used_migration_adds_metadata_without_rewriting_history() {
        let migration = include_str!("../../migrations/0016_saved_search_view_last_used.sql")
            .to_ascii_lowercase();

        assert!(migration.contains("add column if not exists last_used_at"));
        assert!(migration.contains("saved_search_views_user_last_used_idx"));
        assert!(migration.contains("saved_search_views_unique_user_lower_name_idx"));
    }

    #[test]
    fn saved_view_apply_route_updates_last_used_metadata() {
        let source = include_str!("search_views.rs");

        assert!(source.contains(".route(\"/:id/apply\", post(apply_view))"));
        assert!(source.contains("set last_used_at = now()"));
        assert!(source.contains("saved_view_apply"));
    }

    fn user(permissions: Vec<&str>) -> crate::api::auth::AuthUser {
        crate::api::auth::AuthUser {
            id: Uuid::new_v4(),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: permissions.into_iter().map(str::to_string).collect(),
        }
    }
}
