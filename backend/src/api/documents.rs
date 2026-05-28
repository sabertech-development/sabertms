use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{require_permission, SEARCH_DOCUMENTS},
    state::AppState,
};

pub fn document_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_documents).post(upload_document))
        .route("/:id", get(get_document))
}

const DEFAULT_DOCUMENT_LIST_LIMIT: i64 = 50;
const MAX_DOCUMENT_LIST_LIMIT: i64 = 100;
const MAX_DOCUMENT_UPLOAD_BYTES: i64 = 50 * 1024 * 1024;

#[derive(Debug, Deserialize)]
struct DocumentListQuery {
    sort: Option<String>,
    limit: Option<i64>,
    view: Option<String>,
    owner: Option<String>,
    status: Option<String>,
    source: Option<String>,
    #[serde(rename = "type")]
    document_type: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    age: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentUploadRequest {
    pub document_type: String,
    pub linked_record_type: String,
    pub linked_record_id: Option<Uuid>,
    pub file_name: String,
    pub content_type: Option<String>,
    pub file_size_bytes: Option<i64>,
    pub source: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentUpload {
    document_type: String,
    linked_record_type: String,
    linked_record_id: Uuid,
    file_name: String,
    content_type: String,
    file_size_bytes: i64,
    source: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentRecord {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub file_name: String,
    pub document_type: String,
    pub status: String,
    pub virus_scan_status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentLibraryRecord {
    pub id: Uuid,
    pub document_type: String,
    pub load_id: Option<Uuid>,
    pub load_number: Option<String>,
    pub customer: Option<String>,
    pub carrier: Option<String>,
    pub status: String,
    pub owner: Option<String>,
    pub uploaded_by: String,
    pub upload_time: DateTime<Utc>,
    pub source: String,
    pub virus_scan_status: String,
    pub review_state: String,
}

#[derive(Debug, Serialize)]
pub struct DocumentUploadResponse {
    pub document: DocumentRecord,
    pub upload_state: &'static str,
    pub progress_percent: u8,
    pub failure: Option<String>,
}

async fn list_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DocumentListQuery>,
) -> Response {
    let user = match require_document_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let limit = query
        .limit
        .unwrap_or(DEFAULT_DOCUMENT_LIST_LIMIT)
        .clamp(1, MAX_DOCUMENT_LIST_LIMIT);
    let sort_clause = document_list_sort_clause(query.sort.as_deref().unwrap_or_default());
    let filters = DocumentReviewQueueFilters::from_query(&query);
    let age_clause = document_review_queue_age_clause(filters.age.as_deref());
    let sql = format!(
        r#"
        with carrier_events as (
            select distinct on (load_events.load_id)
                load_events.load_id,
                carriers.name as carrier_name
            from load_events
            left join carriers on carriers.id = case
                when load_events.event_data->>'carrier_id' ~* '^[0-9a-f]{{8}}-[0-9a-f]{{4}}-[0-9a-f]{{4}}-[0-9a-f]{{4}}-[0-9a-f]{{12}}$'
                then (load_events.event_data->>'carrier_id')::uuid
                else null
            end
            where load_events.event_data ? 'carrier_id'
            order by load_events.load_id, load_events.created_at desc
        ),
        load_sources as (
            select distinct on (load_events.load_id)
                load_events.load_id,
                coalesce(nullif(load_events.event_data->>'source', ''), 'stloads') as source
            from load_events
            where load_events.event_data ? 'loadboard_source_id'
               or lower(coalesce(load_events.event_data->>'source', '')) in ('stloads', 'email', 'edi', 'api')
            order by load_events.load_id, load_events.created_at desc
        ),
        document_rows as (
        select
            documents.id,
            documents.document_type,
            case when documents.entity_type = 'load' then loads.id else null end as load_id,
            case when documents.entity_type = 'load' then loads.load_number else null end as load_number,
            customers.name as customer,
            carrier_events.carrier_name as carrier,
            documents.status,
            owner.display_name as owner,
            'System'::text as uploaded_by,
            documents.created_at as upload_time,
            coalesce(load_sources.source, 'upload') as source,
            coalesce(nullif(documents.virus_scan_status, ''), 'pending') as virus_scan_status,
            case
                when lower(coalesce(nullif(documents.virus_scan_status, ''), 'pending')) in ('failed', 'infected') then 'scan_failed'
                when lower(coalesce(nullif(documents.virus_scan_status, ''), 'pending')) <> 'clean' then 'scan_pending'
                when owner.display_name is null then 'owner_assignment'
                when lower(documents.status) in ('rejected', 'void', 'voided') then 'correction_requested'
                when lower(documents.status) in ('approval_required', 'pending_approval') then 'approval_required'
                when lower(documents.status) in ('rejection_required', 'pending_rejection') then 'rejection_required'
                when lower(documents.status) in ('approved', 'active', 'complete', 'completed', 'received') then 'ready'
                else 'needs_review'
            end as review_state,
            lower(coalesce(owner.display_name, '')) as owner_filter,
            lower(coalesce(customers.name, '')) as customer_filter,
            lower(coalesce(carrier_events.carrier_name, '')) as carrier_filter
        from documents
        left join loads on documents.entity_type = 'load' and loads.id = documents.entity_id
        left join customers on customers.id = loads.customer_id
        left join users owner on owner.id = loads.assigned_user_id
        left join carrier_events on carrier_events.load_id = loads.id
        left join load_sources on load_sources.load_id = loads.id
        where documents.company_name = $1
        )
        select id, document_type, load_id, load_number, customer, carrier, status, owner,
               uploaded_by, upload_time, source, virus_scan_status, review_state
        from document_rows
        where ($3::bool = false or review_state in (
            'needs_review', 'correction_requested', 'approval_required', 'rejection_required',
            'owner_assignment', 'scan_failed', 'scan_pending'
        ))
          and ($4::text is null or ($4 = 'unassigned' and owner is null) or owner_filter = $4)
          and ($5::text is null or review_state = $5)
          and ($6::text is null or source = $6)
          and ($7::text is null or document_type = $7)
          and ($8::text is null or customer_filter = $8)
          and ($9::text is null or carrier_filter = $9)
          {age_clause}
        order by {sort_clause}
        limit $2
        "#
    );

    match sqlx::query_as::<_, DocumentLibraryRecord>(&sql)
        .bind(company_name)
        .bind(limit)
        .bind(filters.review_only)
        .bind(filters.owner.as_deref())
        .bind(filters.status.as_deref())
        .bind(filters.source.as_deref())
        .bind(filters.document_type.as_deref())
        .bind(filters.customer.as_deref())
        .bind(filters.carrier.as_deref())
        .fetch_all(db)
        .await
    {
        Ok(records) => Json(records).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_list_query_failed",
        ),
    }
}

async fn upload_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentUploadRequest>,
) -> Response {
    let user = match require_document_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let upload = match validate_document_upload_request(&request) {
        Ok(upload) => upload,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match linked_record_exists(
        db,
        company_name,
        &upload.linked_record_type,
        upload.linked_record_id,
    )
    .await
    {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "linked_record_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "linked_record_lookup_failed",
            )
        }
    }

    let id = Uuid::new_v4();
    match sqlx::query_as::<_, DocumentRecord>(
        r#"
        insert into documents (
            id, entity_type, entity_id, file_name, document_type, status, virus_scan_status, company_name
        )
        values ($1, $2, $3, $4, $5, 'uploaded', 'pending', $6)
        returning id, entity_type, entity_id, file_name, document_type, status,
                  coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
                  created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(&upload.linked_record_type)
    .bind(upload.linked_record_id)
    .bind(&upload.file_name)
    .bind(&upload.document_type)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(document) => (
            StatusCode::CREATED,
            Json(DocumentUploadResponse {
                document,
                upload_state: "received",
                progress_percent: 100,
                failure: None,
            }),
        )
            .into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_upload_failed"),
    }
}

async fn get_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, entity_type, entity_id, file_name, document_type, status,
               coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
               created_at, updated_at
        from documents
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => Json(record).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_query_failed"),
    }
}

async fn require_document_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    require_permission(&user, SEARCH_DOCUMENTS)?;
    Ok(user)
}

fn required_document_company_scope(user: &AuthUser) -> Result<&str, Response> {
    let company_name = user.company_name.as_deref().unwrap_or_default().trim();
    if company_name.is_empty() {
        Err(api_error(StatusCode::FORBIDDEN, "company_scope_required"))
    } else {
        Ok(company_name)
    }
}

fn document_list_sort_clause(sort: &str) -> &'static str {
    match sort {
        "type_asc" => "document_type asc, upload_time desc, id asc",
        "type_desc" => "document_type desc, upload_time desc, id asc",
        "status_asc" => "status asc, upload_time desc, id asc",
        "status_desc" => "status desc, upload_time desc, id asc",
        "owner_asc" => "owner asc nulls last, upload_time desc, id asc",
        "owner_desc" => "owner desc nulls last, upload_time desc, id asc",
        "uploaded_asc" => "upload_time asc, id asc",
        "uploaded_desc" => "upload_time desc, id asc",
        "source_asc" => "source asc, upload_time desc, id asc",
        "source_desc" => "source desc, upload_time desc, id asc",
        _ => "upload_time desc, id asc",
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct DocumentReviewQueueFilters {
    review_only: bool,
    owner: Option<String>,
    status: Option<String>,
    source: Option<String>,
    document_type: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    age: Option<String>,
}

impl DocumentReviewQueueFilters {
    fn from_query(query: &DocumentListQuery) -> Self {
        Self {
            review_only: document_review_queue_view(query.view.as_deref()),
            owner: normalize_document_review_owner(query.owner.as_deref()),
            status: normalize_document_review_status(query.status.as_deref()),
            source: normalize_document_review_source(query.source.as_deref()),
            document_type: query
                .document_type
                .as_deref()
                .and_then(|value| normalize_document_classification(value).ok()),
            customer: normalize_document_review_text_filter(query.customer.as_deref()),
            carrier: normalize_document_review_text_filter(query.carrier.as_deref()),
            age: normalize_document_review_age(query.age.as_deref()),
        }
    }
}

fn document_review_queue_view(value: Option<&str>) -> bool {
    matches!(
        value.map(normalize_document_token).as_deref(),
        Some("review")
    )
}

fn normalize_document_review_owner(value: Option<&str>) -> Option<String> {
    let value = value?.trim();
    if value.eq_ignore_ascii_case("unassigned") {
        return Some("unassigned".to_string());
    }
    normalize_document_review_text_filter(Some(value))
}

fn normalize_document_review_text_filter(value: Option<&str>) -> Option<String> {
    let value = value?.trim().to_ascii_lowercase();
    if value.is_empty()
        || value.len() > 80
        || !value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, ' ' | '.' | '&'))
    {
        None
    } else {
        Some(value)
    }
}

fn normalize_document_review_status(value: Option<&str>) -> Option<String> {
    match value
        .map(normalize_document_token)
        .unwrap_or_default()
        .as_str()
    {
        "needs_review" => Some("needs_review".to_string()),
        "correction_requested" => Some("correction_requested".to_string()),
        "approval_required" => Some("approval_required".to_string()),
        "rejection_required" => Some("rejection_required".to_string()),
        "owner_assignment" | "unassigned" => Some("owner_assignment".to_string()),
        "scan_failed" => Some("scan_failed".to_string()),
        "scan_pending" => Some("scan_pending".to_string()),
        _ => None,
    }
}

fn normalize_document_review_source(value: Option<&str>) -> Option<String> {
    let source = normalize_document_source(value);
    if value.is_some() && source != "upload"
        || matches!(
            value.map(normalize_document_token).as_deref(),
            Some("upload")
        )
    {
        Some(source)
    } else {
        None
    }
}

fn normalize_document_review_age(value: Option<&str>) -> Option<String> {
    match value
        .map(normalize_document_token)
        .unwrap_or_default()
        .as_str()
    {
        "today" | "over_1_day" | "over_3_days" | "over_7_days" | "over_30_days" => {
            Some(normalize_document_token(value.unwrap_or_default()))
        }
        _ => None,
    }
}

fn document_review_queue_age_clause(age: Option<&str>) -> &'static str {
    match age {
        Some("today") => "and upload_time >= date_trunc('day', now())",
        Some("over_1_day") => "and upload_time < now() - interval '1 day'",
        Some("over_3_days") => "and upload_time < now() - interval '3 days'",
        Some("over_7_days") => "and upload_time < now() - interval '7 days'",
        Some("over_30_days") => "and upload_time < now() - interval '30 days'",
        _ => "",
    }
}

fn document_scan_allows_external_action(virus_scan_status: &str) -> bool {
    virus_scan_status.trim().eq_ignore_ascii_case("clean")
}

fn document_review_state(status: &str, virus_scan_status: &str) -> &'static str {
    let scan_status = normalize_document_token(virus_scan_status);
    if matches!(scan_status.as_str(), "failed" | "infected") {
        return "scan_failed";
    }
    if scan_status != "clean" {
        return "scan_pending";
    }

    match normalize_document_token(status).as_str() {
        "approval_required" | "pending_approval" => "approval_required",
        "rejection_required" | "pending_rejection" => "rejection_required",
        "approved" | "active" | "complete" | "completed" | "received" => "ready",
        "rejected" | "void" | "voided" => "correction_requested",
        _ => "needs_review",
    }
}

fn validate_document_upload_request(
    request: &DocumentUploadRequest,
) -> Result<NormalizedDocumentUpload, &'static str> {
    let document_type = normalize_document_classification(&request.document_type)?;

    let file_name = request.file_name.trim().to_string();
    if file_name.is_empty() {
        return Err("file_name_required");
    }

    let content_type = normalize_document_content_type(request.content_type.as_deref())
        .ok_or("content_type_required")?;
    if !is_approved_document_content_type(&content_type) {
        return Err("unsupported_document_file_type");
    }

    let file_size_bytes = request.file_size_bytes.ok_or("file_size_required")?;
    if file_size_bytes <= 0 {
        return Err("invalid_file_size");
    }
    if file_size_bytes > MAX_DOCUMENT_UPLOAD_BYTES {
        return Err("document_file_too_large");
    }

    let linked_record_type = normalize_linked_record_type(&request.linked_record_type)
        .ok_or("invalid_linked_record_type")?;
    let linked_record_id = request.linked_record_id.ok_or("linked_record_required")?;
    let source = normalize_document_source(request.source.as_deref());

    Ok(NormalizedDocumentUpload {
        document_type,
        linked_record_type,
        linked_record_id,
        file_name,
        content_type,
        file_size_bytes,
        source,
    })
}

fn normalize_linked_record_type(value: &str) -> Option<String> {
    match normalize_document_token(value).as_str() {
        "load" | "carrier" | "customer" | "task" | "claim" | "invoice" | "tracking_event" => {
            Some(normalize_document_token(value))
        }
        "tracking" | "load_event" => Some("tracking_event".to_string()),
        _ => None,
    }
}

fn normalize_document_source(value: Option<&str>) -> String {
    match value
        .map(normalize_document_token)
        .unwrap_or_default()
        .as_str()
    {
        "email" => "email".to_string(),
        "edi" => "edi".to_string(),
        "stloads" => "stloads".to_string(),
        "carrier_portal" => "carrier_portal".to_string(),
        "customer_portal" => "customer_portal".to_string(),
        "api" => "api".to_string(),
        "generated_template" => "generated_template".to_string(),
        _ => "upload".to_string(),
    }
}

fn normalize_document_content_type(value: Option<&str>) -> Option<String> {
    value
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
}

fn normalize_document_classification(value: &str) -> Result<String, &'static str> {
    let token = normalize_document_token(value);
    if token.is_empty() {
        return Err("document_type_required");
    }

    let classification = match token.as_str() {
        "bol" | "bill_of_lading" => "bol",
        "pod" | "proof_of_delivery" => "pod",
        "rate_confirmation" | "rate_confirm" | "ratecon" => "rate_confirmation",
        "invoice" => "invoice",
        "lumper_receipt" | "lumper" => "lumper_receipt",
        "scale_ticket" | "scale" => "scale_ticket",
        "accessorial_proof" | "accessorial" => "accessorial_proof",
        "carrier_packet" => "carrier_packet",
        "insurance" | "insurance_certificate" => "insurance",
        "w_9" | "w9" => "w_9",
        "claim_document" | "claim" => "claim_document",
        "photo" | "image" => "photo",
        "email_attachment" | "email" => "email_attachment",
        "custom" | "custom_document" | "custom_documents" => "custom",
        _ => return Err("invalid_document_type"),
    };

    Ok(classification.to_string())
}

fn is_approved_document_content_type(value: &str) -> bool {
    matches!(
        value,
        "application/pdf"
            | "image/jpeg"
            | "image/png"
            | "image/webp"
            | "text/plain"
            | "text/csv"
            | "application/msword"
            | "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            | "application/vnd.ms-excel"
            | "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    )
}

fn normalize_document_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

async fn linked_record_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    linked_record_type: &str,
    linked_record_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let query = match linked_record_type {
        "load" => "select exists(select 1 from loads where company_name = $1 and id = $2)",
        "carrier" => "select exists(select 1 from carriers where company_name = $1 and id = $2)",
        "customer" => "select exists(select 1 from customers where company_name = $1 and id = $2)",
        "task" => "select exists(select 1 from tasks where company_name = $1 and id = $2)",
        "invoice" => "select exists(select 1 from invoices where company_name = $1 and id = $2)",
        "claim" => {
            "select exists(
                select 1
                from load_events
                join loads on loads.id = load_events.load_id
                where loads.company_name = $1
                  and load_events.id = $2
                  and load_events.event_type = 'load_claim_opened'
            )"
        }
        "tracking_event" => {
            "select exists(
                select 1
                from load_events
                join loads on loads.id = load_events.load_id
                where loads.company_name = $1
                  and load_events.id = $2
            )"
        }
        _ => return Ok(false),
    };

    sqlx::query_scalar::<_, bool>(query)
        .bind(company_name)
        .bind(linked_record_id)
        .fetch_one(db)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn document_detail_response_preserves_core_fields() {
        let id = Uuid::from_u128(7);
        let record = DocumentRecord {
            id,
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(1)),
            file_name: "rate-confirmation.pdf".to_string(),
            document_type: "rate_confirmation".to_string(),
            status: "active".to_string(),
            virus_scan_status: "clean".to_string(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.id, id);
        assert_eq!(record.file_name, "rate-confirmation.pdf");
        assert_eq!(record.document_type, "rate_confirmation");
    }

    #[test]
    fn document_routes_mount_detail_endpoint() {
        let _routes = document_routes();
    }

    #[test]
    fn document_list_sort_tokens_cover_library_columns() {
        assert_eq!(
            document_list_sort_clause("type_asc"),
            "document_type asc, upload_time desc, id asc"
        );
        assert_eq!(
            document_list_sort_clause("status_desc"),
            "status desc, upload_time desc, id asc"
        );
        assert_eq!(
            document_list_sort_clause("owner_asc"),
            "owner asc nulls last, upload_time desc, id asc"
        );
        assert_eq!(
            document_list_sort_clause("uploaded_desc"),
            "upload_time desc, id asc"
        );
        assert_eq!(
            document_list_sort_clause("source_asc"),
            "source asc, upload_time desc, id asc"
        );
        assert_eq!(
            document_list_sort_clause("unsupported"),
            "upload_time desc, id asc"
        );
    }

    #[test]
    fn document_review_queue_filters_are_whitelisted_and_route_safe() {
        let filters = DocumentReviewQueueFilters::from_query(&DocumentListQuery {
            sort: Some("owner_asc".to_string()),
            limit: Some(25),
            view: Some("review".to_string()),
            owner: Some("unassigned".to_string()),
            status: Some("needs_review".to_string()),
            source: Some("email".to_string()),
            document_type: Some("pod".to_string()),
            customer: Some("Acme Foods".to_string()),
            carrier: Some("Blue Line".to_string()),
            age: Some("over_7_days".to_string()),
        });

        assert!(filters.review_only);
        assert_eq!(filters.owner.as_deref(), Some("unassigned"));
        assert_eq!(filters.status.as_deref(), Some("needs_review"));
        assert_eq!(filters.source.as_deref(), Some("email"));
        assert_eq!(filters.document_type.as_deref(), Some("pod"));
        assert_eq!(filters.customer.as_deref(), Some("acme foods"));
        assert_eq!(filters.carrier.as_deref(), Some("blue line"));
        assert_eq!(
            document_review_queue_age_clause(filters.age.as_deref()),
            "and upload_time < now() - interval '7 days'"
        );

        let unsafe_filters = DocumentReviewQueueFilters::from_query(&DocumentListQuery {
            sort: None,
            limit: None,
            view: Some("review;drop table documents".to_string()),
            owner: Some("ops@example.com';--".to_string()),
            status: Some("ready".to_string()),
            source: Some("wire".to_string()),
            document_type: Some("wire instructions".to_string()),
            customer: Some(" ".to_string()),
            carrier: Some(" ".to_string()),
            age: Some("forever".to_string()),
        });

        assert!(!unsafe_filters.review_only);
        assert_eq!(unsafe_filters.owner, None);
        assert_eq!(unsafe_filters.status, None);
        assert_eq!(unsafe_filters.source, None);
        assert_eq!(unsafe_filters.document_type, None);
        assert_eq!(unsafe_filters.customer, None);
        assert_eq!(unsafe_filters.carrier, None);
        assert_eq!(
            document_review_queue_age_clause(unsafe_filters.age.as_deref()),
            ""
        );
    }

    #[test]
    fn document_library_record_exposes_table_fields() {
        let id = Uuid::from_u128(7);
        let load_id = Uuid::from_u128(9);
        let record = DocumentLibraryRecord {
            id,
            document_type: "pod".to_string(),
            load_id: Some(load_id),
            load_number: Some("SBR-1001".to_string()),
            customer: Some("Acme Foods".to_string()),
            carrier: Some("Blue Line".to_string()),
            status: "received".to_string(),
            owner: Some("Ops Lead".to_string()),
            uploaded_by: "System".to_string(),
            upload_time: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            source: "upload".to_string(),
            virus_scan_status: "pending".to_string(),
            review_state: "needs_review".to_string(),
        };

        assert_eq!(record.id, id);
        assert_eq!(record.load_id, Some(load_id));
        assert_eq!(record.customer.as_deref(), Some("Acme Foods"));
        assert_eq!(record.owner.as_deref(), Some("Ops Lead"));
        assert_eq!(record.source, "upload");
        assert_eq!(record.virus_scan_status, "pending");
        assert_eq!(record.review_state, "needs_review");
    }

    #[test]
    fn document_scan_state_blocks_external_actions_until_clean() {
        assert!(document_scan_allows_external_action("clean"));
        assert!(!document_scan_allows_external_action("pending"));
        assert!(!document_scan_allows_external_action("failed"));
        assert!(!document_scan_allows_external_action("infected"));
        assert!(!document_scan_allows_external_action("unknown"));
        assert!(!document_scan_allows_external_action(" "));

        assert_eq!(document_review_state("approved", "clean"), "ready");
        assert_eq!(document_review_state("approved", "pending"), "scan_pending");
        assert_eq!(document_review_state("approved", "failed"), "scan_failed");
        assert_eq!(document_review_state("approved", "infected"), "scan_failed");
    }

    #[test]
    fn document_upload_request_requires_type_file_and_linked_record() {
        let missing_type = DocumentUploadRequest {
            document_type: " ".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: Some(Uuid::from_u128(1)),
            file_name: "pod.pdf".to_string(),
            content_type: Some("application/pdf".to_string()),
            file_size_bytes: Some(1024),
            source: Some("upload".to_string()),
        };
        assert_eq!(
            validate_document_upload_request(&missing_type).unwrap_err(),
            "document_type_required"
        );

        let missing_file = DocumentUploadRequest {
            document_type: "pod".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: Some(Uuid::from_u128(1)),
            file_name: " ".to_string(),
            content_type: Some("application/pdf".to_string()),
            file_size_bytes: Some(1024),
            source: Some("upload".to_string()),
        };
        assert_eq!(
            validate_document_upload_request(&missing_file).unwrap_err(),
            "file_name_required"
        );

        let missing_link = DocumentUploadRequest {
            document_type: "pod".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: None,
            file_name: "pod.pdf".to_string(),
            content_type: Some("application/pdf".to_string()),
            file_size_bytes: Some(1024),
            source: Some("upload".to_string()),
        };
        assert_eq!(
            validate_document_upload_request(&missing_link).unwrap_err(),
            "linked_record_required"
        );
    }

    #[test]
    fn document_upload_request_allows_supported_link_targets_and_source() {
        let supported = [
            "load",
            "carrier",
            "customer",
            "task",
            "claim",
            "invoice",
            "tracking_event",
        ];

        for linked_record_type in supported {
            let request = DocumentUploadRequest {
                document_type: "pod".to_string(),
                linked_record_type: linked_record_type.to_string(),
                linked_record_id: Some(Uuid::from_u128(1)),
                file_name: "pod.pdf".to_string(),
                content_type: Some("application/pdf".to_string()),
                file_size_bytes: Some(1024),
                source: Some("carrier_portal".to_string()),
            };
            let normalized = validate_document_upload_request(&request).unwrap();
            assert_eq!(normalized.linked_record_type, linked_record_type);
            assert_eq!(normalized.source, "carrier_portal");
        }

        let unsupported = DocumentUploadRequest {
            document_type: "pod".to_string(),
            linked_record_type: "loadboard".to_string(),
            linked_record_id: Some(Uuid::from_u128(1)),
            file_name: "pod.pdf".to_string(),
            content_type: Some("application/pdf".to_string()),
            file_size_bytes: Some(1024),
            source: Some("upload".to_string()),
        };
        assert_eq!(
            validate_document_upload_request(&unsupported).unwrap_err(),
            "invalid_linked_record_type"
        );
    }

    #[test]
    fn document_upload_file_controls_block_unsafe_or_oversized_files() {
        let mut request = DocumentUploadRequest {
            document_type: "pod".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: Some(Uuid::from_u128(1)),
            file_name: "pod.pdf".to_string(),
            content_type: Some("application/pdf".to_string()),
            file_size_bytes: Some(1024),
            source: Some("upload".to_string()),
        };
        let normalized = validate_document_upload_request(&request).unwrap();
        assert_eq!(normalized.content_type, "application/pdf");
        assert_eq!(normalized.file_size_bytes, 1024);

        request.content_type = Some("application/x-msdownload".to_string());
        assert_eq!(
            validate_document_upload_request(&request).unwrap_err(),
            "unsupported_document_file_type"
        );

        request.content_type = Some("application/pdf".to_string());
        request.file_size_bytes = Some(MAX_DOCUMENT_UPLOAD_BYTES + 1);
        assert_eq!(
            validate_document_upload_request(&request).unwrap_err(),
            "document_file_too_large"
        );

        request.file_size_bytes = Some(0);
        assert_eq!(
            validate_document_upload_request(&request).unwrap_err(),
            "invalid_file_size"
        );

        request.file_size_bytes = None;
        assert_eq!(
            validate_document_upload_request(&request).unwrap_err(),
            "file_size_required"
        );
    }

    #[test]
    fn document_upload_classification_allows_supported_types_and_blocks_unknowns() {
        let supported = [
            ("BOL", "bol"),
            ("POD", "pod"),
            ("rate confirmation", "rate_confirmation"),
            ("invoice", "invoice"),
            ("lumper receipt", "lumper_receipt"),
            ("scale ticket", "scale_ticket"),
            ("accessorial proof", "accessorial_proof"),
            ("carrier packet", "carrier_packet"),
            ("insurance", "insurance"),
            ("W-9", "w_9"),
            ("claim document", "claim_document"),
            ("photo", "photo"),
            ("email attachment", "email_attachment"),
            ("custom document", "custom"),
        ];

        for (raw_type, expected) in supported {
            let request = DocumentUploadRequest {
                document_type: raw_type.to_string(),
                linked_record_type: "load".to_string(),
                linked_record_id: Some(Uuid::from_u128(1)),
                file_name: "document.pdf".to_string(),
                content_type: Some("application/pdf".to_string()),
                file_size_bytes: Some(1024),
                source: Some("upload".to_string()),
            };
            let normalized = validate_document_upload_request(&request).unwrap();
            assert_eq!(normalized.document_type, expected);
        }

        let unsupported = DocumentUploadRequest {
            document_type: "wire instructions".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: Some(Uuid::from_u128(1)),
            file_name: "document.pdf".to_string(),
            content_type: Some("application/pdf".to_string()),
            file_size_bytes: Some(1024),
            source: Some("upload".to_string()),
        };
        assert_eq!(
            validate_document_upload_request(&unsupported).unwrap_err(),
            "invalid_document_type"
        );
    }
}
