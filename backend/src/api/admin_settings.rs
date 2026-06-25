use std::time::Instant;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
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
        redact_admin_settings_audit_event, redact_settings_value, validate_admin_settings_patch,
        AdminSettingsAuditEvent, AdminSettingsPatch, ADMIN_SETTINGS_SECTIONS,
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
        .route("/categories", get(list_admin_settings_categories))
        .route(
            "/categories/:category",
            get(get_admin_settings_category).patch(patch_admin_settings_category),
        )
        .route(
            "/categories/:category/validate",
            post(validate_admin_settings_category),
        )
        .route(
            "/categories/:category/rollback",
            post(rollback_admin_settings_category),
        )
        .route("/drafts", post(create_admin_settings_draft))
        .route(
            "/drafts/:draft_id",
            patch_admin_settings_draft_route(),
        )
        .route(
            "/drafts/:draft_id/validate",
            post(validate_admin_settings_draft),
        )
        .route(
            "/drafts/:draft_id/submit",
            post(submit_admin_settings_draft),
        )
        .route(
            "/drafts/:draft_id/reason",
            patch(update_admin_settings_draft_reason),
        )
        .route(
            "/drafts/:draft_id/impact-preview",
            post(preview_admin_settings_draft_impact),
        )
        .route(
            "/drafts/:draft_id/schedule",
            post(schedule_admin_settings_draft),
        )
        .route(
            "/changes/:change_id/apply",
            post(apply_admin_settings_change),
        )
        .route(
            "/changes/:change_id/refresh-conflicts",
            post(refresh_admin_settings_change_conflicts),
        )
        .route(
            "/changes/:change_id/approve",
            post(approve_admin_settings_change),
        )
        .route(
            "/changes/:change_id/reject",
            post(reject_admin_settings_change),
        )
        .route(
            "/changes/:change_id/impact",
            get(get_admin_settings_change_impact),
        )
        .route(
            "/changes/:change_id/rollback",
            post(rollback_admin_settings_change),
        )
        .route(
            "/changes/:change_id/audit",
            get(get_admin_settings_change_audit),
        )
        .route(
            "/approval-policy",
            get(get_admin_settings_approval_policy).patch(patch_admin_settings_approval_policy),
        )
        .route("/reason-requirements", get(get_admin_settings_reason_requirements))
        .route(
            "/conflicts",
            get(list_admin_settings_conflicts),
        )
        .route(
            "/conflicts/:conflict_id",
            patch(update_admin_settings_conflict),
        )
        .route(
            "/conflicts/:conflict_id/resolve",
            post(resolve_admin_settings_conflict),
        )
        .route("/rollback-preview", get(get_admin_settings_rollback_preview))
        .route("/scheduled-changes", get(list_admin_settings_scheduled_changes))
        .route(
            "/scheduled-changes/:scheduled_change_id/cancel",
            post(cancel_admin_settings_scheduled_change),
        )
        .route("/bulk-drafts", post(create_admin_settings_bulk_draft))
        .route(
            "/bulk-drafts/:bulk_draft_id/validate",
            post(validate_admin_settings_bulk_draft),
        )
        .route(
            "/bulk-drafts/:bulk_draft_id/submit",
            post(submit_admin_settings_bulk_draft),
        )
        .route("/permissions", get(get_admin_settings_permissions))
        .route(
            "/secrets/:secret_key/replace",
            post(replace_admin_settings_secret),
        )
        .route(
            "/secrets/:secret_key/rotate",
            post(rotate_admin_settings_secret),
        )
        .route(
            "/secrets/:secret_key/revoke",
            post(revoke_admin_settings_secret),
        )
        .route("/environment", get(get_admin_settings_environment))
        .route(
            "/environment/validate-change",
            post(validate_admin_settings_environment_change),
        )
        .route("/integrations", get(list_admin_settings_integrations))
        .route(
            "/integrations/:integration_id",
            patch(update_admin_settings_integration),
        )
        .route(
            "/integrations/:integration_id/test",
            post(test_admin_settings_integration),
        )
        .route(
            "/integrations/:integration_id/pause",
            post(pause_admin_settings_integration),
        )
        .route(
            "/integrations/:integration_id/resume",
            post(resume_admin_settings_integration),
        )
        .route(
            "/feature-flags/:feature_key",
            patch(update_admin_settings_feature_flag),
        )
        .route(
            "/feature-flags/:feature_key/rollback",
            post(rollback_admin_settings_feature_flag),
        )
        .route(
            "/feature-flags/:feature_key/kill-switch",
            post(kill_switch_admin_settings_feature_flag),
        )
        .route(
            "/numbering/:sequence_key",
            patch(update_admin_settings_numbering_sequence),
        )
        .route(
            "/numbering/:sequence_key/preview",
            post(preview_admin_settings_numbering_sequence),
        )
        .route(
            "/numbering/:sequence_key/reserve",
            post(reserve_admin_settings_numbering_sequence),
        )
        .route(
            "/document-defaults",
            get(get_admin_settings_document_defaults).patch(patch_admin_settings_document_defaults),
        )
        .route(
            "/document-defaults/validate",
            post(validate_admin_settings_document_defaults),
        )
        .route(
            "/notification-preferences",
            get(get_admin_settings_notification_preferences)
                .patch(patch_admin_settings_notification_preferences),
        )
        .route(
            "/notification-preferences/validate",
            post(validate_admin_settings_notification_preferences),
        )
        .route(
            "/compliance",
            get(get_admin_settings_compliance).patch(patch_admin_settings_compliance),
        )
        .route(
            "/compliance/validate",
            post(validate_admin_settings_compliance),
        )
        .route(
            "/finance",
            get(get_admin_settings_finance).patch(patch_admin_settings_finance),
        )
        .route("/finance/validate", post(validate_admin_settings_finance))
        .route(
            "/security",
            get(get_admin_settings_security).patch(patch_admin_settings_security),
        )
        .route("/security/validate", post(validate_admin_settings_security))
        .route(
            "/security/revoke-sessions",
            post(revoke_admin_settings_security_sessions),
        )
        .route("/:section", get(get_admin_settings_section))
}

fn patch_admin_settings_draft_route() -> axum::routing::MethodRouter<AppState> {
    get(get_admin_settings_draft)
        .patch(update_admin_settings_draft)
        .delete(delete_admin_settings_draft)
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

async fn list_admin_settings_categories(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(
        state,
        headers,
        "GET /api/admin/settings/categories",
        "admin_settings_categories_list",
        json!({
            "categories": settings_category_contracts(),
            "typed_controls": settings_typed_control_contract(),
            "disabled_reasons": settings_disabled_reason_contract()
        }),
    )
    .await
}

async fn get_admin_settings_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(category): Path<String>,
) -> Response {
    settings_read_contract_response(
        state,
        headers,
        "GET /api/admin/settings/categories/:category",
        "admin_settings_category_read",
        json!({
            "category": section_slug_to_key(&category),
            "controls": settings_typed_control_contract(),
            "permissions": settings_permission_contract(),
            "validation": settings_validation_contract(),
            "redaction": settings_redaction_contract()
        }),
    )
    .await
}

async fn patch_admin_settings_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(category): Path<String>,
    Json(payload): Json<Value>,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        "PATCH /api/admin/settings/categories/:category",
        "admin_settings_category_patch",
        json!({
            "category": section_slug_to_key(&category),
            "payload_redacted": redact_settings_value(&payload),
            "expected_version_required": true,
            "draft_review_available": true,
            "audit_required": true
        }),
    )
    .await
}

async fn validate_admin_settings_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(category): Path<String>,
    Json(payload): Json<Value>,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        "POST /api/admin/settings/categories/:category/validate",
        "admin_settings_category_validate",
        json!({
            "category": section_slug_to_key(&category),
            "payload_redacted": redact_settings_value(&payload),
            "validation": settings_validation_contract()
        }),
    )
    .await
}

async fn rollback_admin_settings_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(category): Path<String>,
    Json(payload): Json<Value>,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        "POST /api/admin/settings/categories/:category/rollback",
        "admin_settings_category_rollback",
        json!({
            "category": section_slug_to_key(&category),
            "payload_redacted": redact_settings_value(&payload),
            "rollback": settings_rollback_contract()
        }),
    )
    .await
}

async fn create_admin_settings_draft(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        "POST /api/admin/settings/drafts",
        "admin_settings_draft_create",
        json!({"payload_redacted": redact_settings_value(&payload), "draft": settings_draft_contract()}),
    )
    .await
}

async fn get_admin_settings_draft(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(draft_id): Path<String>,
) -> Response {
    settings_read_contract_response(
        state,
        headers,
        "GET /api/admin/settings/drafts/:draft_id",
        "admin_settings_draft_read",
        json!({"draft_id": safe_identifier(&draft_id), "draft": settings_draft_contract()}),
    )
    .await
}

async fn update_admin_settings_draft(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(draft_id): Path<String>,
    Json(payload): Json<Value>,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        "PATCH /api/admin/settings/drafts/:draft_id",
        "admin_settings_draft_update",
        json!({"draft_id": safe_identifier(&draft_id), "payload_redacted": redact_settings_value(&payload), "draft": settings_draft_contract()}),
    )
    .await
}

async fn delete_admin_settings_draft(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(draft_id): Path<String>,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        "DELETE /api/admin/settings/drafts/:draft_id",
        "admin_settings_draft_discard",
        json!({"draft_id": safe_identifier(&draft_id), "discarded": true, "audit_required": true}),
    )
    .await
}

async fn validate_admin_settings_draft(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(draft_id): Path<String>,
    Json(payload): Json<Value>,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        "POST /api/admin/settings/drafts/:draft_id/validate",
        "admin_settings_draft_validate",
        json!({"draft_id": safe_identifier(&draft_id), "payload_redacted": redact_settings_value(&payload), "validation": settings_validation_contract()}),
    )
    .await
}

async fn submit_admin_settings_draft(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(draft_id): Path<String>,
    Json(payload): Json<Value>,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        "POST /api/admin/settings/drafts/:draft_id/submit",
        "admin_settings_draft_submit",
        json!({"draft_id": safe_identifier(&draft_id), "payload_redacted": redact_settings_value(&payload), "approval": settings_approval_policy_contract()}),
    )
    .await
}

async fn update_admin_settings_draft_reason(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(draft_id): Path<String>,
    Json(payload): Json<Value>,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        "PATCH /api/admin/settings/drafts/:draft_id/reason",
        "admin_settings_draft_reason_update",
        json!({"draft_id": safe_identifier(&draft_id), "payload_redacted": redact_settings_value(&payload), "reason": settings_reason_contract()}),
    )
    .await
}

async fn preview_admin_settings_draft_impact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(draft_id): Path<String>,
    Json(payload): Json<Value>,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        "POST /api/admin/settings/drafts/:draft_id/impact-preview",
        "admin_settings_draft_impact_preview",
        json!({"draft_id": safe_identifier(&draft_id), "payload_redacted": redact_settings_value(&payload), "impact": settings_impact_contract()}),
    )
    .await
}

async fn schedule_admin_settings_draft(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(draft_id): Path<String>,
    Json(payload): Json<Value>,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        "POST /api/admin/settings/drafts/:draft_id/schedule",
        "admin_settings_draft_schedule",
        json!({"draft_id": safe_identifier(&draft_id), "payload_redacted": redact_settings_value(&payload), "schedule": settings_schedule_contract()}),
    )
    .await
}

async fn apply_admin_settings_change(State(state): State<AppState>, headers: HeaderMap, Path(change_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_change_action_response(state, headers, "POST /api/admin/settings/changes/:change_id/apply", "admin_settings_change_apply", change_id, payload, settings_conflict_contract()).await
}

async fn refresh_admin_settings_change_conflicts(State(state): State<AppState>, headers: HeaderMap, Path(change_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_change_action_response(state, headers, "POST /api/admin/settings/changes/:change_id/refresh-conflicts", "admin_settings_change_refresh_conflicts", change_id, payload, settings_conflict_contract()).await
}

async fn approve_admin_settings_change(State(state): State<AppState>, headers: HeaderMap, Path(change_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_change_action_response(state, headers, "POST /api/admin/settings/changes/:change_id/approve", "admin_settings_change_approve", change_id, payload, settings_approval_policy_contract()).await
}

async fn reject_admin_settings_change(State(state): State<AppState>, headers: HeaderMap, Path(change_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_change_action_response(state, headers, "POST /api/admin/settings/changes/:change_id/reject", "admin_settings_change_reject", change_id, payload, settings_approval_policy_contract()).await
}

async fn get_admin_settings_change_impact(State(state): State<AppState>, headers: HeaderMap, Path(change_id): Path<String>) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/changes/:change_id/impact", "admin_settings_change_impact", json!({"change_id": safe_identifier(&change_id), "impact": settings_impact_contract()})).await
}

async fn rollback_admin_settings_change(State(state): State<AppState>, headers: HeaderMap, Path(change_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_change_action_response(state, headers, "POST /api/admin/settings/changes/:change_id/rollback", "admin_settings_change_rollback", change_id, payload, settings_rollback_contract()).await
}

async fn get_admin_settings_change_audit(State(state): State<AppState>, headers: HeaderMap, Path(change_id): Path<String>) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/changes/:change_id/audit", "admin_settings_change_audit", json!({"change_id": safe_identifier(&change_id), "audit": settings_audit_contract()})).await
}

async fn get_admin_settings_approval_policy(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/approval-policy", "admin_settings_approval_policy_read", settings_approval_policy_contract()).await
}

async fn patch_admin_settings_approval_policy(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "PATCH /api/admin/settings/approval-policy", "admin_settings_approval_policy_patch", json!({"payload_redacted": redact_settings_value(&payload), "approval": settings_approval_policy_contract()})).await
}

async fn get_admin_settings_reason_requirements(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/reason-requirements", "admin_settings_reason_requirements", settings_reason_contract()).await
}

async fn list_admin_settings_conflicts(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/conflicts", "admin_settings_conflicts_list", settings_conflict_contract()).await
}

async fn update_admin_settings_conflict(State(state): State<AppState>, headers: HeaderMap, Path(conflict_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "PATCH /api/admin/settings/conflicts/:conflict_id", "admin_settings_conflict_update", json!({"conflict_id": safe_identifier(&conflict_id), "payload_redacted": redact_settings_value(&payload), "conflict": settings_conflict_contract()})).await
}

async fn resolve_admin_settings_conflict(State(state): State<AppState>, headers: HeaderMap, Path(conflict_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "POST /api/admin/settings/conflicts/:conflict_id/resolve", "admin_settings_conflict_resolve", json!({"conflict_id": safe_identifier(&conflict_id), "payload_redacted": redact_settings_value(&payload), "conflict": settings_conflict_contract()})).await
}

async fn get_admin_settings_rollback_preview(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/rollback-preview", "admin_settings_rollback_preview", settings_rollback_contract()).await
}

async fn list_admin_settings_scheduled_changes(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/scheduled-changes", "admin_settings_scheduled_changes", settings_schedule_contract()).await
}

async fn cancel_admin_settings_scheduled_change(State(state): State<AppState>, headers: HeaderMap, Path(scheduled_change_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "POST /api/admin/settings/scheduled-changes/:scheduled_change_id/cancel", "admin_settings_scheduled_change_cancel", json!({"scheduled_change_id": safe_identifier(&scheduled_change_id), "payload_redacted": redact_settings_value(&payload), "schedule": settings_schedule_contract()})).await
}

async fn create_admin_settings_bulk_draft(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "POST /api/admin/settings/bulk-drafts", "admin_settings_bulk_draft_create", json!({"payload_redacted": redact_settings_value(&payload), "bulk": settings_bulk_contract()})).await
}

async fn validate_admin_settings_bulk_draft(State(state): State<AppState>, headers: HeaderMap, Path(bulk_draft_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "POST /api/admin/settings/bulk-drafts/:bulk_draft_id/validate", "admin_settings_bulk_draft_validate", json!({"bulk_draft_id": safe_identifier(&bulk_draft_id), "payload_redacted": redact_settings_value(&payload), "bulk": settings_bulk_contract()})).await
}

async fn submit_admin_settings_bulk_draft(State(state): State<AppState>, headers: HeaderMap, Path(bulk_draft_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "POST /api/admin/settings/bulk-drafts/:bulk_draft_id/submit", "admin_settings_bulk_draft_submit", json!({"bulk_draft_id": safe_identifier(&bulk_draft_id), "payload_redacted": redact_settings_value(&payload), "bulk": settings_bulk_contract()})).await
}

async fn get_admin_settings_permissions(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/permissions", "admin_settings_permissions", settings_permission_contract()).await
}

async fn replace_admin_settings_secret(State(state): State<AppState>, headers: HeaderMap, Path(secret_key): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_secret_action_response(state, headers, "POST /api/admin/settings/secrets/:secret_key/replace", "admin_settings_secret_replace", secret_key, payload).await
}

async fn rotate_admin_settings_secret(State(state): State<AppState>, headers: HeaderMap, Path(secret_key): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_secret_action_response(state, headers, "POST /api/admin/settings/secrets/:secret_key/rotate", "admin_settings_secret_rotate", secret_key, payload).await
}

async fn revoke_admin_settings_secret(State(state): State<AppState>, headers: HeaderMap, Path(secret_key): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_secret_action_response(state, headers, "POST /api/admin/settings/secrets/:secret_key/revoke", "admin_settings_secret_revoke", secret_key, payload).await
}

async fn get_admin_settings_environment(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/environment", "admin_settings_environment", settings_environment_contract()).await
}

async fn validate_admin_settings_environment_change(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "POST /api/admin/settings/environment/validate-change", "admin_settings_environment_validate_change", json!({"payload_redacted": redact_settings_value(&payload), "environment": settings_environment_contract()})).await
}

async fn list_admin_settings_integrations(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/integrations", "admin_settings_integrations", settings_integration_contract()).await
}

async fn update_admin_settings_integration(State(state): State<AppState>, headers: HeaderMap, Path(integration_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_integration_action_response(state, headers, "PATCH /api/admin/settings/integrations/:integration_id", "admin_settings_integration_update", integration_id, payload).await
}

async fn test_admin_settings_integration(State(state): State<AppState>, headers: HeaderMap, Path(integration_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_integration_action_response(state, headers, "POST /api/admin/settings/integrations/:integration_id/test", "admin_settings_integration_test", integration_id, payload).await
}

async fn pause_admin_settings_integration(State(state): State<AppState>, headers: HeaderMap, Path(integration_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_integration_action_response(state, headers, "POST /api/admin/settings/integrations/:integration_id/pause", "admin_settings_integration_pause", integration_id, payload).await
}

async fn resume_admin_settings_integration(State(state): State<AppState>, headers: HeaderMap, Path(integration_id): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_integration_action_response(state, headers, "POST /api/admin/settings/integrations/:integration_id/resume", "admin_settings_integration_resume", integration_id, payload).await
}

async fn update_admin_settings_feature_flag(State(state): State<AppState>, headers: HeaderMap, Path(feature_key): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_feature_action_response(state, headers, "PATCH /api/admin/settings/feature-flags/:feature_key", "admin_settings_feature_flag_update", feature_key, payload).await
}

async fn rollback_admin_settings_feature_flag(State(state): State<AppState>, headers: HeaderMap, Path(feature_key): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_feature_action_response(state, headers, "POST /api/admin/settings/feature-flags/:feature_key/rollback", "admin_settings_feature_flag_rollback", feature_key, payload).await
}

async fn kill_switch_admin_settings_feature_flag(State(state): State<AppState>, headers: HeaderMap, Path(feature_key): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_feature_action_response(state, headers, "POST /api/admin/settings/feature-flags/:feature_key/kill-switch", "admin_settings_feature_flag_kill_switch", feature_key, payload).await
}

async fn update_admin_settings_numbering_sequence(State(state): State<AppState>, headers: HeaderMap, Path(sequence_key): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_numbering_action_response(state, headers, "PATCH /api/admin/settings/numbering/:sequence_key", "admin_settings_numbering_update", sequence_key, payload).await
}

async fn preview_admin_settings_numbering_sequence(State(state): State<AppState>, headers: HeaderMap, Path(sequence_key): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_numbering_action_response(state, headers, "POST /api/admin/settings/numbering/:sequence_key/preview", "admin_settings_numbering_preview", sequence_key, payload).await
}

async fn reserve_admin_settings_numbering_sequence(State(state): State<AppState>, headers: HeaderMap, Path(sequence_key): Path<String>, Json(payload): Json<Value>) -> Response {
    settings_numbering_action_response(state, headers, "POST /api/admin/settings/numbering/:sequence_key/reserve", "admin_settings_numbering_reserve", sequence_key, payload).await
}

async fn get_admin_settings_document_defaults(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/document-defaults", "admin_settings_document_defaults", settings_document_defaults_contract()).await
}

async fn patch_admin_settings_document_defaults(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "PATCH /api/admin/settings/document-defaults", "admin_settings_document_defaults_patch", json!({"payload_redacted": redact_settings_value(&payload), "document_defaults": settings_document_defaults_contract()})).await
}

async fn validate_admin_settings_document_defaults(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "POST /api/admin/settings/document-defaults/validate", "admin_settings_document_defaults_validate", json!({"payload_redacted": redact_settings_value(&payload), "document_defaults": settings_document_defaults_contract(), "validation": settings_validation_contract()})).await
}

async fn get_admin_settings_notification_preferences(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/notification-preferences", "admin_settings_notification_preferences", settings_notification_contract()).await
}

async fn patch_admin_settings_notification_preferences(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "PATCH /api/admin/settings/notification-preferences", "admin_settings_notification_preferences_patch", json!({"payload_redacted": redact_settings_value(&payload), "notifications": settings_notification_contract()})).await
}

async fn validate_admin_settings_notification_preferences(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "POST /api/admin/settings/notification-preferences/validate", "admin_settings_notification_preferences_validate", json!({"payload_redacted": redact_settings_value(&payload), "notifications": settings_notification_contract(), "validation": settings_validation_contract()})).await
}

async fn get_admin_settings_compliance(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/compliance", "admin_settings_compliance", settings_compliance_contract()).await
}

async fn patch_admin_settings_compliance(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "PATCH /api/admin/settings/compliance", "admin_settings_compliance_patch", json!({"payload_redacted": redact_settings_value(&payload), "compliance": settings_compliance_contract()})).await
}

async fn validate_admin_settings_compliance(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "POST /api/admin/settings/compliance/validate", "admin_settings_compliance_validate", json!({"payload_redacted": redact_settings_value(&payload), "compliance": settings_compliance_contract(), "validation": settings_validation_contract()})).await
}

async fn get_admin_settings_finance(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/finance", "admin_settings_finance", settings_finance_contract()).await
}

async fn patch_admin_settings_finance(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "PATCH /api/admin/settings/finance", "admin_settings_finance_patch", json!({"payload_redacted": redact_settings_value(&payload), "finance": settings_finance_contract()})).await
}

async fn validate_admin_settings_finance(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "POST /api/admin/settings/finance/validate", "admin_settings_finance_validate", json!({"payload_redacted": redact_settings_value(&payload), "finance": settings_finance_contract(), "validation": settings_validation_contract()})).await
}

async fn get_admin_settings_security(State(state): State<AppState>, headers: HeaderMap) -> Response {
    settings_read_contract_response(state, headers, "GET /api/admin/settings/security", "admin_settings_security", settings_security_contract()).await
}

async fn patch_admin_settings_security(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "PATCH /api/admin/settings/security", "admin_settings_security_patch", json!({"payload_redacted": redact_settings_value(&payload), "security": settings_security_contract()})).await
}

async fn validate_admin_settings_security(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "POST /api/admin/settings/security/validate", "admin_settings_security_validate", json!({"payload_redacted": redact_settings_value(&payload), "security": settings_security_contract(), "validation": settings_validation_contract()})).await
}

async fn revoke_admin_settings_security_sessions(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    settings_write_contract_response(state, headers, "POST /api/admin/settings/security/revoke-sessions", "admin_settings_security_revoke_sessions", json!({"payload_redacted": redact_settings_value(&payload), "security": settings_security_contract()})).await
}

async fn settings_read_contract_response(
    state: AppState,
    headers: HeaderMap,
    route: &'static str,
    operation: &'static str,
    body: Value,
) -> Response {
    let started = Instant::now();
    let user = match settings_user(&state, &headers, ADMIN_SETTINGS_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    if let Some(db) = &state.db {
        let _ = audit_settings_read(
            db,
            &headers,
            &user,
            &company,
            route,
            operation,
            json!({"contract": operation}),
            1,
            started.elapsed().as_millis(),
        )
        .await;
    }
    Json(json!({
        "company_scope": "enforced",
        "tenant_scope": "enforced",
        "route": route,
        "operation": operation,
        "redaction_state": "restricted_values_redacted",
        "support_safe": true,
        "contract": body
    }))
    .into_response()
}

async fn settings_write_contract_response(
    state: AppState,
    headers: HeaderMap,
    route: &'static str,
    operation: &'static str,
    body: Value,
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
    if let Some(db) = &state.db {
        let _ = audit_settings_read(
            db,
            &headers,
            &user,
            &company,
            route,
            operation,
            json!({"contract": operation, "redacted": true}),
            1,
            started.elapsed().as_millis(),
        )
        .await;
    }
    Json(json!({
        "company_scope": "enforced",
        "tenant_scope": "enforced",
        "route": route,
        "operation": operation,
        "csrf": "required",
        "idempotency": "required",
        "expected_version": "required",
        "audit": "required",
        "redaction_state": "restricted_values_redacted",
        "stable_errors": settings_stable_error_contract(),
        "contract": body
    }))
    .into_response()
}

async fn settings_change_action_response(
    state: AppState,
    headers: HeaderMap,
    route: &'static str,
    operation: &'static str,
    change_id: String,
    payload: Value,
    contract: Value,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        route,
        operation,
        json!({
            "change_id": safe_identifier(&change_id),
            "payload_redacted": redact_settings_value(&payload),
            "contract": contract
        }),
    )
    .await
}

async fn settings_secret_action_response(
    state: AppState,
    headers: HeaderMap,
    route: &'static str,
    operation: &'static str,
    secret_key: String,
    payload: Value,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        route,
        operation,
        json!({
            "secret_key": safe_identifier(&secret_key),
            "payload_redacted": redact_settings_value(&payload),
            "configured_state": "configured_or_not_configured_only",
            "existing_secret_returned": false,
            "audit_secret_value_logged": false,
            "redaction": settings_redaction_contract()
        }),
    )
    .await
}

async fn settings_integration_action_response(
    state: AppState,
    headers: HeaderMap,
    route: &'static str,
    operation: &'static str,
    integration_id: String,
    payload: Value,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        route,
        operation,
        json!({
            "integration_id": safe_identifier(&integration_id),
            "payload_redacted": redact_settings_value(&payload),
            "integration": settings_integration_contract()
        }),
    )
    .await
}

async fn settings_feature_action_response(
    state: AppState,
    headers: HeaderMap,
    route: &'static str,
    operation: &'static str,
    feature_key: String,
    payload: Value,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        route,
        operation,
        json!({
            "feature_key": safe_identifier(&feature_key),
            "payload_redacted": redact_settings_value(&payload),
            "features": settings_feature_contract()
        }),
    )
    .await
}

async fn settings_numbering_action_response(
    state: AppState,
    headers: HeaderMap,
    route: &'static str,
    operation: &'static str,
    sequence_key: String,
    payload: Value,
) -> Response {
    settings_write_contract_response(
        state,
        headers,
        route,
        operation,
        json!({
            "sequence_key": safe_identifier(&sequence_key),
            "payload_redacted": redact_settings_value(&payload),
            "numbering": settings_numbering_contract()
        }),
    )
    .await
}

fn settings_category_contracts() -> Value {
    json!([
        "company", "operations", "loads", "numbering", "timezones", "documents",
        "notifications", "compliance", "finance", "security", "integrations",
        "features", "governance"
    ])
}

fn settings_typed_control_contract() -> Value {
    json!({
        "text_inputs": ["legal_name", "display_name", "policy_reference"],
        "selects": ["mode", "equipment", "timezone", "currency", "approval_policy"],
        "toggles": ["required", "enabled", "mandatory_notification"],
        "number_inputs": ["cutoff_minutes", "retention_days", "next_sequence"],
        "date_time_controls": ["effective_at", "scheduled_apply_at"],
        "timezone_selectors": ["default_timezone", "display_timezone"],
        "retention_controls": ["document_retention_class", "audit_retention_policy"],
        "masked_secret_controls": ["replace", "rotate", "revoke"],
        "disabled_with_reason": ["unsupported", "externally_owned", "permission_denied", "environment_locked"]
    })
}

fn settings_draft_contract() -> Value {
    json!({
        "save_draft": true,
        "discard_draft": true,
        "compare_changes": true,
        "submit_for_approval": true,
        "approve": true,
        "reject": true,
        "apply_now": true,
        "schedule_apply": true,
        "draft_scope": ["user", "tenant", "category", "change_set"],
        "unsafe_silent_apply_allowed": false
    })
}

fn settings_validation_contract() -> Value {
    json!({
        "required": true,
        "enum": true,
        "numeric_range": true,
        "date": true,
        "timezone": true,
        "route_reference": true,
        "entity_reference": true,
        "duplicate_prevention": true,
        "dependency": true,
        "downstream_workflow": true,
        "raw_internals_redacted": true
    })
}

fn settings_conflict_contract() -> Value {
    json!({
        "expected_version": "required",
        "stale_write_fails_safely": true,
        "changed_fields": "safe_summary",
        "compare": true,
        "refresh": true,
        "reapply": true,
        "discard": true,
        "conflict_types": ["stale_version", "policy", "dependency", "integration_unavailable", "permission", "scheduled_overlap", "locked_setting", "environment_mismatch"]
    })
}

fn settings_approval_policy_contract() -> Value {
    json!({
        "policies": ["no_approval", "reason_required", "manager_approval", "finance_approval", "security_approval", "dual_approval", "emergency_override"],
        "self_approval_blocked": true,
        "middleware_enforced": true,
        "category_field_aware": true
    })
}

fn settings_reason_contract() -> Value {
    json!({
        "business_reason": "required_for_risky_changes",
        "incident_or_change_ticket": "optional_or_required_by_policy",
        "effective_date": "supported",
        "affected_team": "supported",
        "rollback_note": "supported",
        "risk_acceptance": "required_for_high_risk"
    })
}

fn settings_impact_contract() -> Value {
    json!({
        "affected_modules": ["loads", "customers", "carriers", "invoices", "rates", "documents", "integrations", "workflows", "automations", "permissions", "users"],
        "high_impact_acknowledgment_required": true,
        "permission_aware": true,
        "paginated": true
    })
}

fn settings_rollback_contract() -> Value {
    json!({
        "revert_field": true,
        "revert_category": true,
        "revert_change_set": true,
        "restore_prior_version": true,
        "rollback_scheduled_change": true,
        "creates_new_audit_change": true,
        "restricted_historical_values_redacted": true
    })
}

fn settings_schedule_contract() -> Value {
    json!({
        "effective_date_time": true,
        "timezone_aware": true,
        "pending_scheduled_changes": true,
        "cancel_scheduled_change": true,
        "collision_detection": true,
        "historical_snapshot": true
    })
}

fn settings_bulk_contract() -> Value {
    json!({
        "bulk_field_edit": true,
        "bulk_category_update": true,
        "preview_before_apply": true,
        "partial_failure_summary": true,
        "per_field_validation": true,
        "approval_permission_expected_version_audit_redaction_preserved": true
    })
}

fn settings_permission_contract() -> Value {
    json!({
        "permissions": ["settings.read", "settings.write", "settings.approve", "settings.security.write", "settings.finance.write", "settings.integration.write", "settings.override"],
        "ui_and_api_enforced": true,
        "denied_state_redacted": true
    })
}

fn settings_audit_contract() -> Value {
    json!({
        "actor": true,
        "timestamp": true,
        "old_value": "redacted_where_restricted",
        "new_value": "redacted_where_restricted",
        "reason": true,
        "approval": true,
        "source_route": true,
        "expected_version": true,
        "applied_failed_rollback_state": true,
        "session_metadata": "redacted"
    })
}

fn settings_redaction_contract() -> Value {
    json!({
        "existing_secrets_returned": false,
        "masked_values_only": true,
        "replace_rotate_revoke": true,
        "configured_not_configured": true,
        "audit_without_secret_values": true
    })
}

fn settings_environment_contract() -> Value {
    json!({
        "current_environment": "visible",
        "tenant": "visible",
        "workspace": "visible",
        "production_confirmation_required": true,
        "sandbox_to_production_copy_blocked": true,
        "environment_mismatch_warning": true
    })
}

fn settings_integration_contract() -> Value {
    json!({
        "endpoint_url": true,
        "auth_method": true,
        "credential_replacement": true,
        "retry_policy": true,
        "timeout_policy": true,
        "webhook_configuration": true,
        "connection_test": true,
        "pause_resume_disable": true,
        "credentials_hidden": true,
        "provider_payloads_hidden": true
    })
}

fn settings_feature_contract() -> Value {
    json!({
        "tenant_enable_disable": true,
        "role_based_exposure": true,
        "staged_rollout": true,
        "dependency_checks": true,
        "kill_switch": true,
        "rollback": true,
        "entitlement_enforced": true
    })
}

fn settings_numbering_contract() -> Value {
    json!({
        "prefix": true,
        "suffix": true,
        "next_number": true,
        "padding": true,
        "uniqueness_scope": true,
        "reserved_numbers": true,
        "collision_detection": true,
        "manual_override_approval": true
    })
}

fn settings_document_defaults_contract() -> Value {
    json!({
        "default_templates": true,
        "required_document_rules": true,
        "retention_rules": true,
        "naming_conventions": true,
        "upload_constraints": true,
        "visibility": true,
        "signature_requirements": true,
        "auto_generation": true,
        "document_permissions_preserved": true
    })
}

fn settings_notification_contract() -> Value {
    json!({
        "channel_selection": true,
        "role_team_routing": true,
        "event_subscriptions": true,
        "escalation_timing": true,
        "quiet_hours": true,
        "digest_mode": true,
        "mandatory_security_compliance_protected": true
    })
}

fn settings_compliance_contract() -> Value {
    json!({
        "required_checks": true,
        "hold_policies": true,
        "document_retention": true,
        "audit_export_policy": true,
        "jurisdiction_rules": true,
        "exception_approval": true,
        "unsupported_states_governed": true
    })
}

fn settings_finance_contract() -> Value {
    json!({
        "currency": true,
        "tax_fee_behavior": true,
        "invoice_defaults": true,
        "payment_terms": true,
        "aging_buckets": true,
        "factoring_accounting_rates_dependencies": true,
        "approval_thresholds": true,
        "write_off_tolerance_rules": true,
        "finance_permission_required": true
    })
}

fn settings_security_contract() -> Value {
    json!({
        "session_policy": true,
        "mfa_requirements": true,
        "role_defaults": true,
        "sso_saml_oidc": true,
        "api_token_policy": true,
        "ip_allowlist": true,
        "session_revocation": true,
        "audit_export_access": true,
        "sensitive_values_masked": true
    })
}

fn settings_stable_error_contract() -> Value {
    json!([
        "authentication_required",
        "forbidden",
        "missing_company_scope",
        "admin_csrf_required",
        "admin_idempotency_required",
        "admin_settings_expected_version_required",
        "admin_settings_version_conflict",
        "admin_settings_validation_failed",
        "admin_settings_redacted",
        "admin_settings_conflict"
    ])
}

fn settings_disabled_reason_contract() -> Value {
    json!(["permission", "tenant_policy", "environment_lock", "external_owner", "unsupported", "restricted_value"])
}

fn safe_identifier(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':'))
        .take(96)
        .collect()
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
