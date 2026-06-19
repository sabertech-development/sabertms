use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, require_user, AuthUser},
        starter_billing::{require_starter_tms_entitlement, StarterTmsPremiumAction},
    },
    state::AppState,
};

const STARTER_DOCUMENTS_SOURCE: &str = "starter_tms";
const STARTER_DOCUMENTS_CUSTOMER_ROUTE: &str = "/tms";
const STARTER_DOCUMENTS_LOAD_SOURCE_LABEL: &str = "Starter TMS /tms";
const STARTER_DOCUMENTS_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_DOCUMENTS_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_DOCUMENTS_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_DOCUMENTS_DEFAULT_LIMIT: i64 = 25;
const STARTER_DOCUMENTS_MAX_LIMIT: i64 = 50;
const STARTER_DOCUMENTS_MAX_FILE_BYTES: i64 = 10 * 1024 * 1024;
const STARTER_DOCUMENTS_RETENTION_DAYS: i64 = 90;
const STARTER_DOCUMENTS_AUDIT_EVIDENCE: &str = "company_scoped_starter_document_upload_event";

pub fn starter_documents_routes() -> Router<AppState> {
    Router::new().route(
        "/documents",
        get(get_starter_documents).post(upload_starter_document),
    )
}

#[derive(Debug, Deserialize)]
struct StarterDocumentsQuery {
    load_id: Option<Uuid>,
    limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct StarterDocumentUploadRequest {
    load_id: Uuid,
    intent: String,
    file_name: String,
    content_type: String,
    file_size_bytes: i64,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct StarterDocumentsResponse {
    source: &'static str,
    customer_route: &'static str,
    empty: bool,
    documents: Vec<StarterDocumentItem>,
    upload_intents: Vec<StarterDocumentIntent>,
    scan_states: Vec<StarterDocumentScanState>,
    retention_days: i64,
    packet_export_enabled: bool,
    audit_evidence: &'static str,
    stable_errors: Vec<&'static str>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct StarterDocumentUploadResponse {
    source: &'static str,
    customer_route: &'static str,
    replayed: bool,
    document: StarterDocumentItem,
    packet_export_enabled: bool,
    audit_evidence: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterDocumentIntent {
    intent: &'static str,
    label: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterDocumentScanState {
    state: &'static str,
    label: &'static str,
    customer_next_action: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterDocumentItem {
    safe_document_ref: String,
    load_id: Uuid,
    load_number: String,
    intent: String,
    label: String,
    file_name: String,
    content_type: String,
    file_size_bytes: i64,
    scan_state: String,
    scan_label: &'static str,
    packet_state: String,
    retention_state: String,
    retention_expires_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct StarterDocumentRow {
    safe_document_ref: String,
    load_id: Uuid,
    load_number: String,
    intent: String,
    label: String,
    file_name: String,
    content_type: String,
    file_size_bytes: i64,
    scan_state: String,
    packet_state: String,
    retention_state: String,
    retention_expires_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NormalizedStarterDocumentUpload {
    load_id: Uuid,
    intent: &'static str,
    label: &'static str,
    file_name: String,
    content_type: String,
    file_size_bytes: i64,
}

async fn get_starter_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<StarterDocumentsQuery>,
) -> Response {
    let user = match starter_documents_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = starter_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let limit = query
        .limit
        .unwrap_or(STARTER_DOCUMENTS_DEFAULT_LIMIT)
        .clamp(1, STARTER_DOCUMENTS_MAX_LIMIT);

    let rows = match starter_document_rows(db, &company_name, query.load_id, limit).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_documents_query_failed",
            )
        }
    };

    let documents = rows
        .into_iter()
        .map(starter_document_item)
        .collect::<Vec<_>>();
    Json(StarterDocumentsResponse {
        source: STARTER_DOCUMENTS_SOURCE,
        customer_route: STARTER_DOCUMENTS_CUSTOMER_ROUTE,
        empty: documents.is_empty(),
        packet_export_enabled: !documents.is_empty(),
        documents,
        upload_intents: starter_document_intents(),
        scan_states: starter_document_scan_states(),
        retention_days: STARTER_DOCUMENTS_RETENTION_DAYS,
        audit_evidence: STARTER_DOCUMENTS_AUDIT_EVIDENCE,
        stable_errors: starter_document_stable_errors(),
    })
    .into_response()
}

async fn upload_starter_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<StarterDocumentUploadRequest>,
) -> Response {
    let user = match starter_documents_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = starter_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = starter_documents_require_csrf(&headers) {
        return response;
    }
    let idempotency_key = match starter_documents_idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let upload = match normalize_starter_document_upload(payload) {
        Ok(upload) => upload,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    if let Ok(Some(row)) =
        starter_document_row_for_idempotency(db, &company_name, &idempotency_key).await
    {
        return Json(StarterDocumentUploadResponse {
            source: STARTER_DOCUMENTS_SOURCE,
            customer_route: STARTER_DOCUMENTS_CUSTOMER_ROUTE,
            replayed: true,
            document: starter_document_item(row),
            packet_export_enabled: true,
            audit_evidence: STARTER_DOCUMENTS_AUDIT_EVIDENCE,
        })
        .into_response();
    }

    match starter_load_is_company_scoped_starter_load(db, &company_name, upload.load_id).await {
        Ok(true) => {}
        Ok(false) => {
            return api_error(StatusCode::NOT_FOUND, "starter_tms_document_load_not_found")
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_documents_query_failed",
            )
        }
    }

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_document_upload_failed",
            )
        }
    };

    let document_id = Uuid::new_v4();
    let safe_document_ref = starter_document_safe_ref(document_id);
    let row = match insert_starter_document(
        &mut tx,
        document_id,
        &safe_document_ref,
        &company_name,
        &upload,
        user.id,
        &idempotency_key,
    )
    .await
    {
        Ok(row) => row,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_document_upload_failed",
            )
        }
    };

    if insert_starter_document_audit_event(
        &mut tx,
        &company_name,
        &upload,
        &safe_document_ref,
        user.id,
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_document_audit_failed",
        );
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_document_upload_failed",
        );
    }

    Json(StarterDocumentUploadResponse {
        source: STARTER_DOCUMENTS_SOURCE,
        customer_route: STARTER_DOCUMENTS_CUSTOMER_ROUTE,
        replayed: false,
        document: starter_document_item(row),
        packet_export_enabled: true,
        audit_evidence: STARTER_DOCUMENTS_AUDIT_EVIDENCE,
    })
    .into_response()
}

async fn starter_documents_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    require_starter_tms_entitlement(state, &user, StarterTmsPremiumAction::DocumentUpload).await?;
    Ok(user)
}

async fn starter_document_rows(
    db: &PgPool,
    company_name: &str,
    load_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<StarterDocumentRow>, sqlx::Error> {
    sqlx::query_as::<_, StarterDocumentRow>(
        r#"
        select
            starter_tms_documents.safe_document_ref,
            starter_tms_documents.load_id,
            loads.load_number,
            starter_tms_documents.intent,
            starter_tms_documents.label,
            starter_tms_documents.file_name,
            starter_tms_documents.content_type,
            starter_tms_documents.file_size_bytes,
            starter_tms_documents.scan_state,
            starter_tms_documents.packet_state,
            starter_tms_documents.retention_state,
            starter_tms_documents.retention_expires_at,
            starter_tms_documents.created_at
        from starter_tms_documents
        join loads
          on loads.id = starter_tms_documents.load_id
         and lower(loads.company_name) = lower(starter_tms_documents.company_name)
        where lower(starter_tms_documents.company_name) = lower($1)
          and ($2::uuid is null or starter_tms_documents.load_id = $2)
        order by starter_tms_documents.created_at desc, starter_tms_documents.id desc
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(load_id)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn starter_document_row_for_idempotency(
    db: &PgPool,
    company_name: &str,
    idempotency_key: &str,
) -> Result<Option<StarterDocumentRow>, sqlx::Error> {
    sqlx::query_as::<_, StarterDocumentRow>(
        r#"
        select
            starter_tms_documents.safe_document_ref,
            starter_tms_documents.load_id,
            loads.load_number,
            starter_tms_documents.intent,
            starter_tms_documents.label,
            starter_tms_documents.file_name,
            starter_tms_documents.content_type,
            starter_tms_documents.file_size_bytes,
            starter_tms_documents.scan_state,
            starter_tms_documents.packet_state,
            starter_tms_documents.retention_state,
            starter_tms_documents.retention_expires_at,
            starter_tms_documents.created_at
        from starter_tms_documents
        join loads
          on loads.id = starter_tms_documents.load_id
         and lower(loads.company_name) = lower(starter_tms_documents.company_name)
        where lower(starter_tms_documents.company_name) = lower($1)
          and starter_tms_documents.idempotency_key = $2
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(idempotency_key)
    .fetch_optional(db)
    .await
}

async fn insert_starter_document(
    tx: &mut Transaction<'_, Postgres>,
    document_id: Uuid,
    safe_document_ref: &str,
    company_name: &str,
    upload: &NormalizedStarterDocumentUpload,
    user_id: Uuid,
    idempotency_key: &str,
) -> Result<StarterDocumentRow, sqlx::Error> {
    sqlx::query_as::<_, StarterDocumentRow>(
        r#"
        insert into starter_tms_documents (
            id, company_name, load_id, safe_document_ref, intent, label, file_name,
            content_type, file_size_bytes, scan_state, packet_state, retention_state,
            retention_expires_at, uploaded_by_user_id, idempotency_key
        )
        values (
            $1, $2, $3, $4, $5, $6, $7,
            $8, $9, 'pending_scan', 'included_in_packet', 'retained_90_days',
            now() + interval '90 days', $10, $11
        )
        returning
            safe_document_ref,
            load_id,
            (select load_number from loads where loads.id = starter_tms_documents.load_id) as load_number,
            intent,
            label,
            file_name,
            content_type,
            file_size_bytes,
            scan_state,
            packet_state,
            retention_state,
            retention_expires_at,
            created_at
        "#,
    )
    .bind(document_id)
    .bind(company_name)
    .bind(upload.load_id)
    .bind(safe_document_ref)
    .bind(upload.intent)
    .bind(upload.label)
    .bind(&upload.file_name)
    .bind(&upload.content_type)
    .bind(upload.file_size_bytes)
    .bind(user_id)
    .bind(idempotency_key)
    .fetch_one(&mut **tx)
    .await
}

async fn insert_starter_document_audit_event(
    tx: &mut Transaction<'_, Postgres>,
    company_name: &str,
    upload: &NormalizedStarterDocumentUpload,
    safe_document_ref: &str,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, 'starter_document_uploaded', $3, $4::jsonb)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(upload.load_id)
    .bind(user_id)
    .bind(
        json!({
            "company_scope": "session_company_only",
            "company_name_present": !company_name.trim().is_empty(),
            "route": "POST /api/starter-tms/documents",
            "customer_route": STARTER_DOCUMENTS_CUSTOMER_ROUTE,
            "operation": "starter_document_uploaded",
            "safe_document_ref": safe_document_ref,
            "intent": upload.intent,
            "label": upload.label,
            "file_name_present": !upload.file_name.is_empty(),
            "content_type": upload.content_type,
            "file_size_bytes": upload.file_size_bytes,
            "scan_state": "pending_scan",
            "packet_state": "included_in_packet",
            "retention_days": STARTER_DOCUMENTS_RETENTION_DAYS,
            "audit_evidence": STARTER_DOCUMENTS_AUDIT_EVIDENCE
        })
        .to_string(),
    )
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

async fn starter_load_is_company_scoped_starter_load(
    db: &PgPool,
    company_name: &str,
    load_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from loads
            join lateral (
                select load_events.event_data
                from load_events
                where load_events.load_id = loads.id
                  and load_events.event_type = 'load_created'
                  and lower(coalesce(
                      load_events.event_data->'after'->>'source_label',
                      load_events.event_data->>'source_label',
                      ''
                  )) = lower($3)
                order by load_events.created_at asc, load_events.id asc
                limit 1
            ) create_event on true
            where loads.id = $2
              and lower(loads.company_name) = lower($1)
        )
        "#,
    )
    .bind(company_name)
    .bind(load_id)
    .bind(STARTER_DOCUMENTS_LOAD_SOURCE_LABEL)
    .fetch_one(db)
    .await
}

fn normalize_starter_document_upload(
    request: StarterDocumentUploadRequest,
) -> Result<NormalizedStarterDocumentUpload, &'static str> {
    let (intent, label) = starter_document_intent_label(&request.intent)
        .ok_or("starter_tms_document_invalid_intent")?;
    let file_name = normalize_starter_document_file_name(&request.file_name)?;
    let content_type = normalize_starter_document_content_type(&request.content_type)?;
    if request.file_size_bytes <= 0 || request.file_size_bytes > STARTER_DOCUMENTS_MAX_FILE_BYTES {
        return Err("starter_tms_document_file_invalid");
    }

    Ok(NormalizedStarterDocumentUpload {
        load_id: request.load_id,
        intent,
        label,
        file_name,
        content_type,
        file_size_bytes: request.file_size_bytes,
    })
}

fn starter_document_intent_label(value: &str) -> Option<(&'static str, &'static str)> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "pod" | "upload_pod" => Some(("upload_pod", "Upload POD")),
        "rate_confirmation" | "rate_con" | "upload_rate_confirmation" => {
            Some(("upload_rate_confirmation", "Upload rate confirmation"))
        }
        "lumper_receipt" | "upload_lumper_receipt" => {
            Some(("upload_lumper_receipt", "Upload lumper receipt"))
        }
        "scale_ticket" | "upload_scale_ticket" => {
            Some(("upload_scale_ticket", "Upload scale ticket"))
        }
        "attach_to_starter_load" | "attach_to_starter_created_load" | "attach" => {
            Some(("attach_to_starter_load", "Attach to Starter-created load"))
        }
        _ => None,
    }
}

fn normalize_starter_document_file_name(value: &str) -> Result<String, &'static str> {
    let name = value.trim();
    if name.is_empty()
        || name.len() > 160
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
        || name.chars().any(|ch| ch.is_control())
    {
        return Err("starter_tms_document_file_invalid");
    }
    let extension = name
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !matches!(extension.as_str(), "pdf" | "png" | "jpg" | "jpeg" | "txt") {
        return Err("starter_tms_document_file_invalid");
    }
    Ok(name.to_string())
}

fn normalize_starter_document_content_type(value: &str) -> Result<String, &'static str> {
    let content_type = value.trim().to_ascii_lowercase();
    if matches!(
        content_type.as_str(),
        "application/pdf" | "image/png" | "image/jpeg" | "text/plain"
    ) {
        Ok(content_type)
    } else {
        Err("starter_tms_document_file_invalid")
    }
}

fn starter_document_item(row: StarterDocumentRow) -> StarterDocumentItem {
    StarterDocumentItem {
        safe_document_ref: row.safe_document_ref,
        load_id: row.load_id,
        load_number: row.load_number,
        intent: row.intent,
        label: row.label,
        file_name: row.file_name,
        content_type: row.content_type,
        file_size_bytes: row.file_size_bytes,
        scan_label: starter_document_scan_label(&row.scan_state),
        scan_state: row.scan_state,
        packet_state: row.packet_state,
        retention_state: row.retention_state,
        retention_expires_at: row.retention_expires_at,
        created_at: row.created_at,
    }
}

fn starter_document_scan_label(scan_state: &str) -> &'static str {
    match scan_state {
        "scan_clean" => "Scan complete",
        "scan_unavailable" => "Scan unavailable",
        "scan_failed" => "Needs review",
        _ => "Scan pending",
    }
}

fn starter_document_intents() -> Vec<StarterDocumentIntent> {
    vec![
        StarterDocumentIntent {
            intent: "upload_pod",
            label: "Upload POD",
        },
        StarterDocumentIntent {
            intent: "upload_rate_confirmation",
            label: "Upload rate confirmation",
        },
        StarterDocumentIntent {
            intent: "upload_lumper_receipt",
            label: "Upload lumper receipt",
        },
        StarterDocumentIntent {
            intent: "upload_scale_ticket",
            label: "Upload scale ticket",
        },
        StarterDocumentIntent {
            intent: "attach_to_starter_load",
            label: "Attach to Starter-created load",
        },
    ]
}

fn starter_document_scan_states() -> Vec<StarterDocumentScanState> {
    vec![
        StarterDocumentScanState {
            state: "pending_scan",
            label: "Scan pending",
            customer_next_action: "Keep the document attached while Saber TMS checks it.",
        },
        StarterDocumentScanState {
            state: "scan_clean",
            label: "Scan complete",
            customer_next_action: "Document can stay in the packet.",
        },
        StarterDocumentScanState {
            state: "scan_unavailable",
            label: "Scan unavailable",
            customer_next_action: "Contact support if the packet is blocked.",
        },
        StarterDocumentScanState {
            state: "scan_failed",
            label: "Needs review",
            customer_next_action: "Upload a clean copy or contact support.",
        },
    ]
}

fn starter_document_stable_errors() -> Vec<&'static str> {
    vec![
        "authentication_required",
        "starter_tms_company_scope_required",
        "database_unconfigured",
        "starter_tms_document_load_not_found",
        "starter_tms_document_invalid_intent",
        "starter_tms_document_file_invalid",
        "starter_tms_document_csrf_required",
        "starter_tms_document_idempotency_required",
        "starter_tms_document_idempotency_invalid",
        "starter_tms_documents_query_failed",
        "starter_tms_document_upload_failed",
        "starter_tms_document_audit_failed",
    ]
}

fn starter_documents_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    let valid = headers
        .get(STARTER_DOCUMENTS_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(|value| value == STARTER_DOCUMENTS_CSRF_TOKEN)
        .unwrap_or(false);
    if valid {
        Ok(())
    } else {
        Err(api_error(
            StatusCode::FORBIDDEN,
            "starter_tms_document_csrf_required",
        ))
    }
}

fn starter_documents_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let Some(value) = headers
        .get(STARTER_DOCUMENTS_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "starter_tms_document_idempotency_required",
        ));
    };
    if value.len() > 120 || value.chars().any(|ch| ch.is_control()) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "starter_tms_document_idempotency_invalid",
        ));
    }
    Ok(value.to_string())
}

fn starter_company_scope(user: &AuthUser) -> Option<String> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company_name| !company_name.is_empty())
        .map(str::to_string)
}

fn starter_document_safe_ref(id: Uuid) -> String {
    format!("starter-doc-{}", id.simple())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::{header, Request, StatusCode},
    };
    use tower::ServiceExt;

    use crate::{
        config::AppConfig, loadboard::client::LoadboardClient, middleware::rate_limit::RateLimiter,
        state::AppState,
    };

    fn test_state() -> AppState {
        let mut config = AppConfig::from_env();
        config.database_url = None;

        AppState {
            config,
            db: None,
            search_rate_limiter: RateLimiter::default(),
            loadboard_client: LoadboardClient::new("https://stloads.example", None),
        }
    }

    #[test]
    fn starter_document_upload_accepts_only_lite_intents_and_safe_files() {
        for (intent, label) in [
            ("upload_pod", "Upload POD"),
            ("Upload rate confirmation", "Upload rate confirmation"),
            ("upload_lumper_receipt", "Upload lumper receipt"),
            ("upload_scale_ticket", "Upload scale ticket"),
            ("attach_to_starter_load", "Attach to Starter-created load"),
        ] {
            let request = StarterDocumentUploadRequest {
                load_id: Uuid::from_u128(7),
                intent: intent.to_string(),
                file_name: "packet.pdf".to_string(),
                content_type: "application/pdf".to_string(),
                file_size_bytes: 1024,
            };
            let normalized = normalize_starter_document_upload(request).expect("valid upload");
            assert_eq!(normalized.label, label);
            assert_eq!(normalized.content_type, "application/pdf");
        }

        for request in [
            StarterDocumentUploadRequest {
                load_id: Uuid::from_u128(7),
                intent: "carrier invoice".to_string(),
                file_name: "packet.pdf".to_string(),
                content_type: "application/pdf".to_string(),
                file_size_bytes: 1024,
            },
            StarterDocumentUploadRequest {
                load_id: Uuid::from_u128(7),
                intent: "upload_pod".to_string(),
                file_name: "../pod.pdf".to_string(),
                content_type: "application/pdf".to_string(),
                file_size_bytes: 1024,
            },
            StarterDocumentUploadRequest {
                load_id: Uuid::from_u128(7),
                intent: "upload_pod".to_string(),
                file_name: "pod.exe".to_string(),
                content_type: "application/octet-stream".to_string(),
                file_size_bytes: 1024,
            },
            StarterDocumentUploadRequest {
                load_id: Uuid::from_u128(7),
                intent: "upload_pod".to_string(),
                file_name: "pod.pdf".to_string(),
                content_type: "application/pdf".to_string(),
                file_size_bytes: STARTER_DOCUMENTS_MAX_FILE_BYTES + 1,
            },
        ] {
            assert!(normalize_starter_document_upload(request).is_err());
        }
    }

    #[test]
    fn starter_documents_response_is_customer_safe() {
        let routes = include_str!("../../../apiroutes.md");
        let row = StarterDocumentRow {
            safe_document_ref: "starter-doc-safe".to_string(),
            load_id: Uuid::from_u128(9),
            load_number: "SL-100".to_string(),
            intent: "upload_pod".to_string(),
            label: "Upload POD".to_string(),
            file_name: "pod.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            file_size_bytes: 2048,
            scan_state: "pending_scan".to_string(),
            packet_state: "included_in_packet".to_string(),
            retention_state: "retained_90_days".to_string(),
            retention_expires_at: Utc::now(),
            created_at: Utc::now(),
        };
        let response = StarterDocumentsResponse {
            source: STARTER_DOCUMENTS_SOURCE,
            customer_route: STARTER_DOCUMENTS_CUSTOMER_ROUTE,
            empty: false,
            packet_export_enabled: true,
            documents: vec![starter_document_item(row)],
            upload_intents: starter_document_intents(),
            scan_states: starter_document_scan_states(),
            retention_days: STARTER_DOCUMENTS_RETENTION_DAYS,
            audit_evidence: STARTER_DOCUMENTS_AUDIT_EVIDENCE,
            stable_errors: starter_document_stable_errors(),
        };
        let payload = serde_json::to_string(&response).expect("documents json");

        assert!(routes.contains("Starter Documents Lite route contract"));
        assert_eq!(response.source, "starter_tms");
        assert_eq!(response.customer_route, "/tms");
        assert!(response.packet_export_enabled);
        assert!(response
            .upload_intents
            .iter()
            .any(|intent| intent.label == "Upload POD"));
        assert!(response
            .scan_states
            .iter()
            .any(|state| state.state == "pending_scan" && state.label == "Scan pending"));
        assert!(response
            .stable_errors
            .contains(&"starter_tms_document_file_invalid"));

        for forbidden in [
            "storage_key",
            "signed_url",
            "provider_payload",
            "malware_scan_payload",
            "queue",
            "/api/documents",
            "/documents",
            "company_name",
            "SQL",
            "stack",
            "margin",
            "cost",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter Documents Lite response leaked {forbidden}: {payload}"
            );
        }
    }

    #[test]
    fn starter_documents_queries_are_company_and_starter_load_scoped() {
        let source = include_str!("starter_documents.rs");

        assert!(source.contains("lower(starter_tms_documents.company_name) = lower($1)"));
        assert!(source
            .contains("lower(loads.company_name) = lower(starter_tms_documents.company_name)"));
        assert!(source.contains("where loads.id = $2"));
        assert!(source.contains("and lower(loads.company_name) = lower($1)"));
        assert!(source.contains("load_events.event_type = 'load_created'"));
        assert!(source.contains("source_label"));
        assert_eq!(STARTER_DOCUMENTS_LOAD_SOURCE_LABEL, "Starter TMS /tms");
    }

    #[tokio::test]
    async fn starter_documents_route_requires_authenticated_session() {
        let app = starter_documents_routes().with_state(test_state());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/documents")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE),
            Some(&header::HeaderValue::from_static("application/json"))
        );
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body = String::from_utf8(body.to_vec()).expect("utf8");
        assert!(body.contains("authentication_required"));
    }
}
