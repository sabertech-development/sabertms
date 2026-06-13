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
        .route("/:id/reset", post(reset_view))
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
    view_scope: Option<String>,
    team_key: Option<String>,
    default_source: Option<String>,
    change_reason: Option<String>,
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
    view_scope: SavedSearchViewScope,
    team_key: Option<String>,
    default_source: SavedViewDefaultSource,
    change_reason: String,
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
            view_scope: SavedSearchViewScope::from_raw(self.view_scope.as_deref()),
            team_key: normalize_team_key(self.team_key.as_deref()),
            default_source: SavedViewDefaultSource::from_raw(self.default_source.as_deref()),
            change_reason: normalize_change_reason(self.change_reason.as_deref())?,
        })
    }
}

#[derive(Debug, Deserialize)]
struct SavedSearchViewResetRequest {
    change_reason: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SavedViewDefaultSource {
    User,
    System,
}

impl SavedViewDefaultSource {
    fn from_raw(raw: Option<&str>) -> Self {
        match raw.unwrap_or_default().trim().to_ascii_lowercase().as_str() {
            "system" => Self::System,
            _ => Self::User,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::System => "system",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SavedSearchViewScope {
    Personal,
    Team,
    Company,
}

impl SavedSearchViewScope {
    fn from_raw(raw: Option<&str>) -> Self {
        match raw.unwrap_or_default().trim().to_ascii_lowercase().as_str() {
            "team" => Self::Team,
            "company" => Self::Company,
            _ => Self::Personal,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Personal => "personal",
            Self::Team => "team",
            Self::Company => "company",
        }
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
    view_scope: String,
    owner_label: String,
    team_key: Option<String>,
    editable: bool,
    modified_by_label: String,
    modified_at: DateTime<Utc>,
    default_source: String,
    change_reason: String,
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
    view_scope: String,
    owner_label: Option<String>,
    team_key: Option<String>,
    modified_by_label: Option<String>,
    modified_at: Option<DateTime<Utc>>,
    default_source: String,
    change_reason: Option<String>,
    last_used_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl SavedSearchViewRecord {
    fn view_scope(&self) -> SavedSearchViewScope {
        SavedSearchViewScope::from_raw(Some(&self.view_scope))
    }

    fn into_response(self, user: &AuthUser) -> SavedSearchView {
        let filters =
            serde_json::from_str(&self.filters_json).unwrap_or_else(|_| serde_json::json!({}));
        let view_scope = self.view_scope();
        let editable = can_edit_saved_view(view_scope, self.user_id, user);

        SavedSearchView {
            id: self.id,
            name: self.name,
            query: self.query,
            scope: self.scope,
            filters,
            sort: self.sort,
            pinned: self.pinned,
            is_default: self.is_default,
            view_scope: view_scope.as_str().to_string(),
            owner_label: self
                .owner_label
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| "Owner".to_string()),
            team_key: self.team_key,
            editable,
            modified_by_label: self
                .modified_by_label
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| "Owner".to_string()),
            modified_at: self.modified_at.unwrap_or(self.updated_at),
            default_source: SavedViewDefaultSource::from_raw(Some(&self.default_source))
                .as_str()
                .to_string(),
            change_reason: self
                .change_reason
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| "Initial saved view".to_string()),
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
               pinned, is_default, coalesce(view_scope, 'personal') as view_scope,
               owner_label, team_key, modified_by_label, modified_at,
               coalesce(default_source, 'user') as default_source, change_reason,
               last_used_at, created_at, updated_at
        from saved_search_views
        where
            (user_id = $1)
            or (
                company_name is not null
                and company_name = $2
                and coalesce(view_scope, 'personal') in ('team', 'company')
            )
        order by is_default desc, pinned desc, last_used_at desc nulls last, lower(name), updated_at desc
        "#,
    )
    .bind(user.id)
    .bind(user.company_name.as_deref())
    .fetch_all(db)
    .await
    {
        Ok(records) => Json(SavedSearchViewsResponse {
            views: records
                .into_iter()
                .filter(|record| can_read_saved_view(record.view_scope(), record.user_id, &user))
                .filter(|record| can_use_saved_view_search_scope(&user, &record.scope))
                .map(|record| record.into_response(&user))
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
    if !can_use_saved_view_search_scope(&user, &request.scope) {
        return api_error(StatusCode::FORBIDDEN, "saved_view_scope_forbidden");
    }
    if request.view_scope != SavedSearchViewScope::Personal && user.company_name.is_none() {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    }
    if request.view_scope != SavedSearchViewScope::Personal && !can_manage_shared_saved_views(&user)
    {
        return api_error(StatusCode::FORBIDDEN, "saved_view_shared_not_permitted");
    }

    match sqlx::query_as::<_, SavedSearchViewRecord>(
        r#"
        with cleared_default as (
            update saved_search_views
            set is_default = false, updated_at = now()
            where company_name is not distinct from $10
              and coalesce(view_scope, 'personal') = $11
              and (($11 = 'personal' and user_id = $2) or $11 <> 'personal')
              and $9 = true
        )
        insert into saved_search_views (
            id, user_id, name, query, scope, filters, sort, pinned, is_default,
            company_name, view_scope, owner_label, team_key,
            modified_by_label, modified_at, default_source, change_reason
        )
        values ($1, $2, $3, $4, $5, $6::jsonb, $7, $8, $9, $10, $11, $12, $13, $14, now(), $15, $16)
        returning id, user_id, name, query, scope, filters::text as filters_json, sort,
                  pinned, is_default, coalesce(view_scope, 'personal') as view_scope,
                  owner_label, team_key, modified_by_label, modified_at,
                  coalesce(default_source, 'user') as default_source, change_reason,
                  last_used_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(user.id)
    .bind(&request.name)
    .bind(&request.query)
    .bind(&request.scope)
    .bind(request.filters.to_string())
    .bind(&request.sort)
    .bind(request.pinned)
    .bind(request.is_default)
    .bind(user.company_name.as_deref())
    .bind(request.view_scope.as_str())
    .bind(saved_view_owner_label(&user))
    .bind(request.team_key.as_deref())
    .bind(saved_view_owner_label(&user))
    .bind(request.default_source.as_str())
    .bind(&request.change_reason)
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
                Some(
                    &record
                        .change_reason
                        .clone()
                        .unwrap_or(request.change_reason),
                ),
                true,
                started,
            )
            .await;
            (StatusCode::CREATED, Json(record.into_response(&user))).into_response()
        }
        Err(error) if is_unique_violation(&error) => {
            api_error(StatusCode::CONFLICT, "saved_view_name_exists")
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saved_view_create_failed",
        ),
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
    if !can_use_saved_view_search_scope(&user, &request.scope) {
        return api_error(StatusCode::FORBIDDEN, "saved_view_scope_forbidden");
    }
    if request.view_scope != SavedSearchViewScope::Personal && user.company_name.is_none() {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    }
    if request.view_scope != SavedSearchViewScope::Personal && !can_manage_shared_saved_views(&user)
    {
        return api_error(StatusCode::FORBIDDEN, "saved_view_shared_not_permitted");
    }
    let can_manage_shared = can_manage_shared_saved_views(&user);

    match sqlx::query_as::<_, SavedSearchViewRecord>(
        r#"
        with cleared_default as (
            update saved_search_views
            set is_default = false, updated_at = now()
            where company_name is not distinct from $10
              and coalesce(view_scope, 'personal') = $11
              and id <> $1
              and (($11 = 'personal' and user_id = $2) or $11 <> 'personal')
              and $9 = true
        )
        update saved_search_views
        set name = $3,
            query = $4,
            scope = $5,
            filters = $6::jsonb,
            sort = $7,
            pinned = $8,
            is_default = $9,
            company_name = $10,
            view_scope = $11,
            owner_label = $12,
            team_key = $13,
            modified_by_label = $15,
            modified_at = now(),
            default_source = $16,
            change_reason = $17,
            updated_at = now()
        where id = $1
          and (
            user_id = $2
            or (
                $14 = true
                and company_name is not distinct from $10
                and coalesce(view_scope, 'personal') in ('team', 'company')
            )
          )
        returning id, user_id, name, query, scope, filters::text as filters_json, sort,
                  pinned, is_default, coalesce(view_scope, 'personal') as view_scope,
                  owner_label, team_key, modified_by_label, modified_at,
                  coalesce(default_source, 'user') as default_source, change_reason,
                  last_used_at, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(&request.name)
    .bind(&request.query)
    .bind(&request.scope)
    .bind(request.filters.to_string())
    .bind(&request.sort)
    .bind(request.pinned)
    .bind(request.is_default)
    .bind(user.company_name.as_deref())
    .bind(request.view_scope.as_str())
    .bind(saved_view_owner_label(&user))
    .bind(request.team_key.as_deref())
    .bind(can_manage_shared)
    .bind(saved_view_owner_label(&user))
    .bind(request.default_source.as_str())
    .bind(&request.change_reason)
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
                Some(
                    record
                        .change_reason
                        .as_deref()
                        .unwrap_or(&request.change_reason),
                ),
                true,
                started,
            )
            .await;
            Json(record.into_response(&user)).into_response()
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
        where id = $1
          and (
            user_id = $2
            or (
                company_name is not null
                and company_name = $3
                and coalesce(view_scope, 'personal') in ('team', 'company')
            )
          )
        returning id, user_id, name, query, scope, filters::text as filters_json, sort,
                  pinned, is_default, coalesce(view_scope, 'personal') as view_scope,
                  owner_label, team_key, modified_by_label, modified_at,
                  coalesce(default_source, 'user') as default_source, change_reason,
                  last_used_at, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(user.company_name.as_deref())
    .fetch_optional(db)
    .await
    {
        Ok(Some(record))
            if can_read_saved_view(record.view_scope(), record.user_id, &user)
                && can_use_saved_view_search_scope(&user, &record.scope) =>
        {
            write_view_audit(
                db,
                &user,
                &headers,
                "saved_view_apply",
                Some(record.id),
                None,
                true,
                started,
            )
            .await;
            Json(record.into_response(&user)).into_response()
        }
        Ok(Some(_)) => api_error(StatusCode::FORBIDDEN, "saved_view_scope_forbidden"),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "saved_view_not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "saved_view_apply_failed"),
    }
}

async fn reset_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<SavedSearchViewResetRequest>,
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

    let change_reason = match normalize_change_reason(request.change_reason.as_deref()) {
        Ok(reason) => reason,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };
    let can_manage_shared = can_manage_shared_saved_views(&user);

    match sqlx::query_as::<_, SavedSearchViewRecord>(
        r#"
        with target as (
            select id, user_id, company_name, coalesce(view_scope, 'personal') as view_scope
            from saved_search_views
            where id = $1
              and (
                user_id = $2
                or (
                    $3 = true
                    and company_name is not distinct from $4
                    and coalesce(view_scope, 'personal') in ('team', 'company')
                )
              )
        ),
        cleared_default as (
            update saved_search_views
            set is_default = false, updated_at = now()
            where company_name is not distinct from (select company_name from target)
              and coalesce(view_scope, 'personal') = (select view_scope from target)
              and id <> $1
        )
        update saved_search_views
        set query = '',
            scope = 'all',
            filters = '{}'::jsonb,
            sort = 'updated_desc',
            pinned = false,
            is_default = true,
            default_source = 'system',
            modified_by_label = $5,
            modified_at = now(),
            change_reason = $6,
            updated_at = now()
        where id in (select id from target)
        returning id, user_id, name, query, scope, filters::text as filters_json, sort,
                  pinned, is_default, coalesce(view_scope, 'personal') as view_scope,
                  owner_label, team_key, modified_by_label, modified_at,
                  coalesce(default_source, 'user') as default_source, change_reason,
                  last_used_at, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(can_manage_shared)
    .bind(user.company_name.as_deref())
    .bind(saved_view_owner_label(&user))
    .bind(&change_reason)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) if can_use_saved_view_search_scope(&user, &record.scope) => {
            write_view_audit(
                db,
                &user,
                &headers,
                "saved_view_reset",
                Some(record.id),
                Some(record.change_reason.as_deref().unwrap_or(&change_reason)),
                true,
                started,
            )
            .await;
            Json(record.into_response(&user)).into_response()
        }
        Ok(Some(_)) => api_error(StatusCode::FORBIDDEN, "saved_view_scope_forbidden"),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "saved_view_not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "saved_view_reset_failed"),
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
    let can_manage_shared = can_manage_shared_saved_views(&user);

    match sqlx::query(
        r#"
        delete from saved_search_views
        where id = $1
          and (
            user_id = $2
            or (
                $3 = true
                and company_name is not distinct from $4
                and coalesce(view_scope, 'personal') in ('team', 'company')
            )
          )
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(can_manage_shared)
    .bind(user.company_name.as_deref())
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
                None,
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
    change_reason: Option<&str>,
    success: bool,
    started: Instant,
) {
    let mut filters = vec![("operation", Some(operation))];
    if let Some(reason) = change_reason.filter(|value| !value.trim().is_empty()) {
        filters.push(("change_reason", Some(reason)));
    }
    let mut event = if success {
        SearchAuditEvent::new(
            Some(user.id),
            None,
            "saved_views",
            audit_filters(&filters),
            1,
            started.elapsed().as_millis(),
        )
    } else {
        SearchAuditEvent::rejected(
            Some(user.id),
            None,
            "saved_views",
            audit_filters(&filters),
            started.elapsed().as_millis(),
        )
    };
    event = event
        .for_company(user.company_name.as_deref())
        .with_route(match operation {
            "saved_view_create" => "POST /api/search/views",
            "saved_view_update" => "PUT /api/search/views/:id",
            "saved_view_apply" => "POST /api/search/views/:id/apply",
            "saved_view_reset" => "POST /api/search/views/:id/reset",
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

fn can_read_saved_view(scope: SavedSearchViewScope, record_user_id: Uuid, user: &AuthUser) -> bool {
    match scope {
        SavedSearchViewScope::Personal => is_view_owner(record_user_id, user.id),
        SavedSearchViewScope::Team | SavedSearchViewScope::Company => user.company_name.is_some(),
    }
}

fn can_edit_saved_view(scope: SavedSearchViewScope, record_user_id: Uuid, user: &AuthUser) -> bool {
    is_view_owner(record_user_id, user.id)
        || (scope != SavedSearchViewScope::Personal && can_manage_shared_saved_views(user))
}

fn can_manage_shared_saved_views(user: &AuthUser) -> bool {
    has_permission(user, "search.views.manage")
        || has_permission(user, "search.views.share")
        || has_permission(user, "search.admin")
}

fn can_use_saved_view_search_scope(user: &AuthUser, scope: &str) -> bool {
    if !has_search_read_permission(user) {
        return false;
    }

    match normalize_scope(scope).as_str() {
        "all" | "tasks" => true,
        "loads" | "tracking" | "tenders" | "ltl_orders" | "loadboard" => {
            has_permission(user, "search.loads")
        }
        "events" => has_permission(user, "search.admin"),
        "network" | "customers" | "carriers" | "locations" | "contacts" | "shippers" | "assets" => {
            has_permission(user, "search.network")
        }
        "documents" | "messages" | "document_templates" => has_permission(user, "search.documents"),
        "invoices" => has_permission(user, "search.accounting"),
        _ => false,
    }
}

fn has_search_read_permission(user: &AuthUser) -> bool {
    has_permission(user, "search.read")
}

fn has_permission(user: &AuthUser, permission: &str) -> bool {
    user.permissions
        .iter()
        .any(|value| value.eq_ignore_ascii_case(permission))
}

fn saved_view_owner_label(user: &AuthUser) -> String {
    if user.display_name.trim().is_empty() {
        user.email.clone()
    } else {
        user.display_name.clone()
    }
}

fn normalize_team_key(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            value
                .chars()
                .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-'))
                .take(64)
                .collect::<String>()
        })
        .filter(|value| !value.is_empty())
}

fn normalize_change_reason(raw: Option<&str>) -> Result<String, &'static str> {
    let reason = raw.unwrap_or_default().trim();
    if reason.is_empty() {
        return Err("saved_view_change_reason_required");
    }
    let sanitized = reason
        .chars()
        .filter(|ch| !ch.is_control())
        .take(160)
        .collect::<String>()
        .trim()
        .to_string();
    if sanitized.is_empty() {
        Err("saved_view_change_reason_required")
    } else {
        Ok(sanitized)
    }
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
            view_scope: Some("team".to_string()),
            team_key: Some("dispatch".to_string()),
            default_source: Some("system".to_string()),
            change_reason: Some("  Promote dispatch default  ".to_string()),
        };

        let normalized = request.normalized().unwrap();

        assert_eq!(normalized.name, "Hot Loads");
        assert_eq!(normalized.filters["status"], "entered");
        assert!(normalized.pinned);
        assert!(normalized.is_default);
        assert_eq!(normalized.view_scope, super::SavedSearchViewScope::Team);
        assert_eq!(normalized.team_key.as_deref(), Some("dispatch"));
        assert_eq!(
            normalized.default_source,
            super::SavedViewDefaultSource::System
        );
        assert_eq!(normalized.change_reason, "Promote dispatch default");
    }

    #[test]
    fn saved_view_governance_requires_safe_change_reason() {
        let request = super::SavedSearchViewRequest {
            name: "Hot Loads".to_string(),
            query: "SBR".to_string(),
            scope: "loads".to_string(),
            filters: None,
            sort: "updated_desc".to_string(),
            pinned: None,
            is_default: None,
            view_scope: None,
            team_key: None,
            default_source: None,
            change_reason: Some(" \n\t ".to_string()),
        };

        assert_eq!(
            request.normalized().unwrap_err(),
            "saved_view_change_reason_required"
        );
        assert_eq!(
            super::normalize_change_reason(Some("Reset to baseline")).unwrap(),
            "Reset to baseline"
        );
    }

    #[test]
    fn shared_saved_view_scope_and_edit_permissions_are_explicit() {
        let owner = Uuid::new_v4();
        let teammate = Uuid::new_v4();
        let owner_user = user_with_id(owner, vec!["search.read"]);
        let teammate_user = user_with_id(teammate, vec!["search.read"]);
        let manager = user_with_id(teammate, vec!["search.read", "search.views.manage"]);

        assert!(super::can_read_saved_view(
            super::SavedSearchViewScope::Personal,
            owner,
            &owner_user
        ));
        assert!(!super::can_read_saved_view(
            super::SavedSearchViewScope::Personal,
            owner,
            &teammate_user
        ));
        assert!(super::can_read_saved_view(
            super::SavedSearchViewScope::Team,
            owner,
            &teammate_user
        ));
        assert!(super::can_read_saved_view(
            super::SavedSearchViewScope::Company,
            owner,
            &teammate_user
        ));
        assert!(super::can_edit_saved_view(
            super::SavedSearchViewScope::Team,
            owner,
            &owner_user
        ));
        assert!(!super::can_edit_saved_view(
            super::SavedSearchViewScope::Team,
            owner,
            &teammate_user
        ));
        assert!(super::can_edit_saved_view(
            super::SavedSearchViewScope::Company,
            owner,
            &manager
        ));
    }

    #[test]
    fn saved_view_scope_permissions_prevent_hidden_filter_exposure() {
        let load_user = user(vec!["search.read", "search.loads"]);
        let network_user = user(vec!["search.read", "search.network"]);

        assert!(super::can_use_saved_view_search_scope(&load_user, "loads"));
        assert!(super::can_use_saved_view_search_scope(
            &load_user, "tracking"
        ));
        assert!(!super::can_use_saved_view_search_scope(
            &load_user,
            "customers"
        ));
        assert!(super::can_use_saved_view_search_scope(
            &network_user,
            "customers"
        ));
        assert!(!super::can_use_saved_view_search_scope(
            &network_user,
            "invoices"
        ));
    }

    #[test]
    fn shared_saved_view_migration_adds_scope_owner_and_indexes() {
        let migration = include_str!("../../migrations/0338_search_shared_saved_views.sql")
            .to_ascii_lowercase();

        assert!(migration.contains("add column if not exists view_scope"));
        assert!(migration.contains("add column if not exists team_key"));
        assert!(migration.contains("add column if not exists owner_label"));
        assert!(migration.contains("saved_search_views_company_scope_idx"));
        assert!(migration.contains("saved_search_views_company_shared_name_idx"));
    }

    #[test]
    fn saved_view_governance_migration_adds_modifier_default_source_and_reason() {
        let migration = include_str!("../../migrations/0339_search_saved_view_governance.sql")
            .to_ascii_lowercase();

        assert!(migration.contains("add column if not exists modified_by_label"));
        assert!(migration.contains("add column if not exists modified_at"));
        assert!(migration.contains("add column if not exists default_source"));
        assert!(migration.contains("add column if not exists change_reason"));
        assert!(migration.contains("saved_search_views_default_source_check"));
        assert!(migration.contains("saved_search_views_governance_idx"));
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

    #[test]
    fn saved_view_reset_route_restores_system_default_and_audits_reason() {
        let source = include_str!("search_views.rs");

        assert!(source.contains(".route(\"/:id/reset\", post(reset_view))"));
        assert!(source.contains("default_source = 'system'"));
        assert!(source.contains("saved_view_reset"));
        assert!(source.contains("POST /api/search/views/:id/reset"));
        assert!(source.contains("saved_view_change_reason_required"));
    }

    fn user(permissions: Vec<&str>) -> crate::api::auth::AuthUser {
        user_with_id(Uuid::new_v4(), permissions)
    }

    fn user_with_id(id: Uuid, permissions: Vec<&str>) -> crate::api::auth::AuthUser {
        crate::api::auth::AuthUser {
            id,
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: permissions.into_iter().map(str::to_string).collect(),
        }
    }
}
