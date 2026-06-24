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
        permissions::{has_permission, ADMIN_SETTINGS_READ, ADMIN_SETTINGS_WRITE},
    },
    domain::settings::{
        changed_admin_settings_fields, default_admin_settings, merge_admin_settings_section,
        redact_admin_settings_audit_event, validate_admin_settings_patch, AdminSettingsAuditEvent,
        AdminSettingsPatch, ADMIN_SETTINGS_SECTIONS,
    },
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const ADMIN_CSRF_HEADER: &str = "x-sabertms-csrf";
const ADMIN_CSRF_TOKEN: &str = "admin.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";

pub fn admin_settings_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_admin_settings).patch(update_admin_settings))
        .route("/audit", get(list_admin_settings_audit))
        .route("/:section", get(get_admin_settings_section))
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct AdminSettingsPatchRequest {
    section: String,
    values: Value,
    reason: Option<String>,
    expected_version: Option<i32>,
}

#[derive(Debug, FromRow)]
struct AdminSettingsRow {
    settings: Value,
    version: i32,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct AdminSettingsAuditRow {
    id: Uuid,
    section: String,
    changed_fields: Vec<String>,
    before_values: Value,
    after_values: Value,
    changed_by_user_id: Option<Uuid>,
    change_reason: Option<String>,
    correlation_id: Option<String>,
    created_at: DateTime<Utc>,
}

async fn get_admin_settings(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let started = Instant::now();
    let user = match settings_user(&state, &headers, ADMIN_SETTINGS_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return settings_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let row = fetch_or_default_settings(db, &company).await;
    let row = match row {
        Ok(row) => row,
        Err(_) => {
            return settings_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_settings_query_failed",
            )
        }
    };
    let _ = audit_settings_read(
        db,
        &headers,
        &user,
        &company,
        "GET /api/admin/settings",
        "admin_settings_read",
        json!({"sections": ADMIN_SETTINGS_SECTIONS}),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "settings": row.settings,
        "sections": ADMIN_SETTINGS_SECTIONS,
        "version": row.version,
        "updated_at": row.updated_at,
        "permissions": {
            "can_read": true,
            "can_write": has_permission(&user, ADMIN_SETTINGS_WRITE)
        }
    }))
    .into_response()
}

async fn get_admin_settings_section(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(section): Path<String>,
) -> Response {
    let user = match settings_user(&state, &headers, ADMIN_SETTINGS_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let section_key = section_slug_to_key(&section);
    if !ADMIN_SETTINGS_SECTIONS.contains(&section_key.as_str()) {
        return settings_error(
            &headers,
            StatusCode::NOT_FOUND,
            "admin_settings_unsupported_section",
        );
    }
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return settings_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let row = match fetch_or_default_settings(db, &company).await {
        Ok(row) => row,
        Err(_) => {
            return settings_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_settings_query_failed",
            )
        }
    };
    Json(json!({
        "section": section_key,
        "values": row.settings.get(&section_key).cloned().unwrap_or(Value::Null),
        "version": row.version
    }))
    .into_response()
}

async fn update_admin_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AdminSettingsPatchRequest>,
) -> Response {
    let started = Instant::now();
    let user = match settings_mutation_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return settings_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let patch = AdminSettingsPatch {
        section: request.section.trim().to_string(),
        values: request.values,
        reason: request.reason,
    };
    let errors = validate_admin_settings_patch(&patch);
    if !errors.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": "admin_settings_validation_failed",
                "errors": errors,
                "correlation_id": correlation_id_from_headers(&headers)
            })),
        )
            .into_response();
    }
    let idempotency_key = idempotency_key(&headers).unwrap_or_default();
    let request_hash = request_hash(
        &json!({
            "company": company,
            "section": patch.section,
            "values": patch.values,
            "reason": patch.reason,
            "expected_version": request.expected_version
        })
        .to_string(),
    );
    if let Ok(Some(replay)) = fetch_idempotent_settings_audit(db, &company, &idempotency_key).await
    {
        if replay.request_hash == request_hash {
            return Json(json!({"settings": replay.after_values, "replayed": true}))
                .into_response();
        }
        return settings_error(
            &headers,
            StatusCode::CONFLICT,
            "admin_settings_idempotency_conflict",
        );
    }

    let current = match fetch_or_default_settings(db, &company).await {
        Ok(row) => row,
        Err(_) => {
            return settings_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_settings_query_failed",
            )
        }
    };
    let Some(expected_version) = request.expected_version else {
        return settings_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "admin_settings_expected_version_required",
        );
    };
    if expected_version != current.version {
        return settings_error(
            &headers,
            StatusCode::CONFLICT,
            "admin_settings_version_conflict",
        );
    }
    let next = merge_admin_settings_section(&current.settings, &patch.section, &patch.values);
    let changed_fields = changed_admin_settings_fields(&current.settings, &next, &patch.section);
    let version = current.version + 1;
    if upsert_admin_settings(
        db,
        &company,
        &next,
        version,
        &user,
        &idempotency_key,
        &request_hash,
    )
    .await
    .is_err()
    {
        return settings_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "admin_settings_update_failed",
        );
    }
    let audit_id = Uuid::new_v4();
    if insert_admin_settings_audit(
        db,
        audit_id,
        &company,
        &patch.section,
        &changed_fields,
        &current.settings,
        &next,
        &user,
        patch.reason.as_deref(),
        &headers,
        &idempotency_key,
        &request_hash,
    )
    .await
    .is_err()
    {
        return settings_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "admin_settings_audit_failed",
        );
    }
    let _ = audit_settings_read(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/admin/settings",
        "admin_settings_updated",
        json!({"section": patch.section, "changed_fields": changed_fields}),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "settings": next,
        "version": version,
        "audit_id": audit_id,
        "changed_fields": changed_fields
    }))
    .into_response()
}

async fn list_admin_settings_audit(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match settings_user(&state, &headers, ADMIN_SETTINGS_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return settings_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = sqlx::query_as::<_, AdminSettingsAuditRow>(
        r#"
        select id, section, changed_fields, before_values, after_values,
               changed_by_user_id, change_reason, correlation_id, created_at
        from admin_tenant_settings_audit
        where company_name = $1
        order by created_at desc, id
        limit 100
        "#,
    )
    .bind(&company)
    .fetch_all(db)
    .await;
    let rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return settings_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_settings_audit_query_failed",
            )
        }
    };
    let events: Vec<_> = rows
        .into_iter()
        .map(|row| {
            let redacted = redact_admin_settings_audit_event(&AdminSettingsAuditEvent {
                section: row.section.clone(),
                changed_fields: row.changed_fields.clone(),
                before: row.before_values,
                after: row.after_values,
            });
            json!({
                "id": row.id,
                "section": row.section,
                "changed_fields": row.changed_fields,
                "changed_by_user_id": row.changed_by_user_id,
                "change_reason": row.change_reason,
                "correlation_id": row.correlation_id,
                "created_at": row.created_at,
                "values": redacted
            })
        })
        .collect();
    Json(json!({"events": events, "count": events.len()})).into_response()
}

async fn settings_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, permission) {
        return Err(settings_error(headers, StatusCode::FORBIDDEN, "forbidden"));
    }
    Ok(user)
}

async fn settings_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<AuthUser, Response> {
    let user = settings_user(state, headers, ADMIN_SETTINGS_WRITE).await?;
    match headers
        .get(ADMIN_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
    {
        Some(ADMIN_CSRF_TOKEN) => {}
        _ => {
            return Err(settings_error(
                headers,
                StatusCode::FORBIDDEN,
                "admin_csrf_required",
            ))
        }
    }
    if idempotency_key(headers).is_none() {
        return Err(settings_error(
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

async fn fetch_or_default_settings(
    db: &sqlx::PgPool,
    company: &str,
) -> Result<AdminSettingsRow, sqlx::Error> {
    let row = sqlx::query_as::<_, AdminSettingsRow>(
        r#"
        select settings, version, updated_at
        from admin_tenant_settings
        where company_name = $1
        limit 1
        "#,
    )
    .bind(company)
    .fetch_optional(db)
    .await?;
    Ok(row.unwrap_or(AdminSettingsRow {
        settings: default_admin_settings(),
        version: 0,
        updated_at: Utc::now(),
    }))
}

async fn upsert_admin_settings(
    db: &sqlx::PgPool,
    company: &str,
    settings: &Value,
    version: i32,
    user: &AuthUser,
    idempotency_key: &str,
    request_hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into admin_tenant_settings (
            company_name, settings, version, updated_by_user_id, idempotency_key, request_hash
        )
        values ($1, $2, $3, $4, $5, $6)
        on conflict (company_name) do update
        set settings = excluded.settings,
            version = excluded.version,
            updated_by_user_id = excluded.updated_by_user_id,
            idempotency_key = excluded.idempotency_key,
            request_hash = excluded.request_hash,
            updated_at = now()
        "#,
    )
    .bind(company)
    .bind(settings)
    .bind(version)
    .bind(user.id)
    .bind(idempotency_key)
    .bind(request_hash)
    .execute(db)
    .await
    .map(|_| ())
}

async fn insert_admin_settings_audit(
    db: &sqlx::PgPool,
    id: Uuid,
    company: &str,
    section: &str,
    changed_fields: &[String],
    before_values: &Value,
    after_values: &Value,
    user: &AuthUser,
    reason: Option<&str>,
    headers: &HeaderMap,
    idempotency_key: &str,
    request_hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into admin_tenant_settings_audit (
            id, company_name, section, changed_fields, before_values, after_values,
            changed_by_user_id, change_reason, correlation_id, idempotency_key, request_hash
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        "#,
    )
    .bind(id)
    .bind(company)
    .bind(section)
    .bind(changed_fields)
    .bind(before_values)
    .bind(after_values)
    .bind(user.id)
    .bind(reason)
    .bind(correlation_id_from_headers(headers))
    .bind(idempotency_key)
    .bind(request_hash)
    .execute(db)
    .await
    .map(|_| ())
}

async fn fetch_idempotent_settings_audit(
    db: &sqlx::PgPool,
    company: &str,
    idempotency_key: &str,
) -> Result<Option<AdminSettingsAuditRowReplay>, sqlx::Error> {
    sqlx::query_as::<_, AdminSettingsAuditRowReplay>(
        r#"
        select after_values, request_hash
        from admin_tenant_settings_audit
        where company_name = $1 and idempotency_key = $2
        limit 1
        "#,
    )
    .bind(company)
    .bind(idempotency_key)
    .fetch_optional(db)
    .await
}

#[derive(Debug, FromRow)]
struct AdminSettingsAuditRowReplay {
    after_values: Value,
    request_hash: String,
}

async fn audit_settings_read(
    db: &sqlx::PgPool,
    headers: &HeaderMap,
    user: &AuthUser,
    company: &str,
    route: &str,
    operation: &str,
    filters: Value,
    result_count: usize,
    duration_ms: u128,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        SearchAuditEvent::new(
            Some(user.id),
            None,
            "admin_settings",
            filters,
            result_count,
            duration_ms,
        )
        .for_company(Some(company))
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("admin_tenant_settings"), Some(company))
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

fn settings_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
    if let Some(correlation_id) = correlation_id_from_headers(headers) {
        api_error_with_correlation(status, code, Some(&correlation_id)).into_response()
    } else {
        api_error(status, code).into_response()
    }
}

fn section_slug_to_key(section: &str) -> String {
    section.trim().replace('-', "_")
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
    fn admin_settings_routes_require_guards_and_docs() {
        let source = include_str!("admin_settings.rs");
        let docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0298_admin_settings_workspace.sql");

        for required in [
            "admin_settings_routes",
            "GET /api/admin/settings",
            "PATCH /api/admin/settings",
            "GET /api/admin/settings/audit",
            "admin.settings.read",
            "admin.settings.write",
            "x-sabertms-csrf",
            "idempotency-key",
            "admin_settings_updated",
            "admin_tenant_settings",
            "admin_tenant_settings_audit",
        ] {
            assert!(
                source.contains(required),
                "missing admin settings source {required}"
            );
            assert!(
                docs.contains(required),
                "missing admin settings docs {required}"
            );
            assert!(
                source.contains(required) || migration.contains(required),
                "missing settings source or migration {required}"
            );
        }
    }

    #[test]
    fn admin_settings_patch_validation_blocks_unsupported_mutations() {
        let request = AdminSettingsPatchRequest {
            section: "timezones".to_string(),
            values: json!({"default_timezone": "Mars/Base", "raw_sql": "select 1"}),
            reason: None,
            expected_version: Some(1),
        };
        let patch = AdminSettingsPatch {
            section: request.section,
            values: request.values,
            reason: request.reason,
        };
        let errors = validate_admin_settings_patch(&patch);
        assert!(errors.contains(&"admin_settings_invalid_timezone".to_string()));
        assert!(errors.contains(&"unsupported_admin_settings_field".to_string()));
    }
}
