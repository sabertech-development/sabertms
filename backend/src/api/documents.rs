use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{FromRow, PgPool};
use std::collections::HashSet;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{has_permission, SEARCH_DOCUMENTS},
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

pub fn document_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_documents).post(upload_document))
        .route("/email/ingest", post(ingest_email_documents))
        .route("/stloads/sync", post(sync_stloads_documents))
        .route("/billing/handoff", post(create_document_billing_handoff))
        .route(
            "/compliance/handoff",
            post(create_document_compliance_handoff),
        )
        .route("/export", post(export_documents))
        .route("/bulk", post(bulk_document_action))
        .route("/duplicates/validate", post(validate_document_duplicate))
        .route("/packages", post(create_document_package))
        .route(
            "/packages/:package_id/download",
            post(download_document_package),
        )
        .route("/requests", post(create_document_request))
        .route("/requests/:request_id", get(get_document_request))
        .route(
            "/requests/:request_id/reminders",
            post(send_document_request_reminder),
        )
        .route(
            "/requests/:request_id/documents",
            post(link_document_request_documents),
        )
        .route("/merge", post(merge_documents))
        .route(
            "/:id/notes",
            get(list_document_notes).post(create_document_note),
        )
        .route(
            "/:id/notes/:note_id",
            patch(update_document_note).delete(delete_document_note),
        )
        .route("/:id/audit", get(get_document_audit))
        .route("/:id", get(get_document))
        .route(
            "/:id/photo-metadata",
            get(get_document_photo_metadata).put(update_document_photo_metadata),
        )
        .route(
            "/:id/photo-evidence",
            get(get_document_photo_evidence).put(update_document_photo_evidence),
        )
        .route(
            "/:id/quality",
            get(get_document_quality).put(update_document_quality),
        )
        .route(
            "/:id/matching-confidence",
            get(get_document_matching_confidence).put(update_document_matching_confidence),
        )
        .route(
            "/:id/matching-conflicts",
            get(get_document_matching_conflict_resolution),
        )
        .route(
            "/:id/matching-conflicts/resolve",
            post(resolve_document_matching_conflict),
        )
        .route(
            "/:id/corrections",
            get(get_document_correction).post(record_document_correction),
        )
        .route(
            "/:id/review-assignment",
            get(get_document_review_assignment).put(update_document_review_assignment),
        )
        .route(
            "/:id/visibility",
            get(get_document_visibility).put(update_document_visibility),
        )
        .route("/:id/duplicates/mark", post(mark_document_duplicate))
        .route("/:id/archive", post(archive_document))
        .route("/:id/delete", post(delete_document))
        .route("/:id/restore", post(restore_document))
        .route("/:id/purge", post(purge_document))
        .route("/:id/download", post(download_document))
        .route("/:id/split", post(split_document))
        .route("/:id/share", post(share_document))
        .route("/:id/links", post(link_document))
        .route("/:id/links/:link_id", delete(unlink_document))
        .route("/:id/preview", get(preview_document))
        .route("/:id/review", post(review_document))
        .route(
            "/:id/expiration",
            get(get_document_expiration).post(update_document_expiration),
        )
        .route(
            "/:id/retention",
            get(get_document_retention).post(update_document_retention),
        )
        .route(
            "/:id/legal-hold",
            get(get_document_legal_hold).put(update_document_legal_hold),
        )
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

const DOCUMENT_PERMISSION_VIEW: &str = "documents.view";
const DOCUMENT_PERMISSION_UPLOAD: &str = "documents.upload";
const DOCUMENT_PERMISSION_PREVIEW: &str = "documents.preview";
const DOCUMENT_PERMISSION_DOWNLOAD: &str = "documents.download";
const DOCUMENT_PERMISSION_APPROVE: &str = "documents.approve";
const DOCUMENT_PERMISSION_REJECT: &str = "documents.reject";
const DOCUMENT_PERMISSION_DELETE: &str = "documents.delete";
const DOCUMENT_PERMISSION_ARCHIVE: &str = "documents.archive";
const DOCUMENT_PERMISSION_RESTORE: &str = "documents.restore";
const DOCUMENT_PERMISSION_PURGE: &str = "documents.purge";
const DOCUMENT_PERMISSION_OCR: &str = "documents.ocr";
const DOCUMENT_PERMISSION_LINK: &str = "documents.link";
const DOCUMENT_PERMISSION_EXPORT: &str = "documents.export";
const DOCUMENT_PERMISSION_SHARE: &str = "documents.share";
const DOCUMENT_PERMISSION_ADMIN: &str = "documents.admin";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DocumentPermission {
    View,
    Upload,
    Preview,
    Download,
    Approve,
    Reject,
    Delete,
    Archive,
    Restore,
    Purge,
    Ocr,
    Link,
    Export,
    Share,
    Admin,
}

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
    pub external_source_id: Option<String>,
    pub received_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DocumentEmailIngestionRequest {
    pub message_id: String,
    pub sender: String,
    pub subject: Option<String>,
    pub received_at: Option<String>,
    pub match_confidence_threshold: Option<f64>,
    pub attachments: Vec<DocumentEmailAttachmentRequest>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DocumentEmailAttachmentRequest {
    pub file_name: String,
    pub content_type: Option<String>,
    pub file_size_bytes: Option<i64>,
    pub file_hash: Option<String>,
    pub document_type: Option<String>,
    pub external_source_id: Option<String>,
    pub match_candidates: Option<Vec<DocumentEmailMatchCandidateRequest>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DocumentEmailMatchCandidateRequest {
    pub linked_record_type: String,
    pub linked_record_id: Option<Uuid>,
    pub confidence: f64,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DocumentStloadsSyncRequest {
    pub stloads_load_id: String,
    pub load_id: Option<Uuid>,
    pub synced_at: Option<String>,
    pub documents: Vec<DocumentStloadsSyncDocumentRequest>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DocumentStloadsSyncDocumentRequest {
    pub stloads_document_id: String,
    pub document_type: String,
    pub file_name: String,
    pub content_type: Option<String>,
    pub file_size_bytes: Option<i64>,
    pub file_hash: Option<String>,
    pub stloads_url: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DocumentBillingHandoffRequest {
    pub load_id: Option<Uuid>,
    pub invoice_id: Option<Uuid>,
    pub document_ids: Vec<Uuid>,
    pub required_document_types: Option<Vec<String>>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DocumentComplianceHandoffRequest {
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub document_ids: Vec<Uuid>,
    pub required_document_types: Option<Vec<String>>,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentReviewRequest {
    pub action: String,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentShareRequest {
    pub recipient_type: String,
    pub recipient: String,
    pub channel: Option<String>,
    pub message_id: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentRequestCreateRequest {
    pub recipient_type: String,
    pub recipient: String,
    pub channel: Option<String>,
    pub linked_record_type: String,
    pub linked_record_id: Option<Uuid>,
    pub requested_document_types: Vec<String>,
    pub message: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentRequestLinkRequest {
    pub document_ids: Vec<Uuid>,
    pub response_state: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentRequestReminderRequest {
    pub document_types: Vec<String>,
    pub channel: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentMatchingConfidenceRequest {
    pub threshold: Option<f64>,
    pub candidates: Vec<DocumentMatchingCandidateRequest>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DocumentMatchingCandidateRequest {
    pub linked_record_type: String,
    pub linked_record_id: Option<Uuid>,
    pub confidence: f64,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentMatchingConflictResolutionRequest {
    pub selected_record_type: String,
    pub selected_record_id: Option<Uuid>,
    pub reason: String,
    pub candidates: Vec<DocumentMatchingCandidateRequest>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentPackageRequest {
    pub package_name: String,
    pub package_type: String,
    pub document_ids: Vec<Uuid>,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentSplitRequest {
    pub reason: String,
    pub parts: Vec<DocumentSplitPartRequest>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentSplitPartRequest {
    pub file_name: String,
    pub document_type: Option<String>,
    pub page_start: i32,
    pub page_end: i32,
}

#[derive(Debug, Deserialize)]
pub struct DocumentMergeRequest {
    pub file_name: String,
    pub document_type: String,
    pub document_ids: Vec<Uuid>,
    pub reason: String,
}

#[derive(Debug, Deserialize)]
pub struct DocumentPhotoMetadataRequest {
    pub captured_at: Option<String>,
    pub location_latitude: Option<f64>,
    pub location_longitude: Option<f64>,
    pub source: Option<String>,
    pub uploader: Option<String>,
    pub exif_policy: Option<String>,
    pub exif_present: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentPhotoEvidenceRequest {
    pub evidence_type: String,
    pub linked_record_type: String,
    pub linked_record_id: Option<Uuid>,
    pub review_state: Option<String>,
    pub note: Option<String>,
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
pub struct DocumentCorrectionRequest {
    pub corrected_version_id: Option<Uuid>,
    pub correction_request_id: Option<Uuid>,
    pub reason: String,
    pub supplied_by: String,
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

#[derive(Debug, Deserialize)]
pub struct DocumentQualityCheckRequest {
    pub unreadable_scan: Option<bool>,
    pub missing_pages: Option<bool>,
    pub wrong_document_type: Option<bool>,
    pub blank_file: Option<bool>,
    pub low_confidence_ocr: Option<bool>,
    pub ocr_confidence: Option<f64>,
    pub quality_score: Option<i32>,
    pub failure_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentReviewAssignmentRequest {
    pub owner_user_id: Option<Uuid>,
    pub due_at: Option<String>,
    pub queue: Option<String>,
    pub priority: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentVisibilityRequest {
    pub visibility: String,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentExpirationRequest {
    pub expiration_date: Option<String>,
    pub alert_days_before: Option<i32>,
    pub task_required: Option<bool>,
    pub failure_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentRetentionRequest {
    pub retention_class: Option<String>,
    pub retention_until: Option<String>,
    pub legal_hold: Option<bool>,
    pub policy_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentLegalHoldRequest {
    pub legal_hold: bool,
    pub reason: Option<String>,
    pub release_reason: Option<String>,
    pub hold_type: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentNoteRequest {
    pub note: String,
    pub visibility: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentNoteUpdateRequest {
    pub note: Option<String>,
    pub visibility: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentNoteDeleteRequest {
    pub reason: String,
}

#[derive(Debug, Deserialize)]
pub struct DocumentBulkActionRequest {
    pub action: String,
    pub document_ids: Vec<Uuid>,
    pub reason: Option<String>,
    pub owner_user_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentExportRequest {
    pub document_ids: Vec<Uuid>,
    pub format: Option<String>,
    pub recipient_type: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentLifecycleRequest {
    pub reason: String,
}

#[derive(Debug, Deserialize)]
pub struct DocumentPurgeRequest {
    pub reason: String,
    pub confirm: Option<bool>,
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
    external_source_id: Option<String>,
    received_at: DateTime<Utc>,
}

#[derive(Debug, PartialEq, Eq)]
struct DocumentImmutableOriginalMetadata {
    original_file_name: String,
    content_type: String,
    file_size_bytes: i64,
    file_hash: Option<String>,
    original_object_key: String,
}

#[derive(Debug, PartialEq, Eq)]
struct DocumentStorageContract {
    bucket: &'static str,
    object_key: String,
    signed_url_policy: &'static str,
    encryption: &'static str,
    metadata: serde_json::Value,
}

#[derive(Debug, PartialEq)]
struct NormalizedDocumentEmailIngestion {
    message_id: String,
    sender: String,
    subject: Option<String>,
    received_at: DateTime<Utc>,
    match_confidence_threshold: f64,
    attachments: Vec<NormalizedDocumentEmailAttachment>,
}

#[derive(Debug, PartialEq)]
struct NormalizedDocumentEmailAttachment {
    file_name: String,
    content_type: String,
    file_size_bytes: i64,
    file_hash: Option<String>,
    document_type: String,
    external_source_id: Option<String>,
    match_state: &'static str,
    selected_match: Option<NormalizedDocumentEmailMatchCandidate>,
    match_candidates: Vec<NormalizedDocumentEmailMatchCandidate>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct NormalizedDocumentEmailMatchCandidate {
    linked_record_type: String,
    linked_record_id: Uuid,
    confidence: f64,
    reason: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentStloadsSync {
    stloads_load_id: String,
    load_id: Uuid,
    synced_at: DateTime<Utc>,
    documents: Vec<NormalizedDocumentStloadsSyncDocument>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentStloadsSyncDocument {
    stloads_document_id: String,
    document_type: String,
    file_name: String,
    content_type: String,
    file_size_bytes: i64,
    file_hash: Option<String>,
    stloads_url: Option<String>,
    updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentBillingHandoff {
    load_id: Uuid,
    invoice_id: Option<Uuid>,
    document_ids: Vec<Uuid>,
    required_document_types: Vec<String>,
    reason: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentComplianceHandoff {
    entity_type: String,
    entity_id: Uuid,
    document_ids: Vec<Uuid>,
    required_document_types: Vec<String>,
    reason: Option<String>,
}

#[derive(Debug, Clone)]
struct DocumentComplianceHandoffItem {
    document: DocumentRecord,
    compliance_state: String,
    expiration_status: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentLink {
    linked_record_type: String,
    linked_record_id: Uuid,
    reason: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentShare {
    recipient_type: String,
    recipient: String,
    channel: String,
    message_id: Option<String>,
    note: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentRequestCreate {
    recipient_type: String,
    recipient: String,
    channel: String,
    linked_record_type: String,
    linked_record_id: Uuid,
    requested_document_types: Vec<String>,
    message: Option<String>,
    response_state: String,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentRequestLink {
    document_ids: Vec<Uuid>,
    response_state: String,
    note: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentRequestReminder {
    document_types: Vec<String>,
    channel: String,
    note: Option<String>,
    delivery_state: String,
    reminder_count: i32,
    rate_limited_until: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq)]
struct NormalizedDocumentMatchingCandidate {
    linked_record_type: String,
    linked_record_id: Uuid,
    confidence: f64,
    reason: Option<String>,
}

#[derive(Debug, PartialEq)]
struct NormalizedDocumentMatchingConfidence {
    threshold: f64,
    candidates: Vec<NormalizedDocumentMatchingCandidate>,
    selected_match: Option<NormalizedDocumentMatchingCandidate>,
    top_confidence: Option<f64>,
    match_state: String,
    review_state: String,
    note: Option<String>,
}

#[derive(Debug, PartialEq)]
struct NormalizedDocumentMatchingConflictResolution {
    selected_record_type: String,
    selected_record_id: Uuid,
    reason: String,
    candidates: Vec<NormalizedDocumentMatchingCandidate>,
    conflict_state: String,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentPackage {
    package_name: String,
    package_type: String,
    document_ids: Vec<Uuid>,
    reason: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentSplit {
    reason: String,
    parts: Vec<NormalizedDocumentSplitPart>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentSplitPart {
    file_name: String,
    document_type: String,
    page_start: i32,
    page_end: i32,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentMerge {
    file_name: String,
    document_type: String,
    document_ids: Vec<Uuid>,
    reason: String,
}

#[derive(Debug, PartialEq)]
struct NormalizedDocumentPhotoMetadata {
    captured_at: Option<DateTime<Utc>>,
    location_latitude: Option<f64>,
    location_longitude: Option<f64>,
    source: String,
    uploader: String,
    exif_policy: String,
    exif_present: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentPhotoEvidence {
    evidence_type: String,
    linked_record_type: String,
    linked_record_id: Uuid,
    review_state: String,
    note: Option<String>,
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
struct NormalizedDocumentCorrection {
    corrected_version_id: Uuid,
    correction_request_id: Option<Uuid>,
    reason: String,
    supplied_by: String,
    original_status: String,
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

#[derive(Debug, PartialEq)]
struct NormalizedDocumentQualityCheck {
    unreadable_scan: bool,
    missing_pages: bool,
    wrong_document_type: bool,
    blank_file: bool,
    low_confidence_ocr: bool,
    ocr_confidence: Option<f64>,
    quality_score: i32,
    quality_state: String,
    review_state: String,
    failure_codes: Vec<String>,
    failure_reason: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentReviewAssignment {
    owner_user_id: Uuid,
    due_at: DateTime<Utc>,
    queue: String,
    priority: String,
    sla_state: String,
    escalated: bool,
    escalated_at: Option<DateTime<Utc>>,
    escalated_queue: Option<String>,
    note: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentVisibility {
    visibility: String,
    reason: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentRetention {
    retention_class: String,
    retention_until: NaiveDate,
    legal_hold: bool,
    purge_allowed: bool,
    purge_block_reason: Option<String>,
    policy_reason: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentPurge {
    reason: String,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentExpiration {
    expiration_date: Option<NaiveDate>,
    expiration_status: String,
    alert_days_before: i32,
    task_required: bool,
    failure_reason: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentLegalHold {
    legal_hold: bool,
    reason: Option<String>,
    release_reason: Option<String>,
    hold_type: String,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentNote {
    note: String,
    redacted_note: String,
    visibility: String,
    external_visible: bool,
    reason: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentNoteUpdate {
    note: Option<String>,
    redacted_note: Option<String>,
    visibility: Option<String>,
    external_visible: Option<bool>,
    reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DocumentBulkAction {
    Approve,
    Reject,
    RequestCorrection,
    AssignOwner,
    Download,
    Archive,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentBulkAction {
    action: DocumentBulkAction,
    action_token: &'static str,
    document_ids: Vec<Uuid>,
    reason: Option<String>,
    owner_user_id: Option<Uuid>,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentExport {
    document_ids: Vec<Uuid>,
    format: String,
    recipient_type: String,
    reason: String,
}

#[derive(Debug, PartialEq, Eq)]
struct NormalizedDocumentLifecycleAction {
    action: &'static str,
    status: &'static str,
    operation: &'static str,
    reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, FromRow)]
pub struct DocumentRecord {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub file_name: String,
    pub document_type: String,
    pub status: String,
    pub virus_scan_status: String,
    pub source: String,
    pub external_source_id: Option<String>,
    pub received_at: DateTime<Utc>,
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
    pub external_source_id: Option<String>,
    pub received_at: DateTime<Utc>,
    pub virus_scan_status: String,
    pub review_state: String,
    pub health_state: String,
}

#[derive(Debug, Serialize)]
pub struct DocumentUploadResponse {
    pub document: DocumentRecord,
    pub upload_state: &'static str,
    pub progress_percent: u8,
    pub failure: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentEmailIngestionResponse {
    pub ingestion_id: Uuid,
    pub message_id: String,
    pub received_at: DateTime<Utc>,
    pub attachment_count: usize,
    pub auto_linked_count: usize,
    pub needs_review_count: usize,
    pub documents: Vec<DocumentEmailIngestionDocumentResponse>,
}

#[derive(Debug, Serialize)]
pub struct DocumentEmailIngestionDocumentResponse {
    pub document: DocumentRecord,
    pub match_state: String,
    pub match_confidence: Option<f64>,
    pub matched_record_type: Option<String>,
    pub matched_record_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct DocumentStloadsSyncResponse {
    pub sync_id: Uuid,
    pub stloads_load_id: String,
    pub load_id: Uuid,
    pub synced_at: DateTime<Utc>,
    pub imported_count: usize,
    pub duplicate_count: usize,
    pub documents: Vec<DocumentStloadsSyncItemResponse>,
}

#[derive(Debug, Serialize)]
pub struct DocumentStloadsSyncItemResponse {
    pub stloads_document_id: String,
    pub action: String,
    pub document: Option<DocumentRecord>,
}

#[derive(Debug, Serialize)]
pub struct DocumentBillingHandoffResponse {
    pub handoff_id: Uuid,
    pub load_id: Uuid,
    pub invoice_id: Option<Uuid>,
    pub handoff_state: &'static str,
    pub document_count: usize,
    pub documents: Vec<DocumentRecord>,
}

#[derive(Debug, Serialize)]
pub struct DocumentComplianceHandoffResponse {
    pub handoff_id: Uuid,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub handoff_state: String,
    pub approved_count: usize,
    pub expired_count: usize,
    pub missing_required_types: Vec<String>,
    pub documents: Vec<DocumentComplianceHandoffDocumentResponse>,
}

#[derive(Debug, Serialize)]
pub struct DocumentComplianceHandoffDocumentResponse {
    pub document: DocumentRecord,
    pub compliance_state: String,
    pub expiration_status: Option<String>,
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
    pub signed_url: Option<DocumentSignedUrl>,
    pub redaction: DocumentRedactionSummary,
    pub watermark: DocumentWatermarkSummary,
    pub visibility: DocumentVisibilitySummary,
}

#[derive(Debug, Serialize)]
pub struct DocumentDownloadResponse {
    pub document_id: Uuid,
    pub file_name: String,
    pub content_type: String,
    pub download_state: &'static str,
    pub signed_url: DocumentSignedUrl,
    pub redaction: DocumentRedactionSummary,
    pub watermark: DocumentWatermarkSummary,
    pub visibility: DocumentVisibilitySummary,
}

#[derive(Debug, Serialize)]
pub struct DocumentShareResponse {
    pub share_id: Uuid,
    pub document_id: Uuid,
    pub recipient_type: String,
    pub recipient: String,
    pub channel: String,
    pub delivery_state: String,
    pub sent_at: DateTime<Utc>,
    pub actor: String,
    pub message_id: String,
    pub redaction: DocumentRedactionSummary,
    pub watermark: DocumentWatermarkSummary,
    pub visibility: DocumentVisibilitySummary,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
pub struct DocumentRequestRecord {
    pub id: Uuid,
    pub recipient_type: String,
    pub recipient: String,
    pub channel: String,
    pub linked_record_type: String,
    pub linked_record_id: Uuid,
    pub requested_document_types: Vec<String>,
    pub message: Option<String>,
    pub response_state: String,
    pub requested_by_email: String,
    pub requested_at: DateTime<Utc>,
    pub responded_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentRequestResponse {
    pub request: DocumentRequestRecord,
    pub linked_document_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
pub struct DocumentRequestReminderRecord {
    pub id: Uuid,
    pub request_id: Uuid,
    pub recipient_type: String,
    pub recipient: String,
    pub channel: String,
    pub document_types: Vec<String>,
    pub delivery_state: String,
    pub reminder_count: i32,
    pub rate_limited_until: Option<DateTime<Utc>>,
    pub note: Option<String>,
    pub sent_by_email: String,
    pub sent_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentRequestReminderResponse {
    pub request: DocumentRequestRecord,
    pub reminder: DocumentRequestReminderRecord,
}

#[derive(Debug, Clone, Serialize, PartialEq, FromRow)]
pub struct DocumentMatchingConfidenceRecord {
    pub document_id: Uuid,
    pub threshold: f64,
    pub match_state: String,
    pub review_state: String,
    pub top_confidence: Option<f64>,
    pub matched_record_type: Option<String>,
    pub matched_record_id: Option<Uuid>,
    pub match_reason: Option<String>,
    pub candidates: serde_json::Value,
    pub review_required: bool,
    pub note: Option<String>,
    pub updated_by_email: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentMatchingConfidenceResponse {
    pub matching: DocumentMatchingConfidenceRecord,
}

#[derive(Debug, Clone, Serialize, PartialEq, FromRow)]
pub struct DocumentMatchingConflictResolutionRecord {
    pub document_id: Uuid,
    pub selected_record_type: String,
    pub selected_record_id: Uuid,
    pub reason: String,
    pub candidates: serde_json::Value,
    pub conflict_state: String,
    pub resolved_by_email: String,
    pub resolved_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentMatchingConflictResolutionResponse {
    pub resolution: DocumentMatchingConflictResolutionRecord,
}

#[derive(Debug, Serialize)]
pub struct DocumentPackageResponse {
    pub package_id: Uuid,
    pub package_name: String,
    pub package_type: String,
    pub package_state: &'static str,
    pub document_count: usize,
    pub created_at: DateTime<Utc>,
    pub created_by: String,
    pub reason: Option<String>,
    pub documents: Vec<DocumentPackageItemResponse>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DocumentPackageItemResponse {
    pub package_order: i32,
    pub document_id: Uuid,
    pub file_name: String,
    pub document_type: String,
    pub status: String,
    pub redaction: DocumentRedactionSummary,
    pub watermark: DocumentWatermarkSummary,
}

#[derive(Debug, Serialize)]
pub struct DocumentPackageDownloadResponse {
    pub package_id: Uuid,
    pub download_state: &'static str,
    pub document_count: i64,
    pub downloaded_at: DateTime<Utc>,
    pub downloaded_by: String,
}

#[derive(Debug, Serialize)]
pub struct DocumentSplitResponse {
    pub operation_id: Uuid,
    pub source_document_id: Uuid,
    pub action: &'static str,
    pub reason: String,
    pub derived_documents: Vec<DocumentSplitPartResponse>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DocumentSplitPartResponse {
    pub document: DocumentRecord,
    pub source_document_id: Uuid,
    pub page_start: i32,
    pub page_end: i32,
    pub package_order: i32,
}

#[derive(Debug, Serialize)]
pub struct DocumentMergeResponse {
    pub operation_id: Uuid,
    pub action: &'static str,
    pub merged_document: DocumentRecord,
    pub source_document_ids: Vec<Uuid>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, FromRow)]
pub struct DocumentPhotoMetadataRecord {
    pub document_id: Uuid,
    pub captured_at: Option<DateTime<Utc>>,
    pub location_latitude: Option<f64>,
    pub location_longitude: Option<f64>,
    pub source: String,
    pub uploader: String,
    pub exif_policy: String,
    pub exif_present: bool,
    pub exif_preserved: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentPhotoMetadataResponse {
    pub metadata: DocumentPhotoMetadataRecord,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
pub struct DocumentPhotoEvidenceRecord {
    pub document_id: Uuid,
    pub evidence_type: String,
    pub linked_record_type: String,
    pub linked_record_id: Uuid,
    pub review_state: String,
    pub note: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentPhotoEvidenceResponse {
    pub evidence: DocumentPhotoEvidenceRecord,
}

#[derive(Debug, FromRow)]
struct DocumentPackageDownloadRecord {
    package_id: Uuid,
    document_count: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DocumentSignedUrl {
    pub url: String,
    pub expires_at: DateTime<Utc>,
    pub action: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DocumentWatermarkSummary {
    pub applied: bool,
    pub code: &'static str,
    pub label: &'static str,
    pub blocks_external_share: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DocumentWatermarkRecipient {
    Internal,
    Customer,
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

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
pub struct DocumentCorrectionRecord {
    pub original_document_id: Uuid,
    pub original_status: String,
    pub corrected_version_id: Uuid,
    pub correction_request_id: Option<Uuid>,
    pub reason: String,
    pub supplied_by: String,
    pub original_preserved: bool,
    pub correction_state: String,
    pub recorded_by_email: String,
    pub recorded_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentCorrectionResponse {
    pub correction: DocumentCorrectionRecord,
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

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentQualityCheckRecord {
    pub document_id: Uuid,
    pub unreadable_scan: bool,
    pub missing_pages: bool,
    pub wrong_document_type: bool,
    pub blank_file: bool,
    pub low_confidence_ocr: bool,
    pub ocr_confidence: Option<f64>,
    pub quality_score: i32,
    pub quality_state: String,
    pub review_state: String,
    pub failure_codes: Vec<String>,
    pub failure_reason: Option<String>,
    pub checked_by_email: String,
    pub checked_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentQualityCheckResponse {
    pub quality: DocumentQualityCheckRecord,
    pub route_to_review: bool,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentReviewAssignmentRecord {
    pub document_id: Uuid,
    pub owner_user_id: Uuid,
    pub due_at: DateTime<Utc>,
    pub queue: String,
    pub priority: String,
    pub sla_state: String,
    pub escalated: bool,
    pub escalated_at: Option<DateTime<Utc>>,
    pub escalated_queue: Option<String>,
    pub note: Option<String>,
    pub assigned_by_email: String,
    pub assigned_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentReviewAssignmentResponse {
    pub assignment: DocumentReviewAssignmentRecord,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DocumentVisibilitySummary {
    pub visibility: String,
    pub customer_visible: bool,
    pub carrier_visible: bool,
    pub driver_visible: bool,
    pub accounting_only: bool,
    pub compliance_only: bool,
    pub blocks_external_share: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
pub struct DocumentVisibilityRecord {
    pub document_id: Uuid,
    pub visibility: String,
    pub customer_visible: bool,
    pub carrier_visible: bool,
    pub driver_visible: bool,
    pub accounting_only: bool,
    pub compliance_only: bool,
    pub blocks_external_share: bool,
    pub reason: Option<String>,
    pub updated_by_email: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentVisibilityResponse {
    pub visibility: DocumentVisibilityRecord,
    pub summary: DocumentVisibilitySummary,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentExpirationRecord {
    pub document_id: Uuid,
    pub expiration_date: Option<NaiveDate>,
    pub expiration_status: String,
    pub alert_days_before: i32,
    pub task_required: bool,
    pub task_created_id: Option<Uuid>,
    pub failure_reason: Option<String>,
    pub updated_by_email: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentExpirationResponse {
    pub expiration: DocumentExpirationRecord,
    pub task_created: bool,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct DocumentRetentionRecord {
    pub document_id: Uuid,
    pub retention_class: String,
    pub retention_until: NaiveDate,
    pub legal_hold: bool,
    pub purge_allowed: bool,
    pub purge_block_reason: Option<String>,
    pub policy_reason: Option<String>,
    pub updated_by_email: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentRetentionResponse {
    pub retention: DocumentRetentionRecord,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentLegalHoldRecord {
    pub document_id: Uuid,
    pub legal_hold: bool,
    pub reason: Option<String>,
    pub release_reason: Option<String>,
    pub hold_type: String,
    pub updated_by_email: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentLegalHoldResponse {
    pub legal_hold: DocumentLegalHoldRecord,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
pub struct DocumentPurgeRecord {
    pub document_id: Uuid,
    pub purge_state: String,
    pub block_reason: Option<String>,
    pub retention_class: String,
    pub retention_until: NaiveDate,
    pub legal_hold: bool,
    pub reason: String,
    pub purged_by_email: String,
    pub purged_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentPurgeResponse {
    pub purge: DocumentPurgeRecord,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentNoteRecord {
    pub id: Uuid,
    pub document_id: Uuid,
    pub note_text: String,
    pub redacted_note_text: String,
    pub visibility: String,
    pub external_visible: bool,
    pub created_by_email: String,
    pub updated_by_email: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct DocumentNotesResponse {
    pub notes: Vec<DocumentNoteRecord>,
}

#[derive(Debug, Serialize)]
pub struct DocumentNoteResponse {
    pub note: DocumentNoteRecord,
    pub action: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DocumentBulkActionResponse {
    pub action: &'static str,
    pub requested_count: usize,
    pub success_count: usize,
    pub failure_count: usize,
    pub results: Vec<DocumentBulkActionResult>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DocumentExportItem {
    pub document_id: Uuid,
    pub file_name: String,
    pub document_type: String,
    pub status: String,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub source: String,
    pub received_at: DateTime<Utc>,
    pub visibility: DocumentVisibilitySummary,
    pub redaction: DocumentRedactionSummary,
}

#[derive(Debug, Serialize)]
pub struct DocumentExportResponse {
    pub export_id: Uuid,
    pub export_state: &'static str,
    pub format: String,
    pub recipient_type: String,
    pub document_count: usize,
    pub metadata_included: bool,
    pub created_at: DateTime<Utc>,
    pub created_by: String,
    pub reason: String,
    pub documents: Vec<DocumentExportItem>,
}

#[derive(Debug, Serialize)]
pub struct DocumentBulkActionResult {
    pub document_id: Uuid,
    pub success: bool,
    pub action: &'static str,
    pub status: Option<String>,
    pub error: Option<&'static str>,
    pub document: Option<DocumentRecord>,
    pub download: Option<DocumentDownloadResponse>,
    pub owner_user_id: Option<Uuid>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentAuditRecord {
    pub id: Uuid,
    pub document_id: Uuid,
    pub actor_user_id: Option<Uuid>,
    pub route: String,
    pub operation: String,
    pub result_type: Option<String>,
    pub record_id: Option<String>,
    pub linked_record_type: Option<String>,
    pub linked_record_id: Option<String>,
    pub correlation_id: Option<String>,
    pub custody: Option<DocumentCustodyRecord>,
    pub details: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DocumentCustodyRecord {
    pub actor: Option<String>,
    pub action: String,
    pub source: Option<String>,
    pub destination: Option<String>,
    pub timestamp: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentAuditTrailResponse {
    pub document_id: Uuid,
    pub audit: Vec<DocumentAuditRecord>,
}

#[derive(Debug, FromRow)]
struct DocumentAuditLogRow {
    id: Uuid,
    user_id: Option<Uuid>,
    route: String,
    operation: String,
    result_type: Option<String>,
    record_id: Option<String>,
    correlation_id: Option<String>,
    filters: serde_json::Value,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentLifecycleResponse {
    pub document: DocumentRecord,
    pub action: String,
    pub reason: String,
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
    let user = match require_document_user_for(&state, &headers, DocumentPermission::View).await {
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
            coalesce(nullif(documents.source, ''), 'upload') as source,
            documents.external_source_id,
            coalesce(documents.received_at, documents.created_at) as received_at,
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
            case
                when lower(documents.status) = 'archived' then 'archived'
                when lower(documents.status) in ('deleted', 'purged') then 'deleted'
                when lower(documents.status) in ('legal_hold', 'legalhold', 'hold') then 'legal_hold'
                when lower(documents.status) in ('expired', 'retention_expired', 'retention_blocked') then 'expired'
                when lower(documents.status) in ('rejected', 'void', 'voided') then 'rejected'
                when lower(coalesce(nullif(documents.virus_scan_status, ''), 'pending')) in ('failed', 'infected') then 'scan_failed'
                when lower(coalesce(nullif(documents.virus_scan_status, ''), 'pending')) <> 'clean' then 'scan_pending'
                when owner.display_name is null or documents.entity_id is null then 'missing_data'
                when lower(documents.status) in ('approved', 'active', 'complete', 'completed', 'received', 'ready') then 'ready'
                else 'needs_review'
            end as health_state,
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
                coalesce(nullif(documents.source, ''), 'upload'),
                coalesce(documents.external_source_id, ''),
                coalesce(latest_text_extractions.redacted_text, '')
            )) as search_text
        from documents
        left join loads on documents.entity_type = 'load' and loads.id = documents.entity_id
        left join customers on customers.id = loads.customer_id
        left join users owner on owner.id = loads.assigned_user_id
        left join carrier_events on carrier_events.load_id = loads.id
        left join latest_text_extractions on latest_text_extractions.document_id = documents.id
        where documents.company_name = $1
        )
        select id, document_type, load_id, load_number, customer, carrier, status, owner,
               uploaded_by, upload_time, source, external_source_id, received_at,
               virus_scan_status, review_state, health_state
        from document_rows
        where ($3::bool = false or review_state in (
            'needs_review', 'correction_requested', 'approval_required', 'rejection_required',
            'owner_assignment', 'scan_failed', 'scan_pending'
        ))
          and ($4::text is null or ($4 = 'unassigned' and owner is null) or owner_filter = $4)
          and ($5::text is null or review_state = $5 or health_state = $5 or status_filter = $5)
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
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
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
    let immutable_metadata = document_immutable_original_metadata(
        company_name,
        id,
        &upload.file_name,
        &upload.content_type,
        upload.file_size_bytes,
        upload.file_hash.as_deref(),
    );
    let storage_contract = match document_storage_contract(
        company_name,
        id,
        &immutable_metadata.original_object_key,
        &immutable_metadata.content_type,
        immutable_metadata.file_size_bytes,
        immutable_metadata.file_hash.as_deref(),
    ) {
        Ok(contract) => contract,
        Err(error) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, error),
    };
    let document = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        insert into documents (
            id, entity_type, entity_id, file_name, document_type, status,
            virus_scan_status, company_name, file_hash, file_size_bytes,
            source, external_source_id, received_at, original_file_name,
            content_type, immutable_original_object_key, storage_bucket,
            storage_object_key, storage_signed_url_policy, storage_encryption,
            storage_metadata
        )
        values ($1, $2, $3, $4, $5, 'uploaded', 'pending', $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19)
        returning id, entity_type, entity_id, file_name, document_type, status,
                  coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
                  coalesce(nullif(source, ''), 'upload') as source,
                  external_source_id,
                  coalesce(received_at, created_at) as received_at,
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
    .bind(&upload.source)
    .bind(upload.external_source_id.as_deref())
    .bind(upload.received_at)
    .bind(&immutable_metadata.original_file_name)
    .bind(&immutable_metadata.content_type)
    .bind(&immutable_metadata.original_object_key)
    .bind(storage_contract.bucket)
    .bind(&storage_contract.object_key)
    .bind(storage_contract.signed_url_policy)
    .bind(storage_contract.encryption)
    .bind(&storage_contract.metadata)
    .fetch_one(db)
    .await
    {
        Ok(document) => document,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_upload_failed"),
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit =
        document_upload_audit_event(&user, company_name, &document, correlation_id.as_deref());
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_upload_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(DocumentUploadResponse {
            document,
            upload_state: "received",
            progress_percent: 100,
            failure: None,
        }),
    )
        .into_response()
}

async fn ingest_email_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentEmailIngestionRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let ingestion = match validate_document_email_ingestion_request(&request) {
        Ok(ingestion) => ingestion,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let ingestion_id = Uuid::new_v4();
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_email_ingestion_begin_failed",
            )
        }
    };

    if sqlx::query(
        r#"
        insert into document_email_ingestions (
            id, company_name, message_id, sender, subject, received_at,
            attachment_count, match_confidence_threshold, ingested_by_user_id, ingested_by_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        "#,
    )
    .bind(ingestion_id)
    .bind(company_name)
    .bind(&ingestion.message_id)
    .bind(&ingestion.sender)
    .bind(ingestion.subject.as_deref())
    .bind(ingestion.received_at)
    .bind(ingestion.attachments.len() as i32)
    .bind(ingestion.match_confidence_threshold)
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_email_ingestion_failed",
        );
    }

    let mut documents = Vec::with_capacity(ingestion.attachments.len());
    let mut auto_linked_count = 0usize;
    let mut needs_review_count = 0usize;

    for (index, attachment) in ingestion.attachments.iter().enumerate() {
        let selected_match = match verified_document_email_match(db, company_name, attachment).await
        {
            Ok(candidate) => candidate,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_email_match_lookup_failed",
                )
            }
        };
        let (entity_type, entity_id, status, match_state) = match selected_match.as_ref() {
            Some(candidate) => {
                auto_linked_count += 1;
                (
                    candidate.linked_record_type.as_str(),
                    Some(candidate.linked_record_id),
                    "uploaded",
                    "auto_linked",
                )
            }
            None => {
                needs_review_count += 1;
                ("email", None, "needs_review", "needs_review")
            }
        };
        let document_id = Uuid::new_v4();
        let external_source_id = attachment
            .external_source_id
            .clone()
            .unwrap_or_else(|| format!("{}#{}", ingestion.message_id, index + 1));
        let immutable_metadata = document_immutable_original_metadata(
            company_name,
            document_id,
            &attachment.file_name,
            &attachment.content_type,
            attachment.file_size_bytes,
            attachment.file_hash.as_deref(),
        );
        let storage_contract = match document_storage_contract(
            company_name,
            document_id,
            &immutable_metadata.original_object_key,
            &immutable_metadata.content_type,
            immutable_metadata.file_size_bytes,
            immutable_metadata.file_hash.as_deref(),
        ) {
            Ok(contract) => contract,
            Err(error) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, error),
        };

        let document = match sqlx::query_as::<_, DocumentRecord>(
            r#"
            insert into documents (
                id, entity_type, entity_id, file_name, document_type, status,
                virus_scan_status, company_name, file_hash, file_size_bytes,
                source, external_source_id, received_at, original_file_name,
                content_type, immutable_original_object_key, storage_bucket,
                storage_object_key, storage_signed_url_policy, storage_encryption,
                storage_metadata
            )
            values ($1, $2, $3, $4, $5, $6, 'pending', $7, $8, $9, 'email', $10, $11, $12, $13, $14, $15, $16, $17, $18, $19)
            returning id, entity_type, entity_id, file_name, document_type, status,
                      coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
                      coalesce(nullif(source, ''), 'upload') as source,
                      external_source_id,
                      coalesce(received_at, created_at) as received_at,
                      created_at, updated_at
            "#,
        )
        .bind(document_id)
        .bind(entity_type)
        .bind(entity_id)
        .bind(&attachment.file_name)
        .bind(&attachment.document_type)
        .bind(status)
        .bind(company_name)
        .bind(attachment.file_hash.as_deref())
        .bind(attachment.file_size_bytes)
        .bind(&external_source_id)
        .bind(ingestion.received_at)
        .bind(&immutable_metadata.original_file_name)
        .bind(&immutable_metadata.content_type)
        .bind(&immutable_metadata.original_object_key)
        .bind(storage_contract.bucket)
        .bind(&storage_contract.object_key)
        .bind(storage_contract.signed_url_policy)
        .bind(storage_contract.encryption)
        .bind(&storage_contract.metadata)
        .fetch_one(&mut *tx)
        .await
        {
            Ok(document) => document,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_email_ingestion_failed",
                )
            }
        };

        let match_candidates =
            serde_json::to_value(&attachment.match_candidates).unwrap_or_else(|_| json!([]));
        if sqlx::query(
            r#"
            insert into document_email_attachments (
                id, company_name, ingestion_id, document_id, file_name, content_type,
                file_size_bytes, file_hash, document_type, match_state, match_confidence,
                matched_record_type, matched_record_id, match_reason, match_candidates
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(ingestion_id)
        .bind(document.id)
        .bind(&attachment.file_name)
        .bind(&attachment.content_type)
        .bind(attachment.file_size_bytes)
        .bind(attachment.file_hash.as_deref())
        .bind(&attachment.document_type)
        .bind(match_state)
        .bind(
            selected_match
                .as_ref()
                .map(|candidate| candidate.confidence),
        )
        .bind(
            selected_match
                .as_ref()
                .map(|candidate| candidate.linked_record_type.as_str()),
        )
        .bind(
            selected_match
                .as_ref()
                .map(|candidate| candidate.linked_record_id),
        )
        .bind(
            selected_match
                .as_ref()
                .and_then(|candidate| candidate.reason.as_deref()),
        )
        .bind(match_candidates)
        .execute(&mut *tx)
        .await
        .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_email_ingestion_failed",
            );
        }

        documents.push(DocumentEmailIngestionDocumentResponse {
            document,
            match_state: match_state.to_string(),
            match_confidence: selected_match
                .as_ref()
                .map(|candidate| candidate.confidence),
            matched_record_type: selected_match
                .as_ref()
                .map(|candidate| candidate.linked_record_type.clone()),
            matched_record_id: selected_match
                .as_ref()
                .map(|candidate| candidate.linked_record_id),
        });
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_email_ingestion_commit_failed",
        );
    }

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_email_ingestion_audit_event(
        &user,
        company_name,
        ingestion_id,
        &ingestion,
        auto_linked_count,
        needs_review_count,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_email_ingestion_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(DocumentEmailIngestionResponse {
            ingestion_id,
            message_id: ingestion.message_id,
            received_at: ingestion.received_at,
            attachment_count: documents.len(),
            auto_linked_count,
            needs_review_count,
            documents,
        }),
    )
        .into_response()
}

async fn sync_stloads_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentStloadsSyncRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let sync = match validate_document_stloads_sync_request(&request) {
        Ok(sync) => sync,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match linked_record_exists(db, company_name, "load", sync.load_id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "linked_record_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "linked_record_lookup_failed",
            )
        }
    }

    let sync_id = Uuid::new_v4();
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_stloads_sync_begin_failed",
            )
        }
    };

    if sqlx::query(
        r#"
        insert into document_stloads_syncs (
            id, company_name, stloads_load_id, load_id, synced_at,
            document_count, synced_by_user_id, synced_by_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
    )
    .bind(sync_id)
    .bind(company_name)
    .bind(&sync.stloads_load_id)
    .bind(sync.load_id)
    .bind(sync.synced_at)
    .bind(sync.documents.len() as i32)
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_stloads_sync_failed",
        );
    }

    let mut documents = Vec::with_capacity(sync.documents.len());
    let mut imported_count = 0usize;
    let mut duplicate_count = 0usize;

    for item in &sync.documents {
        let existing =
            match stloads_document_exists(db, company_name, &item.stloads_document_id).await {
                Ok(existing) => existing,
                Err(_) => {
                    return api_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "document_stloads_duplicate_lookup_failed",
                    )
                }
            };

        if existing {
            if sqlx::query(
                r#"
                insert into document_stloads_sync_items (
                    id, company_name, sync_id, document_id, stloads_load_id,
                    stloads_document_id, stloads_url, stloads_updated_at, action
                )
                values ($1, $2, $3, null, $4, $5, $6, $7, 'duplicate_skipped')
                "#,
            )
            .bind(Uuid::new_v4())
            .bind(company_name)
            .bind(sync_id)
            .bind(&sync.stloads_load_id)
            .bind(&item.stloads_document_id)
            .bind(item.stloads_url.as_deref())
            .bind(item.updated_at)
            .execute(&mut *tx)
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_stloads_sync_failed",
                );
            }
            duplicate_count += 1;
            documents.push(DocumentStloadsSyncItemResponse {
                stloads_document_id: item.stloads_document_id.clone(),
                action: "duplicate_skipped".to_string(),
                document: None,
            });
            continue;
        }

        let document_id = Uuid::new_v4();
        let immutable_metadata = document_immutable_original_metadata(
            company_name,
            document_id,
            &item.file_name,
            &item.content_type,
            item.file_size_bytes,
            item.file_hash.as_deref(),
        );
        let storage_contract = match document_storage_contract(
            company_name,
            document_id,
            &immutable_metadata.original_object_key,
            &immutable_metadata.content_type,
            immutable_metadata.file_size_bytes,
            immutable_metadata.file_hash.as_deref(),
        ) {
            Ok(contract) => contract,
            Err(error) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, error),
        };
        let document = match sqlx::query_as::<_, DocumentRecord>(
            r#"
            insert into documents (
                id, entity_type, entity_id, file_name, document_type, status,
                virus_scan_status, company_name, file_hash, file_size_bytes,
                source, external_source_id, received_at, original_file_name,
                content_type, immutable_original_object_key, storage_bucket,
                storage_object_key, storage_signed_url_policy, storage_encryption,
                storage_metadata
            )
            values ($1, 'load', $2, $3, $4, 'uploaded', 'pending', $5, $6, $7, 'stloads', $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
            returning id, entity_type, entity_id, file_name, document_type, status,
                      coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
                      coalesce(nullif(source, ''), 'upload') as source,
                      external_source_id,
                      coalesce(received_at, created_at) as received_at,
                      created_at, updated_at
            "#,
        )
        .bind(document_id)
        .bind(sync.load_id)
        .bind(&item.file_name)
        .bind(&item.document_type)
        .bind(company_name)
        .bind(item.file_hash.as_deref())
        .bind(item.file_size_bytes)
        .bind(&item.stloads_document_id)
        .bind(sync.synced_at)
        .bind(&immutable_metadata.original_file_name)
        .bind(&immutable_metadata.content_type)
        .bind(&immutable_metadata.original_object_key)
        .bind(storage_contract.bucket)
        .bind(&storage_contract.object_key)
        .bind(storage_contract.signed_url_policy)
        .bind(storage_contract.encryption)
        .bind(&storage_contract.metadata)
        .fetch_one(&mut *tx)
        .await
        {
            Ok(document) => document,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_stloads_sync_failed",
                )
            }
        };

        if sqlx::query(
            r#"
            insert into document_stloads_sync_items (
                id, company_name, sync_id, document_id, stloads_load_id,
                stloads_document_id, stloads_url, stloads_updated_at, action
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, 'imported')
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(sync_id)
        .bind(document.id)
        .bind(&sync.stloads_load_id)
        .bind(&item.stloads_document_id)
        .bind(item.stloads_url.as_deref())
        .bind(item.updated_at)
        .execute(&mut *tx)
        .await
        .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_stloads_sync_failed",
            );
        }

        imported_count += 1;
        documents.push(DocumentStloadsSyncItemResponse {
            stloads_document_id: item.stloads_document_id.clone(),
            action: "imported".to_string(),
            document: Some(document),
        });
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_stloads_sync_commit_failed",
        );
    }

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_stloads_sync_audit_event(
        &user,
        company_name,
        sync_id,
        &sync,
        imported_count,
        duplicate_count,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_stloads_sync_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(DocumentStloadsSyncResponse {
            sync_id,
            stloads_load_id: sync.stloads_load_id,
            load_id: sync.load_id,
            synced_at: sync.synced_at,
            imported_count,
            duplicate_count,
            documents,
        }),
    )
        .into_response()
}

async fn create_document_billing_handoff(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentBillingHandoffRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Export).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let handoff = match validate_document_billing_handoff_request(&request) {
        Ok(handoff) => handoff,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match linked_record_exists(db, company_name, "load", handoff.load_id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "linked_record_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "linked_record_lookup_failed",
            )
        }
    }
    if let Some(invoice_id) = handoff.invoice_id {
        match linked_record_exists(db, company_name, "invoice", invoice_id).await {
            Ok(true) => {}
            Ok(false) => return api_error(StatusCode::NOT_FOUND, "invoice_not_found"),
            Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "invoice_lookup_failed"),
        }
    }

    let documents = match billing_handoff_documents(db, company_name, &handoff.document_ids).await {
        Ok(documents) => documents,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_billing_handoff_query_failed",
            )
        }
    };
    if documents.len() != handoff.document_ids.len() {
        return api_error(
            StatusCode::NOT_FOUND,
            "document_billing_handoff_document_not_found",
        );
    }
    if let Err(error) = document_billing_handoff_policy(&handoff, &documents) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let handoff_id = Uuid::new_v4();
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_billing_handoff_begin_failed",
            )
        }
    };

    if sqlx::query(
        r#"
        insert into document_billing_handoffs (
            id, company_name, load_id, invoice_id, handoff_state,
            required_document_types, reason, handed_off_by_user_id, handed_off_by_email
        )
        values ($1, $2, $3, $4, 'ready', $5, $6, $7, $8)
        "#,
    )
    .bind(handoff_id)
    .bind(company_name)
    .bind(handoff.load_id)
    .bind(handoff.invoice_id)
    .bind(json!(handoff.required_document_types))
    .bind(handoff.reason.as_deref())
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_billing_handoff_failed",
        );
    }

    for document in &documents {
        if sqlx::query(
            r#"
            insert into document_billing_handoff_items (
                id, company_name, handoff_id, document_id, document_type, document_status
            )
            values ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(handoff_id)
        .bind(document.id)
        .bind(&document.document_type)
        .bind(&document.status)
        .execute(&mut *tx)
        .await
        .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_billing_handoff_failed",
            );
        }
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_billing_handoff_commit_failed",
        );
    }

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_billing_handoff_audit_event(
        &user,
        company_name,
        handoff_id,
        &handoff,
        &documents,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_billing_handoff_audit_failed",
        );
    }

    Json(DocumentBillingHandoffResponse {
        handoff_id,
        load_id: handoff.load_id,
        invoice_id: handoff.invoice_id,
        handoff_state: "ready",
        document_count: documents.len(),
        documents,
    })
    .into_response()
}

async fn create_document_compliance_handoff(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentComplianceHandoffRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Export).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let handoff = match validate_document_compliance_handoff_request(&request) {
        Ok(handoff) => handoff,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match linked_record_exists(db, company_name, &handoff.entity_type, handoff.entity_id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "linked_record_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "linked_record_lookup_failed",
            )
        }
    }

    let documents =
        match compliance_handoff_documents(db, company_name, &handoff.document_ids).await {
            Ok(documents) => documents,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_compliance_handoff_query_failed",
                )
            }
        };
    if documents.len() != handoff.document_ids.len() {
        return api_error(
            StatusCode::NOT_FOUND,
            "document_compliance_handoff_document_not_found",
        );
    }
    let items = document_compliance_handoff_items(&handoff, documents);
    let missing_required_types = document_compliance_missing_required_types(&handoff, &items);
    if let Err(error) =
        document_compliance_handoff_policy(&handoff, &items, &missing_required_types)
    {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let handoff_id = Uuid::new_v4();
    let handoff_state = document_compliance_handoff_state(&items, &missing_required_types);
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_compliance_handoff_begin_failed",
            )
        }
    };

    if sqlx::query(
        r#"
        insert into document_compliance_handoffs (
            id, company_name, entity_type, entity_id, handoff_state,
            required_document_types, missing_required_types, reason,
            handed_off_by_user_id, handed_off_by_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        "#,
    )
    .bind(handoff_id)
    .bind(company_name)
    .bind(&handoff.entity_type)
    .bind(handoff.entity_id)
    .bind(&handoff_state)
    .bind(json!(handoff.required_document_types))
    .bind(json!(missing_required_types))
    .bind(handoff.reason.as_deref())
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_compliance_handoff_failed",
        );
    }

    for item in &items {
        if sqlx::query(
            r#"
            insert into document_compliance_handoff_items (
                id, company_name, handoff_id, document_id, document_type,
                document_status, compliance_state, expiration_status
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(handoff_id)
        .bind(item.document.id)
        .bind(&item.document.document_type)
        .bind(&item.document.status)
        .bind(&item.compliance_state)
        .bind(item.expiration_status.as_deref())
        .execute(&mut *tx)
        .await
        .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_compliance_handoff_failed",
            );
        }
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_compliance_handoff_commit_failed",
        );
    }

    let approved_count = items
        .iter()
        .filter(|item| item.compliance_state == "approved")
        .count();
    let expired_count = items
        .iter()
        .filter(|item| item.compliance_state == "expired")
        .count();
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_compliance_handoff_audit_event(
        &user,
        company_name,
        handoff_id,
        &handoff,
        &items,
        &missing_required_types,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_compliance_handoff_audit_failed",
        );
    }

    Json(DocumentComplianceHandoffResponse {
        handoff_id,
        entity_type: handoff.entity_type,
        entity_id: handoff.entity_id,
        handoff_state,
        approved_count,
        expired_count,
        missing_required_types,
        documents: items
            .into_iter()
            .map(|item| DocumentComplianceHandoffDocumentResponse {
                document: item.document,
                compliance_state: item.compliance_state,
                expiration_status: item.expiration_status,
            })
            .collect(),
    })
    .into_response()
}

async fn validate_document_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentUploadRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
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
    match require_document_user_for(&state, &headers, DocumentPermission::View).await {
        Ok(_) => {}
        Err(response) => return response,
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, entity_type, entity_id, file_name, document_type, status,
               coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
               coalesce(nullif(source, ''), 'upload') as source,
               external_source_id,
               coalesce(received_at, created_at) as received_at,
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
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Reject).await {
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
                  coalesce(nullif(source, ''), 'upload') as source,
                  external_source_id,
                  coalesce(received_at, created_at) as received_at,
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
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Ocr).await {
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

async fn get_document_expiration(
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
                "document_expiration_query_failed",
            )
        }
    }

    match sqlx::query_as::<_, DocumentExpirationRecord>(
        r#"
        select document_id, expiration_date, expiration_status, alert_days_before,
               task_required, task_created_id, failure_reason, updated_by_email, updated_at
        from document_expirations
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(expiration)) => Json(DocumentExpirationResponse {
            expiration,
            task_created: false,
        })
        .into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "document_expiration_not_tracked"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_expiration_query_failed",
        ),
    }
}

async fn update_document_expiration(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentExpirationRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Admin).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let expiration = match validate_document_expiration_request(&request, Utc::now().date_naive()) {
        Ok(expiration) => expiration,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let document = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, entity_type, entity_id, file_name, document_type, status,
               coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
               coalesce(nullif(source, ''), 'upload') as source,
               external_source_id,
               coalesce(received_at, created_at) as received_at,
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
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_expiration_update_failed",
            )
        }
    };

    let expiration_id = Uuid::new_v4();
    let mut record = match sqlx::query_as::<_, DocumentExpirationRecord>(
        r#"
        insert into document_expirations (
            id, company_name, document_id, expiration_date, expiration_status,
            alert_days_before, task_required, failure_reason, updated_by_user_id, updated_by_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        on conflict (company_name, document_id)
        do update set
            expiration_date = excluded.expiration_date,
            expiration_status = excluded.expiration_status,
            alert_days_before = excluded.alert_days_before,
            task_required = excluded.task_required,
            failure_reason = excluded.failure_reason,
            updated_by_user_id = excluded.updated_by_user_id,
            updated_by_email = excluded.updated_by_email,
            updated_at = now()
        returning document_id, expiration_date, expiration_status, alert_days_before,
                  task_required, task_created_id, failure_reason, updated_by_email, updated_at
        "#,
    )
    .bind(expiration_id)
    .bind(company_name)
    .bind(id)
    .bind(expiration.expiration_date)
    .bind(&expiration.expiration_status)
    .bind(expiration.alert_days_before)
    .bind(expiration.task_required)
    .bind(expiration.failure_reason.as_deref())
    .bind(user.id)
    .bind(&user.email)
    .fetch_one(db)
    .await
    {
        Ok(record) => record,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_expiration_update_failed",
            )
        }
    };

    let mut task_created = false;
    if document_expiration_should_create_task(&record) {
        match create_document_expiration_task(db, company_name, &document, &record, &user).await {
            Ok(task_id) => {
                task_created = true;
                record.task_created_id = Some(task_id);
                let _ = sqlx::query(
                    r#"
                    update document_expirations
                    set task_created_id = $1,
                        updated_at = now()
                    where company_name = $2
                      and document_id = $3
                    "#,
                )
                .bind(task_id)
                .bind(company_name)
                .bind(id)
                .execute(db)
                .await;
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_expiration_task_failed",
                )
            }
        }
    }

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_expiration_audit_event(
        &user,
        company_name,
        id,
        &record,
        task_created,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_expiration_audit_failed",
        );
    }

    Json(DocumentExpirationResponse {
        expiration: record,
        task_created,
    })
    .into_response()
}

async fn get_document_retention(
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
                "document_retention_query_failed",
            )
        }
    }

    match sqlx::query_as::<_, DocumentRetentionRecord>(
        r#"
        select document_id, retention_class, retention_until, legal_hold, purge_allowed,
               purge_block_reason, policy_reason, updated_by_email, updated_at
        from document_retention_policies
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(retention)) => Json(DocumentRetentionResponse { retention }).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "document_retention_not_tracked"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_retention_query_failed",
        ),
    }
}

async fn update_document_retention(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentRetentionRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Admin).await {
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

    let document = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, entity_type, entity_id, file_name, document_type, status,
               coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
               coalesce(nullif(source, ''), 'upload') as source,
               external_source_id,
               coalesce(received_at, created_at) as received_at,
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
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_retention_update_failed",
            )
        }
    };

    let retention =
        match validate_document_retention_request(&request, &document, Utc::now().date_naive()) {
            Ok(retention) => retention,
            Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
        };

    let retention_id = Uuid::new_v4();
    let record = match sqlx::query_as::<_, DocumentRetentionRecord>(
        r#"
        insert into document_retention_policies (
            id, company_name, document_id, retention_class, retention_until,
            legal_hold, purge_allowed, purge_block_reason, policy_reason,
            updated_by_user_id, updated_by_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        on conflict (company_name, document_id)
        do update set
            retention_class = excluded.retention_class,
            retention_until = excluded.retention_until,
            legal_hold = excluded.legal_hold,
            purge_allowed = excluded.purge_allowed,
            purge_block_reason = excluded.purge_block_reason,
            policy_reason = excluded.policy_reason,
            updated_by_user_id = excluded.updated_by_user_id,
            updated_by_email = excluded.updated_by_email,
            updated_at = now()
        returning document_id, retention_class, retention_until, legal_hold, purge_allowed,
                  purge_block_reason, policy_reason, updated_by_email, updated_at
        "#,
    )
    .bind(retention_id)
    .bind(company_name)
    .bind(id)
    .bind(&retention.retention_class)
    .bind(retention.retention_until)
    .bind(retention.legal_hold)
    .bind(retention.purge_allowed)
    .bind(retention.purge_block_reason.as_deref())
    .bind(retention.policy_reason.as_deref())
    .bind(user.id)
    .bind(&user.email)
    .fetch_one(db)
    .await
    {
        Ok(record) => record,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_retention_update_failed",
            )
        }
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit =
        document_retention_audit_event(&user, company_name, id, &record, correlation_id.as_deref());
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_retention_audit_failed",
        );
    }

    Json(DocumentRetentionResponse { retention: record }).into_response()
}

async fn get_document_legal_hold(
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
                "document_legal_hold_query_failed",
            )
        }
    }

    match sqlx::query_as::<_, DocumentLegalHoldRecord>(
        r#"
        select document_id, legal_hold, reason, release_reason, hold_type,
               updated_by_email, updated_at
        from document_legal_holds
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(legal_hold)) => Json(DocumentLegalHoldResponse { legal_hold }).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "document_legal_hold_not_tracked"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_legal_hold_query_failed",
        ),
    }
}

async fn update_document_legal_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentLegalHoldRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Admin).await {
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

    let document = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, entity_type, entity_id, file_name, document_type, status,
               coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
               coalesce(nullif(source, ''), 'upload') as source,
               external_source_id,
               coalesce(received_at, created_at) as received_at,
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
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_legal_hold_update_failed",
            )
        }
    };

    let legal_hold = match validate_document_legal_hold_request(&request) {
        Ok(legal_hold) => legal_hold,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let hold_id = Uuid::new_v4();
    let record = match sqlx::query_as::<_, DocumentLegalHoldRecord>(
        r#"
        insert into document_legal_holds (
            id, company_name, document_id, legal_hold, reason, release_reason,
            hold_type, updated_by_user_id, updated_by_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        on conflict (company_name, document_id)
        do update set
            legal_hold = excluded.legal_hold,
            reason = excluded.reason,
            release_reason = excluded.release_reason,
            hold_type = excluded.hold_type,
            updated_by_user_id = excluded.updated_by_user_id,
            updated_by_email = excluded.updated_by_email,
            updated_at = now()
        returning document_id, legal_hold, reason, release_reason, hold_type,
                  updated_by_email, updated_at
        "#,
    )
    .bind(hold_id)
    .bind(company_name)
    .bind(id)
    .bind(legal_hold.legal_hold)
    .bind(legal_hold.reason.as_deref())
    .bind(legal_hold.release_reason.as_deref())
    .bind(&legal_hold.hold_type)
    .bind(user.id)
    .bind(&user.email)
    .fetch_one(db)
    .await
    {
        Ok(record) => record,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_legal_hold_update_failed",
            )
        }
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_legal_hold_audit_event(
        &user,
        company_name,
        &document,
        &record,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_legal_hold_audit_failed",
        );
    }

    Json(DocumentLegalHoldResponse { legal_hold: record }).into_response()
}

async fn list_document_notes(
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
                "document_notes_query_failed",
            )
        }
    }

    match sqlx::query_as::<_, DocumentNoteRecord>(
        r#"
        select id, document_id, note_text, redacted_note_text, visibility,
               external_visible, created_by_email, updated_by_email, created_at,
               updated_at, deleted_at
        from document_notes
        where company_name = $1
          and document_id = $2
          and deleted_at is null
        order by created_at desc, id
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
    {
        Ok(notes) => Json(DocumentNotesResponse { notes }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_notes_query_failed",
        ),
    }
}

async fn create_document_note(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentNoteRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Reject).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let note = match validate_document_note_request(&request) {
        Ok(note) => note,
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
                "document_note_create_failed",
            )
        }
    }

    let note_id = Uuid::new_v4();
    let record = match sqlx::query_as::<_, DocumentNoteRecord>(
        r#"
        insert into document_notes (
            id, company_name, document_id, note_text, redacted_note_text,
            visibility, external_visible, created_by_user_id, created_by_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        returning id, document_id, note_text, redacted_note_text, visibility,
                  external_visible, created_by_email, updated_by_email, created_at,
                  updated_at, deleted_at
        "#,
    )
    .bind(note_id)
    .bind(company_name)
    .bind(id)
    .bind(&note.note)
    .bind(&note.redacted_note)
    .bind(&note.visibility)
    .bind(note.external_visible)
    .bind(user.id)
    .bind(&user.email)
    .fetch_one(db)
    .await
    {
        Ok(record) => record,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_note_create_failed",
            )
        }
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_note_audit_event(
        &user,
        company_name,
        id,
        record.id,
        "document_note_created",
        &record.visibility,
        record.external_visible,
        note.reason.as_deref(),
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_note_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(DocumentNoteResponse {
            note: record,
            action: "created",
        }),
    )
        .into_response()
}

async fn update_document_note(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, note_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<DocumentNoteUpdateRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Reject).await {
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

    let (current_visibility, current_note_text) = match sqlx::query_as::<_, (String, String)>(
        r#"
        select visibility, note_text
        from document_notes
        where company_name = $1
          and document_id = $2
          and id = $3
          and deleted_at is null
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(note_id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(note)) => note,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_note_update_failed",
            )
        }
    };

    let note = match validate_document_note_update_request(
        &request,
        &current_visibility,
        &current_note_text,
    ) {
        Ok(note) => note,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let record = match sqlx::query_as::<_, DocumentNoteRecord>(
        r#"
        update document_notes
        set note_text = coalesce($1, note_text),
            redacted_note_text = coalesce($2, redacted_note_text),
            visibility = coalesce($3, visibility),
            external_visible = coalesce($4, external_visible),
            updated_by_user_id = $5,
            updated_by_email = $6,
            updated_at = now()
        where company_name = $7
          and document_id = $8
          and id = $9
          and deleted_at is null
        returning id, document_id, note_text, redacted_note_text, visibility,
                  external_visible, created_by_email, updated_by_email, created_at,
                  updated_at, deleted_at
        "#,
    )
    .bind(note.note.as_deref())
    .bind(note.redacted_note.as_deref())
    .bind(note.visibility.as_deref())
    .bind(note.external_visible)
    .bind(user.id)
    .bind(&user.email)
    .bind(company_name)
    .bind(id)
    .bind(note_id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_note_update_failed",
            )
        }
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_note_audit_event(
        &user,
        company_name,
        id,
        record.id,
        "document_note_updated",
        &record.visibility,
        record.external_visible,
        Some(&note.reason),
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_note_audit_failed",
        );
    }

    Json(DocumentNoteResponse {
        note: record,
        action: "updated",
    })
    .into_response()
}

async fn delete_document_note(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, note_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<DocumentNoteDeleteRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Reject).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let reason = match normalize_document_note_reason(
        Some(request.reason.as_str()),
        "document_note_delete_reason_required",
    ) {
        Ok(reason) => reason,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let record = match sqlx::query_as::<_, DocumentNoteRecord>(
        r#"
        update document_notes
        set external_visible = false,
            updated_by_user_id = $1,
            updated_by_email = $2,
            deleted_by_user_id = $1,
            deleted_by_email = $2,
            delete_reason = $3,
            updated_at = now(),
            deleted_at = now()
        where company_name = $4
          and document_id = $5
          and id = $6
          and deleted_at is null
        returning id, document_id, note_text, redacted_note_text, visibility,
                  external_visible, created_by_email, updated_by_email, created_at,
                  updated_at, deleted_at
        "#,
    )
    .bind(user.id)
    .bind(&user.email)
    .bind(&reason)
    .bind(company_name)
    .bind(id)
    .bind(note_id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_note_delete_failed",
            )
        }
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_note_audit_event(
        &user,
        company_name,
        id,
        record.id,
        "document_note_deleted",
        &record.visibility,
        record.external_visible,
        Some(&reason),
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_note_audit_failed",
        );
    }

    Json(DocumentNoteResponse {
        note: record,
        action: "deleted",
    })
    .into_response()
}

async fn get_document_audit(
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
                "document_audit_query_failed",
            )
        }
    }

    let document_id = id.to_string();
    let rows = match sqlx::query_as::<_, DocumentAuditLogRow>(
        r#"
        select id, user_id, route, operation, result_type, record_id,
               correlation_id, filters, created_at
        from search_audit_log
        where company_name = $1
          and scope = 'documents'
          and (
              record_id = $2
              or filters @> jsonb_build_object('document_id', $2::text)
              or filters @> jsonb_build_object('document_ids', jsonb_build_array($2::text))
              or filters @> jsonb_build_object('successful_document_ids', jsonb_build_array($2::text))
              or filters @> jsonb_build_object('failed_document_ids', jsonb_build_array($2::text))
              or filters @> jsonb_build_object('duplicate_of_document_id', $2::text)
          )
        order by created_at desc, id desc
        limit 100
        "#,
    )
    .bind(company_name)
    .bind(&document_id)
    .fetch_all(db)
    .await
    {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_audit_query_failed",
            )
        }
    };

    let audit = rows
        .into_iter()
        .map(|row| document_audit_record_from_row(id, row))
        .collect::<Vec<_>>();

    Json(DocumentAuditTrailResponse {
        document_id: id,
        audit,
    })
    .into_response()
}

async fn bulk_document_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentBulkActionRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let bulk = match validate_document_bulk_request(&request) {
        Ok(bulk) => bulk,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    if let Err(response) =
        require_document_permission(&user, document_bulk_permission(bulk.action_token))
    {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Some(owner_user_id) = bulk.owner_user_id {
        match document_bulk_owner_exists(db, company_name, owner_user_id).await {
            Ok(true) => {}
            Ok(false) => {
                return api_error(StatusCode::BAD_REQUEST, "document_bulk_owner_not_found")
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_bulk_owner_lookup_failed",
                )
            }
        }
    }

    let correlation_id = correlation_id_from_headers(&headers);
    let mut results = Vec::with_capacity(bulk.document_ids.len());
    for document_id in &bulk.document_ids {
        results.push(
            apply_document_bulk_action(
                db,
                company_name,
                &user,
                &bulk,
                *document_id,
                correlation_id.as_deref(),
            )
            .await,
        );
    }

    let success_count = results.iter().filter(|result| result.success).count();
    let failure_count = results.len().saturating_sub(success_count);
    let audit = document_bulk_audit_event(
        &user,
        company_name,
        &bulk,
        &results,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_bulk_audit_failed",
        );
    }

    Json(DocumentBulkActionResponse {
        action: bulk.action_token,
        requested_count: results.len(),
        success_count,
        failure_count,
        results,
    })
    .into_response()
}

async fn export_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentExportRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Export).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let export = match validate_document_export_request(&request) {
        Ok(export) => export,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let mut items = Vec::with_capacity(export.document_ids.len());
    for document_id in &export.document_ids {
        let document = match fetch_document_record(db, company_name, *document_id).await {
            Ok(Some(document)) => document,
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_export_query_failed",
                )
            }
        };
        let visibility = match fetch_document_visibility(db, company_name, document.id).await {
            Ok(visibility) => {
                visibility.unwrap_or_else(|| document_default_visibility_record(document.id))
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_export_query_failed",
                )
            }
        };
        let retention = match fetch_document_retention(db, company_name, document.id).await {
            Ok(retention) => retention,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_export_query_failed",
                )
            }
        };
        let legal_hold = match fetch_document_legal_hold(db, company_name, document.id).await {
            Ok(legal_hold) => legal_hold,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_export_query_failed",
                )
            }
        };
        if let Some(error) = document_export_block_reason(
            &document,
            &visibility,
            retention.as_ref(),
            legal_hold.as_ref(),
            &export,
        ) {
            let audit = document_export_audit_event(
                &user,
                company_name,
                &export,
                &items,
                Some(error),
                correlation_id.as_deref(),
            );
            if write_search_audit(db, audit).await.is_err() {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_export_audit_failed",
                );
            }
            return api_error(StatusCode::BAD_REQUEST, error);
        }
        items.push(document_export_item(&document, &visibility));
    }

    let response = document_export_response(&export, items, &user, Uuid::new_v4(), Utc::now());
    let audit = document_export_audit_event(
        &user,
        company_name,
        &export,
        &response.documents,
        None,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_export_audit_failed",
        );
    }

    Json(response).into_response()
}

async fn create_document_package(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentPackageRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Export).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let package = match validate_document_package_request(&request) {
        Ok(package) => package,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let documents =
        match fetch_document_package_documents(db, company_name, &package.document_ids).await {
            Ok(documents) => documents,
            Err("not_found") => return api_error(StatusCode::NOT_FOUND, "not_found"),
            Err(error) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, error),
        };

    let response =
        match document_package_response(&package, &documents, &user, Uuid::new_v4(), Utc::now()) {
            Ok(response) => response,
            Err(error) => return api_error(StatusCode::CONFLICT, error),
        };

    if insert_document_package(db, company_name, &response)
        .await
        .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_package_failed");
    }

    let correlation_id = correlation_id_from_headers(&headers);
    let audit =
        document_package_audit_event(&user, company_name, &response, correlation_id.as_deref());
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_package_audit_failed",
        );
    }

    (StatusCode::CREATED, Json(response)).into_response()
}

async fn download_document_package(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(package_id): Path<Uuid>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Export).await {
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

    let package = match fetch_document_package_download_record(db, company_name, package_id).await {
        Ok(Some(package)) => package,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_package_download_failed",
            )
        }
    };

    let response = document_package_download_response(
        package.package_id,
        package.document_count,
        &user,
        Utc::now(),
    );
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_package_download_audit_event(
        &user,
        company_name,
        &response,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_package_download_audit_failed",
        );
    }

    Json(response).into_response()
}

async fn split_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentSplitRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let split = match validate_document_split_request(&request) {
        Ok(split) => split,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let source = match fetch_document_record(db, company_name, id).await {
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_split_failed"),
    };
    let response = match document_split_response(&source, &split, Uuid::new_v4(), Utc::now()) {
        Ok(response) => response,
        Err(error) => return api_error(StatusCode::CONFLICT, error),
    };
    if insert_document_split_operation(db, company_name, &response)
        .await
        .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_split_failed");
    }
    let correlation_id = correlation_id_from_headers(&headers);
    let audit =
        document_split_audit_event(&user, company_name, &response, correlation_id.as_deref());
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_split_audit_failed",
        );
    }
    (StatusCode::CREATED, Json(response)).into_response()
}

async fn merge_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentMergeRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let merge = match validate_document_merge_request(&request) {
        Ok(merge) => merge,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let documents =
        match fetch_document_package_documents(db, company_name, &merge.document_ids).await {
            Ok(documents) => documents,
            Err("not_found") => return api_error(StatusCode::NOT_FOUND, "not_found"),
            Err(error) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, error),
        };
    let response = match document_merge_response(&documents, &merge, Uuid::new_v4(), Utc::now()) {
        Ok(response) => response,
        Err(error) => return api_error(StatusCode::CONFLICT, error),
    };
    if insert_document_merge_operation(db, company_name, &response)
        .await
        .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_merge_failed");
    }
    let correlation_id = correlation_id_from_headers(&headers);
    let audit =
        document_merge_audit_event(&user, company_name, &response, correlation_id.as_deref());
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_merge_audit_failed",
        );
    }
    (StatusCode::CREATED, Json(response)).into_response()
}

async fn get_document_photo_metadata(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::View).await {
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
    match fetch_document_photo_metadata(db, company_name, id).await {
        Ok(Some(metadata)) => Json(DocumentPhotoMetadataResponse { metadata }).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_photo_metadata_query_failed",
        ),
    }
}

async fn update_document_photo_metadata(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentPhotoMetadataRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let metadata = match validate_document_photo_metadata_request(&request) {
        Ok(metadata) => metadata,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let document = match fetch_document_record(db, company_name, id).await {
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_photo_metadata_query_failed",
            )
        }
    };
    let response = match document_photo_metadata_response(&document, &metadata, Utc::now()) {
        Ok(response) => response,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if upsert_document_photo_metadata(db, company_name, &response.metadata)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_photo_metadata_update_failed",
        );
    }
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_photo_metadata_audit_event(
        &user,
        company_name,
        &response.metadata,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_photo_metadata_audit_failed",
        );
    }
    Json(response).into_response()
}

async fn get_document_photo_evidence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::View).await {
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
    match fetch_document_photo_evidence(db, company_name, id).await {
        Ok(Some(evidence)) => Json(DocumentPhotoEvidenceResponse { evidence }).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_photo_evidence_query_failed",
        ),
    }
}

async fn update_document_photo_evidence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentPhotoEvidenceRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let evidence = match validate_document_photo_evidence_request(&request) {
        Ok(evidence) => evidence,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let document = match fetch_document_record(db, company_name, id).await {
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_photo_evidence_query_failed",
            )
        }
    };
    match photo_evidence_linked_record_exists(
        db,
        company_name,
        &evidence.linked_record_type,
        evidence.linked_record_id,
    )
    .await
    {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "linked_record_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_photo_evidence_link_lookup_failed",
            )
        }
    }
    let response = match document_photo_evidence_response(&document, &evidence, Utc::now()) {
        Ok(response) => response,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if upsert_document_photo_evidence(db, company_name, &response.evidence)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_photo_evidence_update_failed",
        );
    }
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_photo_evidence_audit_event(
        &user,
        company_name,
        &response.evidence,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_photo_evidence_audit_failed",
        );
    }
    Json(response).into_response()
}

async fn get_document_quality(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::View).await {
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
    match fetch_document_quality(db, company_name, id).await {
        Ok(Some(quality)) => Json(DocumentQualityCheckResponse {
            route_to_review: quality.review_state == "needs_review",
            quality,
        })
        .into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_quality_query_failed",
        ),
    }
}

async fn update_document_quality(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentQualityCheckRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let quality = match validate_document_quality_request(&request) {
        Ok(quality) => quality,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let document = match fetch_document_record(db, company_name, id).await {
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_quality_query_failed",
            )
        }
    };
    let response = document_quality_response(&document, &quality, &user, Utc::now());
    if upsert_document_quality(db, company_name, &response.quality)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_quality_update_failed",
        );
    }
    if response.route_to_review
        && route_document_quality_failure_to_review(db, company_name, id)
            .await
            .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_quality_review_route_failed",
        );
    }
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_quality_audit_event(
        &user,
        company_name,
        &response.quality,
        response.route_to_review,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_quality_audit_failed",
        );
    }
    Json(response).into_response()
}

async fn get_document_matching_confidence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::View).await {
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
    match fetch_document_matching_confidence(db, company_name, id).await {
        Ok(Some(matching)) => Json(DocumentMatchingConfidenceResponse { matching }).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_matching_confidence_query_failed",
        ),
    }
}

async fn update_document_matching_confidence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentMatchingConfidenceRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let matching = match validate_document_matching_confidence_request(&request) {
        Ok(matching) => matching,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let document = match fetch_document_record(db, company_name, id).await {
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_matching_confidence_query_failed",
            )
        }
    };
    if let Some(selected_match) = matching.selected_match.as_ref() {
        match linked_record_exists(
            db,
            company_name,
            &selected_match.linked_record_type,
            selected_match.linked_record_id,
        )
        .await
        {
            Ok(true) => {}
            Ok(false) => {
                return api_error(
                    StatusCode::NOT_FOUND,
                    "document_matching_confidence_record_not_found",
                )
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_matching_confidence_record_lookup_failed",
                )
            }
        }
    }
    let response = document_matching_confidence_response(document.id, &matching, &user, Utc::now());
    if upsert_document_matching_confidence(db, company_name, &response.matching)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_matching_confidence_update_failed",
        );
    }
    if route_document_matching_confidence_state(db, company_name, id, &response.matching)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_matching_confidence_route_failed",
        );
    }
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_matching_confidence_audit_event(
        &user,
        company_name,
        &response.matching,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_matching_confidence_audit_failed",
        );
    }
    Json(response).into_response()
}

async fn get_document_matching_conflict_resolution(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::View).await {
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
    match fetch_document_matching_conflict_resolution(db, company_name, id).await {
        Ok(Some(resolution)) => {
            Json(DocumentMatchingConflictResolutionResponse { resolution }).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_matching_conflict_query_failed",
        ),
    }
}

async fn resolve_document_matching_conflict(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentMatchingConflictResolutionRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let resolution = match validate_document_matching_conflict_resolution_request(&request) {
        Ok(resolution) => resolution,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let document = match fetch_document_record(db, company_name, id).await {
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_matching_conflict_query_failed",
            )
        }
    };
    match linked_record_exists(
        db,
        company_name,
        &resolution.selected_record_type,
        resolution.selected_record_id,
    )
    .await
    {
        Ok(true) => {}
        Ok(false) => {
            return api_error(
                StatusCode::NOT_FOUND,
                "document_matching_conflict_record_not_found",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_matching_conflict_record_lookup_failed",
            )
        }
    }
    let response =
        document_matching_conflict_resolution_response(document.id, &resolution, &user, Utc::now());
    if upsert_document_matching_conflict_resolution(db, company_name, &response.resolution)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_matching_conflict_update_failed",
        );
    }
    if route_document_matching_conflict_resolution(db, company_name, id, &response.resolution)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_matching_conflict_route_failed",
        );
    }
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_matching_conflict_resolution_audit_event(
        &user,
        company_name,
        &response.resolution,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_matching_conflict_audit_failed",
        );
    }
    Json(response).into_response()
}

async fn get_document_review_assignment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::View).await {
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
    match fetch_document_review_assignment(db, company_name, id).await {
        Ok(Some(assignment)) => {
            Json(DocumentReviewAssignmentResponse { assignment }).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_review_assignment_query_failed",
        ),
    }
}

async fn update_document_review_assignment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentReviewAssignmentRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let now = Utc::now();
    let assignment = match validate_document_review_assignment_request(&request, now) {
        Ok(assignment) => assignment,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let document = match fetch_document_record(db, company_name, id).await {
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_review_assignment_query_failed",
            )
        }
    };
    match document_bulk_owner_exists(db, company_name, assignment.owner_user_id).await {
        Ok(true) => {}
        Ok(false) => {
            return api_error(
                StatusCode::NOT_FOUND,
                "document_review_assignment_owner_not_found",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_review_assignment_owner_lookup_failed",
            )
        }
    }
    let response = document_review_assignment_response(&document, &assignment, &user, now);
    if upsert_document_review_assignment(db, company_name, &response.assignment)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_review_assignment_update_failed",
        );
    }
    if route_document_review_assignment_to_review(db, company_name, id)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_review_assignment_route_failed",
        );
    }
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_review_assignment_audit_event(
        &user,
        company_name,
        &response.assignment,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_review_assignment_audit_failed",
        );
    }
    Json(response).into_response()
}

async fn get_document_visibility(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::View).await {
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
                "document_visibility_query_failed",
            )
        }
    }
    match fetch_document_visibility(db, company_name, id).await {
        Ok(Some(visibility)) => Json(DocumentVisibilityResponse {
            summary: document_visibility_summary(&visibility.visibility),
            visibility,
        })
        .into_response(),
        Ok(None) => Json(DocumentVisibilityResponse {
            visibility: document_default_visibility_record(id),
            summary: document_visibility_summary("internal"),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_visibility_query_failed",
        ),
    }
}

async fn update_document_visibility(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentVisibilityRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Admin).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let visibility = match validate_document_visibility_request(&request) {
        Ok(visibility) => visibility,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let document = match fetch_document_record(db, company_name, id).await {
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_visibility_query_failed",
            )
        }
    };
    let response = document_visibility_response(&document, &visibility, &user, Utc::now());
    if upsert_document_visibility(db, company_name, &response.visibility)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_visibility_update_failed",
        );
    }
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_visibility_audit_event(
        &user,
        company_name,
        &response.visibility,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_visibility_audit_failed",
        );
    }
    Json(response).into_response()
}

async fn archive_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentLifecycleRequest>,
) -> Response {
    document_lifecycle_action(state, headers, id, request, "archive").await
}

async fn delete_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentLifecycleRequest>,
) -> Response {
    document_lifecycle_action(state, headers, id, request, "delete").await
}

async fn restore_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentLifecycleRequest>,
) -> Response {
    document_lifecycle_action(state, headers, id, request, "restore").await
}

async fn purge_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentPurgeRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Purge).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let purge = match validate_document_purge_request(&request) {
        Ok(purge) => purge,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let document = match fetch_document_record(db, company_name, id).await {
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_purge_query_failed",
            )
        }
    };

    let retention = match fetch_document_retention(db, company_name, id).await {
        Ok(Some(retention)) => retention,
        Ok(None) => return api_error(StatusCode::BAD_REQUEST, "document_retention_not_tracked"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_purge_query_failed",
            )
        }
    };

    let legal_hold = match fetch_document_legal_hold(db, company_name, id).await {
        Ok(legal_hold) => legal_hold,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_purge_query_failed",
            )
        }
    };

    if let Some(block_reason) =
        document_purge_block_reason(&document, Some(&retention), legal_hold.as_ref())
    {
        return api_error(StatusCode::BAD_REQUEST, block_reason);
    }

    let response = document_purge_response(&document, &retention, &purge, &user, Utc::now());
    let previous_status = document.status.clone();

    let document = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        update documents
        set status = 'purged',
            updated_at = now()
        where id = $1
          and company_name = $2
        returning id, entity_type, entity_id, file_name, document_type, status,
                  coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
                  coalesce(nullif(source, ''), 'upload') as source,
                  external_source_id,
                  coalesce(received_at, created_at) as received_at,
                  created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(document) => document,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_purge_update_failed",
            )
        }
    };

    if upsert_document_purge_record(db, company_name, &response.purge)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_purge_record_failed",
        );
    }

    if insert_document_lifecycle_action(
        db,
        company_name,
        id,
        "purge",
        &previous_status,
        &document.status,
        &response.purge.reason,
        &user,
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_purge_lifecycle_failed",
        );
    }

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_purge_audit_event(
        &user,
        company_name,
        &document,
        &response.purge,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_purge_audit_failed",
        );
    }

    Json(response).into_response()
}

async fn document_lifecycle_action(
    state: AppState,
    headers: HeaderMap,
    id: Uuid,
    request: DocumentLifecycleRequest,
    action: &'static str,
) -> Response {
    let user =
        match require_document_user_for(&state, &headers, document_lifecycle_permission(action))
            .await
        {
            Ok(user) => user,
            Err(response) => return response,
        };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let lifecycle = match validate_document_lifecycle_request(action, &request) {
        Ok(lifecycle) => lifecycle,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let current = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, entity_type, entity_id, file_name, document_type, status,
               coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
               coalesce(nullif(source, ''), 'upload') as source,
               external_source_id,
               coalesce(received_at, created_at) as received_at,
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
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_lifecycle_query_failed",
            )
        }
    };

    if let Err(error) = document_lifecycle_policy(db, company_name, &current, &lifecycle).await {
        let status = if error == "not_found" {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::BAD_REQUEST
        };
        return api_error(status, error);
    }

    let target_status = if lifecycle.action == "restore" {
        document_restore_status(db, company_name, id)
            .await
            .unwrap_or_else(|| "uploaded".to_string())
    } else {
        lifecycle.status.to_string()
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
                  coalesce(nullif(source, ''), 'upload') as source,
                  external_source_id,
                  coalesce(received_at, created_at) as received_at,
                  created_at, updated_at
        "#,
    )
    .bind(&target_status)
    .bind(id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(document) => document,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_lifecycle_update_failed",
            )
        }
    };

    if insert_document_lifecycle_action(
        db,
        company_name,
        id,
        lifecycle.action,
        &current.status,
        &target_status,
        &lifecycle.reason,
        &user,
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_lifecycle_action_failed",
        );
    }

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_lifecycle_audit_event(
        &user,
        company_name,
        &current,
        &document,
        &lifecycle,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_lifecycle_audit_failed",
        );
    }

    Json(DocumentLifecycleResponse {
        document,
        action: lifecycle.action.to_string(),
        reason: lifecycle.reason,
    })
    .into_response()
}

async fn preview_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Preview).await
    {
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
               coalesce(nullif(source, ''), 'upload') as source,
               external_source_id,
               coalesce(received_at, created_at) as received_at,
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

    let visibility = match fetch_document_visibility(db, company_name, id).await {
        Ok(visibility) => visibility,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_preview_failed"),
    };
    let mut response = document_preview_response_for_user(&record, company_name, &user, Utc::now());
    response.visibility = document_visibility_summary(
        visibility
            .as_ref()
            .map(|visibility| visibility.visibility.as_str())
            .unwrap_or("internal"),
    );
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_preview_audit_event(
        &user,
        company_name,
        &record,
        &response,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_preview_audit_failed",
        );
    }

    Json(response).into_response()
}

async fn download_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Download).await
    {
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
               coalesce(nullif(source, ''), 'upload') as source,
               external_source_id,
               coalesce(received_at, created_at) as received_at,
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

    let visibility = match fetch_document_visibility(db, company_name, id).await {
        Ok(visibility) => visibility,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_download_failed",
            )
        }
    };
    let response = match document_download_response_with_visibility(
        &record,
        company_name,
        &user,
        Utc::now(),
        visibility.as_ref(),
    ) {
        Ok(response) => response,
        Err(error) => return api_error(StatusCode::CONFLICT, error),
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_download_audit_event(
        &user,
        company_name,
        id,
        &record.file_name,
        &response.signed_url,
        &response.watermark,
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

async fn share_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentShareRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Share).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let share = match validate_document_share_request(&request) {
        Ok(share) => share,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let record = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, entity_type, entity_id, file_name, document_type, status,
               coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
               coalesce(nullif(source, ''), 'upload') as source,
               external_source_id,
               coalesce(received_at, created_at) as received_at,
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
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_share_failed"),
    };

    let visibility = match fetch_document_visibility(db, company_name, id).await {
        Ok(visibility) => visibility,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_share_failed"),
    };
    let share_id = Uuid::new_v4();
    let response = match document_share_response_with_visibility(
        &record,
        &share,
        &user,
        share_id,
        Utc::now(),
        visibility.as_ref(),
    ) {
        Ok(response) => response,
        Err(error) => return api_error(StatusCode::CONFLICT, error),
    };

    if insert_document_external_share(db, company_name, &record, &response, share.note.as_deref())
        .await
        .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "document_share_failed");
    }

    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_share_audit_event(
        &user,
        company_name,
        &record,
        &response,
        share.note.as_deref(),
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_share_audit_failed",
        );
    }

    Json(response).into_response()
}

async fn create_document_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentRequestCreateRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let request = match validate_document_request_create_request(&request) {
        Ok(request) => request,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match linked_record_exists(
        db,
        company_name,
        &request.linked_record_type,
        request.linked_record_id,
    )
    .await
    {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "linked_record_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_request_record_lookup_failed",
            )
        }
    }
    let request_id = Uuid::new_v4();
    let response = document_request_response(request_id, &request, &user, Utc::now());
    if insert_document_request(db, company_name, &response.request)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_request_create_failed",
        );
    }
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_request_audit_event(
        &user,
        company_name,
        &response.request,
        "document_request_created",
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_request_audit_failed",
        );
    }
    (StatusCode::CREATED, Json(response)).into_response()
}

async fn get_document_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<Uuid>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::View).await {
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
    match fetch_document_request_response(db, company_name, request_id).await {
        Ok(Some(response)) => Json(response).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_request_query_failed",
        ),
    }
}

async fn link_document_request_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<Uuid>,
    Json(request): Json<DocumentRequestLinkRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_document_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let link = match validate_document_request_link_request(&request) {
        Ok(link) => link,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Some(existing) = (match fetch_document_request_response(db, company_name, request_id).await
    {
        Ok(response) => response,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_request_query_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };
    match document_ids_exist(db, company_name, &link.document_ids).await {
        Ok(true) => {}
        Ok(false) => {
            return api_error(StatusCode::NOT_FOUND, "document_request_document_not_found")
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_request_document_lookup_failed",
            )
        }
    }
    if link_document_request_rows(db, company_name, request_id, &link, &user)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_request_document_link_failed",
        );
    }
    let response = document_request_link_response(&existing.request, &link, &user, Utc::now());
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_request_link_audit_event(
        &user,
        company_name,
        &response.request,
        &response.linked_document_ids,
        link.note.as_deref(),
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_request_audit_failed",
        );
    }
    Json(response).into_response()
}

async fn send_document_request_reminder(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<Uuid>,
    Json(request): Json<DocumentRequestReminderRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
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
    let Some(existing) = (match fetch_document_request_response(db, company_name, request_id).await
    {
        Ok(response) => response,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_request_query_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };
    let now = Utc::now();
    let last_sent_at =
        match fetch_last_document_request_reminder_at(db, company_name, request_id).await {
            Ok(sent_at) => sent_at,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_request_reminder_lookup_failed",
                )
            }
        };
    let reminder = match validate_document_request_reminder_request(
        &request,
        &existing.request,
        last_sent_at,
        now,
    ) {
        Ok(reminder) => reminder,
        Err(error) => {
            let status = if error == "document_request_reminder_rate_limited" {
                StatusCode::TOO_MANY_REQUESTS
            } else {
                StatusCode::BAD_REQUEST
            };
            return api_error(status, error);
        }
    };
    let response = document_request_reminder_response(
        Uuid::new_v4(),
        &existing.request,
        &reminder,
        &user,
        now,
    );
    if insert_document_request_reminder(db, company_name, &response.reminder)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_request_reminder_create_failed",
        );
    }
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_request_reminder_audit_event(
        &user,
        company_name,
        &response.reminder,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_request_reminder_audit_failed",
        );
    }
    (StatusCode::CREATED, Json(response)).into_response()
}

async fn link_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentLinkRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Link).await {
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
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Link).await {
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
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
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
               coalesce(nullif(source, ''), 'upload') as source,
               external_source_id,
               coalesce(received_at, created_at) as received_at,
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
    let immutable_object_key =
        document_immutable_version_object_key(company_name, id, version_number, version_id);
    let storage_contract = match document_storage_contract_for_object(
        company_name,
        id,
        &immutable_object_key,
        &version.content_type,
        version.file_size_bytes,
        None,
        false,
        Some(version_number),
    ) {
        Ok(contract) => contract,
        Err(error) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, error),
    };
    let record = match sqlx::query_as::<_, DocumentVersionRecord>(
        r#"
        insert into document_versions (
            id, company_name, document_id, version_number, file_name, document_type,
            status, content_type, file_size_bytes, source, reason, created_by_user_id,
            created_by_email, is_current, derived_from_document_id, immutable_object_key,
            storage_bucket, storage_object_key, storage_signed_url_policy,
            storage_encryption, storage_metadata
        )
        values ($1, $2, $3, $4, $5, $6, 'uploaded', $7, $8, $9, $10, $11, $12, true, $3, $13, $14, $15, $16, $17, $18)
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
    .bind(&immutable_object_key)
    .bind(storage_contract.bucket)
    .bind(&storage_contract.object_key)
    .bind(storage_contract.signed_url_policy)
    .bind(storage_contract.encryption)
    .bind(&storage_contract.metadata)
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
               coalesce(nullif(source, ''), 'upload') as source,
               external_source_id,
               coalesce(received_at, created_at) as received_at,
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

async fn get_document_correction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::View).await {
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
    match fetch_document_correction(db, company_name, id).await {
        Ok(Some(correction)) => Json(DocumentCorrectionResponse { correction }).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_correction_query_failed",
        ),
    }
}

async fn record_document_correction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentCorrectionRequest>,
) -> Response {
    let user = match require_document_user_for(&state, &headers, DocumentPermission::Upload).await {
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
    let document = match fetch_document_record(db, company_name, id).await {
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_correction_query_failed",
            )
        }
    };
    let correction = match validate_document_correction_request(&request, &document) {
        Ok(correction) => correction,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    match document_version_exists(db, company_name, id, correction.corrected_version_id).await {
        Ok(true) => {}
        Ok(false) => {
            return api_error(
                StatusCode::NOT_FOUND,
                "document_correction_version_not_found",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_correction_version_lookup_failed",
            )
        }
    }
    if let Some(correction_request_id) = correction.correction_request_id {
        match document_correction_request_exists(db, company_name, correction_request_id).await {
            Ok(true) => {}
            Ok(false) => {
                return api_error(
                    StatusCode::NOT_FOUND,
                    "document_correction_request_not_found",
                )
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "document_correction_request_lookup_failed",
                )
            }
        }
    }
    let response = document_correction_response(id, &correction, &user, Utc::now());
    if upsert_document_correction(db, company_name, &response.correction)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_correction_update_failed",
        );
    }
    let correlation_id = correlation_id_from_headers(&headers);
    let audit = document_correction_audit_event(
        &user,
        company_name,
        &response.correction,
        correlation_id.as_deref(),
    );
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_correction_audit_failed",
        );
    }
    (StatusCode::CREATED, Json(response)).into_response()
}

async fn review_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<DocumentReviewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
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

    if let Err(response) = require_document_permission(&user, document_review_permission(&decision))
    {
        return response;
    }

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
                  coalesce(nullif(source, ''), 'upload') as source,
                  external_source_id,
                  coalesce(received_at, created_at) as received_at,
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

async fn fetch_document_record(
    db: &sqlx::PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<Option<DocumentRecord>, sqlx::Error> {
    sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, entity_type, entity_id, file_name, document_type, status,
               coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
               coalesce(nullif(source, ''), 'upload') as source,
               external_source_id,
               coalesce(received_at, created_at) as received_at,
               created_at, updated_at
        from documents
        where id = $1
          and company_name = $2
        "#,
    )
    .bind(document_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_document_package_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    document_ids: &[Uuid],
) -> Result<Vec<DocumentRecord>, &'static str> {
    let mut documents = Vec::with_capacity(document_ids.len());
    for document_id in document_ids {
        match fetch_document_record(db, company_name, *document_id).await {
            Ok(Some(document)) => documents.push(document),
            Ok(None) => return Err("not_found"),
            Err(_) => return Err("document_package_document_query_failed"),
        }
    }
    Ok(documents)
}

async fn fetch_document_package_download_record(
    db: &sqlx::PgPool,
    company_name: &str,
    package_id: Uuid,
) -> Result<Option<DocumentPackageDownloadRecord>, sqlx::Error> {
    sqlx::query_as::<_, DocumentPackageDownloadRecord>(
        r#"
        select p.id as package_id,
               count(i.document_id)::bigint as document_count
        from document_packages p
        left join document_package_items i
          on i.package_id = p.id
         and i.company_name = p.company_name
        where p.company_name = $1
          and p.id = $2
        group by p.id
        "#,
    )
    .bind(company_name)
    .bind(package_id)
    .fetch_optional(db)
    .await
}

async fn fetch_document_photo_metadata(
    db: &sqlx::PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<Option<DocumentPhotoMetadataRecord>, sqlx::Error> {
    sqlx::query_as::<_, DocumentPhotoMetadataRecord>(
        r#"
        select document_id, captured_at, location_latitude, location_longitude,
               source, uploader, exif_policy, exif_present, exif_preserved, updated_at
        from document_photo_metadata
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_optional(db)
    .await
}

async fn fetch_document_photo_evidence(
    db: &sqlx::PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<Option<DocumentPhotoEvidenceRecord>, sqlx::Error> {
    sqlx::query_as::<_, DocumentPhotoEvidenceRecord>(
        r#"
        select document_id, evidence_type, linked_record_type, linked_record_id,
               review_state, note, updated_at
        from document_photo_evidence
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_optional(db)
    .await
}

async fn fetch_document_quality(
    db: &sqlx::PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<Option<DocumentQualityCheckRecord>, sqlx::Error> {
    sqlx::query_as::<_, DocumentQualityCheckRecord>(
        r#"
        select document_id, unreadable_scan, missing_pages, wrong_document_type,
               blank_file, low_confidence_ocr, ocr_confidence, quality_score,
               quality_state, review_state, failure_codes, failure_reason,
               checked_by_email, checked_at, updated_at
        from document_quality_checks
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_optional(db)
    .await
}

async fn fetch_document_review_assignment(
    db: &sqlx::PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<Option<DocumentReviewAssignmentRecord>, sqlx::Error> {
    sqlx::query_as::<_, DocumentReviewAssignmentRecord>(
        r#"
        select document_id, owner_user_id, due_at, queue, priority, sla_state,
               escalated, escalated_at, escalated_queue, note, assigned_by_email,
               assigned_at, updated_at
        from document_review_assignments
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_optional(db)
    .await
}

async fn fetch_document_visibility(
    db: &sqlx::PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<Option<DocumentVisibilityRecord>, sqlx::Error> {
    sqlx::query_as::<_, DocumentVisibilityRecord>(
        r#"
        select document_id, visibility, customer_visible, carrier_visible,
               driver_visible, accounting_only, compliance_only, blocks_external_share,
               reason, updated_by_email, updated_at
        from document_visibility_policies
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_optional(db)
    .await
}

async fn document_bulk_owner_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    owner_user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from users
            where id = $1
              and company_name = $2
        )
        "#,
    )
    .bind(owner_user_id)
    .bind(company_name)
    .fetch_one(db)
    .await
}

async fn apply_document_bulk_action(
    db: &sqlx::PgPool,
    company_name: &str,
    user: &AuthUser,
    bulk: &NormalizedDocumentBulkAction,
    document_id: Uuid,
    correlation_id: Option<&str>,
) -> DocumentBulkActionResult {
    let current = match fetch_document_record(db, company_name, document_id).await {
        Ok(Some(document)) => document,
        Ok(None) => return document_bulk_failure(document_id, bulk.action_token, "not_found"),
        Err(_) => {
            return document_bulk_failure(
                document_id,
                bulk.action_token,
                "document_bulk_document_query_failed",
            )
        }
    };

    match bulk.action {
        DocumentBulkAction::Approve
        | DocumentBulkAction::Reject
        | DocumentBulkAction::RequestCorrection => {
            apply_document_bulk_review_action(
                db,
                company_name,
                user,
                bulk,
                document_id,
                correlation_id,
            )
            .await
        }
        DocumentBulkAction::Download => {
            apply_document_bulk_download_action(
                db,
                company_name,
                user,
                bulk,
                current,
                correlation_id,
            )
            .await
        }
        DocumentBulkAction::Archive => {
            apply_document_bulk_archive_action(
                db,
                company_name,
                user,
                bulk,
                current,
                correlation_id,
            )
            .await
        }
        DocumentBulkAction::AssignOwner => {
            apply_document_bulk_assign_owner_action(db, company_name, bulk, current).await
        }
    }
}

async fn apply_document_bulk_review_action(
    db: &sqlx::PgPool,
    company_name: &str,
    user: &AuthUser,
    bulk: &NormalizedDocumentBulkAction,
    document_id: Uuid,
    correlation_id: Option<&str>,
) -> DocumentBulkActionResult {
    let decision = document_bulk_review_decision(bulk);
    let document = sqlx::query_as::<_, DocumentRecord>(
        r#"
        update documents
        set status = $1,
            updated_at = now()
        where id = $2
          and company_name = $3
        returning id, entity_type, entity_id, file_name, document_type, status,
                  coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
                  coalesce(nullif(source, ''), 'upload') as source,
                  external_source_id,
                  coalesce(received_at, created_at) as received_at,
                  created_at, updated_at
        "#,
    )
    .bind(decision.status)
    .bind(document_id)
    .bind(company_name)
    .fetch_optional(db)
    .await;

    let document = match document {
        Ok(Some(document)) => document,
        Ok(None) => return document_bulk_failure(document_id, bulk.action_token, "not_found"),
        Err(_) => {
            return document_bulk_failure(
                document_id,
                bulk.action_token,
                "document_bulk_review_failed",
            )
        }
    };

    let audit =
        document_review_audit_event(user, company_name, document_id, &decision, correlation_id);
    if write_search_audit(db, audit).await.is_err() {
        return document_bulk_failure(
            document_id,
            bulk.action_token,
            "document_bulk_item_audit_failed",
        );
    }

    document_bulk_success(
        document_id,
        bulk.action_token,
        Some(document.status.clone()),
        Some(document),
        None,
        None,
    )
}

async fn apply_document_bulk_download_action(
    db: &sqlx::PgPool,
    company_name: &str,
    user: &AuthUser,
    bulk: &NormalizedDocumentBulkAction,
    document: DocumentRecord,
    correlation_id: Option<&str>,
) -> DocumentBulkActionResult {
    let download = match document_download_response(&document, company_name, user, Utc::now()) {
        Ok(response) => response,
        Err(error) => return document_bulk_failure(document.id, bulk.action_token, error),
    };
    let audit = document_download_audit_event(
        user,
        company_name,
        document.id,
        &document.file_name,
        &download.signed_url,
        &download.watermark,
        correlation_id,
    );
    if write_search_audit(db, audit).await.is_err() {
        return document_bulk_failure(
            document.id,
            bulk.action_token,
            "document_bulk_item_audit_failed",
        );
    }

    document_bulk_success(
        document.id,
        bulk.action_token,
        Some(document.status.clone()),
        Some(document),
        Some(download),
        None,
    )
}

async fn apply_document_bulk_archive_action(
    db: &sqlx::PgPool,
    company_name: &str,
    user: &AuthUser,
    bulk: &NormalizedDocumentBulkAction,
    current: DocumentRecord,
    correlation_id: Option<&str>,
) -> DocumentBulkActionResult {
    let lifecycle = NormalizedDocumentLifecycleAction {
        action: "archive",
        status: "archived",
        operation: "document_archived",
        reason: bulk.reason.clone().unwrap_or_default(),
    };
    if let Err(error) = document_lifecycle_policy(db, company_name, &current, &lifecycle).await {
        return document_bulk_failure(current.id, bulk.action_token, error);
    }
    let document = match sqlx::query_as::<_, DocumentRecord>(
        r#"
        update documents
        set status = 'archived',
            updated_at = now()
        where id = $1
          and company_name = $2
        returning id, entity_type, entity_id, file_name, document_type, status,
                  coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
                  coalesce(nullif(source, ''), 'upload') as source,
                  external_source_id,
                  coalesce(received_at, created_at) as received_at,
                  created_at, updated_at
        "#,
    )
    .bind(current.id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(document) => document,
        Err(_) => {
            return document_bulk_failure(
                current.id,
                bulk.action_token,
                "document_bulk_archive_failed",
            )
        }
    };
    if insert_document_lifecycle_action(
        db,
        company_name,
        current.id,
        "archive",
        &current.status,
        "archived",
        &lifecycle.reason,
        user,
    )
    .await
    .is_err()
    {
        return document_bulk_failure(
            current.id,
            bulk.action_token,
            "document_bulk_lifecycle_action_failed",
        );
    }
    let audit = document_lifecycle_audit_event(
        user,
        company_name,
        &current,
        &document,
        &lifecycle,
        correlation_id,
    );
    if write_search_audit(db, audit).await.is_err() {
        return document_bulk_failure(
            current.id,
            bulk.action_token,
            "document_bulk_item_audit_failed",
        );
    }

    document_bulk_success(
        document.id,
        bulk.action_token,
        Some(document.status.clone()),
        Some(document),
        None,
        None,
    )
}

async fn apply_document_bulk_assign_owner_action(
    db: &sqlx::PgPool,
    company_name: &str,
    bulk: &NormalizedDocumentBulkAction,
    document: DocumentRecord,
) -> DocumentBulkActionResult {
    let Some(owner_user_id) = bulk.owner_user_id else {
        return document_bulk_failure(
            document.id,
            bulk.action_token,
            "document_bulk_owner_required",
        );
    };
    if normalize_document_token(&document.entity_type) != "load" || document.entity_id.is_none() {
        return document_bulk_failure(
            document.id,
            bulk.action_token,
            "document_bulk_assign_owner_load_required",
        );
    }
    let load_id = document.entity_id.expect("checked load entity id");
    match sqlx::query(
        r#"
        update loads
        set assigned_user_id = $1,
            updated_at = now()
        where company_name = $2
          and id = $3
        "#,
    )
    .bind(owner_user_id)
    .bind(company_name)
    .bind(load_id)
    .execute(db)
    .await
    {
        Ok(result) if result.rows_affected() == 1 => document_bulk_success(
            document.id,
            bulk.action_token,
            Some(document.status.clone()),
            Some(document),
            None,
            Some(owner_user_id),
        ),
        Ok(_) => document_bulk_failure(document.id, bulk.action_token, "linked_record_not_found"),
        Err(_) => document_bulk_failure(
            document.id,
            bulk.action_token,
            "document_bulk_assign_owner_failed",
        ),
    }
}

async fn ensure_base_document_version(
    db: &sqlx::PgPool,
    company_name: &str,
    document: &DocumentRecord,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    let version_id = Uuid::new_v4();
    let content_type = document_preview_content_type(&document.file_name);
    let immutable_object_key =
        document_immutable_version_object_key(company_name, document.id, 1, version_id);
    let storage_contract = document_storage_contract_for_object(
        company_name,
        document.id,
        &immutable_object_key,
        &content_type,
        1,
        None,
        false,
        Some(1),
    )
    .expect("tenant-scoped version storage key");
    sqlx::query(
        r#"
        insert into document_versions (
            id, company_name, document_id, version_number, file_name, document_type,
            status, content_type, file_size_bytes, source, reason, created_by_user_id,
            created_by_email, is_current, derived_from_document_id, immutable_object_key,
            storage_bucket, storage_object_key, storage_signed_url_policy,
            storage_encryption, storage_metadata
        )
        select $1, $2, $3, 1, $4, $5, $6, $7, 1, 'existing_document',
               'Initial version captured before replacement', $8, $9, true, $3, $10,
               $11, $12, $13, $14, $15
        where not exists (
            select 1
            from document_versions
            where company_name = $2
              and document_id = $3
        )
        "#,
    )
    .bind(version_id)
    .bind(company_name)
    .bind(document.id)
    .bind(&document.file_name)
    .bind(&document.document_type)
    .bind(&document.status)
    .bind(content_type)
    .bind(user.id)
    .bind(&user.email)
    .bind(&immutable_object_key)
    .bind(storage_contract.bucket)
    .bind(&storage_contract.object_key)
    .bind(storage_contract.signed_url_policy)
    .bind(storage_contract.encryption)
    .bind(&storage_contract.metadata)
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
    require_document_user_for(state, headers, DocumentPermission::View).await
}

async fn require_document_user_for(
    state: &AppState,
    headers: &HeaderMap,
    permission: DocumentPermission,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    require_document_permission(&user, permission)?;
    Ok(user)
}

fn require_document_permission(
    user: &AuthUser,
    permission: DocumentPermission,
) -> Result<(), Response> {
    document_user_has_permission(user, permission)
        .then_some(())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "forbidden"))
}

fn document_user_has_permission(user: &AuthUser, permission: DocumentPermission) -> bool {
    has_permission(user, DOCUMENT_PERMISSION_ADMIN)
        || has_permission(user, "search.admin")
        || has_permission(user, document_permission_name(permission))
        || (permission == DocumentPermission::View && has_permission(user, SEARCH_DOCUMENTS))
}

fn document_permission_name(permission: DocumentPermission) -> &'static str {
    match permission {
        DocumentPermission::View => DOCUMENT_PERMISSION_VIEW,
        DocumentPermission::Upload => DOCUMENT_PERMISSION_UPLOAD,
        DocumentPermission::Preview => DOCUMENT_PERMISSION_PREVIEW,
        DocumentPermission::Download => DOCUMENT_PERMISSION_DOWNLOAD,
        DocumentPermission::Approve => DOCUMENT_PERMISSION_APPROVE,
        DocumentPermission::Reject => DOCUMENT_PERMISSION_REJECT,
        DocumentPermission::Delete => DOCUMENT_PERMISSION_DELETE,
        DocumentPermission::Archive => DOCUMENT_PERMISSION_ARCHIVE,
        DocumentPermission::Restore => DOCUMENT_PERMISSION_RESTORE,
        DocumentPermission::Purge => DOCUMENT_PERMISSION_PURGE,
        DocumentPermission::Ocr => DOCUMENT_PERMISSION_OCR,
        DocumentPermission::Link => DOCUMENT_PERMISSION_LINK,
        DocumentPermission::Export => DOCUMENT_PERMISSION_EXPORT,
        DocumentPermission::Share => DOCUMENT_PERMISSION_SHARE,
        DocumentPermission::Admin => DOCUMENT_PERMISSION_ADMIN,
    }
}

fn document_review_permission(decision: &NormalizedDocumentReviewDecision) -> DocumentPermission {
    match decision.action {
        "approve" => DocumentPermission::Approve,
        "reject" | "request_correction" | "mark_duplicate" => DocumentPermission::Reject,
        _ => DocumentPermission::Admin,
    }
}

fn document_lifecycle_permission(action: &str) -> DocumentPermission {
    match action {
        "archive" => DocumentPermission::Archive,
        "delete" => DocumentPermission::Delete,
        "restore" => DocumentPermission::Restore,
        "purge" => DocumentPermission::Purge,
        _ => DocumentPermission::Admin,
    }
}

fn document_bulk_permission(action: &str) -> DocumentPermission {
    match action {
        "approve" => DocumentPermission::Approve,
        "reject" | "request_correction" => DocumentPermission::Reject,
        "download" => DocumentPermission::Download,
        "archive" => DocumentPermission::Archive,
        "assign_owner" => DocumentPermission::Admin,
        _ => DocumentPermission::Admin,
    }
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
    let value = value.map(str::trim).filter(|value| !value.is_empty())?;
    let source = normalize_document_source(Some(value));
    (source != "upload" || normalize_document_token(value) == "upload").then_some(source)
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

fn document_health_state(
    status: &str,
    virus_scan_status: &str,
    owner: Option<&str>,
    linked_record_id: Option<Uuid>,
) -> &'static str {
    let status = normalize_document_token(status);
    match status.as_str() {
        "archived" => return "archived",
        "deleted" | "purged" => return "deleted",
        "legal_hold" | "legalhold" | "hold" => return "legal_hold",
        "expired" | "retention_expired" | "retention_blocked" => return "expired",
        "rejected" | "void" | "voided" => return "rejected",
        _ => {}
    }

    let scan_status = normalize_document_token(virus_scan_status);
    if matches!(scan_status.as_str(), "failed" | "infected") {
        return "scan_failed";
    }
    if scan_status != "clean" {
        return "scan_pending";
    }

    if owner.map(|value| value.trim().is_empty()).unwrap_or(true) || linked_record_id.is_none() {
        return "missing_data";
    }

    match status.as_str() {
        "approved" | "active" | "complete" | "completed" | "received" | "ready" => "ready",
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

fn validate_document_bulk_request(
    request: &DocumentBulkActionRequest,
) -> Result<NormalizedDocumentBulkAction, &'static str> {
    let (action, action_token) = match normalize_document_token(&request.action).as_str() {
        "approve" | "approved" => (DocumentBulkAction::Approve, "approve"),
        "reject" | "rejected" => (DocumentBulkAction::Reject, "reject"),
        "request_correction" | "correction" | "correction_requested" => {
            (DocumentBulkAction::RequestCorrection, "request_correction")
        }
        "assign_owner" | "assign" | "owner_assignment" => {
            (DocumentBulkAction::AssignOwner, "assign_owner")
        }
        "download" => (DocumentBulkAction::Download, "download"),
        "archive" => (DocumentBulkAction::Archive, "archive"),
        _ => return Err("invalid_document_bulk_action"),
    };
    if request.document_ids.is_empty() {
        return Err("document_bulk_document_required");
    }
    if request.document_ids.len() > 100 {
        return Err("document_bulk_document_limit_exceeded");
    }
    let mut seen = HashSet::with_capacity(request.document_ids.len());
    for document_id in &request.document_ids {
        if !seen.insert(*document_id) {
            return Err("document_bulk_duplicate_document");
        }
    }
    let reason = request
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());
    if matches!(
        action,
        DocumentBulkAction::Reject
            | DocumentBulkAction::RequestCorrection
            | DocumentBulkAction::Archive
            | DocumentBulkAction::AssignOwner
    ) && reason.is_none()
    {
        return Err("document_bulk_reason_required");
    }
    if action == DocumentBulkAction::AssignOwner && request.owner_user_id.is_none() {
        return Err("document_bulk_owner_required");
    }

    Ok(NormalizedDocumentBulkAction {
        action,
        action_token,
        document_ids: request.document_ids.clone(),
        reason,
        owner_user_id: request.owner_user_id,
    })
}

fn validate_document_export_request(
    request: &DocumentExportRequest,
) -> Result<NormalizedDocumentExport, &'static str> {
    if request.document_ids.is_empty() {
        return Err("document_export_document_required");
    }
    if request.document_ids.len() > 100 {
        return Err("document_export_document_limit_exceeded");
    }
    let mut seen = HashSet::with_capacity(request.document_ids.len());
    for document_id in &request.document_ids {
        if !seen.insert(*document_id) {
            return Err("document_export_duplicate_document");
        }
    }
    let format = match request
        .format
        .as_deref()
        .map(normalize_document_token)
        .as_deref()
    {
        None | Some("") | Some("csv") => "csv".to_string(),
        Some("json") => "json".to_string(),
        _ => return Err("invalid_document_export_format"),
    };
    let recipient_type = match request
        .recipient_type
        .as_deref()
        .map(normalize_document_token)
        .as_deref()
    {
        None | Some("") | Some("internal") => "internal".to_string(),
        Some("customer") | Some("carrier") | Some("driver") | Some("accounting")
        | Some("compliance") | Some("claims") => {
            normalize_document_token(request.recipient_type.as_deref().unwrap_or_default())
        }
        _ => return Err("invalid_document_export_recipient"),
    };
    let reason = request
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>())
        .ok_or("document_export_reason_required")?;

    Ok(NormalizedDocumentExport {
        document_ids: request.document_ids.clone(),
        format,
        recipient_type,
        reason,
    })
}

fn document_export_block_reason(
    document: &DocumentRecord,
    visibility: &DocumentVisibilityRecord,
    retention: Option<&DocumentRetentionRecord>,
    legal_hold: Option<&DocumentLegalHoldRecord>,
    export: &NormalizedDocumentExport,
) -> Option<&'static str> {
    if let Some(legal_hold) = legal_hold {
        if legal_hold.legal_hold {
            return Some("document_export_legal_hold");
        }
    }
    if matches!(
        normalize_document_token(&document.status).as_str(),
        "legal_hold" | "legalhold" | "hold"
    ) {
        return Some("document_export_legal_hold");
    }
    if matches!(
        normalize_document_token(&document.status).as_str(),
        "retention_expired" | "retention_blocked" | "expired" | "purged" | "deleted"
    ) {
        return Some("document_export_retention_blocked");
    }
    if !document_scan_allows_external_action(&document.virus_scan_status) {
        return Some("document_export_scan_not_clean");
    }
    if let Some(retention) = retention {
        if retention.legal_hold {
            return Some("document_export_legal_hold");
        }
        if !retention.purge_allowed && retention.retention_until <= Utc::now().date_naive() {
            return Some("document_export_retention_blocked");
        }
    }
    if export.recipient_type != "internal"
        && !document_visibility_allows_recipient(
            &document_visibility_summary(&visibility.visibility),
            &export.recipient_type,
        )
    {
        return Some("document_export_visibility_blocked");
    }
    None
}

fn document_export_item(
    document: &DocumentRecord,
    visibility: &DocumentVisibilityRecord,
) -> DocumentExportItem {
    DocumentExportItem {
        document_id: document.id,
        file_name: document_redacted_display_file_name(document),
        document_type: document.document_type.clone(),
        status: document.status.clone(),
        entity_type: document.entity_type.clone(),
        entity_id: document.entity_id,
        source: document.source.clone(),
        received_at: document.received_at,
        visibility: document_visibility_summary(&visibility.visibility),
        redaction: document_redaction_summary(document, DocumentRedactionSurface::Download),
    }
}

fn document_export_response(
    export: &NormalizedDocumentExport,
    documents: Vec<DocumentExportItem>,
    user: &AuthUser,
    export_id: Uuid,
    created_at: DateTime<Utc>,
) -> DocumentExportResponse {
    DocumentExportResponse {
        export_id,
        export_state: "ready",
        format: export.format.clone(),
        recipient_type: export.recipient_type.clone(),
        document_count: documents.len(),
        metadata_included: true,
        created_at,
        created_by: user.email.clone(),
        reason: export.reason.clone(),
        documents,
    }
}

fn document_bulk_review_decision(
    bulk: &NormalizedDocumentBulkAction,
) -> NormalizedDocumentReviewDecision {
    match bulk.action {
        DocumentBulkAction::Approve => NormalizedDocumentReviewDecision {
            action: "approve",
            status: "approved",
            operation: "document_review_approved",
            reason: bulk.reason.clone(),
        },
        DocumentBulkAction::Reject => NormalizedDocumentReviewDecision {
            action: "reject",
            status: "rejected",
            operation: "document_review_rejected",
            reason: bulk.reason.clone(),
        },
        DocumentBulkAction::RequestCorrection => NormalizedDocumentReviewDecision {
            action: "request_correction",
            status: "correction_requested",
            operation: "document_review_correction_requested",
            reason: bulk.reason.clone(),
        },
        _ => NormalizedDocumentReviewDecision {
            action: "approve",
            status: "approved",
            operation: "document_review_approved",
            reason: None,
        },
    }
}

fn document_bulk_success(
    document_id: Uuid,
    action: &'static str,
    status: Option<String>,
    document: Option<DocumentRecord>,
    download: Option<DocumentDownloadResponse>,
    owner_user_id: Option<Uuid>,
) -> DocumentBulkActionResult {
    DocumentBulkActionResult {
        document_id,
        success: true,
        action,
        status,
        error: None,
        document,
        download,
        owner_user_id,
    }
}

fn document_bulk_failure(
    document_id: Uuid,
    action: &'static str,
    error: &'static str,
) -> DocumentBulkActionResult {
    DocumentBulkActionResult {
        document_id,
        success: false,
        action,
        status: None,
        error: Some(error),
        document: None,
        download: None,
        owner_user_id: None,
    }
}

fn document_audit_record_from_row(
    document_id: Uuid,
    row: DocumentAuditLogRow,
) -> DocumentAuditRecord {
    let linked_record_type = row
        .filters
        .get("linked_record_type")
        .and_then(|value| value.as_str())
        .map(ToString::to_string);
    let linked_record_id = row
        .filters
        .get("linked_record_id")
        .or_else(|| row.filters.get("duplicate_of_document_id"))
        .and_then(|value| value.as_str())
        .map(ToString::to_string);

    DocumentAuditRecord {
        id: row.id,
        document_id,
        actor_user_id: row.user_id,
        route: row.route,
        operation: row.operation,
        result_type: row.result_type,
        record_id: row.record_id,
        linked_record_type,
        linked_record_id,
        correlation_id: row.correlation_id,
        custody: document_audit_custody_from_details(&row.filters),
        details: document_audit_redact_value(row.filters),
        created_at: row.created_at,
    }
}

fn document_audit_record_from_event(
    audit_id: Uuid,
    document_id: Uuid,
    event: &SearchAuditEvent,
    created_at: DateTime<Utc>,
) -> DocumentAuditRecord {
    document_audit_record_from_row(
        document_id,
        DocumentAuditLogRow {
            id: audit_id,
            user_id: event.user_id,
            route: event.route.clone(),
            operation: event.operation.clone(),
            result_type: event.result_type.clone(),
            record_id: event.record_id.clone(),
            correlation_id: event.correlation_id.clone(),
            filters: event.filters.clone(),
            created_at,
        },
    )
}

fn document_audit_event_matches_document(event: &SearchAuditEvent, document_id: Uuid) -> bool {
    let document_id = document_id.to_string();
    event.record_id.as_deref() == Some(document_id.as_str())
        || document_audit_value_contains_document_id(&event.filters, &document_id)
}

fn document_audit_value_contains_document_id(value: &serde_json::Value, document_id: &str) -> bool {
    match value {
        serde_json::Value::String(value) => value == document_id,
        serde_json::Value::Array(values) => values
            .iter()
            .any(|value| document_audit_value_contains_document_id(value, document_id)),
        serde_json::Value::Object(values) => values
            .iter()
            .filter(|(key, _)| {
                matches!(
                    key.as_str(),
                    "document_id"
                        | "document_ids"
                        | "successful_document_ids"
                        | "failed_document_ids"
                        | "duplicate_of_document_id"
                )
            })
            .any(|(_, value)| document_audit_value_contains_document_id(value, document_id)),
        _ => false,
    }
}

fn document_audit_redact_value(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::String(value) => {
            serde_json::Value::String(redact_document_sensitive_text(&value))
        }
        serde_json::Value::Array(values) => serde_json::Value::Array(
            values
                .into_iter()
                .map(document_audit_redact_value)
                .collect(),
        ),
        serde_json::Value::Object(values) => serde_json::Value::Object(
            values
                .into_iter()
                .map(|(key, value)| (key, document_audit_redact_value(value)))
                .collect(),
        ),
        value => value,
    }
}

fn document_custody_evidence(
    user: &AuthUser,
    action: &str,
    source: &str,
    destination: &str,
) -> serde_json::Value {
    json!({
        "actor": user.email.as_str(),
        "action": action,
        "source": source,
        "destination": destination,
        "timestamp": Utc::now().to_rfc3339(),
    })
}

fn document_audit_custody_from_details(
    details: &serde_json::Value,
) -> Option<DocumentCustodyRecord> {
    let custody = details.get("custody")?;
    let action = custody.get("action")?.as_str()?.to_string();
    Some(DocumentCustodyRecord {
        actor: custody
            .get("actor")
            .and_then(|value| value.as_str())
            .map(ToString::to_string),
        action,
        source: custody
            .get("source")
            .and_then(|value| value.as_str())
            .map(ToString::to_string),
        destination: custody
            .get("destination")
            .and_then(|value| value.as_str())
            .map(ToString::to_string),
        timestamp: custody
            .get("timestamp")
            .and_then(|value| value.as_str())
            .map(ToString::to_string),
    })
}

fn document_upload_audit_event(
    user: &AuthUser,
    company_name: &str,
    document: &DocumentRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("upload"),
        "documents",
        json!({
            "action": "upload",
            "document_id": document.id,
            "document_type": document.document_type.as_str(),
            "file_name": redact_document_sensitive_text(&document.file_name),
            "linked_record_type": document.entity_type.as_str(),
            "linked_record_id": document.entity_id.map(|value| value.to_string()),
            "source": document.source.as_str(),
            "external_source_id": document.external_source_id.as_deref().map(redact_document_sensitive_text),
            "uploaded_by": user.email.as_str(),
            "uploaded_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, "upload", document.source.as_str(), "documents"),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents")
    .with_operation("document_uploaded")
    .with_record(Some("document"), Some(&document.id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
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
            "custody": document_custody_evidence(user, decision.action, "review_queue", "documents"),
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
    company_name: &str,
    user: &AuthUser,
    now: DateTime<Utc>,
) -> Result<DocumentDownloadResponse, &'static str> {
    document_download_response_with_visibility(record, company_name, user, now, None)
}

fn document_download_response_with_visibility(
    record: &DocumentRecord,
    company_name: &str,
    user: &AuthUser,
    now: DateTime<Utc>,
    visibility: Option<&DocumentVisibilityRecord>,
) -> Result<DocumentDownloadResponse, &'static str> {
    match document_download_block_reason(record) {
        Some(reason) => Err(reason),
        None => Ok(DocumentDownloadResponse {
            document_id: record.id,
            file_name: document_redacted_display_file_name(record),
            content_type: document_preview_content_type(&record.file_name),
            download_state: "ready",
            signed_url: document_signed_url(
                company_name,
                record.id,
                user,
                "download",
                &document_signed_url_object_key(company_name, record.id),
                now,
            ),
            redaction: document_redaction_summary(record, DocumentRedactionSurface::Download),
            watermark: document_watermark_summary(record, DocumentWatermarkRecipient::Internal),
            visibility: document_visibility_summary(
                visibility
                    .map(|visibility| visibility.visibility.as_str())
                    .unwrap_or("internal"),
            ),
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
    signed_url: &DocumentSignedUrl,
    watermark: &DocumentWatermarkSummary,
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
            "signed_url_action": signed_url.action,
            "signed_url_expires_at": signed_url.expires_at.to_rfc3339(),
            "watermark_code": watermark.code,
            "watermark_blocks_external_share": watermark.blocks_external_share,
            "custody": document_custody_evidence(user, "download", "documents", "operator_download"),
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

fn document_preview_audit_event(
    user: &AuthUser,
    company_name: &str,
    document: &DocumentRecord,
    preview: &DocumentPreviewResponse,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("preview"),
        "documents",
        json!({
            "action": "preview",
            "document_id": document.id,
            "document_type": document.document_type.as_str(),
            "file_name": redact_document_sensitive_text(&document.file_name),
            "preview_kind": preview.preview_kind,
            "available": preview.available,
            "unavailable_reason": preview.unavailable_reason,
            "signed_url_action": preview.signed_url.as_ref().map(|url| url.action.as_str()),
            "signed_url_expires_at": preview.signed_url.as_ref().map(|url| url.expires_at.to_rfc3339()),
            "redaction_policy": preview.redaction.policy,
            "watermark_code": preview.watermark.code,
            "watermark_blocks_external_share": preview.watermark.blocks_external_share,
            "previewed_by": user.email.as_str(),
            "previewed_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, "preview", "documents", "preview_panel"),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/preview")
    .with_operation("document_previewed")
    .with_record(Some("document"), Some(&document.id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_share_audit_event(
    user: &AuthUser,
    company_name: &str,
    document: &DocumentRecord,
    share: &DocumentShareResponse,
    note: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("share"),
        "documents",
        json!({
            "action": "external_share",
            "share_id": share.share_id,
            "document_id": document.id,
            "document_type": document.document_type.as_str(),
            "file_name": redact_document_sensitive_text(&document.file_name),
            "recipient_type": share.recipient_type,
            "recipient": redact_document_sensitive_text(&share.recipient),
            "channel": share.channel,
            "delivery_state": share.delivery_state,
            "sent_at": share.sent_at.to_rfc3339(),
            "actor": share.actor,
            "message_id": share.message_id,
            "note": note.map(redact_document_sensitive_text),
            "redaction_policy": share.redaction.policy,
            "watermark_code": share.watermark.code,
            "watermark_blocks_external_share": share.watermark.blocks_external_share,
            "custody": document_custody_evidence(user, "share", "documents", share.recipient_type.as_str()),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/share")
    .with_operation("document_external_shared")
    .with_record(Some("document"), Some(&document.id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_package_audit_event(
    user: &AuthUser,
    company_name: &str,
    package: &DocumentPackageResponse,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let document_ids = package
        .documents
        .iter()
        .map(|item| item.document_id.to_string())
        .collect::<Vec<_>>();
    SearchAuditEvent::new(
        Some(user.id),
        Some("package"),
        "documents",
        json!({
            "action": "package_created",
            "package_id": package.package_id,
            "package_name": redact_document_sensitive_text(&package.package_name),
            "package_type": package.package_type,
            "package_state": package.package_state,
            "document_count": package.document_count,
            "document_ids": document_ids,
            "reason": package.reason.as_deref().map(redact_document_sensitive_text),
            "created_by": package.created_by,
            "created_at": package.created_at.to_rfc3339(),
            "custody": document_custody_evidence(user, "package", "documents", package.package_type.as_str()),
        }),
        package.document_count,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/packages")
    .with_operation("document_package_created")
    .with_record(Some("document_package"), Some(&package.package_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_package_download_audit_event(
    user: &AuthUser,
    company_name: &str,
    download: &DocumentPackageDownloadResponse,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("package_download"),
        "documents",
        json!({
            "action": "package_download",
            "package_id": download.package_id,
            "download_state": download.download_state,
            "document_count": download.document_count,
            "downloaded_by": download.downloaded_by,
            "downloaded_at": download.downloaded_at.to_rfc3339(),
            "custody": document_custody_evidence(user, "package_download", "document_packages", "operator_download"),
        }),
        download.document_count.max(0) as usize,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/packages/:package_id/download")
    .with_operation("document_package_downloaded")
    .with_record(Some("document_package"), Some(&download.package_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_split_audit_event(
    user: &AuthUser,
    company_name: &str,
    split: &DocumentSplitResponse,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let derived_document_ids = split
        .derived_documents
        .iter()
        .map(|item| item.document.id.to_string())
        .collect::<Vec<_>>();
    SearchAuditEvent::new(
        Some(user.id),
        Some("split"),
        "documents",
        json!({
            "action": "split",
            "operation_id": split.operation_id,
            "source_document_id": split.source_document_id,
            "derived_document_ids": derived_document_ids,
            "derived_document_count": split.derived_documents.len(),
            "reason": redact_document_sensitive_text(&split.reason),
            "actor": user.email,
            "custody": document_custody_evidence(user, "split", "documents", "derived_documents"),
        }),
        split.derived_documents.len(),
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/split")
    .with_operation("document_split")
    .with_record(
        Some("document"),
        Some(&split.source_document_id.to_string()),
    )
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_merge_audit_event(
    user: &AuthUser,
    company_name: &str,
    merge: &DocumentMergeResponse,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let source_document_ids = merge
        .source_document_ids
        .iter()
        .map(Uuid::to_string)
        .collect::<Vec<_>>();
    SearchAuditEvent::new(
        Some(user.id),
        Some("merge"),
        "documents",
        json!({
            "action": "merge",
            "operation_id": merge.operation_id,
            "merged_document_id": merge.merged_document.id,
            "source_document_ids": source_document_ids,
            "source_document_count": merge.source_document_ids.len(),
            "reason": redact_document_sensitive_text(&merge.reason),
            "actor": user.email,
            "custody": document_custody_evidence(user, "merge", "documents", "merged_document"),
        }),
        merge.source_document_ids.len(),
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/merge")
    .with_operation("document_merged")
    .with_record(
        Some("document"),
        Some(&merge.merged_document.id.to_string()),
    )
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_photo_metadata_audit_event(
    user: &AuthUser,
    company_name: &str,
    metadata: &DocumentPhotoMetadataRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("photo_metadata"),
        "documents",
        json!({
            "action": "photo_metadata_updated",
            "document_id": metadata.document_id,
            "captured_at": metadata.captured_at.map(|value| value.to_rfc3339()),
            "location_latitude": metadata.location_latitude,
            "location_longitude": metadata.location_longitude,
            "source": metadata.source,
            "uploader": redact_document_sensitive_text(&metadata.uploader),
            "exif_policy": metadata.exif_policy,
            "exif_present": metadata.exif_present,
            "exif_preserved": metadata.exif_preserved,
            "updated_at": metadata.updated_at.to_rfc3339(),
            "custody": document_custody_evidence(user, "photo_metadata", "documents", "photo_inspector"),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/photo-metadata")
    .with_operation("document_photo_metadata_updated")
    .with_record(Some("document"), Some(&metadata.document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_photo_evidence_audit_event(
    user: &AuthUser,
    company_name: &str,
    evidence: &DocumentPhotoEvidenceRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("photo_evidence"),
        "documents",
        json!({
            "action": "photo_evidence_reviewed",
            "document_id": evidence.document_id,
            "evidence_type": evidence.evidence_type,
            "linked_record_type": evidence.linked_record_type,
            "linked_record_id": evidence.linked_record_id,
            "review_state": evidence.review_state,
            "note": evidence.note.as_deref().map(redact_document_sensitive_text),
            "updated_at": evidence.updated_at.to_rfc3339(),
            "custody": document_custody_evidence(user, "photo_evidence", "documents", evidence.evidence_type.as_str()),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/photo-evidence")
    .with_operation("document_photo_evidence_reviewed")
    .with_record(Some("document"), Some(&evidence.document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_quality_audit_event(
    user: &AuthUser,
    company_name: &str,
    quality: &DocumentQualityCheckRecord,
    route_to_review: bool,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("quality_check"),
        "documents",
        json!({
            "action": "quality_check",
            "document_id": quality.document_id,
            "unreadable_scan": quality.unreadable_scan,
            "missing_pages": quality.missing_pages,
            "wrong_document_type": quality.wrong_document_type,
            "blank_file": quality.blank_file,
            "low_confidence_ocr": quality.low_confidence_ocr,
            "ocr_confidence": quality.ocr_confidence,
            "quality_score": quality.quality_score,
            "quality_state": quality.quality_state,
            "review_state": quality.review_state,
            "failure_codes": quality.failure_codes,
            "failure_reason": quality.failure_reason.as_deref().map(redact_document_sensitive_text),
            "route_to_review": route_to_review,
            "checked_by": quality.checked_by_email,
            "checked_at": quality.checked_at.to_rfc3339(),
            "custody": document_custody_evidence(user, "quality_check", "documents", quality.quality_state.as_str()),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/quality")
    .with_operation("document_quality_checked")
    .with_record(Some("document"), Some(&quality.document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_review_assignment_audit_event(
    user: &AuthUser,
    company_name: &str,
    assignment: &DocumentReviewAssignmentRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("review_assignment"),
        "documents",
        json!({
            "action": "review_assignment",
            "document_id": assignment.document_id,
            "owner_user_id": assignment.owner_user_id.to_string(),
            "due_at": assignment.due_at.to_rfc3339(),
            "queue": assignment.queue,
            "priority": assignment.priority,
            "sla_state": assignment.sla_state,
            "escalated": assignment.escalated,
            "escalated_at": assignment.escalated_at.map(|value| value.to_rfc3339()),
            "escalated_queue": assignment.escalated_queue,
            "note": assignment.note.as_deref().map(redact_document_sensitive_text),
            "assigned_by": assignment.assigned_by_email,
            "assigned_at": assignment.assigned_at.to_rfc3339(),
            "custody": document_custody_evidence(user, "review_assignment", "documents", assignment.queue.as_str()),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/review-assignment")
    .with_operation("document_review_assignment_updated")
    .with_record(Some("document"), Some(&assignment.document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_visibility_audit_event(
    user: &AuthUser,
    company_name: &str,
    visibility: &DocumentVisibilityRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("visibility"),
        "documents",
        json!({
            "action": "visibility_updated",
            "document_id": visibility.document_id,
            "visibility": visibility.visibility,
            "customer_visible": visibility.customer_visible,
            "carrier_visible": visibility.carrier_visible,
            "driver_visible": visibility.driver_visible,
            "accounting_only": visibility.accounting_only,
            "compliance_only": visibility.compliance_only,
            "blocks_external_share": visibility.blocks_external_share,
            "reason": visibility.reason.as_deref().map(redact_document_sensitive_text),
            "updated_by": visibility.updated_by_email,
            "updated_at": visibility.updated_at.to_rfc3339(),
            "custody": document_custody_evidence(user, "visibility_update", "documents", visibility.visibility.as_str()),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/visibility")
    .with_operation("document_visibility_updated")
    .with_record(Some("document"), Some(&visibility.document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_request_audit_event(
    user: &AuthUser,
    company_name: &str,
    request: &DocumentRequestRecord,
    operation: &'static str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("document_request"),
        "documents",
        json!({
            "action": "document_request",
            "request_id": request.id,
            "recipient_type": request.recipient_type,
            "recipient": redact_document_sensitive_text(&request.recipient),
            "channel": request.channel,
            "linked_record_type": request.linked_record_type,
            "linked_record_id": request.linked_record_id,
            "requested_document_types": request.requested_document_types,
            "response_state": request.response_state,
            "message": request.message.as_deref().map(redact_document_sensitive_text),
            "requested_by": request.requested_by_email,
            "requested_at": request.requested_at.to_rfc3339(),
            "custody": document_custody_evidence(user, "document_request", "documents", request.recipient_type.as_str()),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/requests")
    .with_operation(operation)
    .with_record(Some("document_request"), Some(&request.id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_request_link_audit_event(
    user: &AuthUser,
    company_name: &str,
    request: &DocumentRequestRecord,
    linked_document_ids: &[Uuid],
    note: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("document_request_link"),
        "documents",
        json!({
            "action": "document_request_documents_linked",
            "request_id": request.id,
            "linked_document_ids": linked_document_ids,
            "linked_count": linked_document_ids.len(),
            "response_state": request.response_state,
            "note": note.map(redact_document_sensitive_text),
            "linked_by": user.email,
            "linked_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, "document_request_link", "documents", request.response_state.as_str()),
        }),
        linked_document_ids.len(),
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/requests/:request_id/documents")
    .with_operation("document_request_documents_linked")
    .with_record(Some("document_request"), Some(&request.id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_request_reminder_audit_event(
    user: &AuthUser,
    company_name: &str,
    reminder: &DocumentRequestReminderRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("document_request_reminder"),
        "documents",
        json!({
            "action": "document_request_reminder_sent",
            "request_id": reminder.request_id,
            "reminder_id": reminder.id,
            "recipient_type": reminder.recipient_type,
            "recipient": reminder.recipient,
            "channel": reminder.channel,
            "document_types": reminder.document_types,
            "delivery_state": reminder.delivery_state,
            "reminder_count": reminder.reminder_count,
            "rate_limited_until": reminder.rate_limited_until.map(|value| value.to_rfc3339()),
            "note": reminder.note.as_deref().map(redact_document_sensitive_text),
            "sent_by": reminder.sent_by_email,
            "sent_at": reminder.sent_at.to_rfc3339(),
            "custody": document_custody_evidence(user, "document_request_reminder", "documents", reminder.delivery_state.as_str()),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/requests/:request_id/reminders")
    .with_operation("document_request_reminder_sent")
    .with_record(Some("document_request"), Some(&reminder.request_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_matching_confidence_audit_event(
    user: &AuthUser,
    company_name: &str,
    matching: &DocumentMatchingConfidenceRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("document_matching_confidence"),
        "documents",
        json!({
            "action": "document_matching_confidence_updated",
            "document_id": matching.document_id,
            "threshold": matching.threshold,
            "match_state": matching.match_state,
            "review_state": matching.review_state,
            "top_confidence": matching.top_confidence,
            "matched_record_type": matching.matched_record_type,
            "matched_record_id": matching.matched_record_id,
            "match_reason": matching.match_reason.as_deref().map(redact_document_sensitive_text),
            "review_required": matching.review_required,
            "candidate_count": matching.candidates.as_array().map(|values| values.len()).unwrap_or(0),
            "note": matching.note.as_deref().map(redact_document_sensitive_text),
            "updated_by": matching.updated_by_email,
            "updated_at": matching.updated_at.to_rfc3339(),
            "custody": document_custody_evidence(user, "matching_confidence", "documents", matching.match_state.as_str()),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/matching-confidence")
    .with_operation("document_matching_confidence_updated")
    .with_record(Some("document"), Some(&matching.document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_matching_conflict_resolution_audit_event(
    user: &AuthUser,
    company_name: &str,
    resolution: &DocumentMatchingConflictResolutionRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("document_matching_conflict"),
        "documents",
        json!({
            "action": "document_matching_conflict_resolved",
            "document_id": resolution.document_id,
            "selected_record_type": resolution.selected_record_type,
            "selected_record_id": resolution.selected_record_id,
            "reason": redact_document_sensitive_text(&resolution.reason),
            "candidate_count": resolution.candidates.as_array().map(|values| values.len()).unwrap_or(0),
            "conflict_state": resolution.conflict_state,
            "resolved_by": resolution.resolved_by_email,
            "resolved_at": resolution.resolved_at.to_rfc3339(),
            "custody": document_custody_evidence(user, "matching_conflict_resolution", "documents", resolution.selected_record_type.as_str()),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/matching-conflicts/resolve")
    .with_operation("document_matching_conflict_resolved")
    .with_record(Some("document"), Some(&resolution.document_id.to_string()))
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
            "custody": document_custody_evidence(user, action, "documents", linked_record_type),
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
            "custody": document_custody_evidence(user, "version_created", source, "documents"),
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

fn document_correction_audit_event(
    user: &AuthUser,
    company_name: &str,
    correction: &DocumentCorrectionRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("document_correction"),
        "documents",
        json!({
            "action": "document_correction_recorded",
            "original_document_id": correction.original_document_id,
            "original_status": correction.original_status,
            "corrected_version_id": correction.corrected_version_id,
            "correction_request_id": correction.correction_request_id,
            "reason": redact_document_sensitive_text(&correction.reason),
            "supplied_by": redact_document_sensitive_text(&correction.supplied_by),
            "original_preserved": correction.original_preserved,
            "correction_state": correction.correction_state,
            "recorded_by": correction.recorded_by_email,
            "recorded_at": correction.recorded_at.to_rfc3339(),
            "custody": document_custody_evidence(user, "document_correction", "documents", correction.correction_state.as_str()),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/corrections")
    .with_operation("document_correction_recorded")
    .with_record(
        Some("document"),
        Some(&correction.original_document_id.to_string()),
    )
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
            "custody": document_custody_evidence(user, "mark_duplicate", "documents", "duplicate_review"),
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

fn document_email_ingestion_audit_event(
    user: &AuthUser,
    company_name: &str,
    ingestion_id: Uuid,
    ingestion: &NormalizedDocumentEmailIngestion,
    auto_linked_count: usize,
    needs_review_count: usize,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("email_ingest"),
        "documents",
        json!({
            "action": "email_ingested",
            "message_id": ingestion.message_id,
            "sender": redact_document_sensitive_text(&ingestion.sender),
            "subject": ingestion.subject.as_deref().map(redact_document_sensitive_text),
            "received_at": ingestion.received_at.to_rfc3339(),
            "attachment_count": ingestion.attachments.len(),
            "auto_linked_count": auto_linked_count,
            "needs_review_count": needs_review_count,
            "threshold": ingestion.match_confidence_threshold,
            "ingested_by": user.email,
            "ingested_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, "email_ingest", "email", "documents"),
        }),
        ingestion.attachments.len(),
        needs_review_count as u128,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/email/ingest")
    .with_operation("document_email_ingested")
    .with_record(
        Some("document_email_ingestion"),
        Some(&ingestion_id.to_string()),
    )
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_stloads_sync_audit_event(
    user: &AuthUser,
    company_name: &str,
    sync_id: Uuid,
    sync: &NormalizedDocumentStloadsSync,
    imported_count: usize,
    duplicate_count: usize,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("stloads_sync"),
        "documents",
        json!({
            "action": "stloads_documents_synced",
            "stloads_load_id": sync.stloads_load_id,
            "load_id": sync.load_id,
            "synced_at": sync.synced_at.to_rfc3339(),
            "document_count": sync.documents.len(),
            "imported_count": imported_count,
            "duplicate_count": duplicate_count,
            "synced_by": user.email,
            "recorded_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, "stloads_sync", "stloads", "documents"),
        }),
        sync.documents.len(),
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/stloads/sync")
    .with_operation("document_stloads_synced")
    .with_record(Some("document_stloads_sync"), Some(&sync_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_billing_handoff_audit_event(
    user: &AuthUser,
    company_name: &str,
    handoff_id: Uuid,
    handoff: &NormalizedDocumentBillingHandoff,
    documents: &[DocumentRecord],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("billing_handoff"),
        "documents",
        json!({
            "action": "billing_handoff",
            "load_id": handoff.load_id,
            "invoice_id": handoff.invoice_id,
            "document_ids": documents.iter().map(|document| document.id).collect::<Vec<_>>(),
            "document_types": documents.iter().map(|document| document.document_type.as_str()).collect::<Vec<_>>(),
            "required_document_types": &handoff.required_document_types,
            "reason": handoff.reason.as_deref(),
            "handed_off_by": user.email,
            "handed_off_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, "billing_handoff", "documents", "billing"),
        }),
        documents.len(),
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/billing/handoff")
    .with_operation("document_billing_handoff")
    .with_record(Some("document_billing_handoff"), Some(&handoff_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_compliance_handoff_audit_event(
    user: &AuthUser,
    company_name: &str,
    handoff_id: Uuid,
    handoff: &NormalizedDocumentComplianceHandoff,
    items: &[DocumentComplianceHandoffItem],
    missing_required_types: &[String],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("compliance_handoff"),
        "documents",
        json!({
            "action": "compliance_handoff",
            "entity_type": handoff.entity_type,
            "entity_id": handoff.entity_id,
            "document_ids": items.iter().map(|item| item.document.id).collect::<Vec<_>>(),
            "document_types": items.iter().map(|item| item.document.document_type.as_str()).collect::<Vec<_>>(),
            "compliance_states": items.iter().map(|item| item.compliance_state.as_str()).collect::<Vec<_>>(),
            "required_document_types": &handoff.required_document_types,
            "missing_required_types": missing_required_types,
            "reason": handoff.reason.as_deref(),
            "handed_off_by": user.email,
            "handed_off_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, "compliance_handoff", "documents", "compliance"),
        }),
        items.len(),
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/compliance/handoff")
    .with_operation("document_compliance_handoff")
    .with_record(
        Some("document_compliance_handoff"),
        Some(&handoff_id.to_string()),
    )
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
            "custody": document_custody_evidence(user, "text_extraction", "documents", extraction_source),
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

fn document_expiration_audit_event(
    user: &AuthUser,
    company_name: &str,
    document_id: Uuid,
    expiration: &DocumentExpirationRecord,
    task_created: bool,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("expiration_update"),
        "documents",
        json!({
            "action": "expiration_update",
            "expiration_date": expiration.expiration_date.map(|value| value.to_string()),
            "expiration_status": expiration.expiration_status,
            "alert_days_before": expiration.alert_days_before,
            "task_required": expiration.task_required,
            "task_created": task_created,
            "task_created_id": expiration.task_created_id.map(|value| value.to_string()),
            "failure_reason": expiration.failure_reason.as_deref().map(redact_document_sensitive_text),
            "updated_by": user.email,
            "updated_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, "expiration_update", "documents", "expiration_policy"),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/expiration")
    .with_operation("document_expiration_updated")
    .with_record(Some("document"), Some(&document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_retention_audit_event(
    user: &AuthUser,
    company_name: &str,
    document_id: Uuid,
    retention: &DocumentRetentionRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("retention_update"),
        "documents",
        json!({
            "action": "retention_update",
            "retention_class": retention.retention_class.as_str(),
            "retention_until": retention.retention_until.to_string(),
            "legal_hold": retention.legal_hold,
            "purge_allowed": retention.purge_allowed,
            "purge_block_reason": retention.purge_block_reason.as_deref(),
            "policy_reason": retention.policy_reason.as_deref().map(redact_document_sensitive_text),
            "updated_by": user.email.as_str(),
            "updated_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, "retention_update", "documents", "retention_policy"),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/retention")
    .with_operation("document_retention_updated")
    .with_record(Some("document"), Some(&document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_legal_hold_audit_event(
    user: &AuthUser,
    company_name: &str,
    document: &DocumentRecord,
    legal_hold: &DocumentLegalHoldRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let operation = if legal_hold.legal_hold {
        "document_legal_hold_placed"
    } else {
        "document_legal_hold_released"
    };
    SearchAuditEvent::new(
        Some(user.id),
        Some(operation),
        "documents",
        json!({
            "action": operation,
            "document_type": document.document_type.as_str(),
            "file_name": redact_document_sensitive_text(&document.file_name),
            "legal_hold": legal_hold.legal_hold,
            "hold_type": legal_hold.hold_type.as_str(),
            "reason": legal_hold.reason.as_deref().map(redact_document_sensitive_text),
            "release_reason": legal_hold.release_reason.as_deref().map(redact_document_sensitive_text),
            "updated_by": user.email.as_str(),
            "updated_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, operation, "documents", "legal_hold"),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/legal-hold")
    .with_operation(operation)
    .with_record(Some("document"), Some(&document.id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_purge_audit_event(
    user: &AuthUser,
    company_name: &str,
    document: &DocumentRecord,
    purge: &DocumentPurgeRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some("document_purged"),
        "documents",
        json!({
            "action": "document_purged",
            "document_type": document.document_type.as_str(),
            "file_name": redact_document_sensitive_text(&document.file_name),
            "purge_state": purge.purge_state.as_str(),
            "block_reason": purge.block_reason.as_deref(),
            "retention_class": purge.retention_class.as_str(),
            "retention_until": purge.retention_until.to_string(),
            "legal_hold": purge.legal_hold,
            "reason": redact_document_sensitive_text(&purge.reason),
            "purged_by": purge.purged_by_email.as_str(),
            "purged_at": purge.purged_at.to_rfc3339(),
            "custody": document_custody_evidence(user, "document_purged", "documents", "purge"),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/:id/purge")
    .with_operation("document_purged")
    .with_record(Some("document"), Some(&document.id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

#[allow(clippy::too_many_arguments)]
fn document_note_audit_event(
    user: &AuthUser,
    company_name: &str,
    document_id: Uuid,
    note_id: Uuid,
    operation: &'static str,
    visibility: &str,
    external_visible: bool,
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let action = match operation {
        "document_note_deleted" => "note_deleted",
        "document_note_updated" => "note_updated",
        _ => "note_created",
    };
    SearchAuditEvent::new(
        Some(user.id),
        Some(action),
        "documents",
        json!({
            "action": action,
            "note_id": note_id,
            "visibility": visibility,
            "external_visible": external_visible,
            "reason": reason.map(redact_document_sensitive_text),
            "actor": user.email.as_str(),
            "acted_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, action, "documents", "review_notes"),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route(match operation {
        "document_note_updated" | "document_note_deleted" => "/api/documents/:id/notes/:note_id",
        _ => "/api/documents/:id/notes",
    })
    .with_operation(operation)
    .with_record(Some("document"), Some(&document_id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_bulk_audit_event(
    user: &AuthUser,
    company_name: &str,
    bulk: &NormalizedDocumentBulkAction,
    results: &[DocumentBulkActionResult],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let successful_document_ids = results
        .iter()
        .filter(|result| result.success)
        .map(|result| result.document_id)
        .collect::<Vec<_>>();
    let failed_document_ids = results
        .iter()
        .filter(|result| !result.success)
        .map(|result| result.document_id)
        .collect::<Vec<_>>();
    SearchAuditEvent::new(
        Some(user.id),
        Some(bulk.action_token),
        "documents",
        json!({
            "action": bulk.action_token,
            "document_ids": &bulk.document_ids,
            "successful_document_ids": successful_document_ids,
            "failed_document_ids": failed_document_ids,
            "success_count": results.iter().filter(|result| result.success).count(),
            "failure_count": results.iter().filter(|result| !result.success).count(),
            "reason": bulk.reason.as_deref().map(redact_document_sensitive_text),
            "owner_user_id": bulk.owner_user_id.map(|value| value.to_string()),
            "actor": user.email.as_str(),
            "acted_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, bulk.action_token, "documents", "bulk_action"),
        }),
        results.len(),
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/bulk")
    .with_operation("document_bulk_action")
    .with_record(Some("document_bulk_action"), Some(bulk.action_token))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_export_audit_event(
    user: &AuthUser,
    company_name: &str,
    export: &NormalizedDocumentExport,
    documents: &[DocumentExportItem],
    failure_reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let document_ids = documents
        .iter()
        .map(|document| document.document_id)
        .collect::<Vec<_>>();
    let operation = if failure_reason.is_some() {
        "document_export_denied"
    } else {
        "document_exported"
    };
    SearchAuditEvent::new(
        Some(user.id),
        Some("document_export"),
        "documents",
        json!({
            "action": "document_export",
            "format": export.format.as_str(),
            "recipient_type": export.recipient_type.as_str(),
            "requested_document_ids": &export.document_ids,
            "document_ids": document_ids,
            "document_count": documents.len(),
            "metadata_included": true,
            "failure_reason": failure_reason,
            "reason": redact_document_sensitive_text(&export.reason),
            "actor": user.email.as_str(),
            "exported_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, operation, "documents", "export"),
        }),
        documents.len(),
        0,
    )
    .for_company(Some(company_name))
    .with_route("/api/documents/export")
    .with_operation(operation)
    .with_record(Some("document_export"), Some(&export.format))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn document_lifecycle_audit_event(
    user: &AuthUser,
    company_name: &str,
    previous: &DocumentRecord,
    document: &DocumentRecord,
    lifecycle: &NormalizedDocumentLifecycleAction,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        Some(lifecycle.action),
        "documents",
        json!({
            "action": lifecycle.action,
            "previous_status": previous.status.as_str(),
            "status": document.status.as_str(),
            "document_type": document.document_type.as_str(),
            "file_name": redact_document_sensitive_text(&document.file_name),
            "reason": redact_document_sensitive_text(&lifecycle.reason),
            "acted_by": user.email.as_str(),
            "acted_at": Utc::now().to_rfc3339(),
            "custody": document_custody_evidence(user, lifecycle.action, previous.status.as_str(), document.status.as_str()),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route(match lifecycle.action {
        "archive" => "/api/documents/:id/archive",
        "delete" => "/api/documents/:id/delete",
        "restore" => "/api/documents/:id/restore",
        _ => "/api/documents/:id",
    })
    .with_operation(lifecycle.operation)
    .with_record(Some("document"), Some(&document.id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

async fn create_document_expiration_task(
    db: &PgPool,
    company_name: &str,
    document: &DocumentRecord,
    expiration: &DocumentExpirationRecord,
    user: &AuthUser,
) -> Result<Uuid, sqlx::Error> {
    let task_id = Uuid::new_v4();
    let title = document_expiration_task_title(document, expiration);
    let source_record_ref = format!("document:{}", document.id);
    let due_at = expiration
        .expiration_date
        .map(document_expiration_task_due_at);

    sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into tasks (
            id, entity_type, entity_id, title, status, due_at, company_name,
            source_record_ref, priority, source, task_type, created_by_user_id
        )
        values (
            $1, 'document', $2, $3, 'open', $4, $5,
            $6, $7, 'documents', 'document_expiration', $8
        )
        returning id
        "#,
    )
    .bind(task_id)
    .bind(document.id)
    .bind(title)
    .bind(due_at)
    .bind(company_name)
    .bind(source_record_ref)
    .bind(document_expiration_task_priority(
        &expiration.expiration_status,
    ))
    .bind(user.id)
    .fetch_one(db)
    .await
}

fn document_expiration_task_title(
    document: &DocumentRecord,
    expiration: &DocumentExpirationRecord,
) -> String {
    let date = expiration
        .expiration_date
        .map(|value| value.to_string())
        .unwrap_or_else(|| "missing date".to_string());
    format!(
        "Review {} document expiration: {} ({})",
        document_type_label(&document.document_type),
        redact_document_sensitive_text(&document.file_name),
        date
    )
    .chars()
    .take(200)
    .collect()
}

fn document_expiration_task_due_at(expiration_date: NaiveDate) -> DateTime<Utc> {
    let due_date = expiration_date
        .checked_sub_signed(Duration::days(7))
        .unwrap_or(expiration_date);
    DateTime::from_naive_utc_and_offset(due_date.and_hms_opt(14, 0, 0).unwrap(), Utc)
}

fn document_expiration_task_priority(status: &str) -> &'static str {
    match status {
        "expired" => "high",
        "expiring" | "missing" => "normal",
        _ => "low",
    }
}

fn document_expiration_should_create_task(expiration: &DocumentExpirationRecord) -> bool {
    expiration.task_required
        && expiration.task_created_id.is_none()
        && matches!(
            expiration.expiration_status.as_str(),
            "missing" | "expiring" | "expired"
        )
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

fn document_watermark_summary(
    record: &DocumentRecord,
    recipient: DocumentWatermarkRecipient,
) -> DocumentWatermarkSummary {
    let status = normalize_document_token(&record.status);
    let (code, label, blocks_external_share) = match status.as_str() {
        "legal_hold" | "legalhold" | "hold" => ("legal_hold", "LEGAL HOLD", true),
        "void" | "voided" | "cancelled" | "canceled" => ("void", "VOID", true),
        "archived" => ("archived", "ARCHIVED", false),
        "duplicate" | "duplicated" => ("duplicate", "DUPLICATE", false),
        _ => match recipient {
            DocumentWatermarkRecipient::Internal => ("internal", "INTERNAL", true),
            DocumentWatermarkRecipient::Customer => ("customer_copy", "CUSTOMER COPY", false),
        },
    };

    DocumentWatermarkSummary {
        applied: true,
        code,
        label,
        blocks_external_share,
    }
}

fn document_watermark_allows_external_share(
    record: &DocumentRecord,
    recipient: DocumentWatermarkRecipient,
) -> bool {
    !document_watermark_summary(record, recipient).blocks_external_share
}

fn document_share_response(
    record: &DocumentRecord,
    share: &NormalizedDocumentShare,
    user: &AuthUser,
    share_id: Uuid,
    now: DateTime<Utc>,
) -> Result<DocumentShareResponse, &'static str> {
    document_share_response_with_visibility(record, share, user, share_id, now, None)
}

fn document_share_response_with_visibility(
    record: &DocumentRecord,
    share: &NormalizedDocumentShare,
    user: &AuthUser,
    share_id: Uuid,
    now: DateTime<Utc>,
    visibility: Option<&DocumentVisibilityRecord>,
) -> Result<DocumentShareResponse, &'static str> {
    if !document_scan_allows_external_action(&record.virus_scan_status) {
        return Err("document_share_scan_not_clean");
    }

    let watermark = document_watermark_summary(record, DocumentWatermarkRecipient::Customer);
    if watermark.blocks_external_share {
        return Err("document_share_watermark_blocked");
    }
    let visibility_summary = document_visibility_summary(
        visibility
            .map(|visibility| visibility.visibility.as_str())
            .unwrap_or("customer_visible"),
    );
    if visibility.is_some()
        && !document_visibility_allows_recipient(&visibility_summary, &share.recipient_type)
    {
        return Err("document_visibility_recipient_blocked");
    }

    Ok(DocumentShareResponse {
        share_id,
        document_id: record.id,
        recipient_type: share.recipient_type.clone(),
        recipient: share.recipient.clone(),
        channel: share.channel.clone(),
        delivery_state: "sent".to_string(),
        sent_at: now,
        actor: user.email.clone(),
        message_id: share
            .message_id
            .clone()
            .unwrap_or_else(|| format!("document-share-{share_id}")),
        redaction: document_redaction_summary(record, DocumentRedactionSurface::ExternalShare),
        watermark,
        visibility: visibility_summary,
    })
}

fn document_request_response(
    request_id: Uuid,
    request: &NormalizedDocumentRequestCreate,
    user: &AuthUser,
    now: DateTime<Utc>,
) -> DocumentRequestResponse {
    DocumentRequestResponse {
        request: DocumentRequestRecord {
            id: request_id,
            recipient_type: request.recipient_type.clone(),
            recipient: request.recipient.clone(),
            channel: request.channel.clone(),
            linked_record_type: request.linked_record_type.clone(),
            linked_record_id: request.linked_record_id,
            requested_document_types: request.requested_document_types.clone(),
            message: request.message.clone(),
            response_state: request.response_state.clone(),
            requested_by_email: user.email.clone(),
            requested_at: now,
            responded_at: None,
            updated_at: now,
        },
        linked_document_ids: Vec::new(),
    }
}

fn document_request_link_response(
    request: &DocumentRequestRecord,
    link: &NormalizedDocumentRequestLink,
    _user: &AuthUser,
    now: DateTime<Utc>,
) -> DocumentRequestResponse {
    let mut request = request.clone();
    request.response_state = link.response_state.clone();
    request.responded_at = Some(now);
    request.updated_at = now;
    DocumentRequestResponse {
        request,
        linked_document_ids: link.document_ids.clone(),
    }
}

fn document_request_reminder_response(
    reminder_id: Uuid,
    request: &DocumentRequestRecord,
    reminder: &NormalizedDocumentRequestReminder,
    user: &AuthUser,
    now: DateTime<Utc>,
) -> DocumentRequestReminderResponse {
    DocumentRequestReminderResponse {
        request: request.clone(),
        reminder: DocumentRequestReminderRecord {
            id: reminder_id,
            request_id: request.id,
            recipient_type: request.recipient_type.clone(),
            recipient: redact_document_sensitive_text(&request.recipient),
            channel: reminder.channel.clone(),
            document_types: reminder.document_types.clone(),
            delivery_state: reminder.delivery_state.clone(),
            reminder_count: reminder.reminder_count,
            rate_limited_until: reminder.rate_limited_until,
            note: reminder.note.clone(),
            sent_by_email: user.email.clone(),
            sent_at: now,
        },
    }
}

fn document_matching_confidence_response(
    document_id: Uuid,
    matching: &NormalizedDocumentMatchingConfidence,
    user: &AuthUser,
    now: DateTime<Utc>,
) -> DocumentMatchingConfidenceResponse {
    let selected_match = matching.selected_match.as_ref();
    let candidates = matching
        .candidates
        .iter()
        .map(|candidate| {
            json!({
                "linked_record_type": candidate.linked_record_type,
                "linked_record_id": candidate.linked_record_id,
                "confidence": candidate.confidence,
                "reason": candidate.reason.as_deref().map(redact_document_sensitive_text),
            })
        })
        .collect::<Vec<_>>();
    DocumentMatchingConfidenceResponse {
        matching: DocumentMatchingConfidenceRecord {
            document_id,
            threshold: matching.threshold,
            match_state: matching.match_state.clone(),
            review_state: matching.review_state.clone(),
            top_confidence: matching.top_confidence,
            matched_record_type: selected_match
                .map(|candidate| candidate.linked_record_type.clone()),
            matched_record_id: selected_match.map(|candidate| candidate.linked_record_id),
            match_reason: selected_match.and_then(|candidate| candidate.reason.clone()),
            candidates: json!(candidates),
            review_required: matching.review_state == "needs_review",
            note: matching.note.clone(),
            updated_by_email: user.email.clone(),
            updated_at: now,
        },
    }
}

fn document_matching_conflict_resolution_response(
    document_id: Uuid,
    resolution: &NormalizedDocumentMatchingConflictResolution,
    user: &AuthUser,
    now: DateTime<Utc>,
) -> DocumentMatchingConflictResolutionResponse {
    let candidates = resolution
        .candidates
        .iter()
        .map(|candidate| {
            json!({
                "linked_record_type": candidate.linked_record_type,
                "linked_record_id": candidate.linked_record_id,
                "confidence": candidate.confidence,
                "reason": candidate.reason.as_deref().map(redact_document_sensitive_text),
            })
        })
        .collect::<Vec<_>>();
    DocumentMatchingConflictResolutionResponse {
        resolution: DocumentMatchingConflictResolutionRecord {
            document_id,
            selected_record_type: resolution.selected_record_type.clone(),
            selected_record_id: resolution.selected_record_id,
            reason: resolution.reason.clone(),
            candidates: json!(candidates),
            conflict_state: resolution.conflict_state.clone(),
            resolved_by_email: user.email.clone(),
            resolved_at: now,
        },
    }
}

fn document_correction_response(
    original_document_id: Uuid,
    correction: &NormalizedDocumentCorrection,
    user: &AuthUser,
    now: DateTime<Utc>,
) -> DocumentCorrectionResponse {
    DocumentCorrectionResponse {
        correction: DocumentCorrectionRecord {
            original_document_id,
            original_status: correction.original_status.clone(),
            corrected_version_id: correction.corrected_version_id,
            correction_request_id: correction.correction_request_id,
            reason: correction.reason.clone(),
            supplied_by: correction.supplied_by.clone(),
            original_preserved: true,
            correction_state: "corrected".to_string(),
            recorded_by_email: user.email.clone(),
            recorded_at: now,
        },
    }
}

fn document_package_response(
    package: &NormalizedDocumentPackage,
    documents: &[DocumentRecord],
    user: &AuthUser,
    package_id: Uuid,
    now: DateTime<Utc>,
) -> Result<DocumentPackageResponse, &'static str> {
    if documents.len() != package.document_ids.len() {
        return Err("document_package_document_not_found");
    }

    let mut items = Vec::with_capacity(documents.len());
    for (index, document) in documents.iter().enumerate() {
        if !document_scan_allows_external_action(&document.virus_scan_status) {
            return Err("document_package_scan_not_clean");
        }
        items.push(DocumentPackageItemResponse {
            package_order: (index + 1) as i32,
            document_id: document.id,
            file_name: document_redacted_display_file_name(document),
            document_type: document.document_type.clone(),
            status: document.status.clone(),
            redaction: document_redaction_summary(document, DocumentRedactionSurface::Download),
            watermark: document_watermark_summary(document, DocumentWatermarkRecipient::Internal),
        });
    }

    Ok(DocumentPackageResponse {
        package_id,
        package_name: package.package_name.clone(),
        package_type: package.package_type.clone(),
        package_state: "ready",
        document_count: items.len(),
        created_at: now,
        created_by: user.email.clone(),
        reason: package.reason.clone(),
        documents: items,
    })
}

fn document_package_download_response(
    package_id: Uuid,
    document_count: i64,
    user: &AuthUser,
    now: DateTime<Utc>,
) -> DocumentPackageDownloadResponse {
    DocumentPackageDownloadResponse {
        package_id,
        download_state: "ready",
        document_count,
        downloaded_at: now,
        downloaded_by: user.email.clone(),
    }
}

fn document_split_response(
    source: &DocumentRecord,
    split: &NormalizedDocumentSplit,
    operation_id: Uuid,
    now: DateTime<Utc>,
) -> Result<DocumentSplitResponse, &'static str> {
    if document_preview_content_type(&source.file_name) != "application/pdf" {
        return Err("document_split_pdf_required");
    }
    if !document_scan_allows_external_action(&source.virus_scan_status) {
        return Err("document_split_scan_not_clean");
    }

    let mut derived_documents = Vec::with_capacity(split.parts.len());
    for (index, part) in split.parts.iter().enumerate() {
        let document = DocumentRecord {
            id: Uuid::from_u128(operation_id.as_u128().saturating_add(index as u128 + 1)),
            entity_type: source.entity_type.clone(),
            entity_id: source.entity_id,
            file_name: part.file_name.clone(),
            document_type: part.document_type.clone(),
            status: "uploaded".to_string(),
            virus_scan_status: "pending".to_string(),
            source: "split".to_string(),
            external_source_id: Some(source.id.to_string()),
            received_at: now,
            created_at: now,
            updated_at: now,
        };
        derived_documents.push(DocumentSplitPartResponse {
            document,
            source_document_id: source.id,
            page_start: part.page_start,
            page_end: part.page_end,
            package_order: (index + 1) as i32,
        });
    }

    Ok(DocumentSplitResponse {
        operation_id,
        source_document_id: source.id,
        action: "split",
        reason: split.reason.clone(),
        derived_documents,
    })
}

fn document_merge_response(
    documents: &[DocumentRecord],
    merge: &NormalizedDocumentMerge,
    operation_id: Uuid,
    now: DateTime<Utc>,
) -> Result<DocumentMergeResponse, &'static str> {
    if documents.len() != merge.document_ids.len() {
        return Err("document_merge_document_not_found");
    }
    for document in documents {
        if !document_scan_allows_external_action(&document.virus_scan_status) {
            return Err("document_merge_scan_not_clean");
        }
    }
    let first = documents
        .first()
        .ok_or("document_merge_document_count_invalid")?;
    let source_document_ids = documents
        .iter()
        .map(|document| document.id)
        .collect::<Vec<_>>();
    let merged_document = DocumentRecord {
        id: operation_id,
        entity_type: first.entity_type.clone(),
        entity_id: first.entity_id,
        file_name: merge.file_name.clone(),
        document_type: merge.document_type.clone(),
        status: "uploaded".to_string(),
        virus_scan_status: "pending".to_string(),
        source: "merge".to_string(),
        external_source_id: Some(
            source_document_ids
                .iter()
                .map(Uuid::to_string)
                .collect::<Vec<_>>()
                .join(","),
        ),
        received_at: now,
        created_at: now,
        updated_at: now,
    };

    Ok(DocumentMergeResponse {
        operation_id,
        action: "merge",
        merged_document,
        source_document_ids,
        reason: merge.reason.clone(),
    })
}

fn document_photo_metadata_response(
    document: &DocumentRecord,
    metadata: &NormalizedDocumentPhotoMetadata,
    now: DateTime<Utc>,
) -> Result<DocumentPhotoMetadataResponse, &'static str> {
    if !document_is_photo_or_image(document) {
        return Err("document_photo_metadata_photo_required");
    }
    let exif_preserved = metadata.exif_present && metadata.exif_policy == "preserve";
    Ok(DocumentPhotoMetadataResponse {
        metadata: DocumentPhotoMetadataRecord {
            document_id: document.id,
            captured_at: metadata.captured_at,
            location_latitude: metadata.location_latitude,
            location_longitude: metadata.location_longitude,
            source: metadata.source.clone(),
            uploader: metadata.uploader.clone(),
            exif_policy: metadata.exif_policy.clone(),
            exif_present: metadata.exif_present,
            exif_preserved,
            updated_at: now,
        },
    })
}

fn document_photo_evidence_response(
    document: &DocumentRecord,
    evidence: &NormalizedDocumentPhotoEvidence,
    now: DateTime<Utc>,
) -> Result<DocumentPhotoEvidenceResponse, &'static str> {
    if !document_is_photo_or_image(document) {
        return Err("document_photo_evidence_photo_required");
    }
    Ok(DocumentPhotoEvidenceResponse {
        evidence: DocumentPhotoEvidenceRecord {
            document_id: document.id,
            evidence_type: evidence.evidence_type.clone(),
            linked_record_type: evidence.linked_record_type.clone(),
            linked_record_id: evidence.linked_record_id,
            review_state: evidence.review_state.clone(),
            note: evidence.note.clone(),
            updated_at: now,
        },
    })
}

fn document_quality_response(
    document: &DocumentRecord,
    quality: &NormalizedDocumentQualityCheck,
    user: &AuthUser,
    now: DateTime<Utc>,
) -> DocumentQualityCheckResponse {
    let route_to_review = quality.review_state == "needs_review";
    DocumentQualityCheckResponse {
        quality: DocumentQualityCheckRecord {
            document_id: document.id,
            unreadable_scan: quality.unreadable_scan,
            missing_pages: quality.missing_pages,
            wrong_document_type: quality.wrong_document_type,
            blank_file: quality.blank_file,
            low_confidence_ocr: quality.low_confidence_ocr,
            ocr_confidence: quality.ocr_confidence,
            quality_score: quality.quality_score,
            quality_state: quality.quality_state.clone(),
            review_state: quality.review_state.clone(),
            failure_codes: quality.failure_codes.clone(),
            failure_reason: quality.failure_reason.clone(),
            checked_by_email: user.email.clone(),
            checked_at: now,
            updated_at: now,
        },
        route_to_review,
    }
}

fn document_review_assignment_response(
    document: &DocumentRecord,
    assignment: &NormalizedDocumentReviewAssignment,
    user: &AuthUser,
    now: DateTime<Utc>,
) -> DocumentReviewAssignmentResponse {
    DocumentReviewAssignmentResponse {
        assignment: DocumentReviewAssignmentRecord {
            document_id: document.id,
            owner_user_id: assignment.owner_user_id,
            due_at: assignment.due_at,
            queue: assignment.queue.clone(),
            priority: assignment.priority.clone(),
            sla_state: assignment.sla_state.clone(),
            escalated: assignment.escalated,
            escalated_at: assignment.escalated_at,
            escalated_queue: assignment.escalated_queue.clone(),
            note: assignment.note.clone(),
            assigned_by_email: user.email.clone(),
            assigned_at: now,
            updated_at: now,
        },
    }
}

fn document_visibility_response(
    document: &DocumentRecord,
    visibility: &NormalizedDocumentVisibility,
    user: &AuthUser,
    now: DateTime<Utc>,
) -> DocumentVisibilityResponse {
    let summary = document_visibility_summary(&visibility.visibility);
    DocumentVisibilityResponse {
        visibility: DocumentVisibilityRecord {
            document_id: document.id,
            visibility: summary.visibility.clone(),
            customer_visible: summary.customer_visible,
            carrier_visible: summary.carrier_visible,
            driver_visible: summary.driver_visible,
            accounting_only: summary.accounting_only,
            compliance_only: summary.compliance_only,
            blocks_external_share: summary.blocks_external_share,
            reason: visibility.reason.clone(),
            updated_by_email: user.email.clone(),
            updated_at: now,
        },
        summary,
    }
}

fn document_default_visibility_record(document_id: Uuid) -> DocumentVisibilityRecord {
    let summary = document_visibility_summary("internal");
    DocumentVisibilityRecord {
        document_id,
        visibility: summary.visibility,
        customer_visible: summary.customer_visible,
        carrier_visible: summary.carrier_visible,
        driver_visible: summary.driver_visible,
        accounting_only: summary.accounting_only,
        compliance_only: summary.compliance_only,
        blocks_external_share: summary.blocks_external_share,
        reason: None,
        updated_by_email: "system".to_string(),
        updated_at: Utc::now(),
    }
}

fn document_visibility_summary(visibility: &str) -> DocumentVisibilitySummary {
    let visibility =
        normalize_document_visibility_value(visibility).unwrap_or_else(|| "internal".to_string());
    DocumentVisibilitySummary {
        customer_visible: visibility == "customer_visible",
        carrier_visible: visibility == "carrier_visible",
        driver_visible: visibility == "driver_visible",
        accounting_only: visibility == "accounting_only",
        compliance_only: visibility == "compliance_only",
        blocks_external_share: visibility == "internal",
        visibility,
    }
}

fn document_is_photo_or_image(document: &DocumentRecord) -> bool {
    normalize_document_token(&document.document_type) == "photo"
        || document_preview_kind(&document_preview_content_type(&document.file_name)) == "image"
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
    document_preview_response_with_visibility(record, None)
}

fn document_preview_response_with_visibility(
    record: &DocumentRecord,
    visibility: Option<&DocumentVisibilityRecord>,
) -> DocumentPreviewResponse {
    document_preview_response_inner(record, None, visibility)
}

fn document_preview_response_for_user(
    record: &DocumentRecord,
    company_name: &str,
    user: &AuthUser,
    now: DateTime<Utc>,
) -> DocumentPreviewResponse {
    document_preview_response_inner(
        record,
        Some(document_signed_url(
            company_name,
            record.id,
            user,
            "preview",
            &document_signed_url_object_key(company_name, record.id),
            now,
        )),
        None,
    )
}

fn document_preview_response_inner(
    record: &DocumentRecord,
    signed_url: Option<DocumentSignedUrl>,
    visibility: Option<&DocumentVisibilityRecord>,
) -> DocumentPreviewResponse {
    let content_type = document_preview_content_type(&record.file_name);
    let preview_kind = document_preview_kind(&content_type);
    let scan_clean = document_scan_allows_external_action(&record.virus_scan_status);
    let supported = preview_kind != "unsupported";
    let available = scan_clean && supported;

    DocumentPreviewResponse {
        document_id: record.id,
        file_name: document_redacted_display_file_name(record),
        content_type,
        preview_kind,
        available,
        unavailable_reason: if !scan_clean {
            Some("scan_not_clean")
        } else if !supported {
            Some("unsupported_preview_type")
        } else {
            None
        },
        signed_url: available.then_some(()).and(signed_url),
        redaction: document_redaction_summary(record, DocumentRedactionSurface::Preview),
        watermark: document_watermark_summary(record, DocumentWatermarkRecipient::Internal),
        visibility: document_visibility_summary(
            visibility
                .map(|visibility| visibility.visibility.as_str())
                .unwrap_or("internal"),
        ),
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

fn validate_document_email_ingestion_request(
    request: &DocumentEmailIngestionRequest,
) -> Result<NormalizedDocumentEmailIngestion, &'static str> {
    let message_id = normalize_document_email_message_id(&request.message_id)
        .ok_or("document_email_message_id_required")?;
    let sender =
        normalize_document_email_sender(&request.sender).ok_or("invalid_document_email_sender")?;
    let subject = request
        .subject
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(300).collect::<String>());
    let received_at = normalize_document_received_at(request.received_at.as_deref())?;
    let match_confidence_threshold = request.match_confidence_threshold.unwrap_or(0.85);
    if !(0.0..=1.0).contains(&match_confidence_threshold) || !match_confidence_threshold.is_finite()
    {
        return Err("invalid_document_email_match_threshold");
    }
    if request.attachments.is_empty() {
        return Err("document_email_attachment_required");
    }
    if request.attachments.len() > 25 {
        return Err("document_email_attachment_limit_exceeded");
    }

    let attachments = request
        .attachments
        .iter()
        .map(|attachment| {
            normalize_document_email_attachment(attachment, match_confidence_threshold)
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(NormalizedDocumentEmailIngestion {
        message_id,
        sender,
        subject,
        received_at,
        match_confidence_threshold,
        attachments,
    })
}

fn validate_document_stloads_sync_request(
    request: &DocumentStloadsSyncRequest,
) -> Result<NormalizedDocumentStloadsSync, &'static str> {
    let stloads_load_id = normalize_document_stloads_source_id(&request.stloads_load_id)
        .ok_or("document_stloads_load_id_required")?;
    let load_id = request.load_id.ok_or("linked_record_required")?;
    let synced_at = normalize_document_received_at(request.synced_at.as_deref())?;
    if request.documents.is_empty() {
        return Err("document_stloads_document_required");
    }
    if request.documents.len() > 100 {
        return Err("document_stloads_document_limit_exceeded");
    }
    let documents = request
        .documents
        .iter()
        .map(normalize_document_stloads_sync_document)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(NormalizedDocumentStloadsSync {
        stloads_load_id,
        load_id,
        synced_at,
        documents,
    })
}

fn validate_document_billing_handoff_request(
    request: &DocumentBillingHandoffRequest,
) -> Result<NormalizedDocumentBillingHandoff, &'static str> {
    let load_id = request.load_id.ok_or("linked_record_required")?;
    if request.document_ids.is_empty() {
        return Err("document_billing_handoff_document_required");
    }
    if request.document_ids.len() > 100 {
        return Err("document_billing_handoff_document_limit_exceeded");
    }
    let mut document_ids = request.document_ids.clone();
    document_ids.sort();
    document_ids.dedup();
    if document_ids.len() != request.document_ids.len() {
        return Err("document_billing_handoff_duplicate_document");
    }

    let required_document_types = match request.required_document_types.as_ref() {
        Some(values) if !values.is_empty() => values
            .iter()
            .map(|value| normalize_document_classification(value))
            .collect::<Result<Vec<_>, _>>()?,
        _ => vec![
            "pod".to_string(),
            "rate_confirmation".to_string(),
            "invoice".to_string(),
        ],
    };
    if required_document_types.is_empty() {
        return Err("document_billing_handoff_required_type_missing");
    }

    let reason = request
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());

    Ok(NormalizedDocumentBillingHandoff {
        load_id,
        invoice_id: request.invoice_id,
        document_ids,
        required_document_types,
        reason,
    })
}

fn validate_document_compliance_handoff_request(
    request: &DocumentComplianceHandoffRequest,
) -> Result<NormalizedDocumentComplianceHandoff, &'static str> {
    let entity_type = normalize_document_compliance_entity_type(&request.entity_type)
        .ok_or("invalid_document_compliance_entity_type")?;
    let entity_id = request.entity_id.ok_or("linked_record_required")?;
    if request.document_ids.is_empty() {
        return Err("document_compliance_handoff_document_required");
    }
    if request.document_ids.len() > 100 {
        return Err("document_compliance_handoff_document_limit_exceeded");
    }
    let mut document_ids = request.document_ids.clone();
    document_ids.sort();
    document_ids.dedup();
    if document_ids.len() != request.document_ids.len() {
        return Err("document_compliance_handoff_duplicate_document");
    }
    let required_document_types = match request.required_document_types.as_ref() {
        Some(values) if !values.is_empty() => values
            .iter()
            .map(|value| normalize_document_classification(value))
            .collect::<Result<Vec<_>, _>>()?,
        _ if entity_type == "carrier" => vec![
            "carrier_packet".to_string(),
            "insurance".to_string(),
            "w_9".to_string(),
        ],
        _ => vec!["w_9".to_string()],
    };
    let reason = request
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());

    Ok(NormalizedDocumentComplianceHandoff {
        entity_type,
        entity_id,
        document_ids,
        required_document_types,
        reason,
    })
}

fn normalize_document_compliance_entity_type(value: &str) -> Option<String> {
    match normalize_document_token(value).as_str() {
        "carrier" | "customer" => Some(normalize_document_token(value)),
        _ => None,
    }
}

fn normalize_document_stloads_sync_document(
    document: &DocumentStloadsSyncDocumentRequest,
) -> Result<NormalizedDocumentStloadsSyncDocument, &'static str> {
    let stloads_document_id = normalize_document_stloads_source_id(&document.stloads_document_id)
        .ok_or("document_stloads_document_id_required")?;
    let document_type = normalize_document_classification(&document.document_type)?;
    let file_name = document.file_name.trim().to_string();
    if file_name.is_empty() {
        return Err("file_name_required");
    }
    let content_type = normalize_document_content_type(document.content_type.as_deref())
        .ok_or("content_type_required")?;
    if !is_approved_document_content_type(&content_type) {
        return Err("unsupported_document_file_type");
    }
    let file_size_bytes = document.file_size_bytes.ok_or("file_size_required")?;
    if file_size_bytes <= 0 {
        return Err("invalid_file_size");
    }
    if file_size_bytes > MAX_DOCUMENT_UPLOAD_BYTES {
        return Err("document_file_too_large");
    }
    let file_hash = normalize_document_file_hash(document.file_hash.as_deref())?;
    let stloads_url = normalize_document_stloads_url(document.stloads_url.as_deref())?;
    let updated_at = match document.updated_at.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() => Some(
            DateTime::parse_from_rfc3339(value)
                .map(|value| value.with_timezone(&Utc))
                .map_err(|_| "invalid_document_stloads_updated_at")?,
        ),
        _ => None,
    };

    Ok(NormalizedDocumentStloadsSyncDocument {
        stloads_document_id,
        document_type,
        file_name,
        content_type,
        file_size_bytes,
        file_hash,
        stloads_url,
        updated_at,
    })
}

fn normalize_document_email_attachment(
    attachment: &DocumentEmailAttachmentRequest,
    threshold: f64,
) -> Result<NormalizedDocumentEmailAttachment, &'static str> {
    let file_name = attachment.file_name.trim().to_string();
    if file_name.is_empty() {
        return Err("file_name_required");
    }
    let content_type = normalize_document_content_type(attachment.content_type.as_deref())
        .ok_or("content_type_required")?;
    if !is_approved_document_content_type(&content_type) {
        return Err("unsupported_document_file_type");
    }
    let file_size_bytes = attachment.file_size_bytes.ok_or("file_size_required")?;
    if file_size_bytes <= 0 {
        return Err("invalid_file_size");
    }
    if file_size_bytes > MAX_DOCUMENT_UPLOAD_BYTES {
        return Err("document_file_too_large");
    }
    let document_type = match attachment.document_type.as_deref() {
        Some(value) if !value.trim().is_empty() => normalize_document_classification(value)?,
        _ => "email_attachment".to_string(),
    };
    let file_hash = normalize_document_file_hash(attachment.file_hash.as_deref())?;
    let external_source_id =
        normalize_document_external_source_id(attachment.external_source_id.as_deref())?;
    let mut match_candidates = attachment
        .match_candidates
        .as_deref()
        .unwrap_or_default()
        .iter()
        .map(normalize_document_email_match_candidate)
        .collect::<Result<Vec<_>, _>>()?;
    match_candidates.sort_by(|left, right| {
        right
            .confidence
            .partial_cmp(&left.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let selected_match = match_candidates
        .iter()
        .find(|candidate| candidate.confidence >= threshold)
        .cloned();
    let match_state = if selected_match.is_some() {
        "auto_linked"
    } else {
        "needs_review"
    };

    Ok(NormalizedDocumentEmailAttachment {
        file_name,
        content_type,
        file_size_bytes,
        file_hash,
        document_type,
        external_source_id,
        match_state,
        selected_match,
        match_candidates,
    })
}

fn normalize_document_email_match_candidate(
    candidate: &DocumentEmailMatchCandidateRequest,
) -> Result<NormalizedDocumentEmailMatchCandidate, &'static str> {
    let linked_record_type =
        normalize_document_email_match_record_type(&candidate.linked_record_type)
            .ok_or("invalid_document_email_match_type")?;
    let linked_record_id = candidate
        .linked_record_id
        .ok_or("document_email_match_record_required")?;
    if !(0.0..=1.0).contains(&candidate.confidence) || !candidate.confidence.is_finite() {
        return Err("invalid_document_email_match_confidence");
    }
    let reason = candidate
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(300).collect::<String>());

    Ok(NormalizedDocumentEmailMatchCandidate {
        linked_record_type,
        linked_record_id,
        confidence: candidate.confidence,
        reason,
    })
}

fn normalize_document_email_match_record_type(value: &str) -> Option<String> {
    match normalize_document_token(value).as_str() {
        "load" | "carrier" | "customer" | "invoice" | "claim" => {
            Some(normalize_document_token(value))
        }
        _ => None,
    }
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

fn validate_document_correction_request(
    request: &DocumentCorrectionRequest,
    original: &DocumentRecord,
) -> Result<NormalizedDocumentCorrection, &'static str> {
    let original_status = normalize_document_token(&original.status);
    if !matches!(
        original_status.as_str(),
        "rejected" | "correction_requested"
    ) {
        return Err("document_correction_original_not_rejected");
    }
    let corrected_version_id = request
        .corrected_version_id
        .ok_or("document_correction_version_required")?;
    let reason = request.reason.trim();
    if reason.is_empty() {
        return Err("document_correction_reason_required");
    }
    let supplied_by = request.supplied_by.trim().to_ascii_lowercase();
    if supplied_by.is_empty()
        || supplied_by.len() > 320
        || !supplied_by
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '@' | '.' | '-' | '_' | '+'))
    {
        return Err("invalid_document_correction_supplier");
    }
    Ok(NormalizedDocumentCorrection {
        corrected_version_id,
        correction_request_id: request.correction_request_id,
        reason: reason.chars().take(500).collect(),
        supplied_by,
        original_status,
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
    let external_source_id =
        normalize_document_external_source_id(request.external_source_id.as_deref())?;
    let received_at = normalize_document_received_at(request.received_at.as_deref())?;

    Ok(NormalizedDocumentUpload {
        document_type,
        linked_record_type,
        linked_record_id,
        file_name,
        content_type,
        file_size_bytes,
        file_hash,
        source,
        external_source_id,
        received_at,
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

fn validate_document_expiration_request(
    request: &DocumentExpirationRequest,
    today: NaiveDate,
) -> Result<NormalizedDocumentExpiration, &'static str> {
    let alert_days_before = request.alert_days_before.unwrap_or(30);
    if !(0..=365).contains(&alert_days_before) {
        return Err("invalid_document_expiration_alert_days");
    }

    let expiration_date = match request.expiration_date.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() => Some(
            NaiveDate::parse_from_str(value, "%Y-%m-%d")
                .map_err(|_| "invalid_document_expiration_date")?,
        ),
        _ => None,
    };
    let failure_reason = request
        .failure_reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());
    let expiration_status =
        document_expiration_status(expiration_date, alert_days_before, today).to_string();

    if expiration_status == "missing" && failure_reason.is_none() {
        return Err("document_expiration_failure_reason_required");
    }

    Ok(NormalizedDocumentExpiration {
        expiration_date,
        expiration_status,
        alert_days_before,
        task_required: request.task_required.unwrap_or(false),
        failure_reason,
    })
}

fn validate_document_retention_request(
    request: &DocumentRetentionRequest,
    document: &DocumentRecord,
    today: NaiveDate,
) -> Result<NormalizedDocumentRetention, &'static str> {
    let retention_class = match request.retention_class.as_deref() {
        Some(value) if !value.trim().is_empty() => {
            normalize_document_retention_class(value).ok_or("invalid_document_retention_class")?
        }
        _ => default_document_retention_class(document).to_string(),
    };
    let retention_until = match request.retention_until.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() => NaiveDate::parse_from_str(value, "%Y-%m-%d")
            .map_err(|_| "invalid_document_retention_date")?,
        _ => default_document_retention_until(document, &retention_class),
    };
    let legal_hold = request.legal_hold.unwrap_or(false);
    let policy_reason = request
        .policy_reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());

    if retention_until < document.created_at.date_naive() {
        return Err("document_retention_before_upload");
    }

    let (purge_allowed, purge_block_reason) =
        document_retention_purge_state(retention_until, legal_hold, today);

    Ok(NormalizedDocumentRetention {
        retention_class,
        retention_until,
        legal_hold,
        purge_allowed,
        purge_block_reason,
        policy_reason,
    })
}

fn document_retention_purge_state(
    retention_until: NaiveDate,
    legal_hold: bool,
    today: NaiveDate,
) -> (bool, Option<String>) {
    if legal_hold {
        return (false, Some("legal_hold".to_string()));
    }
    if retention_until > today {
        return (false, Some("retention_not_satisfied".to_string()));
    }
    (true, None)
}

fn validate_document_purge_request(
    request: &DocumentPurgeRequest,
) -> Result<NormalizedDocumentPurge, &'static str> {
    let reason = request.reason.trim();
    if reason.is_empty() {
        return Err("document_purge_reason_required");
    }
    if request.confirm != Some(true) {
        return Err("document_purge_confirmation_required");
    }

    Ok(NormalizedDocumentPurge {
        reason: reason.chars().take(500).collect(),
    })
}

fn document_purge_block_reason(
    document: &DocumentRecord,
    retention: Option<&DocumentRetentionRecord>,
    legal_hold: Option<&DocumentLegalHoldRecord>,
) -> Option<&'static str> {
    let status = normalize_document_token(&document.status);
    if status == "purged" {
        return Some("document_purge_state_conflict");
    }
    if let Some(legal_hold) = legal_hold {
        if legal_hold.legal_hold {
            return Some("legal_hold");
        }
    }
    let Some(retention) = retention else {
        return Some("document_retention_not_tracked");
    };
    if retention.legal_hold {
        return Some("legal_hold");
    }
    if !retention.purge_allowed {
        return match retention.purge_block_reason.as_deref() {
            Some("legal_hold") => Some("legal_hold"),
            Some("retention_not_satisfied") => Some("retention_not_satisfied"),
            _ => Some("document_retention_not_satisfied"),
        };
    }
    None
}

fn document_purge_response(
    document: &DocumentRecord,
    retention: &DocumentRetentionRecord,
    purge: &NormalizedDocumentPurge,
    user: &AuthUser,
    purged_at: DateTime<Utc>,
) -> DocumentPurgeResponse {
    DocumentPurgeResponse {
        purge: DocumentPurgeRecord {
            document_id: document.id,
            purge_state: "purged".to_string(),
            block_reason: None,
            retention_class: retention.retention_class.clone(),
            retention_until: retention.retention_until,
            legal_hold: false,
            reason: purge.reason.clone(),
            purged_by_email: user.email.clone(),
            purged_at,
        },
    }
}

fn normalize_document_retention_class(value: &str) -> Option<String> {
    match normalize_document_token(value).as_str() {
        "standard" => Some("standard".to_string()),
        "financial" | "billing" | "accounting" => Some("financial".to_string()),
        "compliance" | "authority" | "certificate" => Some("compliance".to_string()),
        "tax" | "w_9" | "w9" => Some("tax".to_string()),
        "claim" | "claims" | "claim_document" => Some("claim".to_string()),
        "custom" => Some("custom".to_string()),
        _ => None,
    }
}

fn default_document_retention_class(document: &DocumentRecord) -> &'static str {
    match normalize_document_token(&document.document_type).as_str() {
        "invoice" | "lumper_receipt" | "rate_confirmation" => "financial",
        "insurance" | "carrier_packet" | "bol" | "pod" => "compliance",
        "w_9" | "w9" => "tax",
        "claim_document" | "claim" => "claim",
        _ => "standard",
    }
}

fn default_document_retention_until(document: &DocumentRecord, retention_class: &str) -> NaiveDate {
    let years = match retention_class {
        "tax" | "claim" => 7,
        "financial" | "compliance" => 6,
        "custom" => 1,
        _ => 3,
    };
    document
        .created_at
        .date_naive()
        .checked_add_signed(Duration::days(365 * years))
        .unwrap_or_else(|| document.created_at.date_naive())
}

fn validate_document_legal_hold_request(
    request: &DocumentLegalHoldRequest,
) -> Result<NormalizedDocumentLegalHold, &'static str> {
    let hold_type = match request.hold_type.as_deref() {
        Some(value) if !value.trim().is_empty() => {
            normalize_document_legal_hold_type(value).ok_or("invalid_document_legal_hold_type")?
        }
        _ => "legal".to_string(),
    };
    let reason = request
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());
    let release_reason = request
        .release_reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());

    if request.legal_hold && reason.is_none() {
        return Err("document_legal_hold_reason_required");
    }
    if !request.legal_hold && release_reason.is_none() {
        return Err("document_legal_hold_release_reason_required");
    }

    Ok(NormalizedDocumentLegalHold {
        legal_hold: request.legal_hold,
        reason,
        release_reason,
        hold_type,
    })
}

fn validate_document_note_request(
    request: &DocumentNoteRequest,
) -> Result<NormalizedDocumentNote, &'static str> {
    let note = normalize_document_note_text(Some(&request.note), "document_note_required")?;
    let visibility = normalize_document_note_visibility(request.visibility.as_deref())?;
    if visibility == "external" && document_text_contains_sensitive_markers(&note) {
        return Err("document_note_external_sensitive");
    }
    let reason = request
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());

    Ok(NormalizedDocumentNote {
        redacted_note: redact_document_sensitive_text(&note),
        note,
        external_visible: visibility == "external",
        visibility,
        reason,
    })
}

fn validate_document_share_request(
    request: &DocumentShareRequest,
) -> Result<NormalizedDocumentShare, &'static str> {
    let recipient_type = normalize_document_share_recipient_type(&request.recipient_type)
        .ok_or("invalid_document_share_recipient_type")?;
    let channel = normalize_document_share_channel(request.channel.as_deref())?;
    let recipient = request.recipient.trim().to_ascii_lowercase();
    if !document_share_recipient_is_valid(&recipient, &channel) {
        return Err("invalid_document_share_recipient");
    }
    let message_id = request
        .message_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(160).collect::<String>());
    let note = request
        .note
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());

    Ok(NormalizedDocumentShare {
        recipient_type,
        recipient,
        channel,
        message_id,
        note,
    })
}

fn validate_document_package_request(
    request: &DocumentPackageRequest,
) -> Result<NormalizedDocumentPackage, &'static str> {
    let package_name = request
        .package_name
        .trim()
        .chars()
        .take(160)
        .collect::<String>();
    if package_name.is_empty() {
        return Err("document_package_name_required");
    }
    let package_type = normalize_document_package_type(&request.package_type)
        .ok_or("invalid_document_package_type")?;
    if request.document_ids.is_empty() {
        return Err("document_package_document_required");
    }
    if request.document_ids.len() > 50 {
        return Err("document_package_document_limit_exceeded");
    }
    let mut seen = HashSet::new();
    for document_id in &request.document_ids {
        if !seen.insert(*document_id) {
            return Err("document_package_duplicate_document");
        }
    }
    let reason = request
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());

    Ok(NormalizedDocumentPackage {
        package_name,
        package_type,
        document_ids: request.document_ids.clone(),
        reason,
    })
}

fn validate_document_split_request(
    request: &DocumentSplitRequest,
) -> Result<NormalizedDocumentSplit, &'static str> {
    let reason = normalize_document_required_reason(
        Some(&request.reason),
        "document_split_reason_required",
    )?;
    if request.parts.is_empty() {
        return Err("document_split_part_required");
    }
    if request.parts.len() > 50 {
        return Err("document_split_part_limit_exceeded");
    }
    let mut parts = Vec::with_capacity(request.parts.len());
    for part in &request.parts {
        if part.page_start < 1 || part.page_end < part.page_start {
            return Err("invalid_document_split_page_range");
        }
        if document_preview_content_type(&part.file_name) != "application/pdf" {
            return Err("document_split_pdf_required");
        }
        let file_name = normalize_document_file_name(&part.file_name)?;
        let document_type = match part.document_type.as_deref() {
            Some(value) if !value.trim().is_empty() => normalize_document_classification(value)?,
            _ => "custom".to_string(),
        };
        parts.push(NormalizedDocumentSplitPart {
            file_name,
            document_type,
            page_start: part.page_start,
            page_end: part.page_end,
        });
    }
    Ok(NormalizedDocumentSplit { reason, parts })
}

fn validate_document_merge_request(
    request: &DocumentMergeRequest,
) -> Result<NormalizedDocumentMerge, &'static str> {
    if request.document_ids.len() < 2 {
        return Err("document_merge_document_count_invalid");
    }
    if request.document_ids.len() > 50 {
        return Err("document_merge_document_limit_exceeded");
    }
    let mut seen = HashSet::new();
    for document_id in &request.document_ids {
        if !seen.insert(*document_id) {
            return Err("document_merge_duplicate_document");
        }
    }
    if document_preview_content_type(&request.file_name) != "application/pdf" {
        return Err("document_merge_pdf_required");
    }
    let file_name = normalize_document_file_name(&request.file_name)?;
    let document_type = normalize_document_classification(&request.document_type)?;
    let reason = normalize_document_required_reason(
        Some(&request.reason),
        "document_merge_reason_required",
    )?;
    Ok(NormalizedDocumentMerge {
        file_name,
        document_type,
        document_ids: request.document_ids.clone(),
        reason,
    })
}

fn validate_document_photo_metadata_request(
    request: &DocumentPhotoMetadataRequest,
) -> Result<NormalizedDocumentPhotoMetadata, &'static str> {
    let captured_at = match request.captured_at.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() => Some(
            DateTime::parse_from_rfc3339(value)
                .map(|value| value.with_timezone(&Utc))
                .map_err(|_| "invalid_document_photo_captured_at")?,
        ),
        _ => None,
    };
    let location_latitude = request.location_latitude;
    if let Some(latitude) = location_latitude {
        if !(-90.0..=90.0).contains(&latitude) {
            return Err("invalid_document_photo_latitude");
        }
    }
    let location_longitude = request.location_longitude;
    if let Some(longitude) = location_longitude {
        if !(-180.0..=180.0).contains(&longitude) {
            return Err("invalid_document_photo_longitude");
        }
    }
    let source = normalize_document_photo_source(request.source.as_deref())?;
    let uploader = request
        .uploader
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(200).collect::<String>())
        .unwrap_or_else(|| "unknown".to_string());
    let exif_policy = normalize_document_photo_exif_policy(request.exif_policy.as_deref())?;
    let exif_present = request.exif_present.unwrap_or(false);

    Ok(NormalizedDocumentPhotoMetadata {
        captured_at,
        location_latitude,
        location_longitude,
        source,
        uploader,
        exif_policy,
        exif_present,
    })
}

fn normalize_document_photo_source(value: Option<&str>) -> Result<String, &'static str> {
    match value.map(normalize_document_token).as_deref() {
        None | Some("") | Some("upload") => Ok("upload".to_string()),
        Some("driver_mobile")
        | Some("customer_portal")
        | Some("carrier_portal")
        | Some("api")
        | Some("email")
        | Some("import") => Ok(normalize_document_token(value.unwrap_or_default())),
        _ => Err("invalid_document_photo_source"),
    }
}

fn normalize_document_photo_exif_policy(value: Option<&str>) -> Result<String, &'static str> {
    match value.map(normalize_document_token).as_deref() {
        None | Some("") | Some("strip") => Ok("strip".to_string()),
        Some("preserve") => Ok("preserve".to_string()),
        _ => Err("invalid_document_photo_exif_policy"),
    }
}

fn validate_document_quality_request(
    request: &DocumentQualityCheckRequest,
) -> Result<NormalizedDocumentQualityCheck, &'static str> {
    let unreadable_scan = request.unreadable_scan.unwrap_or(false);
    let missing_pages = request.missing_pages.unwrap_or(false);
    let wrong_document_type = request.wrong_document_type.unwrap_or(false);
    let blank_file = request.blank_file.unwrap_or(false);
    let mut low_confidence_ocr = request.low_confidence_ocr.unwrap_or(false);
    let ocr_confidence = request.ocr_confidence;
    if let Some(confidence) = ocr_confidence {
        if !(0.0..=1.0).contains(&confidence) {
            return Err("invalid_document_quality_ocr_confidence");
        }
        if confidence < 0.70 {
            low_confidence_ocr = true;
        }
    }

    let mut failure_codes = Vec::new();
    if unreadable_scan {
        failure_codes.push("unreadable_scan".to_string());
    }
    if missing_pages {
        failure_codes.push("missing_pages".to_string());
    }
    if wrong_document_type {
        failure_codes.push("wrong_document_type".to_string());
    }
    if blank_file {
        failure_codes.push("blank_file".to_string());
    }
    if low_confidence_ocr {
        failure_codes.push("low_confidence_ocr".to_string());
    }

    let failure_reason = request
        .failure_reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());
    if !failure_codes.is_empty() && failure_reason.is_none() {
        return Err("document_quality_failure_reason_required");
    }

    let quality_score = request
        .quality_score
        .unwrap_or_else(|| document_quality_score_from_failures(&failure_codes, ocr_confidence));
    if !(0..=100).contains(&quality_score) {
        return Err("invalid_document_quality_score");
    }

    let quality_state = if failure_codes.is_empty() && quality_score >= 70 {
        "passed"
    } else {
        "failed"
    }
    .to_string();
    let review_state = if quality_state == "failed" {
        "needs_review"
    } else {
        "ready"
    }
    .to_string();

    Ok(NormalizedDocumentQualityCheck {
        unreadable_scan,
        missing_pages,
        wrong_document_type,
        blank_file,
        low_confidence_ocr,
        ocr_confidence,
        quality_score,
        quality_state,
        review_state,
        failure_codes,
        failure_reason,
    })
}

fn document_quality_score_from_failures(
    failure_codes: &[String],
    ocr_confidence: Option<f64>,
) -> i32 {
    let penalty = failure_codes.iter().fold(0, |score, code| {
        score
            + match code.as_str() {
                "blank_file" => 100,
                "unreadable_scan" => 40,
                "missing_pages" => 30,
                "wrong_document_type" => 35,
                "low_confidence_ocr" => 25,
                _ => 0,
            }
    });
    let ocr_penalty = ocr_confidence
        .filter(|confidence| *confidence < 0.70)
        .map(|confidence| ((0.70 - confidence) * 50.0).round() as i32)
        .unwrap_or(0);
    (100 - penalty - ocr_penalty).clamp(0, 100)
}

fn validate_document_review_assignment_request(
    request: &DocumentReviewAssignmentRequest,
    now: DateTime<Utc>,
) -> Result<NormalizedDocumentReviewAssignment, &'static str> {
    let owner_user_id = request
        .owner_user_id
        .ok_or("document_review_assignment_owner_required")?;
    let due_at = match request.due_at.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() => DateTime::parse_from_rfc3339(value)
            .map(|value| value.with_timezone(&Utc))
            .map_err(|_| "invalid_document_review_assignment_due_at")?,
        _ => return Err("document_review_assignment_due_at_required"),
    };
    let queue = normalize_document_review_assignment_queue(request.queue.as_deref())?;
    let priority = normalize_document_review_assignment_priority(request.priority.as_deref())?;
    let sla_state = document_review_assignment_sla_state(due_at, now).to_string();
    let escalated = sla_state == "overdue";
    let priority = if escalated && priority != "critical" {
        "critical".to_string()
    } else {
        priority
    };
    let escalated_at = escalated.then_some(now);
    let escalated_queue = escalated.then(|| "document_review_escalations".to_string());
    let note = request
        .note
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());

    Ok(NormalizedDocumentReviewAssignment {
        owner_user_id,
        due_at,
        queue,
        priority,
        sla_state,
        escalated,
        escalated_at,
        escalated_queue,
        note,
    })
}

fn normalize_document_review_assignment_queue(value: Option<&str>) -> Result<String, &'static str> {
    let queue = value
        .map(normalize_document_token)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "document_review".to_string());
    if queue.len() > 80 {
        return Err("invalid_document_review_assignment_queue");
    }
    Ok(queue)
}

fn normalize_document_review_assignment_priority(
    value: Option<&str>,
) -> Result<String, &'static str> {
    match value.map(normalize_document_token).as_deref() {
        None | Some("") | Some("normal") => Ok("normal".to_string()),
        Some("low") => Ok("low".to_string()),
        Some("high") => Ok("high".to_string()),
        Some("urgent") => Ok("urgent".to_string()),
        Some("critical") => Ok("critical".to_string()),
        _ => Err("invalid_document_review_assignment_priority"),
    }
}

fn document_review_assignment_sla_state(due_at: DateTime<Utc>, now: DateTime<Utc>) -> &'static str {
    if due_at <= now {
        "overdue"
    } else if due_at <= now + Duration::hours(24) {
        "due_soon"
    } else {
        "on_track"
    }
}

fn validate_document_visibility_request(
    request: &DocumentVisibilityRequest,
) -> Result<NormalizedDocumentVisibility, &'static str> {
    let visibility = normalize_document_visibility_value(&request.visibility)
        .ok_or("invalid_document_visibility")?;
    let reason = request
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());
    Ok(NormalizedDocumentVisibility { visibility, reason })
}

fn validate_document_request_create_request(
    request: &DocumentRequestCreateRequest,
) -> Result<NormalizedDocumentRequestCreate, &'static str> {
    let recipient_type = normalize_document_request_recipient_type(&request.recipient_type)
        .ok_or("invalid_document_request_recipient_type")?;
    let channel = normalize_document_request_channel(request.channel.as_deref())?;
    let recipient = request.recipient.trim().to_ascii_lowercase();
    if !document_request_recipient_is_valid(&recipient, &channel) {
        return Err("invalid_document_request_recipient");
    }
    let linked_record_type = normalize_linked_record_type(&request.linked_record_type)
        .ok_or("invalid_document_request_record_type")?;
    let linked_record_id = request
        .linked_record_id
        .ok_or("document_request_record_required")?;
    if request.requested_document_types.is_empty() {
        return Err("document_request_type_required");
    }
    if request.requested_document_types.len() > 25 {
        return Err("document_request_type_limit_exceeded");
    }
    let requested_document_types = request
        .requested_document_types
        .iter()
        .map(|document_type| normalize_document_classification(document_type))
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen_types = HashSet::new();
    let requested_document_types = requested_document_types
        .into_iter()
        .filter(|document_type| seen_types.insert(document_type.clone()))
        .collect::<Vec<_>>();
    let message = request
        .message
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());

    Ok(NormalizedDocumentRequestCreate {
        recipient_type,
        recipient,
        channel,
        linked_record_type,
        linked_record_id,
        requested_document_types,
        message,
        response_state: "pending".to_string(),
    })
}

fn validate_document_request_link_request(
    request: &DocumentRequestLinkRequest,
) -> Result<NormalizedDocumentRequestLink, &'static str> {
    if request.document_ids.is_empty() {
        return Err("document_request_document_required");
    }
    if request.document_ids.len() > 50 {
        return Err("document_request_document_limit_exceeded");
    }
    let mut document_ids = request.document_ids.clone();
    document_ids.sort();
    document_ids.dedup();
    let response_state =
        normalize_document_request_response_state(request.response_state.as_deref())?;
    let note = request
        .note
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());
    Ok(NormalizedDocumentRequestLink {
        document_ids,
        response_state,
        note,
    })
}

fn validate_document_request_reminder_request(
    request: &DocumentRequestReminderRequest,
    document_request: &DocumentRequestRecord,
    last_sent_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> Result<NormalizedDocumentRequestReminder, &'static str> {
    if !matches!(
        document_request.response_state.as_str(),
        "pending" | "requested"
    ) {
        return Err("document_request_reminder_not_pending");
    }
    if request.document_types.is_empty() {
        return Err("document_request_reminder_type_required");
    }
    if request.document_types.len() > 25 {
        return Err("document_request_reminder_type_limit_exceeded");
    }
    if let Some(last_sent_at) = last_sent_at {
        if now - last_sent_at < Duration::hours(2) {
            return Err("document_request_reminder_rate_limited");
        }
    }
    let requested_types = document_request
        .requested_document_types
        .iter()
        .cloned()
        .collect::<HashSet<_>>();
    let mut seen_types = HashSet::new();
    let mut document_types = Vec::new();
    for document_type in &request.document_types {
        let normalized = normalize_document_classification(document_type)?;
        if !document_request_reminder_type_is_supported(&normalized) {
            return Err("document_request_reminder_type_not_supported");
        }
        if !requested_types.contains(&normalized) {
            return Err("document_request_reminder_type_not_requested");
        }
        if seen_types.insert(normalized.clone()) {
            document_types.push(normalized);
        }
    }
    if document_types.is_empty() {
        return Err("document_request_reminder_type_required");
    }
    let channel = normalize_document_request_channel(request.channel.as_deref())?;
    let note = request
        .note
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());
    Ok(NormalizedDocumentRequestReminder {
        document_types,
        channel,
        note,
        delivery_state: "sent".to_string(),
        reminder_count: 1,
        rate_limited_until: None,
    })
}

fn validate_document_matching_confidence_request(
    request: &DocumentMatchingConfidenceRequest,
) -> Result<NormalizedDocumentMatchingConfidence, &'static str> {
    let threshold = request.threshold.unwrap_or(0.85);
    if !(0.0..=1.0).contains(&threshold) || !threshold.is_finite() {
        return Err("invalid_document_matching_threshold");
    }
    if request.candidates.is_empty() {
        return Err("document_matching_candidate_required");
    }
    if request.candidates.len() > 25 {
        return Err("document_matching_candidate_limit_exceeded");
    }
    let mut candidates = request
        .candidates
        .iter()
        .map(normalize_document_matching_candidate)
        .collect::<Result<Vec<_>, _>>()?;
    candidates.sort_by(|left, right| {
        right
            .confidence
            .partial_cmp(&left.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    candidates.dedup_by(|left, right| {
        left.linked_record_type == right.linked_record_type
            && left.linked_record_id == right.linked_record_id
    });
    let top_confidence = candidates.first().map(|candidate| candidate.confidence);
    let selected_match = candidates
        .iter()
        .find(|candidate| candidate.confidence >= threshold)
        .cloned();
    let (match_state, review_state) = if selected_match.is_some() {
        ("auto_linked".to_string(), "auto_link_ready".to_string())
    } else {
        ("needs_review".to_string(), "needs_review".to_string())
    };
    let note = request
        .note
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());
    Ok(NormalizedDocumentMatchingConfidence {
        threshold,
        candidates,
        selected_match,
        top_confidence,
        match_state,
        review_state,
        note,
    })
}

fn normalize_document_matching_candidate(
    candidate: &DocumentMatchingCandidateRequest,
) -> Result<NormalizedDocumentMatchingCandidate, &'static str> {
    let linked_record_type =
        normalize_document_email_match_record_type(&candidate.linked_record_type)
            .ok_or("invalid_document_matching_record_type")?;
    let linked_record_id = candidate
        .linked_record_id
        .ok_or("document_matching_record_required")?;
    if !(0.0..=1.0).contains(&candidate.confidence) || !candidate.confidence.is_finite() {
        return Err("invalid_document_matching_confidence");
    }
    let reason = candidate
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(300).collect::<String>());
    Ok(NormalizedDocumentMatchingCandidate {
        linked_record_type,
        linked_record_id,
        confidence: candidate.confidence,
        reason,
    })
}

fn validate_document_matching_conflict_resolution_request(
    request: &DocumentMatchingConflictResolutionRequest,
) -> Result<NormalizedDocumentMatchingConflictResolution, &'static str> {
    let selected_record_type =
        normalize_document_email_match_record_type(&request.selected_record_type)
            .ok_or("invalid_document_matching_conflict_record_type")?;
    let selected_record_id = request
        .selected_record_id
        .ok_or("document_matching_conflict_record_required")?;
    let reason = request.reason.trim();
    if reason.is_empty() {
        return Err("document_matching_conflict_reason_required");
    }
    if request.candidates.len() < 2 {
        return Err("document_matching_conflict_candidate_required");
    }
    if request.candidates.len() > 25 {
        return Err("document_matching_conflict_candidate_limit_exceeded");
    }
    let mut candidates = Vec::new();
    let mut seen = HashSet::new();
    for candidate in &request.candidates {
        let normalized = normalize_document_matching_candidate(candidate)
            .map_err(|_| "invalid_document_matching_conflict_candidate")?;
        let key = (
            normalized.linked_record_type.clone(),
            normalized.linked_record_id,
        );
        if seen.insert(key) {
            candidates.push(normalized);
        }
    }
    if !candidates.iter().any(|candidate| {
        candidate.linked_record_type == selected_record_type
            && candidate.linked_record_id == selected_record_id
    }) {
        return Err("document_matching_conflict_selection_not_candidate");
    }
    Ok(NormalizedDocumentMatchingConflictResolution {
        selected_record_type,
        selected_record_id,
        reason: reason.chars().take(500).collect(),
        candidates,
        conflict_state: "resolved".to_string(),
    })
}

fn document_request_reminder_type_is_supported(document_type: &str) -> bool {
    matches!(
        document_type,
        "pod" | "invoice" | "claim_document" | "insurance" | "w_9" | "carrier_packet"
    )
}

fn normalize_document_request_recipient_type(value: &str) -> Option<String> {
    match normalize_document_token(value).as_str() {
        "carrier" | "customer" | "driver" => Some(normalize_document_token(value)),
        "internal" | "internal_user" | "user" => Some("internal_user".to_string()),
        _ => None,
    }
}

fn normalize_document_request_channel(value: Option<&str>) -> Result<String, &'static str> {
    match value.map(normalize_document_token).as_deref() {
        None | Some("") | Some("email") => Ok("email".to_string()),
        Some("portal") | Some("sms") | Some("task") | Some("api") => {
            Ok(normalize_document_token(value.unwrap_or_default()))
        }
        _ => Err("invalid_document_request_channel"),
    }
}

fn normalize_document_request_response_state(value: Option<&str>) -> Result<String, &'static str> {
    match value.map(normalize_document_token).as_deref() {
        None | Some("") | Some("received") => Ok("received".to_string()),
        Some("pending") | Some("requested") | Some("cancelled") | Some("expired") => {
            Ok(normalize_document_token(value.unwrap_or_default()))
        }
        _ => Err("invalid_document_request_response_state"),
    }
}

fn document_request_recipient_is_valid(recipient: &str, channel: &str) -> bool {
    if channel == "email" {
        document_share_recipient_is_valid(recipient, channel)
    } else {
        !recipient.is_empty()
            && recipient.len() <= 320
            && recipient.chars().all(|ch| {
                ch.is_ascii_alphanumeric() || matches!(ch, '@' | '.' | '-' | '_' | '+' | ':' | '#')
            })
    }
}

fn normalize_document_visibility_value(value: &str) -> Option<String> {
    match normalize_document_token(value).as_str() {
        "internal" | "internal_only" => Some("internal".to_string()),
        "customer_visible" | "customer" => Some("customer_visible".to_string()),
        "carrier_visible" | "carrier" => Some("carrier_visible".to_string()),
        "driver_visible" | "driver" => Some("driver_visible".to_string()),
        "accounting_only" | "accounting" => Some("accounting_only".to_string()),
        "compliance_only" | "compliance" => Some("compliance_only".to_string()),
        _ => None,
    }
}

fn document_visibility_allows_recipient(
    visibility: &DocumentVisibilitySummary,
    recipient_type: &str,
) -> bool {
    match normalize_document_share_recipient_type(recipient_type).as_deref() {
        Some("customer") => visibility.customer_visible,
        Some("carrier") => visibility.carrier_visible,
        Some("driver") => visibility.driver_visible,
        Some("accounting") => visibility.accounting_only,
        Some("compliance") => visibility.compliance_only,
        Some("claims") => visibility.customer_visible || visibility.carrier_visible,
        _ => false,
    }
}

fn validate_document_photo_evidence_request(
    request: &DocumentPhotoEvidenceRequest,
) -> Result<NormalizedDocumentPhotoEvidence, &'static str> {
    let evidence_type = normalize_document_photo_evidence_type(&request.evidence_type)?;
    let linked_record_type =
        normalize_document_photo_evidence_link_type(&request.linked_record_type)?;
    if !document_photo_evidence_link_allowed(&evidence_type, &linked_record_type) {
        return Err("invalid_document_photo_evidence_link_type");
    }
    let linked_record_id = request
        .linked_record_id
        .ok_or("document_photo_evidence_record_required")?;
    let review_state =
        normalize_document_photo_evidence_review_state(request.review_state.as_deref())?;
    let note = request
        .note
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>());

    Ok(NormalizedDocumentPhotoEvidence {
        evidence_type,
        linked_record_type,
        linked_record_id,
        review_state,
        note,
    })
}

fn normalize_document_photo_evidence_type(value: &str) -> Result<String, &'static str> {
    match normalize_document_token(value).as_str() {
        "load_stop" | "stop" => Ok("load_stop".to_string()),
        "tracking_event" | "tracking" => Ok("tracking_event".to_string()),
        "osd" | "os&d" | "os_d" | "os_and_d" | "over_short_damaged" => Ok("osd".to_string()),
        "claim" => Ok("claim".to_string()),
        "detention" => Ok("detention".to_string()),
        "accessorial_proof" | "accessorial" => Ok("accessorial_proof".to_string()),
        _ => Err("invalid_document_photo_evidence_type"),
    }
}

fn normalize_document_photo_evidence_link_type(value: &str) -> Result<String, &'static str> {
    match normalize_document_token(value).as_str() {
        "load_stop" | "stop" => Ok("load_stop".to_string()),
        "load" => Ok("load".to_string()),
        "tracking_event" | "tracking" => Ok("tracking_event".to_string()),
        "claim" => Ok("claim".to_string()),
        "task" => Ok("task".to_string()),
        "invoice" => Ok("invoice".to_string()),
        _ => Err("invalid_document_photo_evidence_link_type"),
    }
}

fn document_photo_evidence_link_allowed(evidence_type: &str, linked_record_type: &str) -> bool {
    matches!(
        (evidence_type, linked_record_type),
        ("load_stop", "load_stop")
            | ("load_stop", "load")
            | ("tracking_event", "tracking_event")
            | ("osd", "claim")
            | ("osd", "task")
            | ("osd", "tracking_event")
            | ("claim", "claim")
            | ("detention", "task")
            | ("detention", "load")
            | ("accessorial_proof", "invoice")
            | ("accessorial_proof", "task")
            | ("accessorial_proof", "load")
    )
}

fn normalize_document_photo_evidence_review_state(
    value: Option<&str>,
) -> Result<String, &'static str> {
    match value.map(normalize_document_token).as_deref() {
        None | Some("") | Some("pending_review") | Some("pending") => {
            Ok("pending_review".to_string())
        }
        Some("reviewed") => Ok("reviewed".to_string()),
        Some("approved") => Ok("approved".to_string()),
        Some("rejected") => Ok("rejected".to_string()),
        _ => Err("invalid_document_photo_evidence_review_state"),
    }
}

fn normalize_document_package_type(value: &str) -> Option<String> {
    match normalize_document_token(value).as_str() {
        "billing" | "claims" | "carrier_onboarding" | "customer_request" => {
            Some(normalize_document_token(value))
        }
        "claim" => Some("claims".to_string()),
        "carrier" | "carrier_packet" => Some("carrier_onboarding".to_string()),
        "customer" => Some("customer_request".to_string()),
        _ => None,
    }
}

fn normalize_document_share_recipient_type(value: &str) -> Option<String> {
    match normalize_document_token(value).as_str() {
        "customer" | "carrier" | "driver" | "accounting" | "compliance" | "claims" => {
            Some(normalize_document_token(value))
        }
        "claim" => Some("claims".to_string()),
        _ => None,
    }
}

fn normalize_document_share_channel(value: Option<&str>) -> Result<String, &'static str> {
    match value.map(normalize_document_token).as_deref() {
        None | Some("") | Some("email") => Ok("email".to_string()),
        Some("portal") | Some("api") => Ok(normalize_document_token(value.unwrap_or_default())),
        _ => Err("invalid_document_share_channel"),
    }
}

fn document_share_recipient_is_valid(recipient: &str, channel: &str) -> bool {
    if recipient.is_empty() || recipient.len() > 320 {
        return false;
    }
    if channel == "email" {
        let Some((local, domain)) = recipient.split_once('@') else {
            return false;
        };
        return !local.is_empty()
            && domain.contains('.')
            && domain
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_'));
    }
    recipient
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.' | '@'))
}

fn validate_document_note_update_request(
    request: &DocumentNoteUpdateRequest,
    current_visibility: &str,
    current_note_text: &str,
) -> Result<NormalizedDocumentNoteUpdate, &'static str> {
    let reason = normalize_document_note_reason(
        request.reason.as_deref(),
        "document_note_update_reason_required",
    )?;
    let note = match request.note.as_deref() {
        Some(_) => Some(normalize_document_note_text(
            request.note.as_deref(),
            "document_note_required",
        )?),
        None => None,
    };
    let visibility = match request.visibility.as_deref() {
        Some(_) => Some(normalize_document_note_visibility(
            request.visibility.as_deref(),
        )?),
        None => None,
    };
    if note.is_none() && visibility.is_none() {
        return Err("document_note_update_required");
    }
    let effective_visibility = visibility.as_deref().unwrap_or(current_visibility);
    let effective_note = note.as_deref().unwrap_or(current_note_text);
    if effective_visibility == "external"
        && document_text_contains_sensitive_markers(effective_note)
    {
        return Err("document_note_external_sensitive");
    }
    let external_visible = visibility
        .as_deref()
        .map(|value| value == "external")
        .or_else(|| note.as_deref().map(|_| effective_visibility == "external"));

    Ok(NormalizedDocumentNoteUpdate {
        redacted_note: note.as_deref().map(redact_document_sensitive_text),
        note,
        visibility,
        external_visible,
        reason,
    })
}

fn normalize_document_note_text(
    value: Option<&str>,
    missing_error: &'static str,
) -> Result<String, &'static str> {
    let note = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(missing_error)?;
    Ok(note.chars().take(2_000).collect())
}

fn normalize_document_required_reason(
    value: Option<&str>,
    missing_error: &'static str,
) -> Result<String, &'static str> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(500).collect::<String>())
        .ok_or(missing_error)
}

fn normalize_document_file_name(value: &str) -> Result<String, &'static str> {
    let file_name = value.trim().chars().take(255).collect::<String>();
    if file_name.is_empty() {
        Err("file_name_required")
    } else {
        Ok(file_name)
    }
}

fn normalize_document_note_reason(
    value: Option<&str>,
    missing_error: &'static str,
) -> Result<String, &'static str> {
    let reason = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(missing_error)?;
    Ok(reason.chars().take(500).collect())
}

fn normalize_document_note_visibility(value: Option<&str>) -> Result<String, &'static str> {
    match value.map(normalize_document_token).as_deref() {
        None | Some("") | Some("internal") => Ok("internal".to_string()),
        Some("review") | Some("review_note") | Some("controlled_review") => {
            Ok("review".to_string())
        }
        Some("external") | Some("customer_visible") | Some("public") => Ok("external".to_string()),
        _ => Err("invalid_document_note_visibility"),
    }
}

fn normalize_document_legal_hold_type(value: &str) -> Option<String> {
    match normalize_document_token(value).as_str() {
        "legal" | "litigation" | "lawsuit" => Some("legal".to_string()),
        "audit" | "regulatory" | "compliance" => Some("audit".to_string()),
        "claim" | "claims" => Some("claim".to_string()),
        "billing" | "invoice" | "payment" => Some("billing".to_string()),
        "customer_dispute" | "dispute" | "customer" => Some("customer_dispute".to_string()),
        _ => None,
    }
}

fn document_legal_hold_blocks_destructive_action(
    legal_hold: Option<&DocumentLegalHoldRecord>,
) -> Result<(), &'static str> {
    if legal_hold.is_some_and(|hold| hold.legal_hold) {
        Err("document_legal_hold_active")
    } else {
        Ok(())
    }
}

fn validate_document_lifecycle_request(
    action: &'static str,
    request: &DocumentLifecycleRequest,
) -> Result<NormalizedDocumentLifecycleAction, &'static str> {
    let reason = request.reason.trim();
    if reason.is_empty() {
        return Err("document_lifecycle_reason_required");
    }
    let (action, status, operation) = match action {
        "archive" => ("archive", "archived", "document_archived"),
        "delete" => ("delete", "deleted", "document_deleted"),
        "restore" => ("restore", "restored", "document_restored"),
        _ => return Err("invalid_document_lifecycle_action"),
    };
    Ok(NormalizedDocumentLifecycleAction {
        action,
        status,
        operation,
        reason: reason.chars().take(500).collect(),
    })
}

fn document_lifecycle_status_allows_action(
    status: &str,
    action: &NormalizedDocumentLifecycleAction,
) -> Result<(), &'static str> {
    let status = normalize_document_token(status);
    match action.action {
        "archive" if matches!(status.as_str(), "archived" | "deleted" | "purged") => {
            Err("document_lifecycle_state_conflict")
        }
        "delete" if matches!(status.as_str(), "deleted" | "purged") => {
            Err("document_lifecycle_state_conflict")
        }
        "restore" if !matches!(status.as_str(), "archived" | "deleted") => {
            Err("document_restore_state_invalid")
        }
        "restore" if status == "purged" => Err("document_restore_not_allowed"),
        _ => Ok(()),
    }
}

async fn document_lifecycle_policy(
    db: &PgPool,
    company_name: &str,
    document: &DocumentRecord,
    action: &NormalizedDocumentLifecycleAction,
) -> Result<(), &'static str> {
    document_lifecycle_status_allows_action(&document.status, action)?;
    if matches!(action.action, "archive" | "delete") {
        let legal_hold = fetch_document_legal_hold(db, company_name, document.id)
            .await
            .map_err(|_| "document_lifecycle_query_failed")?;
        document_legal_hold_blocks_destructive_action(legal_hold.as_ref())?;
    }
    if action.action == "delete" {
        let retention = fetch_document_retention(db, company_name, document.id)
            .await
            .map_err(|_| "document_lifecycle_query_failed")?;
        if let Some(retention) = retention {
            if !retention.purge_allowed {
                return Err("document_retention_not_satisfied");
            }
        }
    }
    Ok(())
}

async fn fetch_document_legal_hold(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<Option<DocumentLegalHoldRecord>, sqlx::Error> {
    sqlx::query_as::<_, DocumentLegalHoldRecord>(
        r#"
        select document_id, legal_hold, reason, release_reason, hold_type,
               updated_by_email, updated_at
        from document_legal_holds
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_optional(db)
    .await
}

async fn fetch_document_retention(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<Option<DocumentRetentionRecord>, sqlx::Error> {
    sqlx::query_as::<_, DocumentRetentionRecord>(
        r#"
        select document_id, retention_class, retention_until, legal_hold, purge_allowed,
               purge_block_reason, policy_reason, updated_by_email, updated_at
        from document_retention_policies
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_optional(db)
    .await
}

async fn upsert_document_purge_record(
    db: &PgPool,
    company_name: &str,
    purge: &DocumentPurgeRecord,
) -> Result<DocumentPurgeRecord, sqlx::Error> {
    sqlx::query_as::<_, DocumentPurgeRecord>(
        r#"
        insert into document_purge_actions (
            company_name, document_id, purge_state, block_reason,
            retention_class, retention_until, legal_hold, reason,
            purged_by_email, purged_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        on conflict (company_name, document_id)
        do update set
            purge_state = excluded.purge_state,
            block_reason = excluded.block_reason,
            retention_class = excluded.retention_class,
            retention_until = excluded.retention_until,
            legal_hold = excluded.legal_hold,
            reason = excluded.reason,
            purged_by_email = excluded.purged_by_email,
            purged_at = excluded.purged_at
        returning document_id, purge_state, block_reason, retention_class,
                  retention_until, legal_hold, reason, purged_by_email, purged_at
        "#,
    )
    .bind(company_name)
    .bind(purge.document_id)
    .bind(&purge.purge_state)
    .bind(purge.block_reason.as_deref())
    .bind(&purge.retention_class)
    .bind(purge.retention_until)
    .bind(purge.legal_hold)
    .bind(&purge.reason)
    .bind(&purge.purged_by_email)
    .bind(purge.purged_at)
    .fetch_one(db)
    .await
}

async fn document_restore_status(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Option<String> {
    sqlx::query_scalar::<_, String>(
        r#"
        select previous_status
        from document_lifecycle_actions
        where company_name = $1
          and document_id = $2
          and action in ('archive', 'delete')
        order by acted_at desc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_optional(db)
    .await
    .ok()
    .flatten()
    .filter(|status| {
        !matches!(
            normalize_document_token(status).as_str(),
            "archived" | "deleted" | "purged"
        )
    })
}

async fn insert_document_lifecycle_action(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
    action: &str,
    previous_status: &str,
    new_status: &str,
    reason: &str,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into document_lifecycle_actions (
            id, company_name, document_id, action, previous_status, new_status,
            reason, acted_by_user_id, acted_by_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(document_id)
    .bind(action)
    .bind(previous_status)
    .bind(new_status)
    .bind(reason)
    .bind(user.id)
    .bind(&user.email)
    .execute(db)
    .await
    .map(|_| ())
}

async fn insert_document_external_share(
    db: &PgPool,
    company_name: &str,
    document: &DocumentRecord,
    share: &DocumentShareResponse,
    note: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into document_external_shares (
            id, company_name, document_id, recipient_type, recipient, channel,
            delivery_state, sent_at, actor_email, message_id, note,
            redaction_policy, watermark_code
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
        "#,
    )
    .bind(share.share_id)
    .bind(company_name)
    .bind(document.id)
    .bind(&share.recipient_type)
    .bind(&share.recipient)
    .bind(&share.channel)
    .bind(&share.delivery_state)
    .bind(share.sent_at)
    .bind(&share.actor)
    .bind(&share.message_id)
    .bind(note)
    .bind(share.redaction.policy)
    .bind(share.watermark.code)
    .execute(db)
    .await
    .map(|_| ())
}

async fn insert_document_package(
    db: &PgPool,
    company_name: &str,
    package: &DocumentPackageResponse,
) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query(
        r#"
        insert into document_packages (
            id, company_name, package_name, package_type, package_state,
            document_count, created_by_email, reason, created_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(package.package_id)
    .bind(company_name)
    .bind(&package.package_name)
    .bind(&package.package_type)
    .bind(package.package_state)
    .bind(package.document_count as i32)
    .bind(&package.created_by)
    .bind(package.reason.as_deref())
    .bind(package.created_at)
    .execute(&mut *tx)
    .await?;

    for item in &package.documents {
        sqlx::query(
            r#"
            insert into document_package_items (
                id, company_name, package_id, package_order, document_id,
                file_name, document_type, document_status, redaction_policy, watermark_code
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(package.package_id)
        .bind(item.package_order)
        .bind(item.document_id)
        .bind(&item.file_name)
        .bind(&item.document_type)
        .bind(&item.status)
        .bind(item.redaction.policy)
        .bind(item.watermark.code)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await
}

async fn insert_document_split_operation(
    db: &PgPool,
    company_name: &str,
    split: &DocumentSplitResponse,
) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query(
        r#"
        insert into document_derived_operations (
            id, company_name, operation_type, source_document_id, result_document_id,
            reason, created_at
        )
        values ($1, $2, 'split', $3, null, $4, now())
        "#,
    )
    .bind(split.operation_id)
    .bind(company_name)
    .bind(split.source_document_id)
    .bind(&split.reason)
    .execute(&mut *tx)
    .await?;

    for item in &split.derived_documents {
        insert_derived_document_row(&mut tx, company_name, &item.document).await?;
        sqlx::query(
            r#"
            insert into document_derived_operation_items (
                id, company_name, operation_id, source_document_id, result_document_id,
                item_order, page_start, page_end
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(split.operation_id)
        .bind(split.source_document_id)
        .bind(item.document.id)
        .bind(item.package_order)
        .bind(item.page_start)
        .bind(item.page_end)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await
}

async fn insert_document_merge_operation(
    db: &PgPool,
    company_name: &str,
    merge: &DocumentMergeResponse,
) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    insert_derived_document_row(&mut tx, company_name, &merge.merged_document).await?;
    sqlx::query(
        r#"
        insert into document_derived_operations (
            id, company_name, operation_type, source_document_id, result_document_id,
            reason, created_at
        )
        values ($1, $2, 'merge', null, $3, $4, now())
        "#,
    )
    .bind(merge.operation_id)
    .bind(company_name)
    .bind(merge.merged_document.id)
    .bind(&merge.reason)
    .execute(&mut *tx)
    .await?;

    for (index, document_id) in merge.source_document_ids.iter().enumerate() {
        sqlx::query(
            r#"
            insert into document_derived_operation_items (
                id, company_name, operation_id, source_document_id, result_document_id,
                item_order, page_start, page_end
            )
            values ($1, $2, $3, $4, $5, $6, null, null)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(merge.operation_id)
        .bind(*document_id)
        .bind(merge.merged_document.id)
        .bind((index + 1) as i32)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await
}

async fn insert_derived_document_row(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    document: &DocumentRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into documents (
            id, company_name, entity_type, entity_id, file_name, document_type,
            status, virus_scan_status, source, external_source_id, received_at,
            created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
        "#,
    )
    .bind(document.id)
    .bind(company_name)
    .bind(&document.entity_type)
    .bind(document.entity_id)
    .bind(&document.file_name)
    .bind(&document.document_type)
    .bind(&document.status)
    .bind(&document.virus_scan_status)
    .bind(&document.source)
    .bind(document.external_source_id.as_deref())
    .bind(document.received_at)
    .bind(document.created_at)
    .bind(document.updated_at)
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

async fn upsert_document_photo_metadata(
    db: &PgPool,
    company_name: &str,
    metadata: &DocumentPhotoMetadataRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into document_photo_metadata (
            company_name, document_id, captured_at, location_latitude, location_longitude,
            source, uploader, exif_policy, exif_present, exif_preserved, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        on conflict (company_name, document_id) do update set
            captured_at = excluded.captured_at,
            location_latitude = excluded.location_latitude,
            location_longitude = excluded.location_longitude,
            source = excluded.source,
            uploader = excluded.uploader,
            exif_policy = excluded.exif_policy,
            exif_present = excluded.exif_present,
            exif_preserved = excluded.exif_preserved,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(company_name)
    .bind(metadata.document_id)
    .bind(metadata.captured_at)
    .bind(metadata.location_latitude)
    .bind(metadata.location_longitude)
    .bind(&metadata.source)
    .bind(&metadata.uploader)
    .bind(&metadata.exif_policy)
    .bind(metadata.exif_present)
    .bind(metadata.exif_preserved)
    .bind(metadata.updated_at)
    .execute(db)
    .await
    .map(|_| ())
}

async fn upsert_document_photo_evidence(
    db: &PgPool,
    company_name: &str,
    evidence: &DocumentPhotoEvidenceRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into document_photo_evidence (
            company_name, document_id, evidence_type, linked_record_type, linked_record_id,
            review_state, note, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        on conflict (company_name, document_id) do update set
            evidence_type = excluded.evidence_type,
            linked_record_type = excluded.linked_record_type,
            linked_record_id = excluded.linked_record_id,
            review_state = excluded.review_state,
            note = excluded.note,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(company_name)
    .bind(evidence.document_id)
    .bind(&evidence.evidence_type)
    .bind(&evidence.linked_record_type)
    .bind(evidence.linked_record_id)
    .bind(&evidence.review_state)
    .bind(&evidence.note)
    .bind(evidence.updated_at)
    .execute(db)
    .await
    .map(|_| ())
}

async fn upsert_document_quality(
    db: &PgPool,
    company_name: &str,
    quality: &DocumentQualityCheckRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into document_quality_checks (
            company_name, document_id, unreadable_scan, missing_pages, wrong_document_type,
            blank_file, low_confidence_ocr, ocr_confidence, quality_score, quality_state,
            review_state, failure_codes, failure_reason, checked_by_email, checked_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
        on conflict (company_name, document_id) do update set
            unreadable_scan = excluded.unreadable_scan,
            missing_pages = excluded.missing_pages,
            wrong_document_type = excluded.wrong_document_type,
            blank_file = excluded.blank_file,
            low_confidence_ocr = excluded.low_confidence_ocr,
            ocr_confidence = excluded.ocr_confidence,
            quality_score = excluded.quality_score,
            quality_state = excluded.quality_state,
            review_state = excluded.review_state,
            failure_codes = excluded.failure_codes,
            failure_reason = excluded.failure_reason,
            checked_by_email = excluded.checked_by_email,
            checked_at = excluded.checked_at,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(company_name)
    .bind(quality.document_id)
    .bind(quality.unreadable_scan)
    .bind(quality.missing_pages)
    .bind(quality.wrong_document_type)
    .bind(quality.blank_file)
    .bind(quality.low_confidence_ocr)
    .bind(quality.ocr_confidence)
    .bind(quality.quality_score)
    .bind(&quality.quality_state)
    .bind(&quality.review_state)
    .bind(&quality.failure_codes)
    .bind(quality.failure_reason.as_deref())
    .bind(&quality.checked_by_email)
    .bind(quality.checked_at)
    .bind(quality.updated_at)
    .execute(db)
    .await
    .map(|_| ())
}

async fn route_document_quality_failure_to_review(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update documents
        set status = 'needs_review',
            updated_at = now()
        where company_name = $1
          and id = $2
          and status not in ('archived', 'deleted', 'purged', 'legal_hold')
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .execute(db)
    .await
    .map(|_| ())
}

async fn upsert_document_review_assignment(
    db: &PgPool,
    company_name: &str,
    assignment: &DocumentReviewAssignmentRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into document_review_assignments (
            company_name, document_id, owner_user_id, due_at, queue, priority,
            sla_state, escalated, escalated_at, escalated_queue, note,
            assigned_by_email, assigned_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
        on conflict (company_name, document_id) do update set
            owner_user_id = excluded.owner_user_id,
            due_at = excluded.due_at,
            queue = excluded.queue,
            priority = excluded.priority,
            sla_state = excluded.sla_state,
            escalated = excluded.escalated,
            escalated_at = excluded.escalated_at,
            escalated_queue = excluded.escalated_queue,
            note = excluded.note,
            assigned_by_email = excluded.assigned_by_email,
            assigned_at = excluded.assigned_at,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(company_name)
    .bind(assignment.document_id)
    .bind(assignment.owner_user_id)
    .bind(assignment.due_at)
    .bind(&assignment.queue)
    .bind(&assignment.priority)
    .bind(&assignment.sla_state)
    .bind(assignment.escalated)
    .bind(assignment.escalated_at)
    .bind(&assignment.escalated_queue)
    .bind(assignment.note.as_deref())
    .bind(&assignment.assigned_by_email)
    .bind(assignment.assigned_at)
    .bind(assignment.updated_at)
    .execute(db)
    .await
    .map(|_| ())
}

async fn route_document_review_assignment_to_review(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update documents
        set status = 'needs_review',
            updated_at = now()
        where company_name = $1
          and id = $2
          and status not in ('archived', 'deleted', 'purged', 'legal_hold')
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .execute(db)
    .await
    .map(|_| ())
}

async fn upsert_document_visibility(
    db: &PgPool,
    company_name: &str,
    visibility: &DocumentVisibilityRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into document_visibility_policies (
            company_name, document_id, visibility, customer_visible, carrier_visible,
            driver_visible, accounting_only, compliance_only, blocks_external_share,
            reason, updated_by_email, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        on conflict (company_name, document_id) do update set
            visibility = excluded.visibility,
            customer_visible = excluded.customer_visible,
            carrier_visible = excluded.carrier_visible,
            driver_visible = excluded.driver_visible,
            accounting_only = excluded.accounting_only,
            compliance_only = excluded.compliance_only,
            blocks_external_share = excluded.blocks_external_share,
            reason = excluded.reason,
            updated_by_email = excluded.updated_by_email,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(company_name)
    .bind(visibility.document_id)
    .bind(&visibility.visibility)
    .bind(visibility.customer_visible)
    .bind(visibility.carrier_visible)
    .bind(visibility.driver_visible)
    .bind(visibility.accounting_only)
    .bind(visibility.compliance_only)
    .bind(visibility.blocks_external_share)
    .bind(visibility.reason.as_deref())
    .bind(&visibility.updated_by_email)
    .bind(visibility.updated_at)
    .execute(db)
    .await
    .map(|_| ())
}

async fn insert_document_request(
    db: &PgPool,
    company_name: &str,
    request: &DocumentRequestRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into document_requests (
            id, company_name, recipient_type, recipient, channel, linked_record_type,
            linked_record_id, requested_document_types, message, response_state,
            requested_by_email, requested_at, responded_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
        "#,
    )
    .bind(request.id)
    .bind(company_name)
    .bind(&request.recipient_type)
    .bind(&request.recipient)
    .bind(&request.channel)
    .bind(&request.linked_record_type)
    .bind(request.linked_record_id)
    .bind(&request.requested_document_types)
    .bind(request.message.as_deref())
    .bind(&request.response_state)
    .bind(&request.requested_by_email)
    .bind(request.requested_at)
    .bind(request.responded_at)
    .bind(request.updated_at)
    .execute(db)
    .await
    .map(|_| ())
}

async fn fetch_document_request_response(
    db: &PgPool,
    company_name: &str,
    request_id: Uuid,
) -> Result<Option<DocumentRequestResponse>, sqlx::Error> {
    let Some(request) = sqlx::query_as::<_, DocumentRequestRecord>(
        r#"
        select id, recipient_type, recipient, channel, linked_record_type, linked_record_id,
               requested_document_types, message, response_state, requested_by_email,
               requested_at, responded_at, updated_at
        from document_requests
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(request_id)
    .fetch_optional(db)
    .await?
    else {
        return Ok(None);
    };
    let linked_document_ids = sqlx::query_scalar::<_, Uuid>(
        r#"
        select document_id
        from document_request_documents
        where company_name = $1
          and request_id = $2
        order by linked_at asc, document_id asc
        "#,
    )
    .bind(company_name)
    .bind(request_id)
    .fetch_all(db)
    .await?;
    Ok(Some(DocumentRequestResponse {
        request,
        linked_document_ids,
    }))
}

async fn link_document_request_rows(
    db: &PgPool,
    company_name: &str,
    request_id: Uuid,
    link: &NormalizedDocumentRequestLink,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    for document_id in &link.document_ids {
        sqlx::query(
            r#"
            insert into document_request_documents (
                company_name, request_id, document_id, linked_by_email
            )
            values ($1, $2, $3, $4)
            on conflict (company_name, request_id, document_id) do update set
                linked_by_email = excluded.linked_by_email,
                linked_at = now()
            "#,
        )
        .bind(company_name)
        .bind(request_id)
        .bind(document_id)
        .bind(&user.email)
        .execute(db)
        .await?;
    }
    sqlx::query(
        r#"
        update document_requests
        set response_state = $3,
            responded_at = now(),
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(request_id)
    .bind(&link.response_state)
    .execute(db)
    .await
    .map(|_| ())
}

async fn fetch_last_document_request_reminder_at(
    db: &PgPool,
    company_name: &str,
    request_id: Uuid,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar::<_, DateTime<Utc>>(
        r#"
        select sent_at
        from document_request_reminders
        where company_name = $1
          and request_id = $2
        order by sent_at desc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(request_id)
    .fetch_optional(db)
    .await
}

async fn insert_document_request_reminder(
    db: &PgPool,
    company_name: &str,
    reminder: &DocumentRequestReminderRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into document_request_reminders (
            id, company_name, request_id, recipient_type, recipient, channel,
            document_types, delivery_state, reminder_count, rate_limited_until,
            note, sent_by_email, sent_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
        "#,
    )
    .bind(reminder.id)
    .bind(company_name)
    .bind(reminder.request_id)
    .bind(&reminder.recipient_type)
    .bind(&reminder.recipient)
    .bind(&reminder.channel)
    .bind(&reminder.document_types)
    .bind(&reminder.delivery_state)
    .bind(reminder.reminder_count)
    .bind(reminder.rate_limited_until)
    .bind(reminder.note.as_deref())
    .bind(&reminder.sent_by_email)
    .bind(reminder.sent_at)
    .execute(db)
    .await
    .map(|_| ())
}

async fn fetch_document_matching_confidence(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<Option<DocumentMatchingConfidenceRecord>, sqlx::Error> {
    sqlx::query_as::<_, DocumentMatchingConfidenceRecord>(
        r#"
        select document_id, threshold, match_state, review_state, top_confidence,
               matched_record_type, matched_record_id, match_reason, candidates,
               review_required, note, updated_by_email, updated_at
        from document_matching_confidence
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_optional(db)
    .await
}

async fn upsert_document_matching_confidence(
    db: &PgPool,
    company_name: &str,
    matching: &DocumentMatchingConfidenceRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into document_matching_confidence (
            company_name, document_id, threshold, match_state, review_state,
            top_confidence, matched_record_type, matched_record_id, match_reason,
            candidates, review_required, note, updated_by_email, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
        on conflict (company_name, document_id) do update set
            threshold = excluded.threshold,
            match_state = excluded.match_state,
            review_state = excluded.review_state,
            top_confidence = excluded.top_confidence,
            matched_record_type = excluded.matched_record_type,
            matched_record_id = excluded.matched_record_id,
            match_reason = excluded.match_reason,
            candidates = excluded.candidates,
            review_required = excluded.review_required,
            note = excluded.note,
            updated_by_email = excluded.updated_by_email,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(company_name)
    .bind(matching.document_id)
    .bind(matching.threshold)
    .bind(&matching.match_state)
    .bind(&matching.review_state)
    .bind(matching.top_confidence)
    .bind(matching.matched_record_type.as_deref())
    .bind(matching.matched_record_id)
    .bind(matching.match_reason.as_deref())
    .bind(&matching.candidates)
    .bind(matching.review_required)
    .bind(matching.note.as_deref())
    .bind(&matching.updated_by_email)
    .bind(matching.updated_at)
    .execute(db)
    .await
    .map(|_| ())
}

async fn route_document_matching_confidence_state(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
    matching: &DocumentMatchingConfidenceRecord,
) -> Result<(), sqlx::Error> {
    if matching.match_state == "auto_linked" {
        sqlx::query(
            r#"
            update documents
            set entity_type = $3,
                entity_id = $4,
                status = case
                    when status in ('archived', 'deleted', 'purged', 'legal_hold') then status
                    else 'uploaded'
                end,
                updated_at = now()
            where company_name = $1
              and id = $2
            "#,
        )
        .bind(company_name)
        .bind(document_id)
        .bind(matching.matched_record_type.as_deref())
        .bind(matching.matched_record_id)
        .execute(db)
        .await
        .map(|_| ())
    } else {
        sqlx::query(
            r#"
            update documents
            set status = case
                    when status in ('archived', 'deleted', 'purged', 'legal_hold') then status
                    else 'needs_review'
                end,
                updated_at = now()
            where company_name = $1
              and id = $2
            "#,
        )
        .bind(company_name)
        .bind(document_id)
        .execute(db)
        .await
        .map(|_| ())
    }
}

async fn fetch_document_matching_conflict_resolution(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<Option<DocumentMatchingConflictResolutionRecord>, sqlx::Error> {
    sqlx::query_as::<_, DocumentMatchingConflictResolutionRecord>(
        r#"
        select document_id, selected_record_type, selected_record_id, reason, candidates,
               conflict_state, resolved_by_email, resolved_at
        from document_matching_conflict_resolutions
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_optional(db)
    .await
}

async fn upsert_document_matching_conflict_resolution(
    db: &PgPool,
    company_name: &str,
    resolution: &DocumentMatchingConflictResolutionRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into document_matching_conflict_resolutions (
            company_name, document_id, selected_record_type, selected_record_id,
            reason, candidates, conflict_state, resolved_by_email, resolved_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        on conflict (company_name, document_id) do update set
            selected_record_type = excluded.selected_record_type,
            selected_record_id = excluded.selected_record_id,
            reason = excluded.reason,
            candidates = excluded.candidates,
            conflict_state = excluded.conflict_state,
            resolved_by_email = excluded.resolved_by_email,
            resolved_at = excluded.resolved_at
        "#,
    )
    .bind(company_name)
    .bind(resolution.document_id)
    .bind(&resolution.selected_record_type)
    .bind(resolution.selected_record_id)
    .bind(&resolution.reason)
    .bind(&resolution.candidates)
    .bind(&resolution.conflict_state)
    .bind(&resolution.resolved_by_email)
    .bind(resolution.resolved_at)
    .execute(db)
    .await
    .map(|_| ())
}

async fn route_document_matching_conflict_resolution(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
    resolution: &DocumentMatchingConflictResolutionRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update documents
        set entity_type = $3,
            entity_id = $4,
            status = case
                when status in ('archived', 'deleted', 'purged', 'legal_hold') then status
                else 'uploaded'
            end,
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .bind(&resolution.selected_record_type)
    .bind(resolution.selected_record_id)
    .execute(db)
    .await
    .map(|_| ())
}

async fn fetch_document_correction(
    db: &PgPool,
    company_name: &str,
    original_document_id: Uuid,
) -> Result<Option<DocumentCorrectionRecord>, sqlx::Error> {
    sqlx::query_as::<_, DocumentCorrectionRecord>(
        r#"
        select original_document_id, original_status, corrected_version_id,
               correction_request_id, reason, supplied_by, original_preserved,
               correction_state, recorded_by_email, recorded_at
        from document_corrections
        where company_name = $1
          and original_document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(original_document_id)
    .fetch_optional(db)
    .await
}

async fn document_version_exists(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
    version_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from document_versions
            where company_name = $1
              and document_id = $2
              and id = $3
        )
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .bind(version_id)
    .fetch_one(db)
    .await
}

async fn document_correction_request_exists(
    db: &PgPool,
    company_name: &str,
    correction_request_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from document_requests
            where company_name = $1
              and id = $2
        )
        "#,
    )
    .bind(company_name)
    .bind(correction_request_id)
    .fetch_one(db)
    .await
}

async fn upsert_document_correction(
    db: &PgPool,
    company_name: &str,
    correction: &DocumentCorrectionRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into document_corrections (
            company_name, original_document_id, original_status, corrected_version_id,
            correction_request_id, reason, supplied_by, original_preserved,
            correction_state, recorded_by_email, recorded_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        on conflict (company_name, original_document_id) do update set
            original_status = excluded.original_status,
            corrected_version_id = excluded.corrected_version_id,
            correction_request_id = excluded.correction_request_id,
            reason = excluded.reason,
            supplied_by = excluded.supplied_by,
            original_preserved = excluded.original_preserved,
            correction_state = excluded.correction_state,
            recorded_by_email = excluded.recorded_by_email,
            recorded_at = excluded.recorded_at
        "#,
    )
    .bind(company_name)
    .bind(correction.original_document_id)
    .bind(&correction.original_status)
    .bind(correction.corrected_version_id)
    .bind(correction.correction_request_id)
    .bind(&correction.reason)
    .bind(&correction.supplied_by)
    .bind(correction.original_preserved)
    .bind(&correction.correction_state)
    .bind(&correction.recorded_by_email)
    .bind(correction.recorded_at)
    .execute(db)
    .await
    .map(|_| ())
}

async fn document_ids_exist(
    db: &PgPool,
    company_name: &str,
    document_ids: &[Uuid],
) -> Result<bool, sqlx::Error> {
    let count = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from documents
        where company_name = $1
          and id = any($2)
        "#,
    )
    .bind(company_name)
    .bind(document_ids)
    .fetch_one(db)
    .await?;
    Ok(count == document_ids.len() as i64)
}

fn document_expiration_status(
    expiration_date: Option<NaiveDate>,
    alert_days_before: i32,
    today: NaiveDate,
) -> &'static str {
    let Some(expiration_date) = expiration_date else {
        return "missing";
    };
    if expiration_date < today {
        "expired"
    } else if expiration_date <= today + Duration::days(alert_days_before as i64) {
        "expiring"
    } else {
        "valid"
    }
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

fn normalize_document_email_message_id(value: &str) -> Option<String> {
    let value = value.trim().trim_matches(['<', '>']);
    if value.is_empty() || value.len() > 200 {
        return None;
    }
    value
        .chars()
        .all(|ch| {
            ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.' | '/' | '#' | '@')
        })
        .then(|| value.to_string())
}

fn normalize_document_email_sender(value: &str) -> Option<String> {
    let value = value.trim().to_ascii_lowercase();
    if value.len() > 254 || value.matches('@').count() != 1 {
        return None;
    }
    let (local, domain) = value.split_once('@')?;
    if local.is_empty()
        || domain.len() < 3
        || !domain.contains('.')
        || !value.chars().all(|ch| {
            ch.is_ascii_alphanumeric() || matches!(ch, '@' | '.' | '-' | '_' | '+' | '%' | '\'')
        })
    {
        None
    } else {
        Some(value)
    }
}

fn normalize_document_stloads_source_id(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 200 {
        return None;
    }
    value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.' | '/' | '#'))
        .then(|| value.to_string())
}

fn normalize_document_stloads_url(value: Option<&str>) -> Result<Option<String>, &'static str> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if value.len() > 500
        || !(value.starts_with("https://") || value.starts_with("http://"))
        || value.chars().any(char::is_whitespace)
    {
        Err("invalid_document_stloads_url")
    } else {
        Ok(Some(value.to_string()))
    }
}

fn normalize_document_external_source_id(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if value.len() > 200 {
        return Err("invalid_document_external_source_id");
    }
    if value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.' | '/' | '#'))
    {
        Ok(Some(value.to_string()))
    } else {
        Err("invalid_document_external_source_id")
    }
}

fn normalize_document_received_at(value: Option<&str>) -> Result<DateTime<Utc>, &'static str> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(Utc::now());
    };
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|_| "invalid_document_received_at")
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

fn document_type_label(value: &str) -> &'static str {
    match normalize_document_token(value).as_str() {
        "bol" => "BOL",
        "pod" => "POD",
        "rate_confirmation" => "Rate confirmation",
        "invoice" => "Invoice",
        "lumper_receipt" => "Lumper receipt",
        "scale_ticket" => "Scale ticket",
        "accessorial_proof" => "Accessorial proof",
        "carrier_packet" => "Carrier packet",
        "insurance" => "Insurance",
        "w_9" | "w9" => "W-9",
        "claim_document" => "Claim document",
        "photo" => "Photo",
        "email_attachment" => "Email attachment",
        _ => "Document",
    }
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

fn document_immutable_original_metadata(
    company_name: &str,
    document_id: Uuid,
    file_name: &str,
    content_type: &str,
    file_size_bytes: i64,
    file_hash: Option<&str>,
) -> DocumentImmutableOriginalMetadata {
    let file_hash = file_hash
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase());
    let object_hash = file_hash.as_deref().unwrap_or("unhashed");
    DocumentImmutableOriginalMetadata {
        original_file_name: file_name.trim().to_string(),
        content_type: content_type.trim().to_ascii_lowercase(),
        file_size_bytes,
        file_hash: file_hash.clone(),
        original_object_key: format!(
            "documents/{}/{}/original/{}",
            document_storage_company_slug(company_name),
            document_id,
            object_hash
        ),
    }
}

fn document_storage_company_slug(company_name: &str) -> String {
    let slug = company_name
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");
    if slug.is_empty() {
        "company".to_string()
    } else {
        slug
    }
}

fn document_immutable_version_object_key(
    company_name: &str,
    document_id: Uuid,
    version_number: i32,
    version_id: Uuid,
) -> String {
    format!(
        "documents/{}/{}/versions/{}/{}",
        document_storage_company_slug(company_name),
        document_id,
        version_number,
        version_id
    )
}

fn document_storage_contract(
    company_name: &str,
    document_id: Uuid,
    immutable_object_key: &str,
    content_type: &str,
    file_size_bytes: i64,
    file_hash: Option<&str>,
) -> Result<DocumentStorageContract, &'static str> {
    document_storage_contract_for_object(
        company_name,
        document_id,
        immutable_object_key,
        content_type,
        file_size_bytes,
        file_hash,
        true,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
fn document_storage_contract_for_object(
    company_name: &str,
    document_id: Uuid,
    immutable_object_key: &str,
    content_type: &str,
    file_size_bytes: i64,
    file_hash: Option<&str>,
    immutable_original: bool,
    version_number: Option<i32>,
) -> Result<DocumentStorageContract, &'static str> {
    let tenant = document_storage_company_slug(company_name);
    let expected_prefix = format!("documents/{tenant}/");
    if !immutable_object_key.starts_with(&expected_prefix) {
        return Err("document_storage_key_tenant_scope_invalid");
    }
    let object_key = format!("tenants/{tenant}/{immutable_object_key}");
    let mut metadata = json!({
        "document_id": document_id.to_string(),
        "company": tenant,
        "content_type": content_type.trim().to_ascii_lowercase(),
        "file_size_bytes": file_size_bytes,
        "file_hash": file_hash.map(|value| value.trim().to_ascii_lowercase()),
        "immutable_original": immutable_original,
    });
    if let Some(version_number) = version_number {
        metadata["version_number"] = json!(version_number);
    }
    Ok(DocumentStorageContract {
        bucket: "sabertms-documents",
        object_key,
        signed_url_policy: "session_scoped_15m",
        encryption: "AES256",
        metadata,
    })
}

fn document_signed_url(
    company_name: &str,
    document_id: Uuid,
    user: &AuthUser,
    action: &str,
    object_key: &str,
    now: DateTime<Utc>,
) -> DocumentSignedUrl {
    let action = normalize_document_token(action);
    let expires_at = now + Duration::minutes(15);
    let tenant = document_storage_company_slug(company_name);
    let url = format!(
        "/api/documents/{}/signed-url?tenant={}&action={}&user={}&object={}&expires={}",
        document_id,
        urlencoding::encode(&tenant),
        urlencoding::encode(&action),
        user.id,
        urlencoding::encode(object_key),
        urlencoding::encode(&expires_at.to_rfc3339())
    );
    DocumentSignedUrl {
        url,
        expires_at,
        action,
    }
}

fn document_signed_url_object_key(company_name: &str, document_id: Uuid) -> String {
    let tenant = document_storage_company_slug(company_name);
    format!("tenants/{tenant}/documents/{tenant}/{document_id}/original/unhashed")
}

fn document_original_bytes_mutation_allowed(action: &str) -> bool {
    matches!(
        normalize_document_token(action).as_str(),
        "version_created" | "derived_file_created"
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
        "load_stop" => {
            "select exists(
                select 1
                from load_appointments
                where company_name = $1
                  and id = $2
            )"
        }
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

async fn photo_evidence_linked_record_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    linked_record_type: &str,
    linked_record_id: Uuid,
) -> Result<bool, sqlx::Error> {
    linked_record_exists(db, company_name, linked_record_type, linked_record_id).await
}

async fn verified_document_email_match(
    db: &sqlx::PgPool,
    company_name: &str,
    attachment: &NormalizedDocumentEmailAttachment,
) -> Result<Option<NormalizedDocumentEmailMatchCandidate>, sqlx::Error> {
    for candidate in &attachment.match_candidates {
        if attachment
            .selected_match
            .as_ref()
            .is_none_or(|selected| candidate.confidence < selected.confidence)
        {
            break;
        }
        if linked_record_exists(
            db,
            company_name,
            &candidate.linked_record_type,
            candidate.linked_record_id,
        )
        .await?
        {
            return Ok(Some(candidate.clone()));
        }
    }
    Ok(None)
}

async fn stloads_document_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    stloads_document_id: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from documents
            where company_name = $1
              and source = 'stloads'
              and external_source_id = $2
        )
        "#,
    )
    .bind(company_name)
    .bind(stloads_document_id)
    .fetch_one(db)
    .await
}

async fn billing_handoff_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    document_ids: &[Uuid],
) -> Result<Vec<DocumentRecord>, sqlx::Error> {
    sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, entity_type, entity_id, file_name, document_type, status,
               coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
               coalesce(nullif(source, ''), 'upload') as source,
               external_source_id,
               coalesce(received_at, created_at) as received_at,
               created_at, updated_at
        from documents
        where company_name = $1
          and id = any($2)
        order by created_at desc, id
        "#,
    )
    .bind(company_name)
    .bind(document_ids)
    .fetch_all(db)
    .await
}

async fn compliance_handoff_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    document_ids: &[Uuid],
) -> Result<Vec<(DocumentRecord, Option<String>)>, sqlx::Error> {
    let rows = sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, entity_type, entity_id, file_name, document_type, status,
               coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
               coalesce(nullif(source, ''), 'upload') as source,
               external_source_id,
               coalesce(received_at, created_at) as received_at,
               created_at, updated_at
        from documents
        where company_name = $1
          and id = any($2)
        order by created_at desc, id
        "#,
    )
    .bind(company_name)
    .bind(document_ids)
    .fetch_all(db)
    .await?;

    let mut output = Vec::with_capacity(rows.len());
    for document in rows {
        let expiration_status = sqlx::query_scalar::<_, String>(
            r#"
            select expiration_status
            from document_expirations
            where company_name = $1
              and document_id = $2
            "#,
        )
        .bind(company_name)
        .bind(document.id)
        .fetch_optional(db)
        .await?;
        output.push((document, expiration_status));
    }
    Ok(output)
}

fn document_billing_handoff_policy(
    handoff: &NormalizedDocumentBillingHandoff,
    documents: &[DocumentRecord],
) -> Result<(), &'static str> {
    for document in documents {
        if !document_billing_handoff_status_allowed(&document.status) {
            return Err("document_billing_handoff_document_not_approved");
        }
        if !document_scan_allows_external_action(&document.virus_scan_status) {
            return Err("document_billing_handoff_scan_not_clean");
        }
        if document.entity_type != "load" || document.entity_id != Some(handoff.load_id) {
            return Err("document_billing_handoff_load_mismatch");
        }
    }
    for required in &handoff.required_document_types {
        if !documents
            .iter()
            .any(|document| document.document_type == *required)
        {
            return Err("document_billing_handoff_required_document_missing");
        }
    }
    Ok(())
}

fn document_billing_handoff_status_allowed(status: &str) -> bool {
    matches!(
        normalize_document_token(status).as_str(),
        "approved" | "complete" | "completed" | "ready"
    )
}

fn document_compliance_handoff_items(
    handoff: &NormalizedDocumentComplianceHandoff,
    documents: Vec<(DocumentRecord, Option<String>)>,
) -> Vec<DocumentComplianceHandoffItem> {
    documents
        .into_iter()
        .map(|(document, expiration_status)| {
            let compliance_state =
                document_compliance_state(handoff, &document, expiration_status.as_deref())
                    .to_string();
            DocumentComplianceHandoffItem {
                document,
                compliance_state,
                expiration_status,
            }
        })
        .collect()
}

fn document_compliance_handoff_policy(
    handoff: &NormalizedDocumentComplianceHandoff,
    items: &[DocumentComplianceHandoffItem],
    missing_required_types: &[String],
) -> Result<(), &'static str> {
    for item in items {
        if item.document.entity_type != handoff.entity_type
            || item.document.entity_id != Some(handoff.entity_id)
        {
            return Err("document_compliance_handoff_entity_mismatch");
        }
        if !document_compliance_type_allowed(&item.document.document_type) {
            return Err("document_compliance_handoff_restricted_type");
        }
        if !document_scan_allows_external_action(&item.document.virus_scan_status) {
            return Err("document_compliance_handoff_scan_not_clean");
        }
        if item.compliance_state == "rejected" {
            return Err("document_compliance_handoff_rejected");
        }
    }
    if !missing_required_types.is_empty() {
        return Err("document_compliance_handoff_required_document_missing");
    }
    Ok(())
}

fn document_compliance_missing_required_types(
    handoff: &NormalizedDocumentComplianceHandoff,
    items: &[DocumentComplianceHandoffItem],
) -> Vec<String> {
    handoff
        .required_document_types
        .iter()
        .filter(|required| {
            !items.iter().any(|item| {
                item.document.document_type == **required
                    && matches!(item.compliance_state.as_str(), "approved" | "expiring")
            })
        })
        .cloned()
        .collect()
}

fn document_compliance_handoff_state(
    items: &[DocumentComplianceHandoffItem],
    missing_required_types: &[String],
) -> String {
    if !missing_required_types.is_empty() {
        "missing".to_string()
    } else if items.iter().any(|item| item.compliance_state == "expired") {
        "expired".to_string()
    } else if items.iter().any(|item| item.compliance_state == "expiring") {
        "expiring".to_string()
    } else {
        "approved".to_string()
    }
}

fn document_compliance_state(
    _handoff: &NormalizedDocumentComplianceHandoff,
    document: &DocumentRecord,
    expiration_status: Option<&str>,
) -> &'static str {
    if matches!(
        normalize_document_token(&document.status).as_str(),
        "rejected" | "void" | "voided" | "correction_requested"
    ) {
        return "rejected";
    }
    if !document_billing_handoff_status_allowed(&document.status) {
        return "missing";
    }
    match expiration_status.map(normalize_document_token).as_deref() {
        Some("expired") => "expired",
        Some("expiring") => "expiring",
        Some("missing") => "missing",
        _ => "approved",
    }
}

fn document_compliance_type_allowed(document_type: &str) -> bool {
    matches!(
        normalize_document_token(document_type).as_str(),
        "carrier_packet" | "insurance" | "w_9" | "custom"
    )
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
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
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
    fn document_chain_of_custody_evidence_tracks_handler_source_and_destination() {
        let document_id = Uuid::from_u128(55);
        let actor_id = Uuid::from_u128(8);
        let actor = AuthUser {
            id: actor_id,
            email: "custody@saber.example".to_string(),
            display_name: "Custody Handler".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let document = DocumentRecord {
            id: document_id,
            document_type: "pod".to_string(),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(9001)),
            file_name: "pod.pdf".to_string(),
            status: "uploaded".to_string(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
            source: "email".to_string(),
            external_source_id: Some("msg-1".to_string()),
            received_at: Utc.with_ymd_and_hms(2026, 5, 31, 11, 59, 0).unwrap(),
            virus_scan_status: "pending".to_string(),
        };

        let audit = document_upload_audit_event(&actor, "Saber Logistics", &document, None);
        assert_eq!(audit.filters["custody"]["actor"], "custody@saber.example");
        assert_eq!(audit.filters["custody"]["action"], "upload");
        assert_eq!(audit.filters["custody"]["source"], "email");
        assert_eq!(audit.filters["custody"]["destination"], "documents");
        assert!(audit.filters["custody"]["timestamp"].is_string());

        let audit_record = document_audit_record_from_event(
            Uuid::from_u128(99),
            document_id,
            &audit,
            Utc.with_ymd_and_hms(2026, 5, 31, 12, 1, 0).unwrap(),
        );
        let custody = audit_record.custody.expect("custody record");
        assert_eq!(custody.actor.as_deref(), Some("custody@saber.example"));
        assert_eq!(custody.action, "upload");
        assert_eq!(custody.source.as_deref(), Some("email"));
        assert_eq!(custody.destination.as_deref(), Some("documents"));
        assert!(custody.timestamp.is_some());
    }

    #[test]
    fn document_immutable_original_metadata_is_stable_for_upload_storage() {
        let document_id = Uuid::from_u128(77);
        let metadata = document_immutable_original_metadata(
            "Saber Logistics",
            document_id,
            " POD Final.pdf ",
            "application/pdf",
            2048,
            Some("ABCDEF1234567890ABCDEF1234567890"),
        );

        assert_eq!(metadata.original_file_name, "POD Final.pdf");
        assert_eq!(metadata.content_type, "application/pdf");
        assert_eq!(metadata.file_size_bytes, 2048);
        assert_eq!(
            metadata.file_hash.as_deref(),
            Some("abcdef1234567890abcdef1234567890")
        );
        assert_eq!(
            metadata.original_object_key,
            "documents/saber_logistics/00000000-0000-0000-0000-00000000004d/original/abcdef1234567890abcdef1234567890"
        );
        assert!(document_original_bytes_mutation_allowed("version_created"));
        assert!(!document_original_bytes_mutation_allowed(
            "replace_original"
        ));
        assert!(!document_original_bytes_mutation_allowed(
            "redaction_applied"
        ));
    }

    #[test]
    fn document_storage_contract_is_tenant_scoped_and_metadata_backed() {
        let contract = document_storage_contract(
            "Saber Logistics",
            Uuid::from_u128(88),
            "documents/saber_logistics/00000000-0000-0000-0000-000000000058/original/hash",
            "application/pdf",
            4096,
            Some("hash"),
        )
        .expect("storage contract");

        assert_eq!(contract.bucket, "sabertms-documents");
        assert_eq!(
            contract.object_key,
            "tenants/saber_logistics/documents/saber_logistics/00000000-0000-0000-0000-000000000058/original/hash"
        );
        assert_eq!(contract.signed_url_policy, "session_scoped_15m");
        assert_eq!(contract.encryption, "AES256");
        assert_eq!(
            contract.metadata["document_id"],
            "00000000-0000-0000-0000-000000000058"
        );
        assert_eq!(contract.metadata["content_type"], "application/pdf");
        assert_eq!(contract.metadata["file_size_bytes"], 4096);
        assert_eq!(contract.metadata["file_hash"], "hash");

        assert_eq!(
            document_storage_contract(
                "Saber Logistics",
                Uuid::from_u128(88),
                "documents/other_company/doc/original/hash",
                "application/pdf",
                4096,
                None,
            )
            .unwrap_err(),
            "document_storage_key_tenant_scope_invalid"
        );
    }

    #[test]
    fn document_signed_urls_are_action_user_and_expiration_scoped() {
        let document_id = Uuid::from_u128(91);
        let user = AuthUser {
            id: Uuid::from_u128(12),
            email: "signed@saber.example".to_string(),
            display_name: "Signed URL User".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![DOCUMENT_PERMISSION_PREVIEW.to_string()],
        };
        let now = Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap();

        let preview = document_signed_url(
            "Saber Logistics",
            document_id,
            &user,
            "preview",
            "tenants/saber_logistics/documents/saber_logistics/doc/original/hash",
            now,
        );
        let download = document_signed_url(
            "Saber Logistics",
            document_id,
            &user,
            "download",
            "tenants/saber_logistics/documents/saber_logistics/doc/original/hash",
            now,
        );

        assert_eq!(preview.action, "preview");
        assert_eq!(preview.expires_at, now + Duration::minutes(15));
        assert!(preview.url.contains("action=preview"));
        assert!(preview
            .url
            .contains("user=00000000-0000-0000-0000-00000000000c"));
        assert!(preview
            .url
            .contains("expires=2026-05-31T12%3A15%3A00%2B00%3A00"));
        assert_ne!(preview.url, download.url);
    }

    #[test]
    fn document_permission_model_gates_view_upload_actions_and_admin_overrides() {
        let view_user = AuthUser {
            id: Uuid::from_u128(201),
            email: "viewer@saber.example".to_string(),
            display_name: "Viewer".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![DOCUMENT_PERMISSION_VIEW.to_string()],
        };
        let upload_user = AuthUser {
            permissions: vec![DOCUMENT_PERMISSION_UPLOAD.to_string()],
            ..view_user.clone()
        };
        let review_user = AuthUser {
            permissions: vec![
                DOCUMENT_PERMISSION_APPROVE.to_string(),
                DOCUMENT_PERMISSION_REJECT.to_string(),
            ],
            ..view_user.clone()
        };
        let admin_user = AuthUser {
            permissions: vec![DOCUMENT_PERMISSION_ADMIN.to_string()],
            ..view_user.clone()
        };

        assert!(document_user_has_permission(
            &view_user,
            DocumentPermission::View
        ));
        assert!(!document_user_has_permission(
            &view_user,
            DocumentPermission::Upload
        ));
        assert!(document_user_has_permission(
            &upload_user,
            DocumentPermission::Upload
        ));
        assert!(document_user_has_permission(
            &review_user,
            DocumentPermission::Approve
        ));
        assert!(document_user_has_permission(
            &review_user,
            DocumentPermission::Reject
        ));
        assert!(document_user_has_permission(
            &admin_user,
            DocumentPermission::Delete
        ));
        assert!(document_user_has_permission(
            &admin_user,
            DocumentPermission::Purge
        ));

        let approve = validate_document_review_request(&DocumentReviewRequest {
            action: "approve".to_string(),
            reason: None,
        })
        .expect("approve");
        assert_eq!(
            document_review_permission(&approve),
            DocumentPermission::Approve
        );
        let reject = validate_document_review_request(&DocumentReviewRequest {
            action: "reject".to_string(),
            reason: Some("Wrong document".to_string()),
        })
        .expect("reject");
        assert_eq!(
            document_review_permission(&reject),
            DocumentPermission::Reject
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
    fn document_notes_validate_visibility_and_block_external_sensitive_text() {
        let document_id = Uuid::from_u128(80);
        let note_id = Uuid::from_u128(81);
        let actor_id = Uuid::from_u128(82);
        let actor = AuthUser {
            id: actor_id,
            email: "notes@saber.example".to_string(),
            display_name: "Document Notes".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };

        let review_note = validate_document_note_request(&DocumentNoteRequest {
            note: " Carrier called with revised appointment ".to_string(),
            visibility: Some("controlled review".to_string()),
            reason: None,
        })
        .expect("review note");
        assert_eq!(review_note.visibility, "review");
        assert!(!review_note.external_visible);

        let external_note = validate_document_note_request(&DocumentNoteRequest {
            note: "Customer-safe delivery note".to_string(),
            visibility: Some("external".to_string()),
            reason: Some("Customer requested status".to_string()),
        })
        .expect("external note");
        assert!(external_note.external_visible);
        assert_eq!(external_note.redacted_note, "Customer-safe delivery note");

        assert_eq!(
            validate_document_note_request(&DocumentNoteRequest {
                note: "internal note: do not share with customer".to_string(),
                visibility: Some("external".to_string()),
                reason: None,
            })
            .unwrap_err(),
            "document_note_external_sensitive"
        );

        let update = validate_document_note_update_request(
            &DocumentNoteUpdateRequest {
                note: Some("Updated customer-safe note".to_string()),
                visibility: None,
                reason: Some("Corrected note".to_string()),
            },
            "external",
            "Customer-safe delivery note",
        )
        .expect("note update");
        assert_eq!(update.reason, "Corrected note");
        assert_eq!(update.external_visible, Some(true));

        assert_eq!(
            validate_document_note_update_request(
                &DocumentNoteUpdateRequest {
                    note: Some("internal note: dispatcher only".to_string()),
                    visibility: None,
                    reason: Some("Corrected note".to_string()),
                },
                "external",
                "Customer-safe delivery note",
            )
            .unwrap_err(),
            "document_note_external_sensitive"
        );
        assert_eq!(
            validate_document_note_update_request(
                &DocumentNoteUpdateRequest {
                    note: None,
                    visibility: Some("external".to_string()),
                    reason: Some("Publishing note".to_string()),
                },
                "internal",
                "internal note: dispatcher only",
            )
            .unwrap_err(),
            "document_note_external_sensitive"
        );
        assert_eq!(
            validate_document_note_update_request(
                &DocumentNoteUpdateRequest {
                    note: Some("Updated note".to_string()),
                    visibility: None,
                    reason: None,
                },
                "internal",
                "Existing internal note",
            )
            .unwrap_err(),
            "document_note_update_reason_required"
        );
        assert_eq!(
            normalize_document_note_reason(Some(" "), "document_note_delete_reason_required")
                .unwrap_err(),
            "document_note_delete_reason_required"
        );

        let audit = document_note_audit_event(
            &actor,
            "Saber Logistics",
            document_id,
            note_id,
            "document_note_created",
            &review_note.visibility,
            review_note.external_visible,
            review_note.reason.as_deref(),
            Some("corr-note"),
        );
        assert_eq!(audit.user_id, Some(actor_id));
        assert_eq!(audit.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(audit.route, "/api/documents/:id/notes");
        assert_eq!(audit.operation, "document_note_created");
        assert_eq!(audit.filters["note_id"], note_id.to_string());
        assert_eq!(audit.filters["visibility"], "review");
        assert_eq!(audit.filters["external_visible"], false);
        assert_eq!(audit.filters["actor"], "notes@saber.example");
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-note"));
    }

    #[test]
    fn document_bulk_request_validates_actions_reasons_owner_and_duplicates() {
        let first = Uuid::from_u128(91);
        let second = Uuid::from_u128(92);
        let owner = Uuid::from_u128(93);

        let approve = validate_document_bulk_request(&DocumentBulkActionRequest {
            action: "approve".to_string(),
            document_ids: vec![first, second],
            reason: None,
            owner_user_id: None,
        })
        .expect("approve bulk");
        assert_eq!(approve.action, DocumentBulkAction::Approve);
        assert_eq!(approve.document_ids, vec![first, second]);

        let archive = validate_document_bulk_request(&DocumentBulkActionRequest {
            action: "archive".to_string(),
            document_ids: vec![first],
            reason: Some("No longer active".to_string()),
            owner_user_id: None,
        })
        .expect("archive bulk");
        assert_eq!(archive.reason.as_deref(), Some("No longer active"));

        let assign = validate_document_bulk_request(&DocumentBulkActionRequest {
            action: "assign_owner".to_string(),
            document_ids: vec![first],
            reason: Some("Queue cleanup".to_string()),
            owner_user_id: Some(owner),
        })
        .expect("assign bulk");
        assert_eq!(assign.owner_user_id, Some(owner));

        assert_eq!(
            validate_document_bulk_request(&DocumentBulkActionRequest {
                action: "request_correction".to_string(),
                document_ids: vec![first],
                reason: None,
                owner_user_id: None,
            })
            .unwrap_err(),
            "document_bulk_reason_required"
        );
        assert_eq!(
            validate_document_bulk_request(&DocumentBulkActionRequest {
                action: "assign_owner".to_string(),
                document_ids: vec![first],
                reason: Some("Queue cleanup".to_string()),
                owner_user_id: None,
            })
            .unwrap_err(),
            "document_bulk_owner_required"
        );
        assert_eq!(
            validate_document_bulk_request(&DocumentBulkActionRequest {
                action: "approve".to_string(),
                document_ids: vec![first, first],
                reason: None,
                owner_user_id: None,
            })
            .unwrap_err(),
            "document_bulk_duplicate_document"
        );
        assert_eq!(
            validate_document_bulk_request(&DocumentBulkActionRequest {
                action: "purge".to_string(),
                document_ids: vec![first],
                reason: Some("Bad action".to_string()),
                owner_user_id: None,
            })
            .unwrap_err(),
            "invalid_document_bulk_action"
        );
    }

    #[test]
    fn document_export_controls_validate_selection_visibility_retention_hold_and_audit() {
        let first = Uuid::from_u128(650);
        let second = Uuid::from_u128(651);
        let actor = AuthUser {
            id: Uuid::from_u128(27),
            email: "exports@saber.example".to_string(),
            display_name: "Document Exporter".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![DOCUMENT_PERMISSION_EXPORT.to_string()],
        };
        let now = Utc.with_ymd_and_hms(2026, 6, 1, 15, 0, 0).unwrap();
        let document = DocumentRecord {
            id: first,
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(652)),
            file_name: "customer-pod.pdf".to_string(),
            document_type: "pod".to_string(),
            status: "approved".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: now - Duration::hours(2),
            created_at: now - Duration::hours(2),
            updated_at: now - Duration::hours(1),
        };
        let customer_visibility = DocumentVisibilityRecord {
            document_id: first,
            visibility: "customer_visible".to_string(),
            customer_visible: true,
            carrier_visible: false,
            driver_visible: false,
            accounting_only: false,
            compliance_only: false,
            blocks_external_share: false,
            reason: Some("Customer copy".to_string()),
            updated_by_email: "visibility@saber.example".to_string(),
            updated_at: now,
        };
        let internal_visibility = document_default_visibility_record(first);
        let export = validate_document_export_request(&DocumentExportRequest {
            document_ids: vec![first, second],
            format: Some("csv".to_string()),
            recipient_type: Some("customer".to_string()),
            reason: Some(" Customer requested POD export ".to_string()),
        })
        .expect("valid export");
        assert_eq!(export.document_ids, vec![first, second]);
        assert_eq!(export.format, "csv");
        assert_eq!(export.recipient_type, "customer");
        assert_eq!(export.reason, "Customer requested POD export");

        assert_eq!(
            validate_document_export_request(&DocumentExportRequest {
                document_ids: vec![],
                format: Some("csv".to_string()),
                recipient_type: Some("internal".to_string()),
                reason: Some("Ops review".to_string()),
            })
            .unwrap_err(),
            "document_export_document_required"
        );
        assert_eq!(
            validate_document_export_request(&DocumentExportRequest {
                document_ids: vec![first, first],
                format: Some("csv".to_string()),
                recipient_type: Some("internal".to_string()),
                reason: Some("Ops review".to_string()),
            })
            .unwrap_err(),
            "document_export_duplicate_document"
        );
        assert_eq!(
            validate_document_export_request(&DocumentExportRequest {
                document_ids: vec![first],
                format: Some("xlsx".to_string()),
                recipient_type: Some("internal".to_string()),
                reason: Some("Ops review".to_string()),
            })
            .unwrap_err(),
            "invalid_document_export_format"
        );

        assert_eq!(
            document_export_block_reason(&document, &internal_visibility, None, None, &export),
            Some("document_export_visibility_blocked")
        );
        assert_eq!(
            document_export_block_reason(
                &document,
                &customer_visibility,
                None,
                Some(&DocumentLegalHoldRecord {
                    document_id: first,
                    legal_hold: true,
                    reason: Some("Claim hold".to_string()),
                    release_reason: None,
                    hold_type: "claim".to_string(),
                    updated_by_email: "legal@saber.example".to_string(),
                    updated_at: now,
                }),
                &export,
            ),
            Some("document_export_legal_hold")
        );
        assert_eq!(
            document_export_block_reason(
                &DocumentRecord {
                    status: "retention_blocked".to_string(),
                    ..document.clone()
                },
                &customer_visibility,
                None,
                None,
                &export,
            ),
            Some("document_export_retention_blocked")
        );

        let item = document_export_item(&document, &customer_visibility);
        let response =
            document_export_response(&export, vec![item], &actor, Uuid::from_u128(653), now);
        assert_eq!(response.export_state, "ready");
        assert_eq!(response.document_count, 1);
        assert!(response.metadata_included);
        assert_eq!(
            response.documents[0].visibility.visibility,
            "customer_visible"
        );

        let audit = document_export_audit_event(
            &actor,
            "Saber Logistics",
            &export,
            &response.documents,
            None,
            Some("corr-export"),
        );
        assert_eq!(audit.route, "/api/documents/export");
        assert_eq!(audit.operation, "document_exported");
        assert_eq!(audit.filters["format"], "csv");
        assert_eq!(audit.filters["recipient_type"], "customer");
        assert_eq!(audit.filters["metadata_included"], true);
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-export"));
    }

    #[test]
    fn document_audit_records_redact_sensitive_filters_and_match_document_evidence() {
        let document_id = Uuid::from_u128(101);
        let audit_id = Uuid::from_u128(102);
        let actor_id = Uuid::from_u128(103);
        let event = SearchAuditEvent::new(
            Some(actor_id),
            Some("download"),
            "documents",
            json!({
                "document_id": document_id,
                "file_name": "internal note: do not share",
                "linked_record_type": "load",
                "linked_record_id": Uuid::from_u128(104),
                "reason": "password ABC123",
                "actor": "ops@saber.example"
            }),
            1,
            0,
        )
        .for_company(Some("Saber Logistics"))
        .with_route("/api/documents/:id/download")
        .with_operation("document_download")
        .with_record(Some("document"), Some(&document_id.to_string()))
        .with_source("saber_tms")
        .with_correlation_id(Some("corr-audit"));

        assert!(document_audit_event_matches_document(&event, document_id));
        let record = document_audit_record_from_event(
            audit_id,
            document_id,
            &event,
            Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
        );
        assert_eq!(record.id, audit_id);
        assert_eq!(record.document_id, document_id);
        assert_eq!(record.route, "/api/documents/:id/download");
        assert_eq!(record.operation, "document_download");
        assert_eq!(record.actor_user_id, Some(actor_id));
        assert_eq!(record.correlation_id.as_deref(), Some("corr-audit"));
        assert_eq!(record.linked_record_type.as_deref(), Some("load"));
        assert_eq!(
            record.linked_record_id.as_deref(),
            Some(Uuid::from_u128(104).to_string().as_str())
        );
        assert_eq!(record.details["file_name"], "[redacted-internal-note]");
        assert_eq!(record.details["reason"], "[redacted]");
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
    fn document_correction_workflow_links_rejected_original_to_corrected_version() {
        let actor = AuthUser {
            id: Uuid::from_u128(25),
            email: "corrections@saber.example".to_string(),
            display_name: "Document Corrections".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let document_id = Uuid::from_u128(640);
        let corrected_version_id = Uuid::from_u128(641);
        let correction_request_id = Uuid::from_u128(642);
        let now = Utc.with_ymd_and_hms(2026, 6, 1, 13, 0, 0).unwrap();
        let rejected = DocumentRecord {
            id: document_id,
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(643)),
            file_name: "rejected-pod.pdf".to_string(),
            document_type: "pod".to_string(),
            status: "rejected".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: now - Duration::hours(3),
            created_at: now - Duration::hours(3),
            updated_at: now - Duration::hours(2),
        };

        let correction = validate_document_correction_request(
            &DocumentCorrectionRequest {
                corrected_version_id: Some(corrected_version_id),
                correction_request_id: Some(correction_request_id),
                reason: "Corrected signed POD page supplied by carrier".to_string(),
                supplied_by: "carrier@example.com".to_string(),
            },
            &rejected,
        )
        .expect("valid correction");
        assert_eq!(correction.corrected_version_id, corrected_version_id);
        assert_eq!(correction.original_status, "rejected");
        assert_eq!(
            correction.correction_request_id,
            Some(correction_request_id)
        );
        assert_eq!(correction.supplied_by, "carrier@example.com");

        assert_eq!(
            validate_document_correction_request(
                &DocumentCorrectionRequest {
                    corrected_version_id: Some(corrected_version_id),
                    correction_request_id: None,
                    reason: "Fixed copy".to_string(),
                    supplied_by: "carrier@example.com".to_string(),
                },
                &DocumentRecord {
                    status: "uploaded".to_string(),
                    ..rejected.clone()
                },
            )
            .unwrap_err(),
            "document_correction_original_not_rejected"
        );
        assert_eq!(
            validate_document_correction_request(
                &DocumentCorrectionRequest {
                    corrected_version_id: Some(corrected_version_id),
                    correction_request_id: None,
                    reason: "  ".to_string(),
                    supplied_by: "carrier@example.com".to_string(),
                },
                &rejected,
            )
            .unwrap_err(),
            "document_correction_reason_required"
        );

        let response = document_correction_response(document_id, &correction, &actor, now);
        assert_eq!(response.correction.original_document_id, document_id);
        assert_eq!(
            response.correction.corrected_version_id,
            corrected_version_id
        );
        assert_eq!(response.correction.original_preserved, true);
        assert_eq!(response.correction.correction_state, "corrected");

        let audit = document_correction_audit_event(
            &actor,
            "Saber Logistics",
            &response.correction,
            Some("corr-correction"),
        );
        assert_eq!(audit.route, "/api/documents/:id/corrections");
        assert_eq!(audit.operation, "document_correction_recorded");
        assert_eq!(
            audit.filters["corrected_version_id"],
            corrected_version_id.to_string()
        );
        assert_eq!(audit.filters["original_preserved"], true);
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-correction"));
    }

    #[test]
    fn document_watermark_policy_applies_state_and_recipient_controls() {
        let base = DocumentRecord {
            id: Uuid::from_u128(50),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(2)),
            file_name: "pod.pdf".to_string(),
            document_type: "pod".to_string(),
            status: "approved".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let internal = document_watermark_summary(&base, DocumentWatermarkRecipient::Internal);
        assert_eq!(internal.code, "internal");
        assert_eq!(internal.label, "INTERNAL");
        assert!(internal.applied);
        assert!(internal.blocks_external_share);
        assert!(!document_watermark_allows_external_share(
            &base,
            DocumentWatermarkRecipient::Internal
        ));

        let customer = document_watermark_summary(&base, DocumentWatermarkRecipient::Customer);
        assert_eq!(customer.code, "customer_copy");
        assert_eq!(customer.label, "CUSTOMER COPY");
        assert!(customer.applied);
        assert!(!customer.blocks_external_share);
        assert!(document_watermark_allows_external_share(
            &base,
            DocumentWatermarkRecipient::Customer
        ));

        for (status, code, label, blocks_external_share) in [
            ("duplicate", "duplicate", "DUPLICATE", false),
            ("voided", "void", "VOID", true),
            ("archived", "archived", "ARCHIVED", false),
            ("legal_hold", "legal_hold", "LEGAL HOLD", true),
        ] {
            let record = DocumentRecord {
                status: status.to_string(),
                ..base.clone()
            };
            let watermark =
                document_watermark_summary(&record, DocumentWatermarkRecipient::Customer);
            assert_eq!(watermark.code, code);
            assert_eq!(watermark.label, label);
            assert!(watermark.applied);
            assert_eq!(watermark.blocks_external_share, blocks_external_share);
            assert_eq!(
                document_watermark_allows_external_share(
                    &record,
                    DocumentWatermarkRecipient::Customer
                ),
                !blocks_external_share
            );
        }

        let preview = document_preview_response(&base);
        assert_eq!(preview.watermark.code, "internal");
    }

    #[test]
    fn document_visibility_controls_gate_external_surfaces_and_api_metadata() {
        let actor = AuthUser {
            id: Uuid::from_u128(20),
            email: "visibility@saber.example".to_string(),
            display_name: "Visibility Admin".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let document = DocumentRecord {
            id: Uuid::from_u128(56),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(2)),
            file_name: "pod.pdf".to_string(),
            document_type: "pod".to_string(),
            status: "approved".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let visibility = validate_document_visibility_request(&DocumentVisibilityRequest {
            visibility: "customer visible".to_string(),
            reason: Some("Release POD to customer portal".to_string()),
        })
        .expect("valid visibility");
        assert_eq!(visibility.visibility, "customer_visible");
        assert_eq!(
            visibility.reason.as_deref(),
            Some("Release POD to customer portal")
        );

        assert_eq!(
            validate_document_visibility_request(&DocumentVisibilityRequest {
                visibility: "public".to_string(),
                reason: None,
            })
            .unwrap_err(),
            "invalid_document_visibility"
        );

        let response = document_visibility_response(
            &document,
            &visibility,
            &actor,
            Utc.with_ymd_and_hms(2026, 5, 31, 18, 0, 0).unwrap(),
        );
        assert_eq!(response.visibility.visibility, "customer_visible");
        assert!(response.visibility.customer_visible);
        assert!(!response.visibility.carrier_visible);
        assert_eq!(response.summary.visibility, "customer_visible");

        let share = validate_document_share_request(&DocumentShareRequest {
            recipient_type: "customer".to_string(),
            recipient: "ap@example.com".to_string(),
            channel: Some("email".to_string()),
            message_id: Some("MSG-VIS".to_string()),
            note: None,
        })
        .expect("valid share");
        let allowed = document_share_response_with_visibility(
            &document,
            &share,
            &actor,
            Uuid::from_u128(57),
            Utc.with_ymd_and_hms(2026, 5, 31, 18, 0, 0).unwrap(),
            Some(&response.visibility),
        )
        .expect("customer-visible document share");
        assert_eq!(allowed.visibility.visibility, "customer_visible");

        let carrier_share = validate_document_share_request(&DocumentShareRequest {
            recipient_type: "carrier".to_string(),
            recipient: "carrier@example.com".to_string(),
            channel: Some("email".to_string()),
            message_id: None,
            note: None,
        })
        .expect("valid carrier share");
        assert_eq!(
            document_share_response_with_visibility(
                &document,
                &carrier_share,
                &actor,
                Uuid::from_u128(58),
                Utc.with_ymd_and_hms(2026, 5, 31, 18, 0, 0).unwrap(),
                Some(&response.visibility),
            )
            .unwrap_err(),
            "document_visibility_recipient_blocked"
        );

        let preview =
            document_preview_response_with_visibility(&document, Some(&response.visibility));
        assert_eq!(preview.visibility.visibility, "customer_visible");
        let download = document_download_response_with_visibility(
            &document,
            "Saber Logistics",
            &actor,
            Utc.with_ymd_and_hms(2026, 5, 31, 18, 0, 0).unwrap(),
            Some(&response.visibility),
        )
        .expect("operator download");
        assert_eq!(download.visibility.visibility, "customer_visible");

        let audit = document_visibility_audit_event(
            &actor,
            "Saber Logistics",
            &response.visibility,
            Some("corr-visibility"),
        );
        assert_eq!(audit.route, "/api/documents/:id/visibility");
        assert_eq!(audit.operation, "document_visibility_updated");
        assert_eq!(audit.filters["visibility"], "customer_visible");
        assert_eq!(audit.filters["customer_visible"], true);
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-visibility"));
    }

    #[test]
    fn document_request_workflow_tracks_recipient_response_and_links_documents() {
        let actor = AuthUser {
            id: Uuid::from_u128(21),
            email: "requests@saber.example".to_string(),
            display_name: "Document Requester".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let request_id = Uuid::from_u128(590);
        let load_id = Uuid::from_u128(591);
        let first_document_id = Uuid::from_u128(592);
        let second_document_id = Uuid::from_u128(593);
        let now = Utc.with_ymd_and_hms(2026, 5, 31, 19, 0, 0).unwrap();

        let request = validate_document_request_create_request(&DocumentRequestCreateRequest {
            recipient_type: "carrier".to_string(),
            recipient: "carrier@example.com".to_string(),
            channel: Some("email".to_string()),
            linked_record_type: "load".to_string(),
            linked_record_id: Some(load_id),
            requested_document_types: vec!["pod".to_string(), "lumper receipt".to_string()],
            message: Some("Please upload POD and lumper receipt".to_string()),
        })
        .expect("valid document request");
        assert_eq!(request.recipient_type, "carrier");
        assert_eq!(request.recipient, "carrier@example.com");
        assert_eq!(request.channel, "email");
        assert_eq!(request.linked_record_type, "load");
        assert_eq!(
            request.requested_document_types,
            vec!["pod", "lumper_receipt"]
        );
        assert_eq!(request.response_state, "pending");

        assert_eq!(
            validate_document_request_create_request(&DocumentRequestCreateRequest {
                recipient_type: "vendor".to_string(),
                recipient: "vendor@example.com".to_string(),
                channel: Some("email".to_string()),
                linked_record_type: "load".to_string(),
                linked_record_id: Some(load_id),
                requested_document_types: vec!["pod".to_string()],
                message: None,
            })
            .unwrap_err(),
            "invalid_document_request_recipient_type"
        );
        assert_eq!(
            validate_document_request_create_request(&DocumentRequestCreateRequest {
                recipient_type: "customer".to_string(),
                recipient: "ap@example.com".to_string(),
                channel: Some("email".to_string()),
                linked_record_type: "load".to_string(),
                linked_record_id: None,
                requested_document_types: vec!["pod".to_string()],
                message: None,
            })
            .unwrap_err(),
            "document_request_record_required"
        );

        let response = document_request_response(request_id, &request, &actor, now);
        assert_eq!(response.request.id, request_id);
        assert_eq!(response.request.response_state, "pending");
        assert_eq!(response.linked_document_ids.len(), 0);
        assert_eq!(response.request.requested_by_email, actor.email);

        let link = validate_document_request_link_request(&DocumentRequestLinkRequest {
            document_ids: vec![second_document_id, first_document_id, second_document_id],
            response_state: Some("received".to_string()),
            note: Some("Carrier uploaded both requested documents".to_string()),
        })
        .expect("valid request link");
        assert_eq!(
            link.document_ids,
            vec![first_document_id, second_document_id]
        );
        assert_eq!(link.response_state, "received");

        assert_eq!(
            validate_document_request_link_request(&DocumentRequestLinkRequest {
                document_ids: vec![],
                response_state: None,
                note: None,
            })
            .unwrap_err(),
            "document_request_document_required"
        );

        let linked = document_request_link_response(&response.request, &link, &actor, now);
        assert_eq!(linked.request.response_state, "received");
        assert_eq!(
            linked.linked_document_ids,
            vec![first_document_id, second_document_id]
        );

        let create_audit = document_request_audit_event(
            &actor,
            "Saber Logistics",
            &response.request,
            "document_request_created",
            Some("corr-request"),
        );
        assert_eq!(create_audit.route, "/api/documents/requests");
        assert_eq!(create_audit.operation, "document_request_created");
        assert_eq!(create_audit.filters["recipient_type"], "carrier");
        assert_eq!(create_audit.filters["recipient"], "[redacted-email]");
        assert_eq!(create_audit.correlation_id.as_deref(), Some("corr-request"));

        let link_audit = document_request_link_audit_event(
            &actor,
            "Saber Logistics",
            &linked.request,
            &linked.linked_document_ids,
            link.note.as_deref(),
            Some("corr-link"),
        );
        assert_eq!(
            link_audit.route,
            "/api/documents/requests/:request_id/documents"
        );
        assert_eq!(link_audit.operation, "document_request_documents_linked");
        assert_eq!(link_audit.filters["response_state"], "received");
        assert_eq!(
            link_audit.filters["linked_document_ids"][0],
            first_document_id.to_string()
        );
        assert_eq!(link_audit.correlation_id.as_deref(), Some("corr-link"));
    }

    #[test]
    fn document_request_reminders_validate_rate_limit_and_audit_delivery() {
        let actor = AuthUser {
            id: Uuid::from_u128(22),
            email: "reminders@saber.example".to_string(),
            display_name: "Document Reminder".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let request_id = Uuid::from_u128(610);
        let load_id = Uuid::from_u128(611);
        let now = Utc.with_ymd_and_hms(2026, 6, 1, 10, 0, 0).unwrap();
        let request = DocumentRequestRecord {
            id: request_id,
            recipient_type: "carrier".to_string(),
            recipient: "carrier@example.com".to_string(),
            channel: "email".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: load_id,
            requested_document_types: vec![
                "pod".to_string(),
                "invoice".to_string(),
                "claim_document".to_string(),
            ],
            message: Some("Need the remaining packet documents".to_string()),
            response_state: "pending".to_string(),
            requested_by_email: "requests@saber.example".to_string(),
            requested_at: now - Duration::hours(6),
            responded_at: None,
            updated_at: now - Duration::hours(6),
        };

        let reminder = validate_document_request_reminder_request(
            &DocumentRequestReminderRequest {
                document_types: vec!["POD".to_string(), "invoice".to_string()],
                channel: Some("email".to_string()),
                note: Some("Second request for missing billing docs".to_string()),
            },
            &request,
            None,
            now,
        )
        .expect("valid reminder");
        assert_eq!(reminder.document_types, vec!["pod", "invoice"]);
        assert_eq!(reminder.channel, "email");
        assert_eq!(reminder.delivery_state, "sent");
        assert_eq!(reminder.reminder_count, 1);
        assert_eq!(reminder.rate_limited_until, None);

        assert_eq!(
            validate_document_request_reminder_request(
                &DocumentRequestReminderRequest {
                    document_types: vec!["insurance".to_string()],
                    channel: Some("email".to_string()),
                    note: None,
                },
                &request,
                None,
                now,
            )
            .unwrap_err(),
            "document_request_reminder_type_not_requested"
        );

        assert_eq!(
            validate_document_request_reminder_request(
                &DocumentRequestReminderRequest {
                    document_types: vec!["pod".to_string()],
                    channel: Some("email".to_string()),
                    note: None,
                },
                &request,
                Some(now - Duration::minutes(30)),
                now,
            )
            .unwrap_err(),
            "document_request_reminder_rate_limited"
        );

        let response = document_request_reminder_response(
            Uuid::from_u128(612),
            &request,
            &reminder,
            &actor,
            now,
        );
        assert_eq!(response.reminder.request_id, request_id);
        assert_eq!(response.reminder.recipient_type, "carrier");
        assert_eq!(response.reminder.recipient, "[redacted-email]");
        assert_eq!(response.reminder.document_types, vec!["pod", "invoice"]);
        assert_eq!(response.reminder.delivery_state, "sent");
        assert_eq!(response.reminder.reminder_count, 1);
        assert_eq!(response.request.response_state, "pending");

        let audit = document_request_reminder_audit_event(
            &actor,
            "Saber Logistics",
            &response.reminder,
            Some("corr-reminder"),
        );
        assert_eq!(audit.route, "/api/documents/requests/:request_id/reminders");
        assert_eq!(audit.operation, "document_request_reminder_sent");
        assert_eq!(audit.filters["document_types"][0], "pod");
        assert_eq!(audit.filters["recipient"], "[redacted-email]");
        assert_eq!(audit.filters["delivery_state"], "sent");
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-reminder"));
    }

    #[test]
    fn document_external_share_validates_recipient_policy_and_audit_contract() {
        let document_id = Uuid::from_u128(51);
        let actor = AuthUser {
            id: Uuid::from_u128(13),
            email: "share@saber.example".to_string(),
            display_name: "Document Sharer".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let document = DocumentRecord {
            id: document_id,
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(2)),
            file_name: "pod.pdf".to_string(),
            document_type: "pod".to_string(),
            status: "approved".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let share = validate_document_share_request(&DocumentShareRequest {
            recipient_type: "customer".to_string(),
            recipient: "ap@example.com".to_string(),
            channel: Some("email".to_string()),
            message_id: Some("MSG-123".to_string()),
            note: Some("Customer POD copy".to_string()),
        })
        .expect("valid customer share");
        assert_eq!(share.recipient_type, "customer");
        assert_eq!(share.recipient, "ap@example.com");
        assert_eq!(share.channel, "email");
        assert_eq!(share.message_id.as_deref(), Some("MSG-123"));
        assert_eq!(share.note.as_deref(), Some("Customer POD copy"));

        assert_eq!(
            validate_document_share_request(&DocumentShareRequest {
                recipient_type: "vendor".to_string(),
                recipient: "vendor@example.com".to_string(),
                channel: Some("email".to_string()),
                message_id: None,
                note: None,
            })
            .unwrap_err(),
            "invalid_document_share_recipient_type"
        );
        assert_eq!(
            validate_document_share_request(&DocumentShareRequest {
                recipient_type: "customer".to_string(),
                recipient: "not an email".to_string(),
                channel: Some("email".to_string()),
                message_id: None,
                note: None,
            })
            .unwrap_err(),
            "invalid_document_share_recipient"
        );

        let response = document_share_response(
            &document,
            &share,
            &actor,
            Uuid::from_u128(52),
            Utc.with_ymd_and_hms(2026, 5, 31, 13, 0, 0).unwrap(),
        )
        .expect("share allowed");
        assert_eq!(response.document_id, document_id);
        assert_eq!(response.delivery_state, "sent");
        assert_eq!(response.actor, "share@saber.example");
        assert_eq!(response.message_id, "MSG-123");
        assert_eq!(response.watermark.code, "customer_copy");
        assert_eq!(response.redaction.policy, "standard");

        let legal_hold = DocumentRecord {
            status: "legal_hold".to_string(),
            ..document.clone()
        };
        assert_eq!(
            document_share_response(
                &legal_hold,
                &share,
                &actor,
                Uuid::from_u128(53),
                Utc.with_ymd_and_hms(2026, 5, 31, 13, 0, 0).unwrap(),
            )
            .unwrap_err(),
            "document_share_watermark_blocked"
        );

        let pending_scan = DocumentRecord {
            virus_scan_status: "pending".to_string(),
            ..document.clone()
        };
        assert_eq!(
            document_share_response(
                &pending_scan,
                &share,
                &actor,
                Uuid::from_u128(54),
                Utc.with_ymd_and_hms(2026, 5, 31, 13, 0, 0).unwrap(),
            )
            .unwrap_err(),
            "document_share_scan_not_clean"
        );

        let audit = document_share_audit_event(
            &actor,
            "Saber Logistics",
            &document,
            &response,
            share.note.as_deref(),
            Some("corr-share"),
        );
        assert_eq!(audit.route, "/api/documents/:id/share");
        assert_eq!(audit.operation, "document_external_shared");
        assert_eq!(audit.filters["recipient_type"], "customer");
        assert_eq!(audit.filters["recipient"], "[redacted-email]");
        assert_eq!(audit.filters["delivery_state"], "sent");
        assert_eq!(audit.filters["message_id"], "MSG-123");
        assert_eq!(audit.filters["watermark_code"], "customer_copy");
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-share"));
    }

    #[test]
    fn document_package_creation_preserves_order_metadata_and_audits_download() {
        let actor = AuthUser {
            id: Uuid::from_u128(14),
            email: "packages@saber.example".to_string(),
            display_name: "Package Builder".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let first = DocumentRecord {
            id: Uuid::from_u128(61),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(2)),
            file_name: "invoice.pdf".to_string(),
            document_type: "invoice".to_string(),
            status: "approved".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };
        let second = DocumentRecord {
            id: Uuid::from_u128(62),
            file_name: "pod.pdf".to_string(),
            document_type: "pod".to_string(),
            ..first.clone()
        };

        let package = validate_document_package_request(&DocumentPackageRequest {
            package_name: " Billing packet ".to_string(),
            package_type: "billing".to_string(),
            document_ids: vec![second.id, first.id],
            reason: Some("Customer billing request".to_string()),
        })
        .expect("valid package");
        assert_eq!(package.package_name, "Billing packet");
        assert_eq!(package.package_type, "billing");
        assert_eq!(package.document_ids, vec![second.id, first.id]);

        assert_eq!(
            validate_document_package_request(&DocumentPackageRequest {
                package_name: "Duplicate packet".to_string(),
                package_type: "claims".to_string(),
                document_ids: vec![first.id, first.id],
                reason: None,
            })
            .unwrap_err(),
            "document_package_duplicate_document"
        );

        let response = document_package_response(
            &package,
            &[second.clone(), first.clone()],
            &actor,
            Uuid::from_u128(63),
            Utc.with_ymd_and_hms(2026, 5, 31, 14, 0, 0).unwrap(),
        )
        .expect("package response");
        assert_eq!(response.package_state, "ready");
        assert_eq!(response.document_count, 2);
        assert_eq!(response.documents[0].package_order, 1);
        assert_eq!(response.documents[0].document_id, second.id);
        assert_eq!(response.documents[0].file_name, "pod.pdf");
        assert_eq!(response.documents[1].package_order, 2);
        assert_eq!(response.documents[1].document_id, first.id);
        assert_eq!(
            response.documents[1].redaction.policy,
            "payment_details_redacted"
        );

        let pending_scan = DocumentRecord {
            virus_scan_status: "pending".to_string(),
            ..second
        };
        assert_eq!(
            document_package_response(
                &package,
                &[pending_scan, first],
                &actor,
                Uuid::from_u128(64),
                Utc.with_ymd_and_hms(2026, 5, 31, 14, 0, 0).unwrap(),
            )
            .unwrap_err(),
            "document_package_scan_not_clean"
        );

        let audit = document_package_audit_event(
            &actor,
            "Saber Logistics",
            &response,
            Some("corr-package"),
        );
        assert_eq!(audit.route, "/api/documents/packages");
        assert_eq!(audit.operation, "document_package_created");
        assert_eq!(audit.filters["package_type"], "billing");
        assert_eq!(audit.filters["document_count"], 2);
        assert_eq!(
            audit.filters["document_ids"][0],
            response.documents[0].document_id.to_string()
        );
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-package"));

        let download = document_package_download_response(
            response.package_id,
            response.document_count as i64,
            &actor,
            Utc.with_ymd_and_hms(2026, 5, 31, 14, 15, 0).unwrap(),
        );
        assert_eq!(download.download_state, "ready");
        assert_eq!(download.document_count, 2);
        let download_audit = document_package_download_audit_event(
            &actor,
            "Saber Logistics",
            &download,
            Some("corr-package-download"),
        );
        assert_eq!(
            download_audit.route,
            "/api/documents/packages/:package_id/download"
        );
        assert_eq!(download_audit.operation, "document_package_downloaded");
        assert_eq!(download_audit.filters["document_count"], 2);
    }

    #[test]
    fn document_split_and_merge_preserve_source_references_and_audit() {
        let actor = AuthUser {
            id: Uuid::from_u128(15),
            email: "splitmerge@saber.example".to_string(),
            display_name: "Split Merge".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let source = DocumentRecord {
            id: Uuid::from_u128(71),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(2)),
            file_name: "combined-pod-invoice.pdf".to_string(),
            document_type: "custom".to_string(),
            status: "approved".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let split = validate_document_split_request(&DocumentSplitRequest {
            reason: "Separate invoice and POD pages".to_string(),
            parts: vec![
                DocumentSplitPartRequest {
                    file_name: "pod-pages.pdf".to_string(),
                    document_type: Some("pod".to_string()),
                    page_start: 1,
                    page_end: 2,
                },
                DocumentSplitPartRequest {
                    file_name: "invoice-pages.pdf".to_string(),
                    document_type: Some("invoice".to_string()),
                    page_start: 3,
                    page_end: 4,
                },
            ],
        })
        .expect("valid split");
        assert_eq!(split.parts[0].page_start, 1);
        assert_eq!(split.parts[1].document_type, "invoice");
        assert_eq!(
            validate_document_split_request(&DocumentSplitRequest {
                reason: "bad range".to_string(),
                parts: vec![DocumentSplitPartRequest {
                    file_name: "bad.pdf".to_string(),
                    document_type: Some("pod".to_string()),
                    page_start: 5,
                    page_end: 4,
                }],
            })
            .unwrap_err(),
            "invalid_document_split_page_range"
        );

        let split_response = document_split_response(
            &source,
            &split,
            Uuid::from_u128(72),
            Utc.with_ymd_and_hms(2026, 5, 31, 15, 0, 0).unwrap(),
        )
        .expect("split response");
        assert_eq!(split_response.action, "split");
        assert_eq!(split_response.derived_documents.len(), 2);
        assert_eq!(
            split_response.derived_documents[0].source_document_id,
            source.id
        );
        assert_eq!(split_response.derived_documents[0].document.source, "split");
        assert_eq!(
            split_response.derived_documents[0]
                .document
                .external_source_id
                .as_deref(),
            Some(source.id.to_string().as_str())
        );

        let split_audit = document_split_audit_event(
            &actor,
            "Saber Logistics",
            &split_response,
            Some("corr-split"),
        );
        assert_eq!(split_audit.route, "/api/documents/:id/split");
        assert_eq!(split_audit.operation, "document_split");
        assert_eq!(split_audit.filters["derived_document_count"], 2);
        assert_eq!(
            split_audit.filters["derived_document_ids"][0],
            split_response.derived_documents[0].document.id.to_string()
        );

        let merge = validate_document_merge_request(&DocumentMergeRequest {
            file_name: "billing-packet.pdf".to_string(),
            document_type: "custom".to_string(),
            document_ids: split_response
                .derived_documents
                .iter()
                .map(|item| item.document.id)
                .collect(),
            reason: "Merge billing packet".to_string(),
        })
        .expect("valid merge");
        assert_eq!(
            validate_document_merge_request(&DocumentMergeRequest {
                file_name: "bad.txt".to_string(),
                document_type: "custom".to_string(),
                document_ids: vec![source.id],
                reason: "not enough docs".to_string(),
            })
            .unwrap_err(),
            "document_merge_document_count_invalid"
        );
        let merge_sources = split_response
            .derived_documents
            .iter()
            .map(|item| DocumentRecord {
                virus_scan_status: "clean".to_string(),
                ..item.document.clone()
            })
            .collect::<Vec<_>>();
        let merge_response = document_merge_response(
            &merge_sources,
            &merge,
            Uuid::from_u128(80),
            Utc.with_ymd_and_hms(2026, 5, 31, 15, 5, 0).unwrap(),
        )
        .expect("merge response");
        assert_eq!(merge_response.action, "merge");
        assert_eq!(merge_response.source_document_ids, merge.document_ids);
        assert_eq!(merge_response.merged_document.source, "merge");
        let expected_source_ids = split_response
            .derived_documents
            .iter()
            .map(|item| item.document.id.to_string())
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(
            merge_response.merged_document.external_source_id.as_deref(),
            Some(expected_source_ids.as_str())
        );

        let merge_audit = document_merge_audit_event(
            &actor,
            "Saber Logistics",
            &merge_response,
            Some("corr-merge"),
        );
        assert_eq!(merge_audit.route, "/api/documents/merge");
        assert_eq!(merge_audit.operation, "document_merged");
        assert_eq!(merge_audit.filters["source_document_count"], 2);
    }

    #[test]
    fn document_photo_metadata_captures_location_source_uploader_and_exif_policy() {
        let actor = AuthUser {
            id: Uuid::from_u128(16),
            email: "photos@saber.example".to_string(),
            display_name: "Photo Metadata".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let photo = DocumentRecord {
            id: Uuid::from_u128(81),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(2)),
            file_name: "damage-photo.jpg".to_string(),
            document_type: "photo".to_string(),
            status: "uploaded".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let metadata = validate_document_photo_metadata_request(&DocumentPhotoMetadataRequest {
            captured_at: Some("2026-05-31T15:30:00Z".to_string()),
            location_latitude: Some(35.4676),
            location_longitude: Some(-97.5164),
            source: Some("driver_mobile".to_string()),
            uploader: Some("driver@example.com".to_string()),
            exif_policy: Some("strip".to_string()),
            exif_present: Some(true),
        })
        .expect("valid photo metadata");
        assert_eq!(metadata.source, "driver_mobile");
        assert_eq!(metadata.uploader, "driver@example.com");
        assert_eq!(metadata.exif_policy, "strip");
        assert!(metadata.exif_present);

        assert_eq!(
            validate_document_photo_metadata_request(&DocumentPhotoMetadataRequest {
                captured_at: None,
                location_latitude: Some(95.0),
                location_longitude: Some(-97.5164),
                source: None,
                uploader: None,
                exif_policy: Some("strip".to_string()),
                exif_present: Some(false),
            })
            .unwrap_err(),
            "invalid_document_photo_latitude"
        );

        let response = document_photo_metadata_response(
            &photo,
            &metadata,
            Utc.with_ymd_and_hms(2026, 5, 31, 15, 45, 0).unwrap(),
        )
        .expect("photo metadata response");
        assert_eq!(response.metadata.document_id, photo.id);
        assert_eq!(response.metadata.location_latitude, Some(35.4676));
        assert_eq!(response.metadata.exif_policy, "strip");
        assert!(response.metadata.exif_present);
        assert!(!response.metadata.exif_preserved);

        let preserve = validate_document_photo_metadata_request(&DocumentPhotoMetadataRequest {
            captured_at: None,
            location_latitude: None,
            location_longitude: None,
            source: Some("customer_portal".to_string()),
            uploader: Some("customer@example.com".to_string()),
            exif_policy: Some("preserve".to_string()),
            exif_present: Some(true),
        })
        .expect("preserve exif");
        let preserved = document_photo_metadata_response(
            &photo,
            &preserve,
            Utc.with_ymd_and_hms(2026, 5, 31, 15, 50, 0).unwrap(),
        )
        .expect("preserved metadata");
        assert!(preserved.metadata.exif_preserved);

        let non_photo = DocumentRecord {
            document_type: "invoice".to_string(),
            file_name: "invoice.pdf".to_string(),
            ..photo.clone()
        };
        assert_eq!(
            document_photo_metadata_response(
                &non_photo,
                &metadata,
                Utc.with_ymd_and_hms(2026, 5, 31, 15, 45, 0).unwrap(),
            )
            .unwrap_err(),
            "document_photo_metadata_photo_required"
        );

        let audit = document_photo_metadata_audit_event(
            &actor,
            "Saber Logistics",
            &response.metadata,
            Some("corr-photo"),
        );
        assert_eq!(audit.route, "/api/documents/:id/photo-metadata");
        assert_eq!(audit.operation, "document_photo_metadata_updated");
        assert_eq!(audit.filters["exif_policy"], "strip");
        assert_eq!(audit.filters["exif_preserved"], false);
        assert_eq!(audit.filters["source"], "driver_mobile");
    }

    #[test]
    fn document_photo_evidence_requires_type_link_and_audits_review() {
        let actor = AuthUser {
            id: Uuid::from_u128(17),
            email: "evidence@saber.example".to_string(),
            display_name: "Photo Evidence".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let photo = DocumentRecord {
            id: Uuid::from_u128(82),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(2)),
            file_name: "osd-photo.jpg".to_string(),
            document_type: "photo".to_string(),
            status: "uploaded".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        for (evidence_type, linked_record_type) in [
            ("load_stop", "load_stop"),
            ("tracking_event", "tracking_event"),
            ("osd", "claim"),
            ("claim", "claim"),
            ("detention", "task"),
            ("accessorial_proof", "invoice"),
        ] {
            let evidence =
                validate_document_photo_evidence_request(&DocumentPhotoEvidenceRequest {
                    evidence_type: evidence_type.to_string(),
                    linked_record_type: linked_record_type.to_string(),
                    linked_record_id: Some(Uuid::from_u128(900)),
                    review_state: Some("reviewed".to_string()),
                    note: Some("Photo supports workflow evidence".to_string()),
                })
                .expect("valid evidence");
            assert_eq!(evidence.evidence_type, evidence_type);
            assert_eq!(evidence.linked_record_type, linked_record_type);
            assert_eq!(evidence.review_state, "reviewed");
        }

        assert_eq!(
            validate_document_photo_evidence_request(&DocumentPhotoEvidenceRequest {
                evidence_type: "claim".to_string(),
                linked_record_type: "claim".to_string(),
                linked_record_id: None,
                review_state: None,
                note: None,
            })
            .unwrap_err(),
            "document_photo_evidence_record_required"
        );
        assert_eq!(
            validate_document_photo_evidence_request(&DocumentPhotoEvidenceRequest {
                evidence_type: "accessorial_proof".to_string(),
                linked_record_type: "customer".to_string(),
                linked_record_id: Some(Uuid::from_u128(901)),
                review_state: None,
                note: None,
            })
            .unwrap_err(),
            "invalid_document_photo_evidence_link_type"
        );

        let evidence = validate_document_photo_evidence_request(&DocumentPhotoEvidenceRequest {
            evidence_type: "osd".to_string(),
            linked_record_type: "claim".to_string(),
            linked_record_id: Some(Uuid::from_u128(902)),
            review_state: Some("approved".to_string()),
            note: Some("OS&D claim photo".to_string()),
        })
        .expect("osd evidence");
        let response = document_photo_evidence_response(
            &photo,
            &evidence,
            Utc.with_ymd_and_hms(2026, 5, 31, 16, 0, 0).unwrap(),
        )
        .expect("evidence response");
        assert_eq!(response.evidence.document_id, photo.id);
        assert_eq!(response.evidence.evidence_type, "osd");
        assert_eq!(response.evidence.linked_record_type, "claim");
        assert_eq!(response.evidence.review_state, "approved");

        let non_photo = DocumentRecord {
            document_type: "invoice".to_string(),
            file_name: "invoice.pdf".to_string(),
            ..photo.clone()
        };
        assert_eq!(
            document_photo_evidence_response(
                &non_photo,
                &evidence,
                Utc.with_ymd_and_hms(2026, 5, 31, 16, 0, 0).unwrap(),
            )
            .unwrap_err(),
            "document_photo_evidence_photo_required"
        );

        let audit = document_photo_evidence_audit_event(
            &actor,
            "Saber Logistics",
            &response.evidence,
            Some("corr-evidence"),
        );
        assert_eq!(audit.route, "/api/documents/:id/photo-evidence");
        assert_eq!(audit.operation, "document_photo_evidence_reviewed");
        assert_eq!(audit.filters["evidence_type"], "osd");
        assert_eq!(audit.filters["linked_record_type"], "claim");
        assert_eq!(audit.filters["review_state"], "approved");
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-evidence"));
    }

    #[test]
    fn document_quality_checks_flag_failures_and_audit_review_routing() {
        let actor = AuthUser {
            id: Uuid::from_u128(18),
            email: "quality@saber.example".to_string(),
            display_name: "Quality Reviewer".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let document = DocumentRecord {
            id: Uuid::from_u128(83),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(2)),
            file_name: "pod-scan.pdf".to_string(),
            document_type: "pod".to_string(),
            status: "uploaded".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 31, 9, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 31, 9, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 31, 9, 0, 0).unwrap(),
        };

        let quality = validate_document_quality_request(&DocumentQualityCheckRequest {
            unreadable_scan: Some(true),
            missing_pages: Some(true),
            wrong_document_type: Some(false),
            blank_file: Some(false),
            low_confidence_ocr: Some(true),
            ocr_confidence: Some(0.42),
            quality_score: None,
            failure_reason: Some("Unreadable POD scan; page 2 missing".to_string()),
        })
        .expect("quality failure");
        assert_eq!(quality.quality_state, "failed");
        assert_eq!(quality.review_state, "needs_review");
        assert_eq!(
            quality.failure_codes,
            vec!["unreadable_scan", "missing_pages", "low_confidence_ocr"]
        );
        assert!(quality.quality_score < 70);

        assert_eq!(
            validate_document_quality_request(&DocumentQualityCheckRequest {
                unreadable_scan: Some(false),
                missing_pages: Some(true),
                wrong_document_type: Some(false),
                blank_file: Some(false),
                low_confidence_ocr: Some(false),
                ocr_confidence: Some(0.91),
                quality_score: None,
                failure_reason: Some(" ".to_string()),
            })
            .unwrap_err(),
            "document_quality_failure_reason_required"
        );
        assert_eq!(
            validate_document_quality_request(&DocumentQualityCheckRequest {
                unreadable_scan: None,
                missing_pages: None,
                wrong_document_type: None,
                blank_file: None,
                low_confidence_ocr: None,
                ocr_confidence: Some(1.25),
                quality_score: None,
                failure_reason: None,
            })
            .unwrap_err(),
            "invalid_document_quality_ocr_confidence"
        );

        let response = document_quality_response(
            &document,
            &quality,
            &actor,
            Utc.with_ymd_and_hms(2026, 5, 31, 17, 0, 0).unwrap(),
        );
        assert_eq!(response.quality.document_id, document.id);
        assert_eq!(response.quality.quality_state, "failed");
        assert_eq!(response.quality.review_state, "needs_review");
        assert!(response.route_to_review);

        let passing = validate_document_quality_request(&DocumentQualityCheckRequest {
            unreadable_scan: Some(false),
            missing_pages: Some(false),
            wrong_document_type: Some(false),
            blank_file: Some(false),
            low_confidence_ocr: Some(false),
            ocr_confidence: Some(0.98),
            quality_score: Some(99),
            failure_reason: None,
        })
        .expect("passing quality");
        assert_eq!(passing.quality_state, "passed");
        assert_eq!(passing.review_state, "ready");
        assert_eq!(passing.quality_score, 99);

        let audit = document_quality_audit_event(
            &actor,
            "Saber Logistics",
            &response.quality,
            response.route_to_review,
            Some("corr-quality"),
        );
        assert_eq!(audit.route, "/api/documents/:id/quality");
        assert_eq!(audit.operation, "document_quality_checked");
        assert_eq!(audit.filters["quality_state"], "failed");
        assert_eq!(audit.filters["route_to_review"], true);
        assert_eq!(audit.filters["failure_codes"][0], "unreadable_scan");
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-quality"));
    }

    #[test]
    fn document_review_assignment_tracks_owner_sla_and_escalation() {
        let actor = AuthUser {
            id: Uuid::from_u128(19),
            email: "assignment@saber.example".to_string(),
            display_name: "Review Assignment".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let document = DocumentRecord {
            id: Uuid::from_u128(84),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(2)),
            file_name: "review-pod.pdf".to_string(),
            document_type: "pod".to_string(),
            status: "needs_review".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 31, 9, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 31, 9, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 31, 9, 0, 0).unwrap(),
        };
        let now = Utc.with_ymd_and_hms(2026, 5, 31, 17, 0, 0).unwrap();
        let owner_user_id = Uuid::from_u128(930);
        let assignment = validate_document_review_assignment_request(
            &DocumentReviewAssignmentRequest {
                owner_user_id: Some(owner_user_id),
                due_at: Some("2026-05-31T16:30:00Z".to_string()),
                queue: Some("claims review".to_string()),
                priority: Some("high".to_string()),
                note: Some("Needs human POD review".to_string()),
            },
            now,
        )
        .expect("valid overdue assignment");
        assert_eq!(assignment.owner_user_id, owner_user_id);
        assert_eq!(assignment.queue, "claims_review");
        assert_eq!(assignment.priority, "critical");
        assert_eq!(assignment.sla_state, "overdue");
        assert!(assignment.escalated);
        assert_eq!(
            assignment.escalated_queue.as_deref(),
            Some("document_review_escalations")
        );

        assert_eq!(
            validate_document_review_assignment_request(
                &DocumentReviewAssignmentRequest {
                    owner_user_id: None,
                    due_at: Some("2026-06-01T16:30:00Z".to_string()),
                    queue: Some("review".to_string()),
                    priority: Some("normal".to_string()),
                    note: None,
                },
                now,
            )
            .unwrap_err(),
            "document_review_assignment_owner_required"
        );
        assert_eq!(
            validate_document_review_assignment_request(
                &DocumentReviewAssignmentRequest {
                    owner_user_id: Some(owner_user_id),
                    due_at: Some("not-a-date".to_string()),
                    queue: Some("review".to_string()),
                    priority: Some("normal".to_string()),
                    note: None,
                },
                now,
            )
            .unwrap_err(),
            "invalid_document_review_assignment_due_at"
        );

        let response = document_review_assignment_response(&document, &assignment, &actor, now);
        assert_eq!(response.assignment.document_id, document.id);
        assert_eq!(response.assignment.owner_user_id, owner_user_id);
        assert_eq!(response.assignment.sla_state, "overdue");
        assert_eq!(response.assignment.priority, "critical");
        assert!(response.assignment.escalated);

        let audit = document_review_assignment_audit_event(
            &actor,
            "Saber Logistics",
            &response.assignment,
            Some("corr-assignment"),
        );
        assert_eq!(audit.route, "/api/documents/:id/review-assignment");
        assert_eq!(audit.operation, "document_review_assignment_updated");
        assert_eq!(audit.filters["owner_user_id"], owner_user_id.to_string());
        assert_eq!(audit.filters["sla_state"], "overdue");
        assert_eq!(audit.filters["escalated"], true);
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-assignment"));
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
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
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
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let allowed = document_download_response(
            &ready,
            "Saber Logistics",
            &actor,
            Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
        )
        .expect("download allowed");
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
        let restricted_download = document_download_response(
            &restricted_ready,
            "Saber Logistics",
            &actor,
            Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
        )
        .expect("restricted download metadata");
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
            document_download_response(
                &pending_scan,
                "Saber Logistics",
                &actor,
                Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
            )
            .unwrap_err(),
            "document_download_scan_not_clean"
        );

        let expired = DocumentRecord {
            status: "retention_expired".to_string(),
            virus_scan_status: "clean".to_string(),
            ..pending_scan
        };
        assert_eq!(
            document_download_response(
                &expired,
                "Saber Logistics",
                &actor,
                Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
            )
            .unwrap_err(),
            "document_download_retention_blocked"
        );

        let legal_hold = DocumentRecord {
            status: "legal_hold".to_string(),
            ..expired
        };
        assert_eq!(
            document_download_response(
                &legal_hold,
                "Saber Logistics",
                &actor,
                Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
            )
            .unwrap_err(),
            "document_download_legal_hold"
        );

        let audit = document_download_audit_event(
            &actor,
            "Saber Logistics",
            document_id,
            "pod.pdf",
            &allowed.signed_url,
            &allowed.watermark,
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
            &allowed.signed_url,
            &allowed.watermark,
            None,
        );
        assert_eq!(
            redacted_audit.filters["file_name"],
            "[redacted-internal-note]"
        );
    }

    #[test]
    fn document_expiration_request_tracks_status_and_task_audit_state() {
        let document_id = Uuid::from_u128(66);
        let actor_id = Uuid::from_u128(10);
        let actor = AuthUser {
            id: actor_id,
            email: "expiration@saber.example".to_string(),
            display_name: "Expiration Reviewer".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let today = NaiveDate::from_ymd_opt(2026, 5, 30).unwrap();

        assert_eq!(
            document_expiration_status(
                Some(NaiveDate::from_ymd_opt(2026, 5, 29).unwrap()),
                30,
                today
            ),
            "expired"
        );
        assert_eq!(
            document_expiration_status(
                Some(NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()),
                30,
                today
            ),
            "expiring"
        );
        assert_eq!(
            document_expiration_status(
                Some(NaiveDate::from_ymd_opt(2026, 8, 1).unwrap()),
                30,
                today
            ),
            "valid"
        );
        assert_eq!(document_expiration_status(None, 30, today), "missing");

        let expiring = validate_document_expiration_request(
            &DocumentExpirationRequest {
                expiration_date: Some("2026-06-15".to_string()),
                alert_days_before: Some(30),
                task_required: Some(true),
                failure_reason: None,
            },
            today,
        )
        .expect("valid expiration");
        assert_eq!(expiring.expiration_status, "expiring");
        assert!(expiring.task_required);

        assert_eq!(
            validate_document_expiration_request(
                &DocumentExpirationRequest {
                    expiration_date: Some("06/15/2026".to_string()),
                    alert_days_before: Some(30),
                    task_required: None,
                    failure_reason: None,
                },
                today,
            )
            .unwrap_err(),
            "invalid_document_expiration_date"
        );
        assert_eq!(
            validate_document_expiration_request(
                &DocumentExpirationRequest {
                    expiration_date: None,
                    alert_days_before: Some(30),
                    task_required: None,
                    failure_reason: None,
                },
                today,
            )
            .unwrap_err(),
            "document_expiration_failure_reason_required"
        );

        let record = DocumentExpirationRecord {
            document_id,
            expiration_date: expiring.expiration_date,
            expiration_status: expiring.expiration_status,
            alert_days_before: expiring.alert_days_before,
            task_required: expiring.task_required,
            task_created_id: None,
            failure_reason: None,
            updated_by_email: actor.email.clone(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 30, 13, 0, 0).unwrap(),
        };
        assert!(document_expiration_should_create_task(&record));

        let audit = document_expiration_audit_event(
            &actor,
            "Saber Logistics",
            document_id,
            &record,
            true,
            Some("corr-expiration"),
        );
        assert_eq!(audit.user_id, Some(actor_id));
        assert_eq!(audit.route, "/api/documents/:id/expiration");
        assert_eq!(audit.operation, "document_expiration_updated");
        assert_eq!(audit.filters["expiration_status"], "expiring");
        assert_eq!(audit.filters["task_required"], true);
        assert_eq!(audit.filters["task_created"], true);
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-expiration"));
    }

    #[test]
    fn document_retention_request_blocks_purge_until_policy_or_hold_is_clear() {
        let document_id = Uuid::from_u128(67);
        let actor_id = Uuid::from_u128(11);
        let actor = AuthUser {
            id: actor_id,
            email: "retention@saber.example".to_string(),
            display_name: "Retention Reviewer".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let document = DocumentRecord {
            id: document_id,
            entity_type: "carrier".to_string(),
            entity_id: Some(Uuid::from_u128(3)),
            file_name: "carrier-w9.pdf".to_string(),
            document_type: "w_9".to_string(),
            status: "approved".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 30, 12, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 30, 12, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 30, 12, 0, 0).unwrap(),
        };
        let today = NaiveDate::from_ymd_opt(2026, 5, 30).unwrap();

        assert_eq!(default_document_retention_class(&document), "tax");
        assert_eq!(
            default_document_retention_until(&document, "tax"),
            NaiveDate::from_ymd_opt(2033, 5, 28).unwrap()
        );
        assert_eq!(
            document_retention_purge_state(
                NaiveDate::from_ymd_opt(2026, 5, 29).unwrap(),
                false,
                today
            ),
            (true, None)
        );
        assert_eq!(
            document_retention_purge_state(
                NaiveDate::from_ymd_opt(2026, 5, 29).unwrap(),
                true,
                today
            ),
            (false, Some("legal_hold".to_string()))
        );

        let retention = validate_document_retention_request(
            &DocumentRetentionRequest {
                retention_class: Some("tax".to_string()),
                retention_until: Some("2030-01-01".to_string()),
                legal_hold: Some(true),
                policy_reason: Some(" Legal review ".to_string()),
            },
            &document,
            today,
        )
        .expect("valid retention");
        assert_eq!(retention.retention_class, "tax");
        assert!(!retention.purge_allowed);
        assert_eq!(retention.purge_block_reason.as_deref(), Some("legal_hold"));
        assert_eq!(retention.policy_reason.as_deref(), Some("Legal review"));

        assert_eq!(
            validate_document_retention_request(
                &DocumentRetentionRequest {
                    retention_class: Some("mystery".to_string()),
                    retention_until: None,
                    legal_hold: None,
                    policy_reason: None,
                },
                &document,
                today,
            )
            .unwrap_err(),
            "invalid_document_retention_class"
        );

        let record = DocumentRetentionRecord {
            document_id,
            retention_class: retention.retention_class,
            retention_until: retention.retention_until,
            legal_hold: retention.legal_hold,
            purge_allowed: retention.purge_allowed,
            purge_block_reason: retention.purge_block_reason,
            policy_reason: retention.policy_reason,
            updated_by_email: actor.email.clone(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 30, 13, 0, 0).unwrap(),
        };
        let audit =
            document_retention_audit_event(&actor, "Saber Logistics", document_id, &record, None);
        assert_eq!(audit.user_id, Some(actor_id));
        assert_eq!(audit.route, "/api/documents/:id/retention");
        assert_eq!(audit.operation, "document_retention_updated");
        assert_eq!(audit.filters["retention_class"], "tax");
        assert_eq!(audit.filters["legal_hold"], true);
        assert_eq!(audit.filters["purge_allowed"], false);
    }

    #[test]
    fn document_purge_workflow_requires_retention_legal_hold_reason_and_audit() {
        let document_id = Uuid::from_u128(646);
        let actor = AuthUser {
            id: Uuid::from_u128(26),
            email: "purge@saber.example".to_string(),
            display_name: "Purge Reviewer".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![DOCUMENT_PERMISSION_PURGE.to_string()],
        };
        let now = Utc.with_ymd_and_hms(2026, 6, 1, 14, 0, 0).unwrap();
        let document = DocumentRecord {
            id: document_id,
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(647)),
            file_name: "expired-pod.pdf".to_string(),
            document_type: "pod".to_string(),
            status: "deleted".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: now - Duration::days(3000),
            created_at: now - Duration::days(3000),
            updated_at: now - Duration::days(10),
        };
        let retention = DocumentRetentionRecord {
            document_id,
            retention_class: "compliance".to_string(),
            retention_until: NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(),
            legal_hold: false,
            purge_allowed: true,
            purge_block_reason: None,
            policy_reason: Some("Retention satisfied".to_string()),
            updated_by_email: "retention@saber.example".to_string(),
            updated_at: now - Duration::days(1),
        };

        assert_eq!(
            validate_document_purge_request(&DocumentPurgeRequest {
                reason: "  ".to_string(),
                confirm: Some(true),
            })
            .unwrap_err(),
            "document_purge_reason_required"
        );
        assert_eq!(
            validate_document_purge_request(&DocumentPurgeRequest {
                reason: "Retention period satisfied".to_string(),
                confirm: Some(false),
            })
            .unwrap_err(),
            "document_purge_confirmation_required"
        );
        assert_eq!(
            document_purge_block_reason(
                &document,
                Some(&DocumentRetentionRecord {
                    purge_allowed: false,
                    purge_block_reason: Some("retention_not_satisfied".to_string()),
                    ..retention.clone()
                }),
                None,
            ),
            Some("retention_not_satisfied")
        );
        assert_eq!(
            document_purge_block_reason(
                &document,
                Some(&retention),
                Some(&DocumentLegalHoldRecord {
                    document_id,
                    legal_hold: true,
                    reason: Some("Claim review".to_string()),
                    release_reason: None,
                    hold_type: "claim".to_string(),
                    updated_by_email: "legal@saber.example".to_string(),
                    updated_at: now,
                }),
            ),
            Some("legal_hold")
        );

        let purge = validate_document_purge_request(&DocumentPurgeRequest {
            reason: " Retention period satisfied; purge approved. ".to_string(),
            confirm: Some(true),
        })
        .expect("valid purge request");
        let response = document_purge_response(&document, &retention, &purge, &actor, now);
        assert_eq!(response.purge.document_id, document_id);
        assert_eq!(response.purge.purge_state, "purged");
        assert_eq!(
            response.purge.reason,
            "Retention period satisfied; purge approved."
        );
        assert_eq!(response.purge.purged_by_email, "purge@saber.example");

        let audit =
            document_purge_audit_event(&actor, "Saber Logistics", &document, &response.purge, None);
        assert_eq!(audit.route, "/api/documents/:id/purge");
        assert_eq!(audit.operation, "document_purged");
        assert_eq!(audit.filters["purge_state"], "purged");
        assert_eq!(audit.filters["retention_until"], "2026-05-01");
        assert_eq!(audit.filters["legal_hold"], false);
    }

    #[test]
    fn document_legal_hold_requires_reasons_blocks_destructive_actions_and_audits() {
        let document_id = Uuid::from_u128(68);
        let actor_id = Uuid::from_u128(12);
        let actor = AuthUser {
            id: actor_id,
            email: "legal@saber.example".to_string(),
            display_name: "Legal Reviewer".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let document = DocumentRecord {
            id: document_id,
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(3)),
            file_name: "claim-photo-jane@example.com.pdf".to_string(),
            document_type: "claim_document".to_string(),
            status: "approved".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 30, 12, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 30, 12, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 30, 12, 0, 0).unwrap(),
        };

        let placed = validate_document_legal_hold_request(&DocumentLegalHoldRequest {
            legal_hold: true,
            reason: Some(" Claim litigation review ".to_string()),
            release_reason: None,
            hold_type: Some("litigation".to_string()),
        })
        .expect("valid hold");
        assert!(placed.legal_hold);
        assert_eq!(placed.hold_type, "legal");
        assert_eq!(placed.reason.as_deref(), Some("Claim litigation review"));

        assert_eq!(
            validate_document_legal_hold_request(&DocumentLegalHoldRequest {
                legal_hold: true,
                reason: None,
                release_reason: None,
                hold_type: None,
            })
            .unwrap_err(),
            "document_legal_hold_reason_required"
        );
        assert_eq!(
            validate_document_legal_hold_request(&DocumentLegalHoldRequest {
                legal_hold: false,
                reason: Some("Claim litigation review".to_string()),
                release_reason: None,
                hold_type: Some("legal".to_string()),
            })
            .unwrap_err(),
            "document_legal_hold_release_reason_required"
        );
        assert_eq!(
            validate_document_legal_hold_request(&DocumentLegalHoldRequest {
                legal_hold: true,
                reason: Some("review".to_string()),
                release_reason: None,
                hold_type: Some("mystery".to_string()),
            })
            .unwrap_err(),
            "invalid_document_legal_hold_type"
        );

        let active = DocumentLegalHoldRecord {
            document_id,
            legal_hold: true,
            reason: placed.reason,
            release_reason: None,
            hold_type: placed.hold_type,
            updated_by_email: actor.email.clone(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 30, 13, 0, 0).unwrap(),
        };
        assert_eq!(
            document_legal_hold_blocks_destructive_action(Some(&active)).unwrap_err(),
            "document_legal_hold_active"
        );

        let audit = document_legal_hold_audit_event(
            &actor,
            "Saber Logistics",
            &document,
            &active,
            Some("corr-hold"),
        );
        assert_eq!(audit.user_id, Some(actor_id));
        assert_eq!(audit.route, "/api/documents/:id/legal-hold");
        assert_eq!(audit.operation, "document_legal_hold_placed");
        assert_eq!(audit.filters["legal_hold"], true);
        assert_eq!(audit.filters["hold_type"], "legal");
        assert_eq!(audit.filters["reason"], "Claim litigation review");
        assert_eq!(audit.filters["file_name"], "[redacted-email]");
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-hold"));

        let released = DocumentLegalHoldRecord {
            legal_hold: false,
            reason: active.reason,
            release_reason: Some("Matter closed".to_string()),
            ..active
        };
        assert!(document_legal_hold_blocks_destructive_action(Some(&released)).is_ok());
        let release_audit =
            document_legal_hold_audit_event(&actor, "Saber Logistics", &document, &released, None);
        assert_eq!(release_audit.operation, "document_legal_hold_released");
        assert_eq!(release_audit.filters["release_reason"], "Matter closed");
    }

    #[test]
    fn document_lifecycle_actions_require_reason_policy_and_audit_evidence() {
        let document_id = Uuid::from_u128(69);
        let actor_id = Uuid::from_u128(13);
        let actor = AuthUser {
            id: actor_id,
            email: "lifecycle@saber.example".to_string(),
            display_name: "Lifecycle Reviewer".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let document = DocumentRecord {
            id: document_id,
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(3)),
            file_name: "pod.pdf".to_string(),
            document_type: "pod".to_string(),
            status: "approved".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 30, 12, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 30, 12, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 30, 12, 0, 0).unwrap(),
        };

        let archive = validate_document_lifecycle_request(
            "archive",
            &DocumentLifecycleRequest {
                reason: " Billing complete ".to_string(),
            },
        )
        .expect("valid archive");
        assert_eq!(archive.action, "archive");
        assert_eq!(archive.status, "archived");
        assert_eq!(archive.reason, "Billing complete");
        assert_eq!(
            validate_document_lifecycle_request(
                "delete",
                &DocumentLifecycleRequest {
                    reason: " ".to_string(),
                },
            )
            .unwrap_err(),
            "document_lifecycle_reason_required"
        );
        assert!(document_lifecycle_status_allows_action(&document.status, &archive).is_ok());
        assert_eq!(
            document_lifecycle_status_allows_action("deleted", &archive).unwrap_err(),
            "document_lifecycle_state_conflict"
        );

        let delete = validate_document_lifecycle_request(
            "delete",
            &DocumentLifecycleRequest {
                reason: "Retention satisfied cleanup".to_string(),
            },
        )
        .expect("valid delete");
        let active_hold = DocumentLegalHoldRecord {
            document_id,
            legal_hold: true,
            reason: Some("Litigation".to_string()),
            release_reason: None,
            hold_type: "legal".to_string(),
            updated_by_email: actor.email.clone(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 30, 13, 0, 0).unwrap(),
        };
        assert_eq!(
            document_legal_hold_blocks_destructive_action(Some(&active_hold)).unwrap_err(),
            "document_legal_hold_active"
        );
        let blocked_retention = DocumentRetentionRecord {
            document_id,
            retention_class: "standard".to_string(),
            retention_until: NaiveDate::from_ymd_opt(2030, 1, 1).unwrap(),
            legal_hold: false,
            purge_allowed: false,
            purge_block_reason: Some("retention_not_satisfied".to_string()),
            policy_reason: Some("Policy".to_string()),
            updated_by_email: actor.email.clone(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 30, 13, 0, 0).unwrap(),
        };
        assert!(!blocked_retention.purge_allowed);
        assert_eq!(delete.operation, "document_deleted");

        let archived = DocumentRecord {
            status: "archived".to_string(),
            ..document.clone()
        };
        let restore = validate_document_lifecycle_request(
            "restore",
            &DocumentLifecycleRequest {
                reason: "Reopened by operations".to_string(),
            },
        )
        .expect("valid restore");
        assert!(document_lifecycle_status_allows_action(&archived.status, &restore).is_ok());
        assert_eq!(
            document_lifecycle_status_allows_action("approved", &restore).unwrap_err(),
            "document_restore_state_invalid"
        );

        let archived_document = DocumentRecord {
            status: "archived".to_string(),
            ..document.clone()
        };
        let audit = document_lifecycle_audit_event(
            &actor,
            "Saber Logistics",
            &document,
            &archived_document,
            &archive,
            Some("corr-lifecycle"),
        );
        assert_eq!(audit.user_id, Some(actor_id));
        assert_eq!(audit.route, "/api/documents/:id/archive");
        assert_eq!(audit.operation, "document_archived");
        assert_eq!(audit.filters["previous_status"], "approved");
        assert_eq!(audit.filters["status"], "archived");
        assert_eq!(audit.filters["reason"], "Billing complete");
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-lifecycle"));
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
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            virus_scan_status: "pending".to_string(),
            review_state: "needs_review".to_string(),
            health_state: "scan_pending".to_string(),
        };

        assert_eq!(record.id, id);
        assert_eq!(record.load_id, Some(load_id));
        assert_eq!(record.customer.as_deref(), Some("Acme Foods"));
        assert_eq!(record.owner.as_deref(), Some("Ops Lead"));
        assert_eq!(record.source, "upload");
        assert_eq!(record.virus_scan_status, "pending");
        assert_eq!(record.review_state, "needs_review");
        assert_eq!(record.health_state, "scan_pending");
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
    fn document_health_state_classifies_release_and_blocking_states() {
        let load_id = Uuid::from_u128(9001);
        assert_eq!(
            document_health_state("approved", "clean", Some("Ops"), Some(load_id)),
            "ready"
        );
        assert_eq!(
            document_health_state("needs_review", "clean", Some("Ops"), Some(load_id)),
            "needs_review"
        );
        assert_eq!(
            document_health_state("approved", "clean", None, Some(load_id)),
            "missing_data"
        );
        assert_eq!(
            document_health_state("approved", "pending", Some("Ops"), Some(load_id)),
            "scan_pending"
        );
        assert_eq!(
            document_health_state("approved", "infected", Some("Ops"), Some(load_id)),
            "scan_failed"
        );
        assert_eq!(
            document_health_state("rejected", "clean", Some("Ops"), Some(load_id)),
            "rejected"
        );
        assert_eq!(
            document_health_state("expired", "clean", Some("Ops"), Some(load_id)),
            "expired"
        );
        assert_eq!(
            document_health_state("legal_hold", "clean", Some("Ops"), Some(load_id)),
            "legal_hold"
        );
        assert_eq!(
            document_health_state("archived", "clean", Some("Ops"), Some(load_id)),
            "archived"
        );
        assert_eq!(
            document_health_state("deleted", "clean", Some("Ops"), Some(load_id)),
            "deleted"
        );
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
            external_source_id: None,
            received_at: None,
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
            external_source_id: None,
            received_at: None,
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
            external_source_id: None,
            received_at: None,
        };
        assert_eq!(
            validate_document_upload_request(&missing_link).unwrap_err(),
            "linked_record_required"
        );
    }

    #[test]
    fn document_email_ingestion_selects_high_confidence_matches_and_routes_unmatched_to_review() {
        let load_id = Uuid::from_u128(100);
        let carrier_id = Uuid::from_u128(101);
        let request = DocumentEmailIngestionRequest {
            message_id: "msg-2026-05-31-001".to_string(),
            sender: "carrier@example.com".to_string(),
            subject: Some("POD and carrier packet".to_string()),
            received_at: Some("2026-05-31T12:30:00Z".to_string()),
            match_confidence_threshold: Some(0.85),
            attachments: vec![
                DocumentEmailAttachmentRequest {
                    file_name: "pod.pdf".to_string(),
                    content_type: Some("application/pdf".to_string()),
                    file_size_bytes: Some(2048),
                    file_hash: None,
                    document_type: Some("pod".to_string()),
                    external_source_id: Some("part-1".to_string()),
                    match_candidates: Some(vec![
                        DocumentEmailMatchCandidateRequest {
                            linked_record_type: "load".to_string(),
                            linked_record_id: Some(load_id),
                            confidence: 0.93,
                            reason: Some("load number in subject".to_string()),
                        },
                        DocumentEmailMatchCandidateRequest {
                            linked_record_type: "carrier".to_string(),
                            linked_record_id: Some(carrier_id),
                            confidence: 0.72,
                            reason: Some("sender domain".to_string()),
                        },
                    ]),
                },
                DocumentEmailAttachmentRequest {
                    file_name: "unknown.txt".to_string(),
                    content_type: Some("text/plain".to_string()),
                    file_size_bytes: Some(512),
                    file_hash: None,
                    document_type: None,
                    external_source_id: None,
                    match_candidates: Some(vec![DocumentEmailMatchCandidateRequest {
                        linked_record_type: "carrier".to_string(),
                        linked_record_id: Some(carrier_id),
                        confidence: 0.42,
                        reason: Some("sender domain only".to_string()),
                    }]),
                },
            ],
        };

        let normalized = validate_document_email_ingestion_request(&request).unwrap();
        assert_eq!(normalized.message_id, "msg-2026-05-31-001");
        assert_eq!(normalized.sender, "carrier@example.com");
        assert_eq!(
            normalized.received_at,
            Utc.with_ymd_and_hms(2026, 5, 31, 12, 30, 0).unwrap()
        );
        assert_eq!(normalized.attachments.len(), 2);
        assert_eq!(normalized.attachments[0].document_type, "pod");
        assert_eq!(normalized.attachments[0].match_state, "auto_linked");
        assert_eq!(
            normalized.attachments[0]
                .selected_match
                .as_ref()
                .map(|candidate| (
                    candidate.linked_record_type.as_str(),
                    candidate.linked_record_id
                )),
            Some(("load", load_id))
        );
        assert_eq!(normalized.attachments[1].document_type, "email_attachment");
        assert_eq!(normalized.attachments[1].match_state, "needs_review");
        assert!(normalized.attachments[1].selected_match.is_none());

        let invalid_sender = DocumentEmailIngestionRequest {
            sender: "not-an-email".to_string(),
            ..request.clone()
        };
        assert_eq!(
            validate_document_email_ingestion_request(&invalid_sender).unwrap_err(),
            "invalid_document_email_sender"
        );
    }

    #[test]
    fn document_matching_confidence_auto_links_above_threshold_and_routes_low_to_review() {
        let actor = AuthUser {
            id: Uuid::from_u128(23),
            email: "matching@saber.example".to_string(),
            display_name: "Document Matching".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let document_id = Uuid::from_u128(620);
        let load_id = Uuid::from_u128(621);
        let carrier_id = Uuid::from_u128(622);
        let now = Utc.with_ymd_and_hms(2026, 6, 1, 11, 0, 0).unwrap();

        let normalized =
            validate_document_matching_confidence_request(&DocumentMatchingConfidenceRequest {
                threshold: Some(0.85),
                candidates: vec![
                    DocumentMatchingCandidateRequest {
                        linked_record_type: "load".to_string(),
                        linked_record_id: Some(load_id),
                        confidence: 0.91,
                        reason: Some("load number and customer reference matched".to_string()),
                    },
                    DocumentMatchingCandidateRequest {
                        linked_record_type: "carrier".to_string(),
                        linked_record_id: Some(carrier_id),
                        confidence: 0.62,
                        reason: Some("sender domain matched carrier".to_string()),
                    },
                ],
                note: Some("Inbound POD matched to load".to_string()),
            })
            .expect("valid confidence request");
        assert_eq!(normalized.match_state, "auto_linked");
        assert_eq!(normalized.review_state, "auto_link_ready");
        assert_eq!(normalized.threshold, 0.85);
        assert_eq!(normalized.top_confidence, Some(0.91));
        assert_eq!(
            normalized
                .selected_match
                .as_ref()
                .map(|candidate| candidate.linked_record_type.as_str()),
            Some("load")
        );

        let response = document_matching_confidence_response(document_id, &normalized, &actor, now);
        assert_eq!(response.matching.document_id, document_id);
        assert_eq!(response.matching.match_state, "auto_linked");
        assert_eq!(response.matching.review_required, false);
        assert_eq!(response.matching.matched_record_id, Some(load_id));

        let low_confidence =
            validate_document_matching_confidence_request(&DocumentMatchingConfidenceRequest {
                threshold: Some(0.85),
                candidates: vec![DocumentMatchingCandidateRequest {
                    linked_record_type: "carrier".to_string(),
                    linked_record_id: Some(carrier_id),
                    confidence: 0.61,
                    reason: Some("sender domain only".to_string()),
                }],
                note: None,
            })
            .expect("valid low confidence request");
        assert_eq!(low_confidence.match_state, "needs_review");
        assert_eq!(low_confidence.review_state, "needs_review");
        assert_eq!(low_confidence.selected_match, None);
        assert_eq!(low_confidence.top_confidence, Some(0.61));

        assert_eq!(
            validate_document_matching_confidence_request(&DocumentMatchingConfidenceRequest {
                threshold: Some(1.25),
                candidates: vec![DocumentMatchingCandidateRequest {
                    linked_record_type: "load".to_string(),
                    linked_record_id: Some(load_id),
                    confidence: 0.91,
                    reason: None,
                }],
                note: None,
            })
            .unwrap_err(),
            "invalid_document_matching_threshold"
        );

        let audit = document_matching_confidence_audit_event(
            &actor,
            "Saber Logistics",
            &response.matching,
            Some("corr-matching"),
        );
        assert_eq!(audit.route, "/api/documents/:id/matching-confidence");
        assert_eq!(audit.operation, "document_matching_confidence_updated");
        assert_eq!(audit.filters["match_state"], "auto_linked");
        assert_eq!(audit.filters["review_required"], false);
        assert_eq!(audit.filters["top_confidence"], 0.91);
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-matching"));
    }

    #[test]
    fn document_matching_conflict_resolution_records_selection_reason_and_audit() {
        let actor = AuthUser {
            id: Uuid::from_u128(24),
            email: "conflicts@saber.example".to_string(),
            display_name: "Document Conflicts".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_DOCUMENTS.to_string()],
        };
        let document_id = Uuid::from_u128(630);
        let load_id = Uuid::from_u128(631);
        let customer_id = Uuid::from_u128(632);
        let carrier_id = Uuid::from_u128(633);
        let now = Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap();

        let resolution = validate_document_matching_conflict_resolution_request(
            &DocumentMatchingConflictResolutionRequest {
                selected_record_type: "load".to_string(),
                selected_record_id: Some(load_id),
                reason: "POD references the selected load number and delivery date".to_string(),
                candidates: vec![
                    DocumentMatchingCandidateRequest {
                        linked_record_type: "customer".to_string(),
                        linked_record_id: Some(customer_id),
                        confidence: 0.78,
                        reason: Some("customer name matched".to_string()),
                    },
                    DocumentMatchingCandidateRequest {
                        linked_record_type: "load".to_string(),
                        linked_record_id: Some(load_id),
                        confidence: 0.74,
                        reason: Some("load number matched".to_string()),
                    },
                    DocumentMatchingCandidateRequest {
                        linked_record_type: "carrier".to_string(),
                        linked_record_id: Some(carrier_id),
                        confidence: 0.69,
                        reason: Some("sender matched carrier".to_string()),
                    },
                ],
            },
        )
        .expect("valid conflict resolution");
        assert_eq!(resolution.selected_record_type, "load");
        assert_eq!(resolution.selected_record_id, load_id);
        assert_eq!(resolution.conflict_state, "resolved");
        assert_eq!(resolution.candidates.len(), 3);
        assert_eq!(resolution.candidates[0].linked_record_type, "customer");

        assert_eq!(
            validate_document_matching_conflict_resolution_request(
                &DocumentMatchingConflictResolutionRequest {
                    selected_record_type: "invoice".to_string(),
                    selected_record_id: Some(Uuid::from_u128(634)),
                    reason: "Invoice number looks close".to_string(),
                    candidates: vec![
                        DocumentMatchingCandidateRequest {
                            linked_record_type: "load".to_string(),
                            linked_record_id: Some(load_id),
                            confidence: 0.74,
                            reason: None,
                        },
                        DocumentMatchingCandidateRequest {
                            linked_record_type: "customer".to_string(),
                            linked_record_id: Some(customer_id),
                            confidence: 0.62,
                            reason: None,
                        },
                    ],
                },
            )
            .unwrap_err(),
            "document_matching_conflict_selection_not_candidate"
        );

        assert_eq!(
            validate_document_matching_conflict_resolution_request(
                &DocumentMatchingConflictResolutionRequest {
                    selected_record_type: "load".to_string(),
                    selected_record_id: Some(load_id),
                    reason: "  ".to_string(),
                    candidates: vec![DocumentMatchingCandidateRequest {
                        linked_record_type: "load".to_string(),
                        linked_record_id: Some(load_id),
                        confidence: 0.74,
                        reason: None,
                    }],
                },
            )
            .unwrap_err(),
            "document_matching_conflict_reason_required"
        );

        let response =
            document_matching_conflict_resolution_response(document_id, &resolution, &actor, now);
        assert_eq!(response.resolution.document_id, document_id);
        assert_eq!(response.resolution.selected_record_type, "load");
        assert_eq!(response.resolution.selected_record_id, load_id);
        assert_eq!(response.resolution.resolved_by_email, actor.email);

        let audit = document_matching_conflict_resolution_audit_event(
            &actor,
            "Saber Logistics",
            &response.resolution,
            Some("corr-conflict"),
        );
        assert_eq!(audit.route, "/api/documents/:id/matching-conflicts/resolve");
        assert_eq!(audit.operation, "document_matching_conflict_resolved");
        assert_eq!(audit.filters["selected_record_type"], "load");
        assert_eq!(audit.filters["candidate_count"], 3);
        assert_eq!(audit.correlation_id.as_deref(), Some("corr-conflict"));
    }

    #[test]
    fn document_stloads_sync_request_preserves_source_ids_and_sync_timestamps() {
        let load_id = Uuid::from_u128(88);
        let request = DocumentStloadsSyncRequest {
            stloads_load_id: "stloads-load-100".to_string(),
            load_id: Some(load_id),
            synced_at: Some("2026-05-31T14:00:00Z".to_string()),
            documents: vec![DocumentStloadsSyncDocumentRequest {
                stloads_document_id: "stloads-doc-abc-123".to_string(),
                document_type: "pod".to_string(),
                file_name: "pod-stloads.pdf".to_string(),
                content_type: Some("application/pdf".to_string()),
                file_size_bytes: Some(4096),
                file_hash: Some("abcdefabcdefabcdefabcdefabcdefab".to_string()),
                stloads_url: Some("https://stloads.example/documents/abc-123".to_string()),
                updated_at: Some("2026-05-31T13:55:00Z".to_string()),
            }],
        };

        let normalized = validate_document_stloads_sync_request(&request).unwrap();
        assert_eq!(normalized.stloads_load_id, "stloads-load-100");
        assert_eq!(normalized.load_id, load_id);
        assert_eq!(
            normalized.synced_at,
            Utc.with_ymd_and_hms(2026, 5, 31, 14, 0, 0).unwrap()
        );
        assert_eq!(
            normalized.documents[0].stloads_document_id,
            "stloads-doc-abc-123"
        );
        assert_eq!(normalized.documents[0].document_type, "pod");
        assert_eq!(
            normalized.documents[0].updated_at,
            Some(Utc.with_ymd_and_hms(2026, 5, 31, 13, 55, 0).unwrap())
        );

        let invalid = DocumentStloadsSyncRequest {
            stloads_load_id: "bad id!".to_string(),
            ..request
        };
        assert_eq!(
            validate_document_stloads_sync_request(&invalid).unwrap_err(),
            "document_stloads_load_id_required"
        );
    }

    #[test]
    fn document_billing_handoff_requires_approved_required_documents() {
        let load_id = Uuid::from_u128(55);
        let pod_id = Uuid::from_u128(56);
        let rate_id = Uuid::from_u128(57);
        let request = DocumentBillingHandoffRequest {
            load_id: Some(load_id),
            invoice_id: Some(Uuid::from_u128(58)),
            document_ids: vec![pod_id, rate_id],
            required_document_types: Some(vec!["pod".to_string(), "rate confirmation".to_string()]),
            reason: Some("Ready for accounting".to_string()),
        };
        let normalized = validate_document_billing_handoff_request(&request).unwrap();
        assert_eq!(normalized.load_id, load_id);
        assert_eq!(
            normalized.required_document_types,
            vec!["pod".to_string(), "rate_confirmation".to_string()]
        );

        let pod = DocumentRecord {
            id: pod_id,
            entity_type: "load".to_string(),
            entity_id: Some(load_id),
            file_name: "pod.pdf".to_string(),
            document_type: "pod".to_string(),
            status: "approved".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
        };
        let rate = DocumentRecord {
            id: rate_id,
            document_type: "rate_confirmation".to_string(),
            file_name: "rate-confirmation.pdf".to_string(),
            ..pod.clone()
        };
        assert!(document_billing_handoff_policy(&normalized, &[pod.clone(), rate]).is_ok());

        assert_eq!(
            document_billing_handoff_policy(&normalized, &[pod.clone()]).unwrap_err(),
            "document_billing_handoff_required_document_missing"
        );
        let rejected = DocumentRecord {
            status: "rejected".to_string(),
            ..pod
        };
        assert_eq!(
            document_billing_handoff_policy(&normalized, &[rejected]).unwrap_err(),
            "document_billing_handoff_document_not_approved"
        );

        let duplicate = DocumentBillingHandoffRequest {
            document_ids: vec![pod_id, pod_id],
            ..request
        };
        assert_eq!(
            validate_document_billing_handoff_request(&duplicate).unwrap_err(),
            "document_billing_handoff_duplicate_document"
        );
    }

    #[test]
    fn document_compliance_handoff_tracks_approved_expired_missing_and_rejected_states() {
        let carrier_id = Uuid::from_u128(77);
        let insurance_id = Uuid::from_u128(78);
        let w9_id = Uuid::from_u128(79);
        let request = DocumentComplianceHandoffRequest {
            entity_type: "carrier".to_string(),
            entity_id: Some(carrier_id),
            document_ids: vec![insurance_id, w9_id],
            required_document_types: Some(vec!["insurance".to_string(), "W-9".to_string()]),
            reason: Some("Carrier compliance review".to_string()),
        };
        let normalized = validate_document_compliance_handoff_request(&request).unwrap();
        assert_eq!(normalized.entity_type, "carrier");
        assert_eq!(
            normalized.required_document_types,
            vec!["insurance".to_string(), "w_9".to_string()]
        );

        let insurance = DocumentRecord {
            id: insurance_id,
            entity_type: "carrier".to_string(),
            entity_id: Some(carrier_id),
            file_name: "insurance.pdf".to_string(),
            document_type: "insurance".to_string(),
            status: "approved".to_string(),
            virus_scan_status: "clean".to_string(),
            source: "upload".to_string(),
            external_source_id: None,
            received_at: Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 31, 12, 0, 0).unwrap(),
        };
        let w9 = DocumentRecord {
            id: w9_id,
            document_type: "w_9".to_string(),
            file_name: "w9.pdf".to_string(),
            ..insurance.clone()
        };
        let items = document_compliance_handoff_items(
            &normalized,
            vec![
                (insurance.clone(), Some("valid".to_string())),
                (w9.clone(), None),
            ],
        );
        assert_eq!(
            document_compliance_missing_required_types(&normalized, &items),
            Vec::<String>::new()
        );
        assert!(document_compliance_handoff_policy(&normalized, &items, &[]).is_ok());
        assert_eq!(document_compliance_handoff_state(&items, &[]), "approved");

        let expired_items = document_compliance_handoff_items(
            &normalized,
            vec![
                (insurance.clone(), Some("expired".to_string())),
                (w9.clone(), None),
            ],
        );
        assert_eq!(expired_items[0].compliance_state, "expired");
        assert_eq!(
            document_compliance_handoff_state(&expired_items, &[]),
            "expired"
        );

        let missing = document_compliance_missing_required_types(&normalized, &items[..1]);
        assert_eq!(missing, vec!["w_9".to_string()]);
        assert_eq!(
            document_compliance_handoff_policy(&normalized, &items[..1], &missing).unwrap_err(),
            "document_compliance_handoff_required_document_missing"
        );

        let rejected = DocumentRecord {
            status: "rejected".to_string(),
            ..w9
        };
        let rejected_items = document_compliance_handoff_items(&normalized, vec![(rejected, None)]);
        assert_eq!(
            document_compliance_handoff_policy(&normalized, &rejected_items, &[]).unwrap_err(),
            "document_compliance_handoff_rejected"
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
                external_source_id: Some("carrier-doc-123".to_string()),
                received_at: Some("2026-05-23T01:00:00Z".to_string()),
            };
            let normalized = validate_document_upload_request(&request).unwrap();
            assert_eq!(normalized.linked_record_type, linked_record_type);
            assert_eq!(normalized.source, "carrier_portal");
            assert_eq!(
                normalized.external_source_id.as_deref(),
                Some("carrier-doc-123")
            );
            assert_eq!(
                normalized.received_at,
                Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap()
            );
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
            external_source_id: None,
            received_at: None,
        };
        assert_eq!(
            validate_document_upload_request(&unsupported).unwrap_err(),
            "invalid_linked_record_type"
        );

        let invalid_external = DocumentUploadRequest {
            document_type: "pod".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: Some(Uuid::from_u128(1)),
            file_name: "pod.pdf".to_string(),
            content_type: Some("application/pdf".to_string()),
            file_size_bytes: Some(1024),
            file_hash: None,
            source: Some("edi".to_string()),
            external_source_id: Some("bad source id!".to_string()),
            received_at: Some("2026-05-23T01:00:00Z".to_string()),
        };
        assert_eq!(
            validate_document_upload_request(&invalid_external).unwrap_err(),
            "invalid_document_external_source_id"
        );

        let invalid_received = DocumentUploadRequest {
            external_source_id: Some("edi-123".to_string()),
            received_at: Some("05/23/2026".to_string()),
            ..invalid_external
        };
        assert_eq!(
            validate_document_upload_request(&invalid_received).unwrap_err(),
            "invalid_document_received_at"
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
            external_source_id: None,
            received_at: None,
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
            external_source_id: Some("message-abc-123".to_string()),
            received_at: Some("2026-05-23T01:00:00Z".to_string()),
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
                external_source_id: None,
                received_at: None,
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
            external_source_id: None,
            received_at: None,
        };
        assert_eq!(
            validate_document_upload_request(&unsupported).unwrap_err(),
            "invalid_document_type"
        );
    }
}
