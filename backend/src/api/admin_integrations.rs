use std::time::Instant;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, api_error_with_correlation, require_user, AuthUser},
        permissions::{
            has_permission, ADMIN_INTEGRATIONS_EVENTS, ADMIN_INTEGRATIONS_READ,
            ADMIN_INTEGRATIONS_ROTATE_SECRET, ADMIN_INTEGRATIONS_TEST, ADMIN_INTEGRATIONS_WRITE,
        },
    },
    domain::integrations::{
        redact_admin_integration_event, redact_integration_value, validate_admin_integration_patch,
        validate_rotation_reason, AdminIntegrationEvent, AdminIntegrationPatch,
        ADMIN_INTEGRATION_PROVIDERS,
    },
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const ADMIN_CSRF_HEADER: &str = "x-sabertms-csrf";
const ADMIN_CSRF_TOKEN: &str = "admin.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";

pub fn admin_integrations_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_admin_integrations))
        .route(
            "/:integration_id",
            get(get_admin_integration).patch(update_admin_integration),
        )
        .route(
            "/:integration_id/test",
            axum::routing::post(test_admin_integration),
        )
        .route(
            "/:integration_id/rotate-secret",
            axum::routing::post(rotate_admin_integration_secret),
        )
        .route(
            "/:integration_id/events",
            get(list_admin_integration_events),
        )
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct AdminIntegrationPatchRequest {
    provider: Option<String>,
    display_name: Option<String>,
    enabled: Option<bool>,
    health_status: Option<String>,
    config: Option<Value>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct AdminIntegrationActionRequest {
    reason: Option<String>,
}

#[derive(Debug, FromRow)]
struct AdminIntegrationRow {
    id: Uuid,
    provider: String,
    display_name: String,
    enabled: bool,
    health_status: String,
    config: Value,
    credential_ref: Option<String>,
    version: i32,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct AdminIntegrationEventRow {
    id: Uuid,
    integration_id: Uuid,
    provider: String,
    operation: String,
    payload: Value,
    actor_user_id: Option<Uuid>,
    reason: Option<String>,
    correlation_id: Option<String>,
    created_at: DateTime<Utc>,
}

async fn list_admin_integrations(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let started = Instant::now();
    let user = match integration_user(&state, &headers, ADMIN_INTEGRATIONS_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return integration_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = sqlx::query_as::<_, AdminIntegrationRow>(
        r#"
        select id, provider, display_name, enabled, health_status, config,
               credential_ref, version, updated_at
        from admin_integrations
        where company_name = $1
        order by provider, display_name, id
        "#,
    )
    .bind(&company)
    .fetch_all(db)
    .await;
    let rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return integration_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_integrations_query_failed",
            )
        }
    };
    let records: Vec<_> = rows.iter().map(integration_json).collect();
    let _ = audit_integration(
        db,
        &headers,
        &user,
        &company,
        "GET /api/admin/integrations",
        "admin_integrations_read",
        None,
        json!({"providers": ADMIN_INTEGRATION_PROVIDERS}),
        records.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "integrations": records,
        "providers": ADMIN_INTEGRATION_PROVIDERS,
        "count": records.len(),
        "permissions": {
            "can_write": has_permission(&user, ADMIN_INTEGRATIONS_WRITE),
            "can_test": has_permission(&user, ADMIN_INTEGRATIONS_TEST),
            "can_rotate_secret": has_permission(&user, ADMIN_INTEGRATIONS_ROTATE_SECRET),
            "can_view_events": has_permission(&user, ADMIN_INTEGRATIONS_EVENTS)
        }
    }))
    .into_response()
}

async fn get_admin_integration(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(integration_id): Path<Uuid>,
) -> Response {
    let user = match integration_user(&state, &headers, ADMIN_INTEGRATIONS_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return integration_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let row = match fetch_integration(db, &company, integration_id).await {
        Ok(Some(row)) => row,
        Ok(None) => {
            return integration_error(
                &headers,
                StatusCode::NOT_FOUND,
                "admin_integration_not_found",
            )
        }
        Err(_) => {
            return integration_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_integrations_query_failed",
            )
        }
    };
    Json(json!({"integration": integration_json(&row)})).into_response()
}

async fn update_admin_integration(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(integration_id): Path<Uuid>,
    Json(request): Json<AdminIntegrationPatchRequest>,
) -> Response {
    let started = Instant::now();
    let user = match integration_mutation_user(&state, &headers, ADMIN_INTEGRATIONS_WRITE).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return integration_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let current = match fetch_integration(db, &company, integration_id).await {
        Ok(Some(row)) => row,
        Ok(None) => {
            return integration_error(
                &headers,
                StatusCode::NOT_FOUND,
                "admin_integration_not_found",
            )
        }
        Err(_) => {
            return integration_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_integrations_query_failed",
            )
        }
    };
    let patch = AdminIntegrationPatch {
        provider: request.provider.unwrap_or_else(|| current.provider.clone()),
        display_name: request.display_name.clone(),
        enabled: request.enabled,
        health_status: request.health_status.clone(),
        config: request.config.clone().unwrap_or_else(|| json!({})),
        reason: request.reason.clone(),
    };
    let errors = validate_admin_integration_patch(&patch);
    if !errors.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "admin_integration_validation_failed", "errors": errors})),
        )
            .into_response();
    }
    let next_config = merge_object(&current.config, request.config.as_ref());
    let next_display_name = request.display_name.unwrap_or(current.display_name);
    let next_enabled = request.enabled.unwrap_or(current.enabled);
    let next_health = request.health_status.unwrap_or(current.health_status);
    let version = current.version + 1;
    if sqlx::query(
        r#"
        update admin_integrations
        set display_name=$1, enabled=$2, health_status=$3, config=$4,
            version=$5, updated_by_user_id=$6, updated_at=now()
        where company_name=$7 and id=$8
        "#,
    )
    .bind(&next_display_name)
    .bind(next_enabled)
    .bind(&next_health)
    .bind(&next_config)
    .bind(version)
    .bind(user.id)
    .bind(&company)
    .bind(integration_id)
    .execute(db)
    .await
    .is_err()
    {
        return integration_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "admin_integration_update_failed",
        );
    }
    let _ = insert_integration_event(
        db,
        &company,
        integration_id,
        &patch.provider,
        "admin_integration_config_updated",
        json!({"before": current.config, "after": next_config, "display_name": next_display_name, "health_status": next_health}),
        &user,
        request.reason.as_deref(),
        &headers,
    )
    .await;
    let _ = audit_integration(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/admin/integrations/:integration_id",
        "admin_integration_config_updated",
        Some(integration_id),
        json!({"provider": patch.provider}),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({"integration_id": integration_id, "version": version, "updated": true}))
        .into_response()
}

async fn test_admin_integration(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(integration_id): Path<Uuid>,
    Json(request): Json<AdminIntegrationActionRequest>,
) -> Response {
    let user = match integration_mutation_user(&state, &headers, ADMIN_INTEGRATIONS_TEST).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return integration_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let row = match fetch_integration(db, &company, integration_id).await {
        Ok(Some(row)) => row,
        _ => {
            return integration_error(
                &headers,
                StatusCode::NOT_FOUND,
                "admin_integration_not_found",
            )
        }
    };
    let status = if row.enabled { "queued" } else { "disabled" };
    let _ = insert_integration_event(
        db,
        &company,
        integration_id,
        &row.provider,
        "admin_integration_test_requested",
        json!({"status": status, "provider": row.provider}),
        &user,
        request.reason.as_deref(),
        &headers,
    )
    .await;
    Json(json!({"integration_id": integration_id, "test_status": status, "raw_provider_payload": Value::Null})).into_response()
}

async fn rotate_admin_integration_secret(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(integration_id): Path<Uuid>,
    Json(request): Json<AdminIntegrationActionRequest>,
) -> Response {
    let user =
        match integration_mutation_user(&state, &headers, ADMIN_INTEGRATIONS_ROTATE_SECRET).await {
            Ok(user) => user,
            Err(response) => return response,
        };
    if let Err(code) = validate_rotation_reason(request.reason.as_deref()) {
        return integration_error(&headers, StatusCode::BAD_REQUEST, code);
    }
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return integration_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let row = match fetch_integration(db, &company, integration_id).await {
        Ok(Some(row)) => row,
        _ => {
            return integration_error(
                &headers,
                StatusCode::NOT_FOUND,
                "admin_integration_not_found",
            )
        }
    };
    let credential_ref = format!("credential-ref-{}", Uuid::new_v4());
    if sqlx::query(
        r#"
        update admin_integrations
        set credential_ref=$1, version=version+1, updated_by_user_id=$2, updated_at=now()
        where company_name=$3 and id=$4
        "#,
    )
    .bind(&credential_ref)
    .bind(user.id)
    .bind(&company)
    .bind(integration_id)
    .execute(db)
    .await
    .is_err()
    {
        return integration_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "admin_integration_secret_rotation_failed",
        );
    }
    let _ = insert_integration_event(
        db,
        &company,
        integration_id,
        &row.provider,
        "admin_integration_secret_rotated",
        json!({"credential_ref": credential_ref, "client_secret": "[redacted]"}),
        &user,
        request.reason.as_deref(),
        &headers,
    )
    .await;
    Json(json!({"integration_id": integration_id, "credential_ref": credential_ref, "secret": Value::Null})).into_response()
}

async fn list_admin_integration_events(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(integration_id): Path<Uuid>,
) -> Response {
    let user = match integration_user(&state, &headers, ADMIN_INTEGRATIONS_EVENTS).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return integration_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = sqlx::query_as::<_, AdminIntegrationEventRow>(
        r#"
        select id, integration_id, provider, operation, payload, actor_user_id,
               reason, correlation_id, created_at
        from admin_integration_events
        where company_name=$1 and integration_id=$2
        order by created_at desc, id
        limit 100
        "#,
    )
    .bind(&company)
    .bind(integration_id)
    .fetch_all(db)
    .await;
    let rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return integration_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_integration_events_query_failed",
            )
        }
    };
    let events: Vec<_> = rows
        .into_iter()
        .map(|row| {
            let event = redact_admin_integration_event(&AdminIntegrationEvent {
                provider: row.provider.clone(),
                operation: row.operation.clone(),
                payload: row.payload,
            });
            json!({
                "id": row.id,
                "integration_id": row.integration_id,
                "provider": row.provider,
                "operation": row.operation,
                "actor_user_id": row.actor_user_id,
                "reason": row.reason,
                "correlation_id": row.correlation_id,
                "created_at": row.created_at,
                "event": event
            })
        })
        .collect();
    Json(json!({"events": events, "count": events.len()})).into_response()
}

async fn integration_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, permission) {
        return Err(integration_error(
            headers,
            StatusCode::FORBIDDEN,
            "forbidden",
        ));
    }
    Ok(user)
}

async fn integration_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = integration_user(state, headers, permission).await?;
    match headers
        .get(ADMIN_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
    {
        Some(ADMIN_CSRF_TOKEN) => {}
        _ => {
            return Err(integration_error(
                headers,
                StatusCode::FORBIDDEN,
                "admin_csrf_required",
            ))
        }
    }
    if idempotency_key(headers).is_none() {
        return Err(integration_error(
            headers,
            StatusCode::BAD_REQUEST,
            "admin_idempotency_required",
        ));
    }
    Ok(user)
}

fn company_scope(user: &AuthUser) -> Result<String, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "missing_company_scope"))
}

async fn fetch_integration(
    db: &sqlx::PgPool,
    company: &str,
    integration_id: Uuid,
) -> Result<Option<AdminIntegrationRow>, sqlx::Error> {
    sqlx::query_as::<_, AdminIntegrationRow>(
        r#"
        select id, provider, display_name, enabled, health_status, config,
               credential_ref, version, updated_at
        from admin_integrations
        where company_name=$1 and id=$2
        limit 1
        "#,
    )
    .bind(company)
    .bind(integration_id)
    .fetch_optional(db)
    .await
}

async fn insert_integration_event(
    db: &sqlx::PgPool,
    company: &str,
    integration_id: Uuid,
    provider: &str,
    operation: &str,
    payload: Value,
    user: &AuthUser,
    reason: Option<&str>,
    headers: &HeaderMap,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into admin_integration_events (
            id, company_name, integration_id, provider, operation, payload,
            actor_user_id, reason, correlation_id, idempotency_key, request_hash
        )
        values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company)
    .bind(integration_id)
    .bind(provider)
    .bind(operation)
    .bind(redact_integration_value(&payload))
    .bind(user.id)
    .bind(reason)
    .bind(correlation_id_from_headers(headers))
    .bind(idempotency_key(headers))
    .bind(request_hash(&payload.to_string()))
    .execute(db)
    .await
    .map(|_| ())
}

async fn audit_integration(
    db: &sqlx::PgPool,
    headers: &HeaderMap,
    user: &AuthUser,
    company: &str,
    route: &str,
    operation: &str,
    record_id: Option<Uuid>,
    filters: Value,
    result_count: usize,
    duration_ms: u128,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        SearchAuditEvent::new(
            Some(user.id),
            None,
            "admin_integrations",
            filters,
            result_count,
            duration_ms,
        )
        .for_company(Some(company))
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some("admin_integration"),
            record_id.map(|id| id.to_string()).as_deref(),
        )
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

fn integration_json(row: &AdminIntegrationRow) -> Value {
    json!({
        "id": row.id,
        "provider": row.provider,
        "display_name": row.display_name,
        "enabled": row.enabled,
        "health_status": row.health_status,
        "config": redact_integration_value(&row.config),
        "credential_ref": row.credential_ref,
        "secret": Value::Null,
        "version": row.version,
        "updated_at": row.updated_at
    })
}

fn merge_object(current: &Value, patch: Option<&Value>) -> Value {
    let mut next = current.clone();
    if let (Some(target), Some(patch)) = (next.as_object_mut(), patch.and_then(Value::as_object)) {
        for (key, value) in patch {
            target.insert(key.clone(), value.clone());
        }
    }
    next
}

fn integration_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
    if let Some(correlation_id) = correlation_id_from_headers(headers) {
        api_error_with_correlation(status, code, Some(&correlation_id)).into_response()
    } else {
        api_error(status, code).into_response()
    }
}

fn idempotency_key(headers: &HeaderMap) -> Option<String> {
    headers
        .get(IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| value.len() >= 8 && value.len() <= 128)
        .map(str::to_string)
}

fn request_hash(value: &str) -> String {
    hex::encode(Sha256::digest(value.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_integrations_routes_require_guards_and_docs() {
        let source = include_str!("admin_integrations.rs");
        let docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0299_admin_integrations_workspace.sql");
        for required in [
            "admin_integrations_routes",
            "GET /api/admin/integrations",
            "GET /api/admin/integrations/:integration_id",
            "PATCH /api/admin/integrations/:integration_id",
            "POST /api/admin/integrations/:integration_id/test",
            "POST /api/admin/integrations/:integration_id/rotate-secret",
            "GET /api/admin/integrations/:integration_id/events",
            "admin.integrations.read",
            "admin.integrations.write",
            "admin.integrations.test",
            "admin.integrations.rotate_secret",
            "admin.integrations.events",
            "x-sabertms-csrf",
            "idempotency-key",
            "admin_integration_secret_rotated",
            "admin_integrations",
            "admin_integration_events",
        ] {
            assert!(
                source.contains(required),
                "missing integrations source {required}"
            );
            assert!(
                docs.contains(required),
                "missing integrations docs {required}"
            );
            assert!(
                source.contains(required) || migration.contains(required),
                "missing integrations source or migration {required}"
            );
        }
    }

    #[test]
    fn admin_integration_update_validation_rejects_raw_secret_payloads() {
        let patch = AdminIntegrationPatch {
            provider: "stloads".to_string(),
            display_name: Some("STLoads".to_string()),
            enabled: Some(true),
            health_status: Some("healthy".to_string()),
            config: json!({"client_secret": "raw"}),
            reason: Some("Update endpoint".to_string()),
        };
        assert!(validate_admin_integration_patch(&patch)
            .contains(&"admin_integration_raw_secret_rejected".to_string()));
    }
}
