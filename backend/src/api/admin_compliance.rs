use std::time::Instant;

use axum::{
    extract::{Path, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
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
            has_permission, ADMIN_COMPLIANCE_EXPORT, ADMIN_COMPLIANCE_READ,
            ADMIN_COMPLIANCE_RESTRICTED, ADMIN_COMPLIANCE_WRITE,
        },
    },
    domain::compliance::{
        redact_compliance_evidence, redact_sensitive_value, validate_admin_compliance_policy_patch,
        AdminComplianceEvidence, AdminCompliancePolicyPatch,
    },
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const ADMIN_CSRF_HEADER: &str = "x-sabertms-csrf";
const ADMIN_CSRF_TOKEN: &str = "admin.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";

pub fn admin_compliance_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_admin_compliance_summary))
        .route("/policies", get(list_admin_compliance_policies))
        .route(
            "/policies/:policy_id",
            axum::routing::patch(update_admin_compliance_policy),
        )
        .route("/evidence", get(list_admin_compliance_evidence))
        .route(
            "/evidence/export",
            axum::routing::post(export_admin_compliance_evidence),
        )
        .route("/holds", get(list_admin_compliance_holds))
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct AdminCompliancePolicyPatchRequest {
    policy_type: Option<String>,
    retention_days: Option<i64>,
    legal_hold_enabled: Option<bool>,
    values: Option<Value>,
    reason: Option<String>,
}

#[derive(Debug, FromRow)]
struct CompliancePolicyRow {
    id: Uuid,
    policy_type: String,
    name: String,
    enabled: bool,
    retention_days: Option<i32>,
    legal_hold_enabled: bool,
    values: Value,
    version: i32,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct ComplianceEvidenceRow {
    id: Uuid,
    evidence_type: String,
    subject_type: String,
    subject_id: Option<String>,
    payload: Value,
    restricted: bool,
    created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct ComplianceHoldRow {
    id: Uuid,
    hold_type: String,
    subject_type: String,
    subject_id: Option<String>,
    reason: String,
    active: bool,
    created_at: DateTime<Utc>,
}

async fn get_admin_compliance_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let started = Instant::now();
    let user = match compliance_user(&state, &headers, ADMIN_COMPLIANCE_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return compliance_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let policies = count_table(db, "admin_compliance_policies", &company)
        .await
        .unwrap_or(0);
    let evidence = count_table(db, "admin_compliance_evidence", &company)
        .await
        .unwrap_or(0);
    let holds = count_table(db, "admin_compliance_holds", &company)
        .await
        .unwrap_or(0);
    let _ = audit_compliance(
        db,
        &headers,
        &user,
        &company,
        "GET /api/admin/compliance",
        "admin_compliance_read",
        None,
        json!({"summary": true}),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "summary": {
            "policy_count": policies,
            "evidence_count": evidence,
            "active_hold_count": holds
        },
        "permissions": {
            "can_write": has_permission(&user, ADMIN_COMPLIANCE_WRITE),
            "can_export": has_permission(&user, ADMIN_COMPLIANCE_EXPORT),
            "can_view_restricted": has_permission(&user, ADMIN_COMPLIANCE_RESTRICTED)
        }
    }))
    .into_response()
}

async fn list_admin_compliance_policies(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match compliance_user(&state, &headers, ADMIN_COMPLIANCE_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return compliance_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = sqlx::query_as::<_, CompliancePolicyRow>(
        r#"
        select id, policy_type, name, enabled, retention_days, legal_hold_enabled,
               values, version, updated_at
        from admin_compliance_policies
        where company_name=$1
        order by policy_type, name, id
        "#,
    )
    .bind(&company)
    .fetch_all(db)
    .await;
    match rows {
        Ok(rows) => Json(json!({"policies": rows.iter().map(policy_json).collect::<Vec<_>>(), "count": rows.len()})).into_response(),
        Err(_) => compliance_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "admin_compliance_policy_query_failed"),
    }
}

async fn update_admin_compliance_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(policy_id): Path<Uuid>,
    Json(request): Json<AdminCompliancePolicyPatchRequest>,
) -> Response {
    let user = match compliance_mutation_user(&state, &headers, ADMIN_COMPLIANCE_WRITE).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return compliance_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let current = match fetch_policy(db, &company, policy_id).await {
        Ok(Some(row)) => row,
        Ok(None) => {
            return compliance_error(
                &headers,
                StatusCode::NOT_FOUND,
                "admin_compliance_policy_not_found",
            )
        }
        Err(_) => {
            return compliance_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_compliance_policy_query_failed",
            )
        }
    };
    let patch = AdminCompliancePolicyPatch {
        policy_type: request
            .policy_type
            .unwrap_or_else(|| current.policy_type.clone()),
        retention_days: request.retention_days,
        legal_hold_enabled: request.legal_hold_enabled,
        values: request.values.clone().unwrap_or_else(|| json!({})),
        reason: request.reason.clone(),
    };
    let errors = validate_admin_compliance_policy_patch(&patch);
    if !errors.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "admin_compliance_policy_validation_failed", "errors": errors})),
        )
            .into_response();
    }
    let next_values = merge_object(&current.values, request.values.as_ref());
    let retention_days_i32 = request
        .retention_days
        .map(|days| days as i32)
        .or(current.retention_days);
    let legal_hold_enabled = request
        .legal_hold_enabled
        .unwrap_or(current.legal_hold_enabled);
    let version = current.version + 1;
    if sqlx::query(
        r#"
        update admin_compliance_policies
        set retention_days=$1, legal_hold_enabled=$2, values=$3, version=$4,
            updated_by_user_id=$5, updated_at=now()
        where company_name=$6 and id=$7
        "#,
    )
    .bind(retention_days_i32)
    .bind(legal_hold_enabled)
    .bind(&next_values)
    .bind(version)
    .bind(user.id)
    .bind(&company)
    .bind(policy_id)
    .execute(db)
    .await
    .is_err()
    {
        return compliance_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "admin_compliance_policy_update_failed",
        );
    }
    let _ = insert_evidence(
        db,
        &company,
        "policy_update",
        "policy",
        Some(policy_id.to_string()),
        json!({"before": current.values, "after": next_values, "reason": request.reason}),
        true,
        &user,
        &headers,
    )
    .await;
    Json(json!({"policy_id": policy_id, "version": version, "updated": true})).into_response()
}

async fn list_admin_compliance_evidence(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match compliance_user(&state, &headers, ADMIN_COMPLIANCE_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let can_view_restricted = has_permission(&user, ADMIN_COMPLIANCE_RESTRICTED);
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return compliance_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = match fetch_evidence(db, &company).await {
        Ok(rows) => rows,
        Err(_) => {
            return compliance_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_compliance_evidence_query_failed",
            )
        }
    };
    Json(json!({"evidence": rows.iter().map(|row| evidence_json(row, can_view_restricted)).collect::<Vec<_>>(), "count": rows.len()})).into_response()
}

async fn export_admin_compliance_evidence(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match compliance_mutation_user(&state, &headers, ADMIN_COMPLIANCE_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let can_view_restricted = has_permission(&user, ADMIN_COMPLIANCE_RESTRICTED);
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return compliance_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = match fetch_evidence(db, &company).await {
        Ok(rows) => rows,
        Err(_) => {
            return compliance_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_compliance_evidence_query_failed",
            )
        }
    };
    let mut csv = "evidence_id,evidence_type,subject_type,subject_id,redaction_state,created_at\n"
        .to_string();
    for row in &rows {
        let redacted = redact_compliance_evidence(
            &AdminComplianceEvidence {
                evidence_type: row.evidence_type.clone(),
                payload: row.payload.clone(),
                restricted: row.restricted,
            },
            can_view_restricted,
        );
        csv.push_str(&format!(
            "{},{},{},{},{},{}\n",
            row.id,
            row.evidence_type,
            row.subject_type,
            row.subject_id.clone().unwrap_or_default(),
            redacted["redaction_state"]
                .as_str()
                .unwrap_or("admin_compliance_safe"),
            row.created_at
        ));
    }
    let _ = audit_compliance(
        db,
        &headers,
        &user,
        &company,
        "POST /api/admin/compliance/evidence/export",
        "admin_compliance_evidence_exported",
        None,
        json!({"count": rows.len()}),
        rows.len(),
        0,
    )
    .await;
    let mut response = csv.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    response
}

async fn list_admin_compliance_holds(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match compliance_user(&state, &headers, ADMIN_COMPLIANCE_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return compliance_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = sqlx::query_as::<_, ComplianceHoldRow>(
        r#"
        select id, hold_type, subject_type, subject_id, reason, active, created_at
        from admin_compliance_holds
        where company_name=$1 and active=true
        order by created_at desc, id
        limit 100
        "#,
    )
    .bind(&company)
    .fetch_all(db)
    .await;
    match rows {
        Ok(rows) => Json(
            json!({"holds": rows.iter().map(hold_json).collect::<Vec<_>>(), "count": rows.len()}),
        )
        .into_response(),
        Err(_) => compliance_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "admin_compliance_holds_query_failed",
        ),
    }
}

async fn compliance_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, permission) {
        return Err(compliance_error(
            headers,
            StatusCode::FORBIDDEN,
            "forbidden",
        ));
    }
    Ok(user)
}

async fn compliance_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = compliance_user(state, headers, permission).await?;
    match headers
        .get(ADMIN_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
    {
        Some(ADMIN_CSRF_TOKEN) => {}
        _ => {
            return Err(compliance_error(
                headers,
                StatusCode::FORBIDDEN,
                "admin_csrf_required",
            ))
        }
    }
    if idempotency_key(headers).is_none() {
        return Err(compliance_error(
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

async fn fetch_policy(
    db: &sqlx::PgPool,
    company: &str,
    policy_id: Uuid,
) -> Result<Option<CompliancePolicyRow>, sqlx::Error> {
    sqlx::query_as::<_, CompliancePolicyRow>(
        r#"
        select id, policy_type, name, enabled, retention_days, legal_hold_enabled,
               values, version, updated_at
        from admin_compliance_policies
        where company_name=$1 and id=$2
        limit 1
        "#,
    )
    .bind(company)
    .bind(policy_id)
    .fetch_optional(db)
    .await
}

async fn fetch_evidence(
    db: &sqlx::PgPool,
    company: &str,
) -> Result<Vec<ComplianceEvidenceRow>, sqlx::Error> {
    sqlx::query_as::<_, ComplianceEvidenceRow>(
        r#"
        select id, evidence_type, subject_type, subject_id, payload, restricted, created_at
        from admin_compliance_evidence
        where company_name=$1
        order by created_at desc, id
        limit 250
        "#,
    )
    .bind(company)
    .fetch_all(db)
    .await
}

async fn count_table(db: &sqlx::PgPool, table: &str, company: &str) -> Result<i64, sqlx::Error> {
    let sql = format!("select count(*) from {table} where company_name=$1");
    sqlx::query_scalar(&sql).bind(company).fetch_one(db).await
}

async fn insert_evidence(
    db: &sqlx::PgPool,
    company: &str,
    evidence_type: &str,
    subject_type: &str,
    subject_id: Option<String>,
    payload: Value,
    restricted: bool,
    user: &AuthUser,
    headers: &HeaderMap,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into admin_compliance_evidence (
            id, company_name, evidence_type, subject_type, subject_id, payload,
            restricted, actor_user_id, correlation_id, idempotency_key, request_hash
        )
        values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company)
    .bind(evidence_type)
    .bind(subject_type)
    .bind(subject_id)
    .bind(redact_sensitive_value(&payload))
    .bind(restricted)
    .bind(user.id)
    .bind(correlation_id_from_headers(headers))
    .bind(idempotency_key(headers))
    .bind(request_hash(&payload.to_string()))
    .execute(db)
    .await
    .map(|_| ())
}

async fn audit_compliance(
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
            "admin_compliance",
            filters,
            result_count,
            duration_ms,
        )
        .for_company(Some(company))
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some("admin_compliance"),
            record_id.map(|id| id.to_string()).as_deref(),
        )
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

fn policy_json(row: &CompliancePolicyRow) -> Value {
    json!({
        "id": row.id,
        "policy_type": row.policy_type,
        "name": row.name,
        "enabled": row.enabled,
        "retention_days": row.retention_days,
        "legal_hold_enabled": row.legal_hold_enabled,
        "values": redact_sensitive_value(&row.values),
        "version": row.version,
        "updated_at": row.updated_at
    })
}

fn evidence_json(row: &ComplianceEvidenceRow, can_view_restricted: bool) -> Value {
    let mut value = redact_compliance_evidence(
        &AdminComplianceEvidence {
            evidence_type: row.evidence_type.clone(),
            payload: row.payload.clone(),
            restricted: row.restricted,
        },
        can_view_restricted,
    );
    if let Some(object) = value.as_object_mut() {
        object.insert("id".to_string(), json!(row.id));
        object.insert("subject_type".to_string(), json!(row.subject_type));
        object.insert("subject_id".to_string(), json!(row.subject_id));
        object.insert("created_at".to_string(), json!(row.created_at));
    }
    value
}

fn hold_json(row: &ComplianceHoldRow) -> Value {
    json!({
        "id": row.id,
        "hold_type": row.hold_type,
        "subject_type": row.subject_type,
        "subject_id": row.subject_id,
        "reason": row.reason,
        "active": row.active,
        "created_at": row.created_at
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

fn compliance_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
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
    fn admin_compliance_routes_require_guards_and_docs() {
        let source = include_str!("admin_compliance.rs");
        let docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0300_admin_compliance_workspace.sql");
        for required in [
            "admin_compliance_routes",
            "GET /api/admin/compliance",
            "GET /api/admin/compliance/policies",
            "PATCH /api/admin/compliance/policies/:policy_id",
            "GET /api/admin/compliance/evidence",
            "POST /api/admin/compliance/evidence/export",
            "GET /api/admin/compliance/holds",
            "admin.compliance.read",
            "admin.compliance.write",
            "admin.compliance.export",
            "admin.compliance.restricted",
            "x-sabertms-csrf",
            "idempotency-key",
            "admin_compliance_policies",
            "admin_compliance_evidence",
            "admin_compliance_holds",
        ] {
            assert!(
                source.contains(required),
                "missing compliance source {required}"
            );
            assert!(
                docs.contains(required),
                "missing compliance docs {required}"
            );
            assert!(
                source.contains(required) || migration.contains(required),
                "missing compliance source or migration {required}"
            );
        }
    }

    #[test]
    fn admin_compliance_policy_validation_blocks_unsafe_updates() {
        let patch = AdminCompliancePolicyPatch {
            policy_type: "retention".to_string(),
            retention_days: Some(5),
            legal_hold_enabled: None,
            values: json!({"private_note": "do not store raw"}),
            reason: Some("Policy cleanup".to_string()),
        };
        let errors = validate_admin_compliance_policy_patch(&patch);
        assert!(errors.contains(&"admin_compliance_retention_days_invalid".to_string()));
        assert!(errors.contains(&"admin_compliance_restricted_payload_rejected".to_string()));
    }
}
