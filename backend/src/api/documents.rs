use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{require_permission, SEARCH_DOCUMENTS},
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

pub fn document_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_documents).post(upload_document))
        .route("/duplicates/validate", post(validate_document_duplicate))
        .route("/:id", get(get_document))
        .route("/:id/duplicates/mark", post(mark_document_duplicate))
        .route("/:id/download", post(download_document))
        .route("/:id/links", post(link_document))
        .route("/:id/links/:link_id", delete(unlink_document))
        .route("/:id/preview", get(preview_document))
        .route("/:id/review", post(review_document))
        .route("/:id/text", get(get_document_text))
        .route("/:id/text/extract", post(extract_document_text))
        .route(
            "/:id/versions",
            get(list_document_versions).post(create_document_version),
        )
        .route("/:id/versions/:version_id", get(get_document_version))
}

const DEFAULT_DOCUMENT_LIST_LIMIT: i64 = 50;
const MAX_DOCUMENT_LIST_LIMIT: i64 = 100;
const MAX_DOCUMENT_UPLOAD_BYTES: i64 = 50 * 1024 * 1024;

#[derive(Debug, Deserialize)]
struct DocumentListQuery {
    q: Option<String>,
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
    date: Option<String>,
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
    pub file_hash: Option<String>,
    pub source: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentReviewRequest {
    pub action: String,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentLinkRequest {
    pub linked_record_type: String,
    pub linked_record_id: Option<Uuid>,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentVersionRequest {
    pub document_type: Option<String>,
    pub file_name: String,
    pub content_type: Option<String>,
    pub file_size_bytes: Option<i64>,
    pub reason: String,
    pub source: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentDuplicateMarkRequest {
    pub duplicate_of_document_id: Option<Uuid>,
    pub reason: String,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTextExtractionRequest {
    pub extraction_status: Option<String>,
    pub extracted_text: Option<String>,
    pub failure_reason: Option<String>,
    pub extraction_source: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentUpload {
    document_type: String,
    linked_record_type: String,
    linked_record_id: Uuid,
    file_name: String,
    content_type: String,
    file_size_bytes: i64,
    file_hash: Option<String>,
    source: String,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentLink {
    linked_record_type: String,
    linked_record_id: Uuid,
    reason: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentVersion {
    document_type: Option<String>,
    file_name: String,
    content_type: String,
    file_size_bytes: i64,
    reason: String,
    source: String,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentDuplicateMark {
    duplicate_of_document_id: Uuid,
    reason: String,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentTextExtraction {
    extraction_status: String,
    raw_text: Option<String>,
    redacted_text: Option<String>,
    failure_reason: Option<String>,
    extraction_source: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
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

#[derive(Debug, Serialize)]
pub struct DocumentReviewResponse {
    pub document: DocumentRecord,
    pub action: String,
    pub status: String,
    pub reason: Option<String>,
    pub reviewed_by: String,
    pub reviewed_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentPreviewResponse {
    pub document_id: Uuid,
    pub file_name: String,
    pub content_type: String,
    pub preview_kind: &'static str,
    pub available: bool,
    pub unavailable_reason: Option<&'static str>,
    pub redaction: DocumentRedactionSummary,
}

#[derive(Debug, Serialize)]
pub struct DocumentDownloadResponse {
    pub document_id: Uuid,
    pub file_name: String,
    pub content_type: String,
    pub download_state: &'static str,
    pub redaction: DocumentRedactionSummary,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentLinkRecord {
    pub id: Uuid,
    pub document_id: Uuid,
    pub linked_record_type: String,
    pub linked_record_id: Uuid,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub removed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct DocumentLinkResponse {
    pub link: DocumentLinkRecord,
    pub action: &'static str,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentVersionRecord {
    pub id: Uuid,
    pub document_id: Uuid,
    pub version_number: i32,
    pub file_name: String,
    pub document_type: String,
    pub status: String,
    pub content_type: String,
    pub file_size_bytes: i64,
    pub source: String,
    pub reason: Option<String>,
    pub created_by_email: String,
    pub created_at: DateTime<Utc>,
    pub is_current: bool,
}

#[derive(Debug, Serialize)]
pub struct DocumentVersionListResponse {
    pub document_id: Uuid,
    pub versions: Vec<DocumentVersionRecord>,
}

#[derive(Debug, Serialize)]
pub struct DocumentVersionResponse {
    pub document: DocumentRecord,
    pub version: DocumentVersionRecord,
    pub action: &'static str,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentDuplicateCandidate {
    pub id: Uuid,
    pub file_name: String,
    pub document_type: String,
    pub status: String,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub file_hash: Option<String>,
    pub file_size_bytes: Option<i64>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentDuplicateCandidateResponse {
    pub id: Uuid,
    pub file_name: String,
    pub document_type: String,
    pub status: String,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub match_reasons: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct DocumentDuplicateValidationResponse {
    pub duplicate_state: &'static str,
    pub candidates: Vec<DocumentDuplicateCandidateResponse>,
}

#[derive(Debug, Serialize)]
pub struct DocumentDuplicateMarkResponse {
    pub document: DocumentRecord,
    pub duplicate_of_document_id: Uuid,
    pub reason: String,
    pub marked_by: String,
    pub marked_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentTextExtractionRecord {
    pub document_id: Uuid,
    pub extraction_status: String,
    pub redacted_text: Option<String>,
    pub failure_reason: Option<String>,
    pub extraction_source: String,
    pub extracted_by_email: String,
    pub extracted_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTextExtractionResponse {
    pub extraction: DocumentTextExtractionRecord,
    pub redacted: bool,
    pub redaction: DocumentRedactionSummary,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DocumentRedactionSummary {
    pub required: bool,
    pub policy: &'static str,
    pub fields_redacted: Vec<&'static str>,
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
        latest_text_extractions as (
            select document_id, redacted_text
            from document_text_extractions
            where company_name = $1
              and extraction_status = 'completed'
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
            lower(coalesce(carrier_events.carrier_name, '')) as carrier_filter,
            lower(coalesce(documents.status, '')) as status_filter,
            lower(concat_ws(' ',
                documents.file_name,
                documents.document_type,
                documents.status,
                coalesce(documents.entity_type, ''),
                coalesce(loads.load_number, ''),
                coalesce(customers.name, ''),
                coalesce(carrier_events.carrier_name, ''),
                coalesce(owner.display_name, ''),
                coalesce(load_sources.source, 'upload'),
                coalesce(latest_text_extractions.redacted_text, '')
            )) as search_text
        from documents
        left join loads on documents.entity_type = 'load' and loads.id = documents.entity_id
        left join customers on customers.id = loads.customer_id
        left join users owner on owner.id = loads.assigned_user_id
        left join carrier_events on carrier_events.load_id = loads.id
        left join load_sources on load_sources.load_id = loads.id
        left join latest_text_extractions on latest_text_extractions.document_id = documents.id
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
          and ($5::text is null or review_state = $5 or status_filter = $5)
          and ($6::text is null or source = $6)
          and ($7::text is null or document_type = $7)
          and ($8::text is null or customer_filter = $8)
          and ($9::text is null or carrier_filter = $9)
          and ($10::text is null or search_text like ('%' || $10 || '%'))
          and ($11::date is null or (upload_time >= $11::date and upload_time < $11::date + interval '1 day'))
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
        .bind(filters.q.as_deref())
        .bind(filters.date)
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
            id, entity_type, entity_id, file_name, document_type, status,
            virus_scan_status, company_name, file_hash, file_size_bytes
        )
        values ($1, $2, $3, $4, $5, 'uploaded', 'pending', $6, $7, $8)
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
    .bind(upload.file_hash.as_deref())
    .bind(upload.file_size_bytes)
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

async fn validate_document_duplicate(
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

    match duplicate_document_candidates(db, company_name, &upload).await {
        Ok(candidates) => Json(DocumentDuplicateValidationResponse {
            duplicate_state: if candidates.is_empty() {
                "clear"
            } else {
                "possible_duplicate"
            },
            candidates,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_duplicate_lookup_failed",
        ),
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

async fn mark_document_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentDuplicateMarkRequest>,
) -> Response {
    let user = match require_document_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let duplicate = match validate_document_duplicate_mark_request(&request) {
        Ok(duplicate) => duplicate,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if duplicate.duplicate_of_document_id == id {
        return api_error(StatusCode::BAD_REQUEST, "document_duplicate_self_reference");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match document_exists(db, company_name, duplicate.duplicate_of_document_id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "duplicate_source_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_duplicate_mark_failed",
            )
        }
    }

    let document = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        update documents
        set status = 'duplicate',
            duplicate_of_document_id = $1,
            duplicate_marked_by_user_id = $2,
            duplicate_marked_at = now(),
            duplicate_reason = $3,
            updated_at = now()
        where id = $4
          and company_name = $5
        returning id, entity_type, entity_id, file_name, document_type, status,
                  coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
                  created_at, updated_at
        "#,
    )
    .bind(duplicate.duplicate_of_document_id)
    .bind(user.id)
    .bind(&duplicate.reason)
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
    {
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_duplicate_mark_failed",
            )
        }
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_duplicate_audit_event(
        &user,
        company_name,
        id,
        duplicate.duplicate_of_document_id,
        &duplicate.reason,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_duplicate_audit_failed",
        );
    }

    Json(DocumentDuplicateMarkResponse {
        document,
        duplicate_of_document_id: duplicate.duplicate_of_document_id,
        reason: duplicate.reason,
        marked_by: user.email,
        marked_at: Utc::now(),
    })
    .into_response()
}

async fn get_document_text(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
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

    match document_exists(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_text_query_failed",
            )
        }
    }

    match sqlx::query_as::<_, DocumentTextExtractionRecord>(
        r#"
        select document_id, extraction_status, redacted_text, failure_reason,
               extraction_source, extracted_by_email, extracted_at, updated_at
        from document_text_extractions
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(extraction)) => Json(DocumentTextExtractionResponse {
            extraction,
            redacted: true,
            redaction: document_text_redaction_summary(),
        })
        .into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "document_text_not_extracted"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_text_query_failed",
        ),
    }
}

async fn extract_document_text(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentTextExtractionRequest>,
) -> Response {
    let user = match require_document_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let extraction = match validate_document_text_extraction_request(&request) {
        Ok(extraction) => extraction,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match document_exists(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_text_extract_failed",
            )
        }
    }

    let extraction_id = Uuid::new_v4();
    let record = match sqlx::query_as::<_, DocumentTextExtractionRecord>(
        r#"
        insert into document_text_extractions (
            id, company_name, document_id, extraction_status, raw_text, redacted_text,
            failure_reason, extraction_source, extracted_by_user_id, extracted_by_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        on conflict (company_name, document_id)
        do update set
            extraction_status = excluded.extraction_status,
            raw_text = excluded.raw_text,
            redacted_text = excluded.redacted_text,
            failure_reason = excluded.failure_reason,
            extraction_source = excluded.extraction_source,
            extracted_by_user_id = excluded.extracted_by_user_id,
            extracted_by_email = excluded.extracted_by_email,
            updated_at = now()
        returning document_id, extraction_status, redacted_text, failure_reason,
                  extraction_source, extracted_by_email, extracted_at, updated_at
        "#,
    )
    .bind(extraction_id)
    .bind(company_name)
    .bind(id)
    .bind(&extraction.extraction_status)
    .bind(extraction.raw_text.as_deref())
    .bind(extraction.redacted_text.as_deref())
    .bind(extraction.failure_reason.as_deref())
    .bind(&extraction.extraction_source)
    .bind(user.id)
    .bind(&user.email)
    .fetch_one(db)
    .await
    {
        Ok(record) => record,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_text_extract_failed",
            )
        }
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_text_extraction_audit_event(
        &user,
        company_name,
        id,
        &record.extraction_status,
        &record.extraction_source,
        record.failure_reason.as_deref(),
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_text_extract_audit_failed",
        );
    }

    Json(DocumentTextExtractionResponse {
        extraction: record,
        redacted: true,
        redaction: document_text_redaction_summary(),
    })
    .into_response()
}

async fn preview_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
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

    let record = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, entity_type, entity_id, file_name, document_type, status,
               coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
               created_at, updated_at
        from documents
        where id = $1
          and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_preview_failed"),
    };

    Json(document_preview_response(&record)).into_response()
}

async fn download_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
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

    let record = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, entity_type, entity_id, file_name, document_type, status,
               coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
               created_at, updated_at
        from documents
        where id = $1
          and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_download_failed",
            )
        }
    };

    let response = match document_download_response(&record) {
        Ok(response) => response,
        Err(error) => return api_error(StatusCode::CONFLICT, error),
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_download_audit_event(
        &user,
        company_name,
        id,
        &record.file_name,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_download_audit_failed",
        );
    }

    Json(response).into_response()
}

async fn link_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentLinkRequest>,
) -> Response {
    let user = match require_document_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let link = match validate_document_link_request(&request) {
        Ok(link) => link,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match document_exists(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_link_failed"),
    }

    match linked_record_exists(
        db,
        company_name,
        &link.linked_record_type,
        link.linked_record_id,
    )
    .await
    {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "document_link_record_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_link_record_lookup_failed",
            )
        }
    }

    let link_id = Uuid::new_v4();
    let record = match sqlx::query_as::<_, DocumentLinkRecord>(
        r#"
        insert into document_links (
            id, company_name, document_id, linked_record_type, linked_record_id,
            linked_by_user_id, reason
        )
        values ($1, $2, $3, $4, $5, $6, $7)
        on conflict (company_name, document_id, linked_record_type, linked_record_id)
        where removed_at is null
        do update set
            reason = coalesce(excluded.reason, document_links.reason),
            updated_at = now()
        returning id, document_id, linked_record_type, linked_record_id, reason,
                  created_at, removed_at
        "#,
    )
    .bind(link_id)
    .bind(company_name)
    .bind(id)
    .bind(&link.linked_record_type)
    .bind(link.linked_record_id)
    .bind(user.id)
    .bind(link.reason.as_deref())
    .fetch_one(db)
    .await
    {
        Ok(record) => record,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_link_failed"),
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_link_audit_event(
        &user,
        company_name,
        id,
        record.id,
        &record.linked_record_type,
        record.linked_record_id,
        "document_link_created",
        record.reason.as_deref(),
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_link_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(DocumentLinkResponse {
            link: record,
            action: "linked",
        }),
    )
        .into_response()
}

async fn unlink_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, link_id)): Path<(Uuid, Uuid)>,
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

    let record = match sqlx::query_as::<_, DocumentLinkRecord>(
        r#"
        update document_links
        set removed_at = now(),
            removed_by_user_id = $4,
            updated_at = now()
        where id = $1
          and document_id = $2
          and company_name = $3
          and removed_at is null
        returning id, document_id, linked_record_type, linked_record_id, reason,
                  created_at, removed_at
        "#,
    )
    .bind(link_id)
    .bind(id)
    .bind(company_name)
    .bind(user.id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_unlink_failed"),
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_link_audit_event(
        &user,
        company_name,
        id,
        record.id,
        &record.linked_record_type,
        record.linked_record_id,
        "document_link_removed",
        record.reason.as_deref(),
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_unlink_audit_failed",
        );
    }

    Json(DocumentLinkResponse {
        link: record,
        action: "unlinked",
    })
    .into_response()
}

async fn list_document_versions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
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

    match document_exists(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_versions_query_failed",
            )
        }
    }

    match sqlx::query_as::<_, DocumentVersionRecord>(
        r#"
        select id, document_id, version_number, file_name, document_type, status,
               content_type, file_size_bytes, source, reason, created_by_email,
               created_at, is_current
        from document_versions
        where company_name = $1
          and document_id = $2
        order by version_number desc
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
    {
        Ok(versions) => Json(DocumentVersionListResponse {
            document_id: id,
            versions,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_versions_query_failed",
        ),
    }
}

async fn get_document_version(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, version_id)): Path<(Uuid, Uuid)>,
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

    match sqlx::query_as::<_, DocumentVersionRecord>(
        r#"
        select id, document_id, version_number, file_name, document_type, status,
               content_type, file_size_bytes, source, reason, created_by_email,
               created_at, is_current
        from document_versions
        where company_name = $1
          and document_id = $2
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(version_id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(version)) => Json(version).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_version_query_failed",
        ),
    }
}

async fn create_document_version(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentVersionRequest>,
) -> Response {
    let user = match require_document_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let version = match validate_document_version_request(&request) {
        Ok(version) => version,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let current = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, entity_type, entity_id, file_name, document_type, status,
               coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
               created_at, updated_at
        from documents
        where id = $1
          and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_version_create_failed",
            )
        }
    };

    if ensure_base_document_version(db, company_name, &current, &user)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_version_create_failed",
        );
    }

    let version_number = match next_document_version_number(db, company_name, id).await {
        Ok(version_number) => version_number,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_version_create_failed",
            )
        }
    };

    if sqlx::query(
        r#"
        update document_versions
        set is_current = false
        where company_name = $1
          and document_id = $2
          and is_current
        "#,
    )
    .bind(company_name)
    .bind(id)
    .execute(db)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_version_create_failed",
        );
    }

    let document_type = version
        .document_type
        .as_deref()
        .unwrap_or(&current.document_type)
        .to_string();
    let version_id = Uuid::new_v4();
    let record = match sqlx::query_as::<_, DocumentVersionRecord>(
        r#"
        insert into document_versions (
            id, company_name, document_id, version_number, file_name, document_type,
            status, content_type, file_size_bytes, source, reason, created_by_user_id,
            created_by_email, is_current
        )
        values ($1, $2, $3, $4, $5, $6, 'uploaded', $7, $8, $9, $10, $11, $12, true)
        returning id, document_id, version_number, file_name, document_type, status,
                  content_type, file_size_bytes, source, reason, created_by_email,
                  created_at, is_current
        "#,
    )
    .bind(version_id)
    .bind(company_name)
    .bind(id)
    .bind(version_number)
    .bind(&version.file_name)
    .bind(&document_type)
    .bind(&version.content_type)
    .bind(version.file_size_bytes)
    .bind(&version.source)
    .bind(&version.reason)
    .bind(user.id)
    .bind(&user.email)
    .fetch_one(db)
    .await
    {
        Ok(record) => record,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_version_create_failed",
            )
        }
    };

    let document = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        update documents
        set file_name = $1,
            document_type = $2,
            status = 'uploaded',
            virus_scan_status = 'pending',
            updated_at = now()
        where id = $3
          and company_name = $4
        returning id, entity_type, entity_id, file_name, document_type, status,
                  coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
                  created_at, updated_at
        "#,
    )
    .bind(&version.file_name)
    .bind(&document_type)
    .bind(id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(document) => document,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_version_create_failed",
            )
        }
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_version_audit_event(
        &user,
        company_name,
        id,
        record.id,
        record.version_number,
        &version.reason,
        &version.source,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_version_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(DocumentVersionResponse {
            document,
            version: record,
            action: "version_created",
        }),
    )
        .into_response()
}

async fn review_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentReviewRequest>,
) -> Response {
    let user = match require_document_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let decision = match validate_document_review_request(&request) {
        Ok(decision) => decision,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let document = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        update documents
        set status = $1,
            updated_at = now()
        where id = $2
          and company_name = $3
        returning id, entity_type, entity_id, file_name, document_type, status,
                  coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
                  created_at, updated_at
        "#,
    )
    .bind(decision.status)
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
    {
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_review_failed"),
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_review_audit_event(
        &user,
        company_name,
        id,
        &decision,
        correlation_id.as_deref(),
    );
    let _ = write_search_audit(db, audit).await;

    let reviewed_at = document.updated_at;
    Json(DocumentReviewResponse {
        document,
        action: decision.action.to_string(),
        status: decision.status.to_string(),
        reason: decision.reason.clone(),
        reviewed_by: user.email,
        reviewed_at,
    })
    .into_response()
}

async fn document_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        "select exists(select 1 from documents where company_name = $1 and id = $2)",
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_one(db)
    .await
}

async fn ensure_base_document_version(
    db: &sqlx::PgPool,
    company_name: &str,
    document: &DocumentRecord,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into document_versions (
            id, company_name, document_id, version_number, file_name, document_type,
            status, content_type, file_size_bytes, source, reason, created_by_user_id,
            created_by_email, is_current
        )
        select $1, $2, $3, 1, $4, $5, $6, $7, 1, 'existing_document',
               'Initial version captured before replacement', $8, $9, true
        where not exists (
            select 1
            from document_versions
            where company_name = $2
              and document_id = $3
        )
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(document.id)
    .bind(&document.file_name)
    .bind(&document.document_type)
    .bind(&document.status)
    .bind(document_preview_content_type(&document.file_name))
    .bind(user.id)
    .bind(&user.email)
    .execute(db)
    .await
    .map(|_| ())
}

async fn next_document_version_number(
    db: &sqlx::PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar::<_, i32>(
        r#"
        select coalesce(max(version_number), 0) + 1
        from document_versions
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_one(db)
    .await
}

async fn duplicate_document_candidates(
    db: &sqlx::PgPool,
    company_name: &str,
    upload: &NormalizedDocumentUpload,
) -> Result<Vec<DocumentDuplicateCandidateResponse>, sqlx::Error> {
    let candidates = sqlx::query_as::<_, DocumentDuplicateCandidate>(
        r#"
        select id, file_name, document_type, status, entity_type, entity_id,
               file_hash, file_size_bytes, created_at
        from documents
        where company_name = $1
          and lower(status) <> 'duplicate'
          and (
              ($2::text is not null and file_hash = $2)
              or (
                  entity_type = $3
                  and entity_id = $4
                  and document_type = $5
                  and lower(file_name) = lower($6)
              )
              or (
                  entity_type = $3
                  and entity_id = $4
                  and document_type = $5
                  and file_size_bytes = $7
              )
          )
        order by created_at desc, id
        limit 10
        "#,
    )
    .bind(company_name)
    .bind(upload.file_hash.as_deref())
    .bind(&upload.linked_record_type)
    .bind(upload.linked_record_id)
    .bind(&upload.document_type)
    .bind(&upload.file_name)
    .bind(upload.file_size_bytes)
    .fetch_all(db)
    .await?;

    Ok(candidates
        .into_iter()
        .filter_map(|candidate| {
            let match_reasons = document_duplicate_match_reasons(&candidate, upload);
            (!match_reasons.is_empty()).then_some(DocumentDuplicateCandidateResponse {
                id: candidate.id,
                file_name: candidate.file_name,
                document_type: candidate.document_type,
                status: candidate.status,
                entity_type: candidate.entity_type,
                entity_id: candidate.entity_id,
                created_at: candidate.created_at,
                match_reasons,
            })
        })
        .collect())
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
    q: Option<String>,
    owner: Option<String>,
    status: Option<String>,
    source: Option<String>,
    document_type: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    date: Option<NaiveDate>,
    age: Option<String>,
}

impl DocumentReviewQueueFilters {
    fn from_query(query: &DocumentListQuery) -> Self {
        Self {
            review_only: document_review_queue_view(query.view.as_deref()),
            q: normalize_document_search_query(query.q.as_deref()),
            owner: normalize_document_review_owner(query.owner.as_deref()),
            status: normalize_document_review_status(query.status.as_deref()),
            source: normalize_document_review_source(query.source.as_deref()),
            document_type: query
                .document_type
                .as_deref()
                .and_then(|value| normalize_document_classification(value).ok()),
            customer: normalize_document_review_text_filter(query.customer.as_deref()),
            carrier: normalize_document_review_text_filter(query.carrier.as_deref()),
            date: normalize_document_search_date(query.date.as_deref()),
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

fn normalize_document_search_query(value: Option<&str>) -> Option<String> {
    let value = value?.trim().to_ascii_lowercase();
    if value.len() < 2
        || value.len() > 120
        || !value.chars().all(|ch| {
            ch.is_ascii_alphanumeric()
                || matches!(ch, ' ' | '.' | '&' | '-' | '_' | '#' | '/' | ':')
        })
    {
        None
    } else {
        Some(value.split_whitespace().collect::<Vec<_>>().join(" "))
    }
}

fn normalize_document_search_date(value: Option<&str>) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value?.trim(), "%Y-%m-%d").ok()
}

fn normalize_document_review_status(value: Option<&str>) -> Option<String> {
    let token = value.map(normalize_document_token).unwrap_or_default();
    match token.as_str() {
        "needs_review" => Some("needs_review".to_string()),
        "correction_requested" => Some("correction_requested".to_string()),
        "approval_required" => Some("approval_required".to_string()),
        "rejection_required" => Some("rejection_required".to_string()),
        "owner_assignment" | "unassigned" => Some("owner_assignment".to_string()),
        "scan_failed" => Some("scan_failed".to_string()),
        "scan_pending" => Some("scan_pending".to_string()),
        _ if token.len() <= 40
            && !token.is_empty()
            && token
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '_') =>
        {
            Some(token)
        }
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

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentReviewDecision {
    action: &'static str,
    status: &'static str,
    operation: &'static str,
    reason: Option<String>,
}

fn validate_document_review_request(
    request: &DocumentReviewRequest,
) -> Result<NormalizedDocumentReviewDecision, &'static str> {
    let action = normalize_document_token(&request.action);
    let (action, status, operation, reason_required) = match action.as_str() {
        "approve" | "approved" => ("approve", "approved", "document_review_approved", false),
        "reject" | "rejected" => ("reject", "rejected", "document_review_rejected", true),
        "request_correction" | "correction_requested" | "correction" => (
            "request_correction",
            "correction_requested",
            "document_review_correction_requested",
            true,
        ),
        "mark_duplicate" | "duplicate" => (
            "mark_duplicate",
            "duplicate",
            "document_review_marked_duplicate",
            false,
        ),
        _ => return Err("invalid_document_review_action"),
    };

    let reason = request
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());

    if reason_required && reason.is_none() {
        return Err("document_review_reason_required");
    }

    Ok(NormalizedDocumentReviewDecision {
        action,
        status,
        operation,
        reason,
    })
}

fn document_review_audit_event(
    user: &AuthUser,
    company_name: &str,
    document_id: Uuid,
    decision: &NormalizedDocumentReviewDecision,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some(decision.action),
        "documents",
        json!({
            "action": decision.action,
            "status": decision.status,
            "reason": decision.reason,
            "reviewed_by": user.email,
            "reviewed_at": Utc::now().to_rfc3339(),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/review")
    .with_operation(decision.operation)
    .with_record(Some("document"), Some(&document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_download_response(
    record: &DocumentRecord,
) -> Result<DocumentDownloadResponse, &'static str> {
    match document_download_block_reason(record) {
        Some(reason) => Err(reason),
        None => Ok(DocumentDownloadResponse {
            document_id: record.id,
            file_name: document_redacted_display_file_name(record),
            content_type: document_preview_content_type(&record.file_name),
            download_state: "ready",
            redaction: document_redaction_summary(record, DocumentRedactionSurface::Download),
        }),
    }
}

fn document_download_block_reason(record: &DocumentRecord) -> Option<&'static str> {
    let status = normalize_document_token(&record.status);
    if matches!(status.as_str(), "legal_hold" | "legalhold" | "hold") {
        return Some("document_download_legal_hold");
    }
    if matches!(
        status.as_str(),
        "retention_expired" | "retention_blocked" | "expired" | "purged" | "deleted"
    ) {
        return Some("document_download_retention_blocked");
    }
    if !document_scan_allows_external_action(&record.virus_scan_status) {
        return Some("document_download_scan_not_clean");
    }
    None
}

fn document_download_audit_event(
    user: &AuthUser,
    company_name: &str,
    document_id: Uuid,
    file_name: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("download"),
        "documents",
        json!({
            "file_name": redact_document_sensitive_text(file_name),
            "downloaded_by": user.email,
            "downloaded_at": Utc::now().to_rfc3339(),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/download")
    .with_operation("document_download")
    .with_record(Some("document"), Some(&document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

#[allow(clippy::too_many_arguments)]
fn document_link_audit_event(
    user: &AuthUser,
    company_name: &str,
    document_id: Uuid,
    link_id: Uuid,
    linked_record_type: &str,
    linked_record_id: Uuid,
    operation: &'static str,
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let action = match operation {
        "document_link_removed" => "unlink",
        _ => "link",
    };
    SearchAuditEvent::new(
        Some(user.id),
        Some(action),
        "documents",
        json!({
            "action": action,
            "link_id": link_id,
            "linked_record_type": linked_record_type,
            "linked_record_id": linked_record_id,
            "reason": reason,
            "actor": user.email,
            "acted_at": Utc::now().to_rfc3339(),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route(if operation == "document_link_removed" {
        "/api/documents/:id/links/:link_id"
    } else {
        "/api/documents/:id/links"
    })
    .with_operation(operation)
    .with_record(Some("document"), Some(&document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

#[allow(clippy::too_many_arguments)]
fn document_version_audit_event(
    user: &AuthUser,
    company_name: &str,
    document_id: Uuid,
    version_id: Uuid,
    version_number: i32,
    reason: &str,
    source: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("version"),
        "documents",
        json!({
            "action": "version_created",
            "version_id": version_id,
            "version_number": version_number,
            "reason": reason,
            "source": source,
            "actor": user.email,
            "created_at": Utc::now().to_rfc3339(),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/versions")
    .with_operation("document_version_created")
    .with_record(Some("document"), Some(&document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_duplicate_audit_event(
    user: &AuthUser,
    company_name: &str,
    document_id: Uuid,
    duplicate_of_document_id: Uuid,
    reason: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("duplicate"),
        "documents",
        json!({
            "action": "mark_duplicate",
            "duplicate_of_document_id": duplicate_of_document_id,
            "reason": reason,
            "marked_by": user.email,
            "marked_at": Utc::now().to_rfc3339(),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/duplicates/mark")
    .with_operation("document_duplicate_marked")
    .with_record(Some("document"), Some(&document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_text_extraction_audit_event(
    user: &AuthUser,
    company_name: &str,
    document_id: Uuid,
    extraction_status: &str,
    extraction_source: &str,
    failure_reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("text_extraction"),
        "documents",
        json!({
            "action": "text_extraction",
            "extraction_status": extraction_status,
            "extraction_source": extraction_source,
            "failure_reason": failure_reason.map(redact_document_sensitive_text),
            "extracted_by": user.email,
            "extracted_at": Utc::now().to_rfc3339(),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/text/extract")
    .with_operation("document_text_extracted")
    .with_record(Some("document"), Some(&document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DocumentRedactionSurface {
    Preview,
    Download,
    Text,
    ExternalShare,
}

fn document_text_redaction_summary() -> DocumentRedactionSummary {
    DocumentRedactionSummary {
        required: true,
        policy: "extracted_text_redacted",
        fields_redacted: vec![
            "credentials",
            "private_contact_data",
            "payment_details",
            "restricted_compliance_data",
            "internal_notes",
        ],
    }
}

fn document_redaction_summary(
    record: &DocumentRecord,
    surface: DocumentRedactionSurface,
) -> DocumentRedactionSummary {
    let policy = document_redaction_policy(record);
    let mut fields = Vec::new();
    if document_requires_restricted_redaction(record) {
        fields.push("file_name");
        fields.push(match surface {
            DocumentRedactionSurface::Preview => "preview_content",
            DocumentRedactionSurface::Download => "download_content",
            DocumentRedactionSurface::Text => "extracted_text",
            DocumentRedactionSurface::ExternalShare => "shared_content",
        });
    }

    DocumentRedactionSummary {
        required: !fields.is_empty(),
        policy,
        fields_redacted: fields,
    }
}

fn document_redaction_policy(record: &DocumentRecord) -> &'static str {
    match normalize_document_token(&record.document_type).as_str() {
        "w_9" | "w9" => "restricted_tax_document",
        "insurance" | "insurance_certificate" | "carrier_packet" => {
            "restricted_compliance_document"
        }
        "invoice" | "lumper_receipt" => "payment_details_redacted",
        "claim_document" | "claim" => "claim_private_data_redacted",
        _ if document_text_contains_sensitive_markers(&record.file_name) => {
            "sensitive_metadata_redacted"
        }
        _ => "standard",
    }
}

fn document_requires_restricted_redaction(record: &DocumentRecord) -> bool {
    document_redaction_policy(record) != "standard"
}

fn document_redacted_display_file_name(record: &DocumentRecord) -> String {
    if document_requires_restricted_redaction(record) {
        format!(
            "{}-document{}",
            document_redaction_policy(record),
            document_file_extension(&record.file_name)
        )
    } else {
        redact_document_sensitive_text(&record.file_name)
    }
}

fn document_file_extension(file_name: &str) -> String {
    file_name
        .rsplit_once('.')
        .map(|(_, extension)| {
            let extension = extension
                .chars()
                .filter(|ch| ch.is_ascii_alphanumeric())
                .take(8)
                .collect::<String>()
                .to_ascii_lowercase();
            if extension.is_empty() {
                String::new()
            } else {
                format!(".{extension}")
            }
        })
        .unwrap_or_default()
}

fn document_preview_response(record: &DocumentRecord) -> DocumentPreviewResponse {
    let content_type = document_preview_content_type(&record.file_name);
    let preview_kind = document_preview_kind(&content_type);
    let scan_clean = document_scan_allows_external_action(&record.virus_scan_status);
    let supported = preview_kind != "unsupported";

    DocumentPreviewResponse {
        document_id: record.id,
        file_name: document_redacted_display_file_name(record),
        content_type,
        preview_kind,
        available: scan_clean && supported,
        unavailable_reason: if !scan_clean {
            Some("scan_not_clean")
        } else if !supported {
            Some("unsupported_preview_type")
        } else {
            None
        },
        redaction: document_redaction_summary(record, DocumentRedactionSurface::Preview),
    }
}

fn document_preview_content_type(file_name: &str) -> String {
    let lower = file_name.trim().to_ascii_lowercase();
    if lower.ends_with(".pdf") {
        "application/pdf".to_string()
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg".to_string()
    } else if lower.ends_with(".png") {
        "image/png".to_string()
    } else if lower.ends_with(".webp") {
        "image/webp".to_string()
    } else {
        "application/octet-stream".to_string()
    }
}

fn document_preview_kind(content_type: &str) -> &'static str {
    match content_type.trim().to_ascii_lowercase().as_str() {
        "application/pdf" => "pdf",
        "image/jpeg" | "image/png" | "image/webp" => "image",
        _ => "unsupported",
    }
}

fn validate_document_link_request(
    request: &DocumentLinkRequest,
) -> Result<NormalizedDocumentLink, &'static str> {
    let linked_record_type = normalize_document_link_record_type(&request.linked_record_type)
        .ok_or("invalid_document_link_type")?;
    let linked_record_id = request
        .linked_record_id
        .ok_or("document_link_record_required")?;
    Ok(NormalizedDocumentLink {
        linked_record_type,
        linked_record_id,
        reason: normalize_document_link_reason(request.reason.as_deref()),
    })
}

fn validate_document_version_request(
    request: &DocumentVersionRequest,
) -> Result<NormalizedDocumentVersion, &'static str> {
    let document_type = match request.document_type.as_deref() {
        Some(value) if !value.trim().is_empty() => Some(normalize_document_classification(value)?),
        _ => None,
    };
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
    let reason = request.reason.trim().to_string();
    if reason.is_empty() {
        return Err("document_version_reason_required");
    }

    Ok(NormalizedDocumentVersion {
        document_type,
        file_name,
        content_type,
        file_size_bytes,
        reason: reason.chars().take(500).collect(),
        source: normalize_document_source(request.source.as_deref()),
    })
}

fn normalize_document_link_record_type(value: &str) -> Option<String> {
    match normalize_document_token(value).as_str() {
        "load" | "task" | "invoice" | "claim" | "tracking_event" => {
            Some(normalize_document_token(value))
        }
        "tracking" | "load_event" => Some("tracking_event".to_string()),
        _ => None,
    }
}

fn normalize_document_link_reason(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect())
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
    let file_hash = normalize_document_file_hash(request.file_hash.as_deref())?;
    let source = normalize_document_source(request.source.as_deref());

    Ok(NormalizedDocumentUpload {
        document_type,
        linked_record_type,
        linked_record_id,
        file_name,
        content_type,
        file_size_bytes,
        file_hash,
        source,
    })
}

fn validate_document_duplicate_mark_request(
    request: &DocumentDuplicateMarkRequest,
) -> Result<NormalizedDocumentDuplicateMark, &'static str> {
    let duplicate_of_document_id = request
        .duplicate_of_document_id
        .ok_or("duplicate_document_required")?;
    let reason = request.reason.trim().to_string();
    if reason.is_empty() {
        return Err("document_duplicate_reason_required");
    }
    Ok(NormalizedDocumentDuplicateMark {
        duplicate_of_document_id,
        reason: reason.chars().take(500).collect(),
    })
}

fn validate_document_text_extraction_request(
    request: &DocumentTextExtractionRequest,
) -> Result<NormalizedDocumentTextExtraction, &'static str> {
    let extraction_status = normalize_document_text_extraction_status(
        request.extraction_status.as_deref().unwrap_or("completed"),
    )
    .ok_or("invalid_document_text_extraction_status")?;
    let raw_text = request
        .extracted_text
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(100_000).collect::<String>());
    let failure_reason = request
        .failure_reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());

    if extraction_status == "completed" && raw_text.is_none() {
        return Err("document_text_required");
    }
    if extraction_status == "failed" && failure_reason.is_none() {
        return Err("document_text_failure_reason_required");
    }

    Ok(NormalizedDocumentTextExtraction {
        redacted_text: raw_text.as_deref().map(redact_document_sensitive_text),
        raw_text,
        failure_reason,
        extraction_status,
        extraction_source: normalize_document_text_extraction_source(
            request.extraction_source.as_deref(),
        ),
    })
}

fn normalize_document_text_extraction_status(value: &str) -> Option<String> {
    match normalize_document_token(value).as_str() {
        "pending" => Some("pending".to_string()),
        "completed" | "complete" | "extracted" => Some("completed".to_string()),
        "failed" | "error" => Some("failed".to_string()),
        _ => None,
    }
}

fn normalize_document_text_extraction_source(value: Option<&str>) -> String {
    match value
        .map(normalize_document_token)
        .unwrap_or_default()
        .as_str()
    {
        "ocr" => "ocr".to_string(),
        "manual" => "manual".to_string(),
        "api" => "api".to_string(),
        "import" => "import".to_string(),
        _ => "ocr".to_string(),
    }
}

fn redact_document_sensitive_text(value: &str) -> String {
    value
        .lines()
        .map(redact_document_sensitive_line)
        .collect::<Vec<_>>()
        .join("\n")
}

fn redact_document_sensitive_line(value: &str) -> String {
    if document_line_contains_internal_note(value) {
        return "[redacted-internal-note]".to_string();
    }
    if document_line_contains_credential(value) {
        return "[redacted-credential]".to_string();
    }
    if document_line_contains_payment_detail(value) {
        return "[redacted-payment-detail]".to_string();
    }
    if document_line_contains_restricted_compliance(value) {
        return "[redacted-compliance-data]".to_string();
    }

    value
        .split_whitespace()
        .map(redact_document_sensitive_token)
        .collect::<Vec<_>>()
        .join(" ")
}

fn redact_document_sensitive_token(value: &str) -> String {
    let token = value.trim();
    let digits = token.chars().filter(|ch| ch.is_ascii_digit()).count();
    if token.contains('@') && token.contains('.') {
        "[redacted-email]".to_string()
    } else if digits >= 9 {
        "[redacted-number]".to_string()
    } else if token.len() >= 24
        && token
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'))
        && token.chars().any(|ch| ch.is_ascii_digit())
        && token.chars().any(|ch| ch.is_ascii_alphabetic())
    {
        "[redacted-token]".to_string()
    } else {
        token.to_string()
    }
}

fn document_text_contains_sensitive_markers(value: &str) -> bool {
    document_line_contains_internal_note(value)
        || document_line_contains_credential(value)
        || document_line_contains_payment_detail(value)
        || document_line_contains_restricted_compliance(value)
}

fn document_line_contains_internal_note(value: &str) -> bool {
    let normalized = normalize_document_sensitive_marker(value);
    [
        "internal note",
        "internal_notes",
        "private note",
        "dispatcher note",
        "do not share",
        "not for customer",
    ]
    .iter()
    .any(|marker| normalized.contains(marker))
}

fn document_line_contains_credential(value: &str) -> bool {
    let normalized = normalize_document_sensitive_marker(value);
    [
        "password",
        "passcode",
        "api key",
        "apikey",
        "secret",
        "token",
        "authorization",
        "bearer",
        "credential",
    ]
    .iter()
    .any(|marker| normalized.contains(marker))
}

fn document_line_contains_payment_detail(value: &str) -> bool {
    let normalized = normalize_document_sensitive_marker(value);
    [
        "bank account",
        "routing",
        "ach",
        "wire",
        "credit card",
        "card number",
        "payment",
        "remittance",
    ]
    .iter()
    .any(|marker| normalized.contains(marker))
}

fn document_line_contains_restricted_compliance(value: &str) -> bool {
    let normalized = normalize_document_sensitive_marker(value);
    [
        "ssn",
        "social security",
        "tax id",
        "tin",
        "ein",
        "w-9",
        "w9",
        "insurance policy",
        "claim strategy",
        "background check",
    ]
    .iter()
    .any(|marker| normalized.contains(marker))
}

fn normalize_document_sensitive_marker(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', '_', ':', '='], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_document_file_hash(value: Option<&str>) -> Result<Option<String>, &'static str> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let hash = value.to_ascii_lowercase();
    if (32..=128).contains(&hash.len())
        && hash
            .chars()
            .all(|ch| ch.is_ascii_hexdigit() || matches!(ch, ':' | '-' | '_'))
    {
        Ok(Some(hash))
    } else {
        Err("invalid_file_hash")
    }
}

fn document_duplicate_match_reasons(
    candidate: &DocumentDuplicateCandidate,
    upload: &NormalizedDocumentUpload,
) -> Vec<&'static str> {
    let mut reasons = Vec::new();
    if upload.file_hash.is_some() && candidate.file_hash == upload.file_hash {
        reasons.push("file_hash");
    }
    if candidate.entity_type == upload.linked_record_type
        && candidate.entity_id == Some(upload.linked_record_id)
        && candidate.document_type == upload.document_type
    {
        if candidate.file_name.eq_ignore_ascii_case(&upload.file_name) {
            reasons.push("load_document_type_file_name");
        }
        if candidate.file_size_bytes == Some(upload.file_size_bytes) {
            reasons.push("load_document_type_file_size");
        }
    }
    reasons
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
            q: None,
            sort: Some("owner_asc".to_string()),
            limit: Some(25),
            view: Some("review".to_string()),
            owner: Some("unassigned".to_string()),
            status: Some("needs_review".to_string()),
            source: Some("email".to_string()),
            document_type: Some("pod".to_string()),
            customer: Some("Acme Foods".to_string()),
            carrier: Some("Blue Line".to_string()),
            date: None,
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
            q: None,
            sort: None,
            limit: None,
            view: Some("review;drop table documents".to_string()),
            owner: Some("ops@example.com';--".to_string()),
            status: Some("ready".to_string()),
            source: Some("wire".to_string()),
            document_type: Some("wire instructions".to_string()),
            customer: Some(" ".to_string()),
            carrier: Some(" ".to_string()),
            date: None,
            age: Some("forever".to_string()),
        });

        assert!(!unsafe_filters.review_only);
        assert_eq!(unsafe_filters.owner, None);
        assert_eq!(unsafe_filters.status.as_deref(), Some("ready"));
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
    fn document_review_decision_requires_reasons_and_records_audit_fields() {
        let document_id = Uuid::from_u128(42);
        let actor_id = Uuid::from_u128(7);
        let actor = AuthUser {
            id: actor_id,
            email: "reviewer@saber.example".to_string(),
            display_name: "Document Reviewer".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };

        let approve = validate_document_review_request(&DocumentReviewRequest {
            action: "approve".to_string(),
            reason: None,
        })
        .expect("approve without reason");
        assert_eq!(approve.status, "approved");
        assert_eq!(approve.operation, "document_review_approved");

        assert_eq!(
            validate_document_review_request(&DocumentReviewRequest {
                action: "reject".to_string(),
                reason: None,
            })
            .unwrap_err(),
            "document_review_reason_required"
        );
        let reject = validate_document_review_request(&DocumentReviewRequest {
            action: "reject".to_string(),
            reason: Some("Wrong POD attached".to_string()),
        })
        .expect("reject with reason");
        assert_eq!(reject.status, "rejected");
        assert_eq!(reject.reason.as_deref(), Some("Wrong POD attached"));

        let audit = document_review_audit_event(
            &actor,
            "Saber Logistics",
            document_id,
            &reject,
            Some("corr-123"),
        );
        assert_eq!(audit.user_id, Some(actor_id));
        assert_eq!(audit.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(audit.route, "/api/documents/:id/review");
        assert_eq!(audit.operation, "document_review_rejected");
        assert_eq!(
            audit.record_id.as_deref(),
            Some("00000000-0000-0000-0000-00000000002a")
        );
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-123"));
        assert_eq!(audit.filters["reason"], "Wrong POD attached");
        assert_eq!(audit.filters["reviewed_by"], "reviewer@saber.example");

        let duplicate = validate_document_review_request(&DocumentReviewRequest {
            action: "mark_duplicate".to_string(),
            reason: Some("Duplicate upload".to_string()),
        })
        .expect("duplicate");
        assert_eq!(duplicate.status, "duplicate");

        assert_eq!(
            validate_document_review_request(&DocumentReviewRequest {
                action: "archive".to_string(),
                reason: None,
            })
            .unwrap_err(),
            "invalid_document_review_action"
        );
    }

    #[test]
    fn document_link_request_allows_workflow_targets_and_records_audit_fields() {
        let document_id = Uuid::from_u128(42);
        let link_id = Uuid::from_u128(43);
        let linked_record_id = Uuid::from_u128(44);
        let actor_id = Uuid::from_u128(8);
        let actor = AuthUser {
            id: actor_id,
            email: "linker@saber.example".to_string(),
            display_name: "Document Linker".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };

        let link = validate_document_link_request(&DocumentLinkRequest {
            linked_record_type: "tracking".to_string(),
            linked_record_id: Some(linked_record_id),
            reason: Some(" POD belongs to tracking stop ".to_string()),
        })
        .expect("tracking link");
        assert_eq!(link.linked_record_type, "tracking_event");
        assert_eq!(link.linked_record_id, linked_record_id);
        assert_eq!(link.reason.as_deref(), Some("POD belongs to tracking stop"));

        assert_eq!(
            validate_document_link_request(&DocumentLinkRequest {
                linked_record_type: "carrier".to_string(),
                linked_record_id: Some(linked_record_id),
                reason: None,
            })
            .unwrap_err(),
            "invalid_document_link_type"
        );
        assert_eq!(
            validate_document_link_request(&DocumentLinkRequest {
                linked_record_type: "load".to_string(),
                linked_record_id: None,
                reason: None,
            })
            .unwrap_err(),
            "document_link_record_required"
        );

        let audit = document_link_audit_event(
            &actor,
            "Saber Logistics",
            document_id,
            link_id,
            &link.linked_record_type,
            link.linked_record_id,
            "document_link_created",
            link.reason.as_deref(),
            Some("corr-link"),
        );
        assert_eq!(audit.user_id, Some(actor_id));
        assert_eq!(audit.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(audit.route, "/api/documents/:id/links");
        assert_eq!(audit.operation, "document_link_created");
        assert_eq!(audit.filters["action"], "link");
        assert_eq!(audit.filters["linked_record_type"], "tracking_event");
        assert_eq!(
            audit.filters["linked_record_id"].as_str(),
            Some(linked_record_id.to_string().as_str())
        );
        assert_eq!(audit.filters["reason"], "POD belongs to tracking stop");
        assert_eq!(audit.filters["actor"], "linker@saber.example");
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-link"));

        let unlink_audit = document_link_audit_event(
            &actor,
            "Saber Logistics",
            document_id,
            link_id,
            "load",
            linked_record_id,
            "document_link_removed",
            None,
            Some("corr-unlink"),
        );
        assert_eq!(unlink_audit.route, "/api/documents/:id/links/:link_id");
        assert_eq!(unlink_audit.operation, "document_link_removed");
        assert_eq!(unlink_audit.filters["action"], "unlink");
    }

    #[test]
    fn document_version_request_requires_reason_and_records_audit_fields() {
        let document_id = Uuid::from_u128(72);
        let version_id = Uuid::from_u128(73);
        let actor_id = Uuid::from_u128(10);
        let actor = AuthUser {
            id: actor_id,
            email: "versions@saber.example".to_string(),
            display_name: "Document Versioner".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };

        let version = validate_document_version_request(&DocumentVersionRequest {
            document_type: Some("proof of delivery".to_string()),
            file_name: " corrected-pod.pdf ".to_string(),
            content_type: Some("APPLICATION/PDF".to_string()),
            file_size_bytes: Some(2048),
            reason: " Corrected signed copy ".to_string(),
            source: Some("email".to_string()),
        })
        .expect("valid version");
        assert_eq!(version.document_type.as_deref(), Some("pod"));
        assert_eq!(version.file_name, "corrected-pod.pdf");
        assert_eq!(version.content_type, "application/pdf");
        assert_eq!(version.file_size_bytes, 2048);
        assert_eq!(version.reason, "Corrected signed copy");
        assert_eq!(version.source, "email");

        assert_eq!(
            validate_document_version_request(&DocumentVersionRequest {
                document_type: None,
                file_name: "corrected-pod.pdf".to_string(),
                content_type: Some("application/pdf".to_string()),
                file_size_bytes: Some(2048),
                reason: " ".to_string(),
                source: None,
            })
            .unwrap_err(),
            "document_version_reason_required"
        );

        let audit = document_version_audit_event(
            &actor,
            "Saber Logistics",
            document_id,
            version_id,
            2,
            &version.reason,
            &version.source,
            Some("corr-version"),
        );
        assert_eq!(audit.user_id, Some(actor_id));
        assert_eq!(audit.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(audit.route, "/api/documents/:id/versions");
        assert_eq!(audit.operation, "document_version_created");
        assert_eq!(audit.filters["action"], "version_created");
        assert_eq!(audit.filters["version_number"], 2);
        assert_eq!(audit.filters["reason"], "Corrected signed copy");
        assert_eq!(audit.filters["source"], "email");
        assert_eq!(audit.filters["actor"], "versions@saber.example");
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-version"));
    }

    #[test]
    fn document_preview_classifies_pdf_images_and_safe_unavailable_states() {
        let pdf = DocumentRecord {
            id: Uuid::from_u128(1),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(2)),
            file_name: "pod.pdf".to_string(),
            document_type: "pod".to_string(),
            status: "approved".to_string(),
            virus_scan_status: "clean".to_string(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };
        let preview = document_preview_response(&pdf);
        assert_eq!(preview.content_type, "application/pdf");
        assert_eq!(preview.preview_kind, "pdf");
        assert!(preview.available);
        assert_eq!(preview.unavailable_reason, None);
        assert!(!preview.redaction.required);

        let image = DocumentRecord {
            file_name: "damage-photo.PNG".to_string(),
            ..pdf
        };
        let preview = document_preview_response(&image);
        assert_eq!(preview.content_type, "image/png");
        assert_eq!(preview.preview_kind, "image");
        assert!(preview.available);

        let pending_scan = DocumentRecord {
            file_name: "bol.pdf".to_string(),
            virus_scan_status: "pending".to_string(),
            ..image
        };
        let preview = document_preview_response(&pending_scan);
        assert!(!preview.available);
        assert_eq!(preview.unavailable_reason, Some("scan_not_clean"));

        let unsupported = DocumentRecord {
            file_name: "rate-confirmation.docx".to_string(),
            virus_scan_status: "clean".to_string(),
            ..pending_scan
        };
        let preview = document_preview_response(&unsupported);
        assert_eq!(preview.preview_kind, "unsupported");
        assert!(!preview.available);
        assert_eq!(preview.unavailable_reason, Some("unsupported_preview_type"));

        let restricted = DocumentRecord {
            file_name: "driver-w9-jane-111-22-3333.pdf".to_string(),
            document_type: "w_9".to_string(),
            ..unsupported
        };
        let preview = document_preview_response(&restricted);
        assert_eq!(preview.file_name, "restricted_tax_document-document.pdf");
        assert!(preview.redaction.required);
        assert_eq!(preview.redaction.policy, "restricted_tax_document");
        assert_eq!(
            preview.redaction.fields_redacted,
            vec!["file_name", "preview_content"]
        );
        assert_eq!(
            document_redaction_summary(&restricted, DocumentRedactionSurface::Text).fields_redacted,
            vec!["file_name", "extracted_text"]
        );
        assert_eq!(
            document_redaction_summary(&restricted, DocumentRedactionSurface::ExternalShare)
                .fields_redacted,
            vec!["file_name", "shared_content"]
        );
    }

    #[test]
    fn document_download_policy_blocks_scan_retention_and_legal_hold_and_audits_ready_downloads() {
        let document_id = Uuid::from_u128(55);
        let actor_id = Uuid::from_u128(9);
        let actor = AuthUser {
            id: actor_id,
            email: "downloader@saber.example".to_string(),
            display_name: "Document Downloader".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let ready = DocumentRecord {
            id: document_id,
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(2)),
            file_name: "pod.pdf".to_string(),
            document_type: "pod".to_string(),
            status: "approved".to_string(),
            virus_scan_status: "clean".to_string(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let allowed = document_download_response(&ready).expect("download allowed");
        assert_eq!(allowed.document_id, document_id);
        assert_eq!(allowed.file_name, "pod.pdf");
        assert_eq!(allowed.content_type, "application/pdf");
        assert_eq!(allowed.download_state, "ready");
        assert!(!allowed.redaction.required);

        let restricted_ready = DocumentRecord {
            file_name: "invoice-routing-123456789.pdf".to_string(),
            document_type: "invoice".to_string(),
            ..ready.clone()
        };
        let restricted_download =
            document_download_response(&restricted_ready).expect("restricted download metadata");
        assert_eq!(
            restricted_download.file_name,
            "payment_details_redacted-document.pdf"
        );
        assert_eq!(
            restricted_download.redaction.policy,
            "payment_details_redacted"
        );
        assert_eq!(
            restricted_download.redaction.fields_redacted,
            vec!["file_name", "download_content"]
        );

        let pending_scan = DocumentRecord {
            virus_scan_status: "pending".to_string(),
            ..ready
        };
        assert_eq!(
            document_download_response(&pending_scan).unwrap_err(),
            "document_download_scan_not_clean"
        );

        let expired = DocumentRecord {
            status: "retention_expired".to_string(),
            virus_scan_status: "clean".to_string(),
            ..pending_scan
        };
        assert_eq!(
            document_download_response(&expired).unwrap_err(),
            "document_download_retention_blocked"
        );

        let legal_hold = DocumentRecord {
            status: "legal_hold".to_string(),
            ..expired
        };
        assert_eq!(
            document_download_response(&legal_hold).unwrap_err(),
            "document_download_legal_hold"
        );

        let audit = document_download_audit_event(
            &actor,
            "Saber Logistics",
            document_id,
            "pod.pdf",
            Some("corr-download"),
        );
        assert_eq!(audit.user_id, Some(actor_id));
        assert_eq!(audit.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(audit.route, "/api/documents/:id/download");
        assert_eq!(audit.operation, "document_download");
        assert_eq!(
            audit.record_id.as_deref(),
            Some(document_id.to_string().as_str())
        );
        assert_eq!(audit.filters["file_name"], "pod.pdf");
        assert_eq!(audit.filters["downloaded_by"], "downloader@saber.example");
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-download"));

        let redacted_audit = document_download_audit_event(
            &actor,
            "Saber Logistics",
            document_id,
            "internal note jane@example.com 555-222-3333.pdf",
            None,
        );
        assert_eq!(
            redacted_audit.filters["file_name"],
            "[redacted-internal-note]"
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
    fn document_search_filters_accept_supported_values_and_reject_unsafe_input() {
        let query = DocumentListQuery {
            q: Some("SBR-1001 POD #A/7".to_string()),
            sort: Some("uploaded_desc".to_string()),
            limit: Some(25),
            view: None,
            owner: Some("Ops Lead".to_string()),
            status: Some("approved".to_string()),
            source: Some("email".to_string()),
            document_type: Some("proof of delivery".to_string()),
            customer: Some("Acme Foods".to_string()),
            carrier: Some("Blue Line".to_string()),
            date: Some("2026-05-23".to_string()),
            age: Some("over_7_days".to_string()),
        };

        let filters = DocumentReviewQueueFilters::from_query(&query);
        assert_eq!(filters.q.as_deref(), Some("sbr-1001 pod #a/7"));
        assert_eq!(filters.owner.as_deref(), Some("ops lead"));
        assert_eq!(filters.status.as_deref(), Some("approved"));
        assert_eq!(filters.source.as_deref(), Some("email"));
        assert_eq!(filters.document_type.as_deref(), Some("pod"));
        assert_eq!(filters.customer.as_deref(), Some("acme foods"));
        assert_eq!(filters.carrier.as_deref(), Some("blue line"));
        assert_eq!(
            filters.date,
            Some(NaiveDate::from_ymd_opt(2026, 5, 23).unwrap())
        );
        assert_eq!(filters.age.as_deref(), Some("over_7_days"));

        let unsafe_query = DocumentListQuery {
            q: Some("x'; drop table documents; --".to_string()),
            sort: None,
            limit: None,
            view: None,
            owner: Some("ops@example.com';--".to_string()),
            status: Some("approved;delete".to_string()),
            source: Some("wire".to_string()),
            document_type: Some("wire instructions".to_string()),
            customer: Some("Acme<script>".to_string()),
            carrier: Some("Blue|Line".to_string()),
            date: Some("05/23/2026".to_string()),
            age: Some("last decade".to_string()),
        };
        let filters = DocumentReviewQueueFilters::from_query(&unsafe_query);
        assert_eq!(filters.q, None);
        assert_eq!(filters.owner, None);
        assert_eq!(filters.status, None);
        assert_eq!(filters.source, None);
        assert_eq!(filters.document_type, None);
        assert_eq!(filters.customer, None);
        assert_eq!(filters.carrier, None);
        assert_eq!(filters.date, None);
        assert_eq!(filters.age, None);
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
            file_hash: None,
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
            file_hash: None,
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
            file_hash: None,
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
                file_hash: None,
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
            file_hash: None,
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
            file_hash: None,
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
    fn document_duplicate_detection_uses_hash_load_type_and_metadata_and_audits_marks() {
        let document_id = Uuid::from_u128(82);
        let duplicate_of_document_id = Uuid::from_u128(81);
        let load_id = Uuid::from_u128(7);
        let actor_id = Uuid::from_u128(11);
        let actor = AuthUser {
            id: actor_id,
            email: "duplicates@saber.example".to_string(),
            display_name: "Duplicate Reviewer".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let request = DocumentUploadRequest {
            document_type: "pod".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: Some(load_id),
            file_name: "POD.pdf".to_string(),
            content_type: Some("application/pdf".to_string()),
            file_size_bytes: Some(2048),
            file_hash: Some("ABCDEF1234567890ABCDEF1234567890".to_string()),
            source: Some("email".to_string()),
        };
        let upload = validate_document_upload_request(&request).expect("valid upload");
        assert_eq!(
            upload.file_hash.as_deref(),
            Some("abcdef1234567890abcdef1234567890")
        );

        let candidate = DocumentDuplicateCandidate {
            id: duplicate_of_document_id,
            file_name: "pod.PDF".to_string(),
            document_type: "pod".to_string(),
            status: "uploaded".to_string(),
            entity_type: "load".to_string(),
            entity_id: Some(load_id),
            file_hash: Some("abcdef1234567890abcdef1234567890".to_string()),
            file_size_bytes: Some(2048),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };
        assert_eq!(
            document_duplicate_match_reasons(&candidate, &upload),
            vec![
                "file_hash",
                "load_document_type_file_name",
                "load_document_type_file_size"
            ]
        );

        assert_eq!(
            validate_document_upload_request(&DocumentUploadRequest {
                file_hash: Some("not a hash!".to_string()),
                ..request
            })
            .unwrap_err(),
            "invalid_file_hash"
        );

        let mark = validate_document_duplicate_mark_request(&DocumentDuplicateMarkRequest {
            duplicate_of_document_id: Some(duplicate_of_document_id),
            reason: "Duplicate POD from email".to_string(),
        })
        .expect("valid duplicate mark");
        assert_eq!(mark.duplicate_of_document_id, duplicate_of_document_id);
        assert_eq!(mark.reason, "Duplicate POD from email");
        assert_eq!(
            validate_document_duplicate_mark_request(&DocumentDuplicateMarkRequest {
                duplicate_of_document_id: Some(duplicate_of_document_id),
                reason: " ".to_string(),
            })
            .unwrap_err(),
            "document_duplicate_reason_required"
        );

        let audit = document_duplicate_audit_event(
            &actor,
            "Saber Logistics",
            document_id,
            duplicate_of_document_id,
            &mark.reason,
            Some("corr-duplicate"),
        );
        assert_eq!(audit.user_id, Some(actor_id));
        assert_eq!(audit.route, "/api/documents/:id/duplicates/mark");
        assert_eq!(audit.operation, "document_duplicate_marked");
        assert_eq!(audit.filters["action"], "mark_duplicate");
        assert_eq!(
            audit.filters["duplicate_of_document_id"].as_str(),
            Some(duplicate_of_document_id.to_string().as_str())
        );
        assert_eq!(audit.filters["reason"], "Duplicate POD from email");
        assert_eq!(audit.filters["marked_by"], "duplicates@saber.example");
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-duplicate"));
    }

    #[test]
    fn document_text_extraction_requires_status_text_or_failure_and_redacts_output() {
        let document_id = Uuid::from_u128(91);
        let actor_id = Uuid::from_u128(12);
        let actor = AuthUser {
            id: actor_id,
            email: "ocr@saber.example".to_string(),
            display_name: "OCR Worker".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };

        let extraction =
            validate_document_text_extraction_request(&DocumentTextExtractionRequest {
                extraction_status: Some("completed".to_string()),
                extracted_text: Some(
                    "POD signed by Jane at jane@example.com phone 555-111-2222".to_string(),
                ),
                failure_reason: None,
                extraction_source: Some("api".to_string()),
            })
            .expect("valid extraction");
        assert_eq!(extraction.extraction_status, "completed");
        assert_eq!(extraction.extraction_source, "api");
        assert_eq!(
            extraction.redacted_text.as_deref(),
            Some("POD signed by Jane at [redacted-email] phone [redacted-number]")
        );
        assert_eq!(
            redact_document_sensitive_text(
                "Internal note: do not share\nPassword: super-secret\nACH routing 123456789"
            ),
            "[redacted-internal-note]\n[redacted-credential]\n[redacted-payment-detail]"
        );
        assert_eq!(
            document_text_redaction_summary().fields_redacted,
            vec![
                "credentials",
                "private_contact_data",
                "payment_details",
                "restricted_compliance_data",
                "internal_notes"
            ]
        );

        assert_eq!(
            validate_document_text_extraction_request(&DocumentTextExtractionRequest {
                extraction_status: Some("completed".to_string()),
                extracted_text: None,
                failure_reason: None,
                extraction_source: None,
            })
            .unwrap_err(),
            "document_text_required"
        );
        assert_eq!(
            validate_document_text_extraction_request(&DocumentTextExtractionRequest {
                extraction_status: Some("failed".to_string()),
                extracted_text: None,
                failure_reason: None,
                extraction_source: None,
            })
            .unwrap_err(),
            "document_text_failure_reason_required"
        );

        let audit = document_text_extraction_audit_event(
            &actor,
            "Saber Logistics",
            document_id,
            &extraction.extraction_status,
            &extraction.extraction_source,
            None,
            Some("corr-ocr"),
        );
        assert_eq!(audit.user_id, Some(actor_id));
        assert_eq!(audit.route, "/api/documents/:id/text/extract");
        assert_eq!(audit.operation, "document_text_extracted");
        assert_eq!(audit.filters["extraction_status"], "completed");
        assert_eq!(audit.filters["extraction_source"], "api");
        assert_eq!(audit.filters["extracted_by"], "ocr@saber.example");
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-ocr"));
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
                file_hash: None,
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
            file_hash: None,
            source: Some("upload".to_string()),
        };
        assert_eq!(
            validate_document_upload_request(&unsupported).unwrap_err(),
            "invalid_document_type"
        );
    }
}
