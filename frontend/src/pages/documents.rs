use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map, use_query_map};
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

const DOCUMENT_LIBRARY_SORTS: &[&str] = &[
    "type_asc",
    "type_desc",
    "status_asc",
    "status_desc",
    "owner_asc",
    "owner_desc",
    "uploaded_asc",
    "uploaded_desc",
    "source_asc",
    "source_desc",
];
const DOCUMENT_REVIEW_STATUSES: &[&str] = &[
    "missing_data",
    "missing_required",
    "needs_review",
    "expiring",
    "rejected",
    "approved",
    "billing_ready",
    "compliance_ready",
    "claims",
    "archived",
    "correction_requested",
    "approval_required",
    "rejection_required",
    "owner_assignment",
    "scan_pending",
    "scan_failed",
];
const DOCUMENT_REVIEW_AGES: &[&str] = &[
    "today",
    "over_1_day",
    "over_3_days",
    "over_7_days",
    "over_30_days",
];
const MAX_DOCUMENT_UPLOAD_BYTES: i64 = 50 * 1024 * 1024;
const APPROVED_DOCUMENT_CONTENT_TYPES: &[(&str, &str)] = &[
    ("application/pdf", "PDF"),
    ("image/jpeg", "JPEG"),
    ("image/png", "PNG"),
    ("image/webp", "WebP"),
    ("text/plain", "Text"),
    ("text/csv", "CSV"),
    ("application/msword", "Word"),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "Word DOCX",
    ),
    ("application/vnd.ms-excel", "Excel"),
    (
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "Excel XLSX",
    ),
];
const DOCUMENT_CLASSIFICATIONS: &[(&str, &str)] = &[
    ("bol", "BOL"),
    ("pod", "POD"),
    ("rate_confirmation", "Rate confirmation"),
    ("invoice", "Invoice"),
    ("label", "Label"),
    ("lumper_receipt", "Lumper receipt"),
    ("scale_ticket", "Scale ticket"),
    ("accessorial_proof", "Accessorial proof"),
    ("carrier_packet", "Carrier packet"),
    ("insurance", "Insurance"),
    ("authority", "Authority"),
    ("w_9", "W-9"),
    ("claim_document", "Claim document"),
    ("claim_form", "Claim form"),
    ("inspection_note", "Inspection note"),
    ("carrier_notice", "Carrier notice"),
    ("customer_evidence", "Customer evidence"),
    ("compliance_document", "Compliance document"),
    ("photo", "Photo"),
    ("photo_evidence", "Photo evidence"),
    ("invoice_packet", "Invoice packet"),
    ("pod_checklist", "POD checklist"),
    ("claim_packet", "Claim packet"),
    ("compliance_packet", "Compliance packet"),
    ("pickup_document", "Pickup document"),
    ("customer_required_document", "Customer-required document"),
    ("carrier_required_document", "Carrier-required document"),
    ("internal_review", "Internal review"),
    ("email_attachment", "Email attachment"),
    ("custom", "Custom"),
];
const DOCUMENT_LINK_RECORD_TYPES: &[(&str, &str)] = &[
    ("load", "Load"),
    ("ltl_order", "LTL order"),
    ("carrier", "Carrier"),
    ("customer", "Customer"),
    ("shipper", "Shipper"),
    ("location", "Location"),
    ("asset", "Asset"),
    ("task", "Task"),
    ("invoice", "Invoice"),
    ("claim", "Claim"),
    ("tracking_event", "Tracking event"),
    ("edi_tender", "EDI tender"),
];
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
const DOCUMENT_PERMISSION_ADMIN: &str = "documents.admin";
#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct DocumentDetail {
    id: String,
    entity_type: String,
    entity_id: Option<String>,
    file_name: String,
    document_type: String,
    status: String,
    virus_scan_status: String,
    source: String,
    external_source_id: Option<String>,
    received_at: String,
    created_at: String,
    updated_at: String,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct DocumentReviewDecisionResponse {
    document: DocumentDetail,
    action: String,
    status: String,
    reason: Option<String>,
    reviewed_by: String,
    reviewed_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentPreviewResponse {
    document_id: String,
    file_name: String,
    content_type: String,
    preview_kind: String,
    available: bool,
    unavailable_reason: Option<String>,
    redaction: DocumentRedactionSummary,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
struct DocumentVersionRecord {
    id: String,
    document_id: String,
    version_number: i32,
    file_name: String,
    document_type: String,
    status: String,
    content_type: String,
    file_size_bytes: i64,
    source: String,
    reason: Option<String>,
    created_by_email: String,
    created_at: String,
    is_current: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentVersionListResponse {
    document_id: String,
    versions: Vec<DocumentVersionRecord>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct DocumentVersionCreateResponse {
    document: DocumentDetail,
    version: DocumentVersionRecord,
    action: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentDuplicateCandidate {
    id: String,
    file_name: String,
    document_type: String,
    status: String,
    entity_type: String,
    entity_id: Option<String>,
    created_at: String,
    match_reasons: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentDuplicateValidationResponse {
    duplicate_state: String,
    candidates: Vec<DocumentDuplicateCandidate>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTextExtractionRecord {
    document_id: String,
    extraction_status: String,
    redacted_text: Option<String>,
    failure_reason: Option<String>,
    extraction_source: String,
    extracted_by_email: String,
    extracted_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTextExtractionResponse {
    extraction: DocumentTextExtractionRecord,
    redacted: bool,
    redaction: DocumentRedactionSummary,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentExpirationRecord {
    document_id: String,
    expiration_date: Option<String>,
    expiration_status: String,
    alert_days_before: i32,
    task_required: bool,
    task_created_id: Option<String>,
    failure_reason: Option<String>,
    updated_by_email: String,
    updated_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentExpirationResponse {
    expiration: DocumentExpirationRecord,
    task_created: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentRetentionRecord {
    document_id: String,
    retention_class: String,
    retention_until: String,
    legal_hold: bool,
    purge_allowed: bool,
    purge_block_reason: Option<String>,
    policy_reason: Option<String>,
    updated_by_email: String,
    updated_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentRetentionResponse {
    retention: DocumentRetentionRecord,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentLegalHoldRecord {
    document_id: String,
    legal_hold: bool,
    reason: Option<String>,
    release_reason: Option<String>,
    hold_type: String,
    updated_by_email: String,
    updated_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentLegalHoldResponse {
    legal_hold: DocumentLegalHoldRecord,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
struct DocumentNoteRecord {
    id: String,
    document_id: String,
    note_text: String,
    redacted_note_text: String,
    visibility: String,
    external_visible: bool,
    created_by_email: String,
    updated_by_email: Option<String>,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentNotesResponse {
    notes: Vec<DocumentNoteRecord>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentRedactionSummary {
    required: bool,
    policy: String,
    fields_redacted: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
struct DocumentLibraryRecord {
    id: String,
    document_type: String,
    load_id: Option<String>,
    load_number: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    status: String,
    owner: Option<String>,
    uploaded_by: String,
    upload_time: String,
    source: String,
    external_source_id: Option<String>,
    received_at: String,
    virus_scan_status: String,
    review_state: String,
    health_state: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentLibraryRow {
    id: String,
    document: String,
    document_type: String,
    related_record: String,
    customer_carrier: String,
    load: String,
    customer: String,
    carrier: String,
    status: String,
    status_summary: String,
    owner: String,
    uploaded_by: String,
    upload_time: String,
    uploaded: String,
    source: String,
    source_summary: String,
    external_source: String,
    received_at: String,
    scan_status: String,
    external_action_state: String,
    review_state: String,
    health_state: String,
    next_action: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentInspectorAction {
    label: String,
    route: String,
    enabled: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct DocumentUiPermissions {
    view: bool,
    upload: bool,
    preview: bool,
    download: bool,
    approve: bool,
    reject: bool,
    delete: bool,
    archive: bool,
    restore: bool,
    purge: bool,
    ocr: bool,
    link: bool,
    export: bool,
    admin: bool,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentSessionResponse {
    user: Option<DocumentSessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentSessionUser {
    email: Option<String>,
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DocumentReviewQueueFilters {
    q: String,
    owner: String,
    status: String,
    source: String,
    document_type: String,
    customer: String,
    carrier: String,
    date: String,
    age: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentSavedView {
    id: &'static str,
    label: &'static str,
    sort: &'static str,
    review_mode: bool,
    filters: DocumentReviewQueueFilters,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DocumentReviewDecisionDraft {
    action: String,
    reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentLinkDraft {
    linked_record_type: String,
    linked_record_id: String,
    reason: String,
}

impl Default for DocumentLinkDraft {
    fn default() -> Self {
        Self {
            linked_record_type: "load".to_string(),
            linked_record_id: String::new(),
            reason: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct DocumentLinkPayload {
    linked_record_type: String,
    linked_record_id: Option<String>,
    reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentVersionDraft {
    document_type: String,
    file_name: String,
    content_type: String,
    file_size_bytes: String,
    reason: String,
    source: String,
}

impl Default for DocumentVersionDraft {
    fn default() -> Self {
        Self {
            document_type: String::new(),
            file_name: String::new(),
            content_type: "application/pdf".to_string(),
            file_size_bytes: String::new(),
            reason: String::new(),
            source: "upload".to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct DocumentVersionPayload {
    document_type: Option<String>,
    file_name: String,
    content_type: String,
    file_size_bytes: Option<i64>,
    reason: String,
    source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentTextExtractionDraft {
    extracted_text: String,
    extraction_status: String,
    failure_reason: String,
    extraction_source: String,
}

impl Default for DocumentTextExtractionDraft {
    fn default() -> Self {
        Self {
            extracted_text: String::new(),
            extraction_status: "completed".to_string(),
            failure_reason: String::new(),
            extraction_source: "ocr".to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct DocumentTextExtractionPayload {
    extraction_status: String,
    extracted_text: Option<String>,
    failure_reason: Option<String>,
    extraction_source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentExpirationDraft {
    expiration_date: String,
    alert_days_before: String,
    task_required: bool,
    failure_reason: String,
}

impl Default for DocumentExpirationDraft {
    fn default() -> Self {
        Self {
            expiration_date: String::new(),
            alert_days_before: "30".to_string(),
            task_required: false,
            failure_reason: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct DocumentExpirationPayload {
    expiration_date: Option<String>,
    alert_days_before: Option<i32>,
    task_required: bool,
    failure_reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentRetentionDraft {
    retention_class: String,
    retention_until: String,
    legal_hold: bool,
    policy_reason: String,
}

impl Default for DocumentRetentionDraft {
    fn default() -> Self {
        Self {
            retention_class: "standard".to_string(),
            retention_until: String::new(),
            legal_hold: false,
            policy_reason: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct DocumentRetentionPayload {
    retention_class: Option<String>,
    retention_until: Option<String>,
    legal_hold: bool,
    policy_reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentLegalHoldDraft {
    legal_hold: bool,
    hold_type: String,
    reason: String,
    release_reason: String,
}

impl Default for DocumentLegalHoldDraft {
    fn default() -> Self {
        Self {
            legal_hold: true,
            hold_type: "legal".to_string(),
            reason: String::new(),
            release_reason: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct DocumentLegalHoldPayload {
    legal_hold: bool,
    reason: Option<String>,
    release_reason: Option<String>,
    hold_type: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentLifecycleDraft {
    action: String,
    reason: String,
}

impl Default for DocumentLifecycleDraft {
    fn default() -> Self {
        Self {
            action: "archive".to_string(),
            reason: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct DocumentLifecyclePayload {
    reason: String,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct DocumentLifecycleResponse {
    document: DocumentDetail,
    action: String,
    reason: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct DocumentUploadDraft {
    document_type: String,
    linked_record_type: String,
    linked_record_id: String,
    file_name: String,
    content_type: String,
    file_size_bytes: String,
    file_hash: String,
    source: String,
    external_source_id: String,
    received_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DocumentUploadProgressState {
    Ready,
    Uploading,
    Received,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentUploadProgress {
    percent: u8,
    state: DocumentUploadProgressState,
    error: Option<String>,
}

impl Default for DocumentUploadProgress {
    fn default() -> Self {
        Self {
            percent: 0,
            state: DocumentUploadProgressState::Ready,
            error: None,
        }
    }
}

#[component]
pub fn DocumentsPage() -> impl IntoView {
    let navigate = use_navigate();
    let upload_draft = create_rw_signal(DocumentUploadDraft {
        linked_record_type: "load".to_string(),
        content_type: "application/pdf".to_string(),
        source: "upload".to_string(),
        ..DocumentUploadDraft::default()
    });
    let upload_progress = create_rw_signal(DocumentUploadProgress::default());
    let query = use_query_map();
    let sort: Memo<String> = create_memo(move |_| {
        let raw_sort = query
            .get()
            .get("sort")
            .cloned()
            .unwrap_or_else(|| "uploaded_desc".to_string());
        normalize_document_library_sort(&raw_sort)
    });
    let review_filters: Memo<DocumentReviewQueueFilters> =
        create_memo(move |_| document_review_queue_filters_from_query(&query.get()));
    let review_mode: Memo<bool> = create_memo(move |_| {
        query
            .get()
            .get("view")
            .map(|value| normalize_document_token(value) == "review")
            .unwrap_or(false)
    });
    let selected_document_id: Memo<Option<String>> = create_memo(move |_| {
        query
            .get()
            .get("selected_id")
            .cloned()
            .filter(|value| !value.trim().is_empty())
    });
    let permissions = create_rw_signal(Vec::<String>::new());
    let user_email = create_rw_signal(String::new());
    let sort_navigate = navigate.clone();
    let saved_view_navigate = navigate.clone();
    let documents = create_resource(
        move || (sort.get(), review_mode.get(), review_filters.get()),
        {
            let navigate = navigate.clone();
            move |(sort, review_mode, filters): (String, bool, DocumentReviewQueueFilters)| {
                let navigate = navigate.clone();
                async move {
                    let route = if review_mode {
                        document_review_queue_route(&sort, &filters)
                    } else {
                        document_library_route(&sort, &filters)
                    };
                    match Request::get(&route).send().await {
                        Ok(response) if response.ok() => {
                            match response.json::<Vec<DocumentLibraryRecord>>().await {
                                Ok(records) => Ok(records),
                                Err(_) => Err("Document library unavailable".to_string()),
                            }
                        }
                        Ok(response) => {
                            let status = response.status();
                            if status == 401 || status == 403 {
                                navigate("/login", Default::default());
                            }
                            Err(detail_error_message(status, "Document library"))
                        }
                        Err(_) => Err("Document library unavailable".to_string()),
                    }
                }
            }
        },
    );
    let inspector_versions = create_resource(
        move || selected_document_id.get(),
        move |selected_id| async move {
            let Some(id) = selected_id else {
                return Vec::<DocumentVersionRecord>::new();
            };
            match Request::get(&document_versions_route(&id)).send().await {
                Ok(response) if response.ok() => response
                    .json::<DocumentVersionListResponse>()
                    .await
                    .map(|payload| payload.versions)
                    .unwrap_or_default(),
                _ => Vec::new(),
            }
        },
    );
    let inspector_notes = create_resource(
        move || selected_document_id.get(),
        move |selected_id| async move {
            let Some(id) = selected_id else {
                return Vec::<DocumentNoteRecord>::new();
            };
            match Request::get(&document_notes_route(&id)).send().await {
                Ok(response) if response.ok() => response
                    .json::<DocumentNotesResponse>()
                    .await
                    .map(|payload| payload.notes)
                    .unwrap_or_default(),
                _ => Vec::new(),
            }
        },
    );
    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get("/api/auth/session").send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<DocumentSessionResponse>().await {
                        permissions.try_set(
                            session
                                .user
                                .as_ref()
                                .map(|user| user.permissions.clone())
                                .unwrap_or_default(),
                        );
                        user_email
                            .try_set(session.user.and_then(|user| user.email).unwrap_or_default());
                    }
                }
            }
        });
    });
    let submit_upload = {
        let upload_draft = upload_draft.clone();
        let upload_progress = upload_progress.clone();
        let permissions = permissions.clone();
        move |_| {
            if !document_ui_permissions(&permissions.get_untracked()).upload {
                upload_progress.set(DocumentUploadProgress {
                    percent: 0,
                    state: DocumentUploadProgressState::Failed,
                    error: Some("Document upload permission required".to_string()),
                });
                return;
            }
            let draft = upload_draft.get_untracked();
            let errors = document_upload_draft_errors(&draft);
            if !errors.is_empty() {
                upload_progress.set(DocumentUploadProgress {
                    percent: 0,
                    state: DocumentUploadProgressState::Failed,
                    error: Some(errors.join(", ")),
                });
                return;
            }

            upload_progress.set(DocumentUploadProgress {
                percent: 15,
                state: DocumentUploadProgressState::Uploading,
                error: None,
            });

            spawn_local(async move {
                let document_type = normalize_document_classification(&draft.document_type)
                    .unwrap_or_else(|| draft.document_type.trim());
                let body = serde_json::json!({
                    "document_type": document_type,
                    "linked_record_type": draft.linked_record_type.trim(),
                    "linked_record_id": draft.linked_record_id.trim(),
                    "file_name": draft.file_name.trim(),
                    "content_type": draft.content_type.trim(),
                    "file_size_bytes": draft.file_size_bytes.trim().parse::<i64>().unwrap_or_default(),
                    "file_hash": optional_document_file_hash(&draft.file_hash),
                    "source": draft.source.trim(),
                    "external_source_id": non_empty_trimmed(&draft.external_source_id),
                    "received_at": non_empty_trimmed(&draft.received_at),
                });

                match Request::post(document_duplicate_validate_route()).json(&body) {
                    Ok(request) => match request.send().await {
                        Ok(response) if response.ok() => {
                            if let Ok(duplicates) =
                                response.json::<DocumentDuplicateValidationResponse>().await
                            {
                                if !duplicates.candidates.is_empty() {
                                    upload_progress.set(DocumentUploadProgress {
                                        percent: 15,
                                        state: DocumentUploadProgressState::Failed,
                                        error: Some(document_duplicate_warning(&duplicates)),
                                    });
                                    return;
                                }
                            }
                        }
                        Ok(response) => {
                            upload_progress.set(DocumentUploadProgress {
                                percent: 15,
                                state: DocumentUploadProgressState::Failed,
                                error: Some(detail_error_message(
                                    response.status(),
                                    "Duplicate check",
                                )),
                            });
                            return;
                        }
                        Err(_) => {
                            upload_progress.set(DocumentUploadProgress {
                                percent: 15,
                                state: DocumentUploadProgressState::Failed,
                                error: Some("Duplicate check unavailable".to_string()),
                            });
                            return;
                        }
                    },
                    Err(_) => {
                        upload_progress.set(DocumentUploadProgress {
                            percent: 0,
                            state: DocumentUploadProgressState::Failed,
                            error: Some("Duplicate check unavailable".to_string()),
                        });
                        return;
                    }
                }

                let request = Request::post("/api/documents").json(&body);
                match request {
                    Ok(request) => match request.send().await {
                        Ok(response) if response.ok() => {
                            upload_progress.set(DocumentUploadProgress {
                                percent: 100,
                                state: DocumentUploadProgressState::Received,
                                error: None,
                            })
                        }
                        Ok(response) => upload_progress.set(DocumentUploadProgress {
                            percent: 15,
                            state: DocumentUploadProgressState::Failed,
                            error: Some(detail_error_message(response.status(), "Document upload")),
                        }),
                        Err(_) => upload_progress.set(DocumentUploadProgress {
                            percent: 15,
                            state: DocumentUploadProgressState::Failed,
                            error: Some("Document upload unavailable".to_string()),
                        }),
                    },
                    Err(_) => upload_progress.set(DocumentUploadProgress {
                        percent: 0,
                        state: DocumentUploadProgressState::Failed,
                        error: Some("Document upload unavailable".to_string()),
                    }),
                }
            });
        }
    };
    view! {
        <section class="feature-page enterprise-route-shell phase5-route-aligned phase5-documents-route documents-page">
            <header class="feature-header enterprise-command-header documents-workspace-header">
                <div>
                    <p class="eyebrow">"Documents Workspace"</p>
                    <h1>"Documents"</h1>
                    <p class="documents-workspace-subtitle">"Operational files, review queues, upload status, and evidence tied to loads and partners."</p>
                    <nav class="documents-workspace-switcher" aria-label="Documents workspace sections">
                        <a class="active" href="/documents" aria-current="page">"Library"</a>
                        <a href="/document-templates">"Templates"</a>
                    </nav>
                </div>
                <button class="primary-action" type="button">"Upload"</button>
            </header>

            <section class="feature-layout documents-library-layout">
                <section class="work-area documents-operational-worklist">
                    <nav class="queue-tabs documents-compact-tabs" aria-label="Document queues">
                        <a class=move || if review_mode.get() { "" } else { "active" } href="/documents">"Library"</a>
                        <a class=move || if review_mode.get() { "active" } else { "" } href="/documents?view=review">"Review"</a>
                        <button type="button">"Checklist"</button>
                        <button type="button">"Sources"</button>
                    </nav>
                    <div class="grid-header">
                        <h2>{move || if review_mode.get() { "Operational Document Review" } else { "Operational Document Worklist" }}</h2>
                        <div class="grid-tools">
                            <select
                                aria-label="Saved document view"
                                on:change=move |event| {
                                    let value = event_target_value(&event);
                                    if let Some(saved_view) = document_saved_view_by_id(&value) {
                                        let scope = user_email.get_untracked();
                                        write_document_selected_saved_view(&scope, saved_view.id);
                                        saved_view_navigate(&document_saved_view_browser_route(&saved_view), Default::default());
                                    }
                                }
                            >
                                {move || {
                                    let current = document_saved_view_id_for_state(&sort.get(), review_mode.get(), &review_filters.get())
                                        .map(ToString::to_string)
                                        .or_else(|| read_document_selected_saved_view(&user_email.get()))
                                        .unwrap_or_default();
                                    document_builtin_saved_views().into_iter().map(|saved_view| {
                                        let selected = saved_view.id == current;
                                        view! { <option value=saved_view.id selected=selected>{saved_view.label}</option> }
                                    }).collect_view()
                                }}
                            </select>
                            <select
                                aria-label="Sort documents"
                                on:change=move |event| {
                                    let value = event_target_value(&event);
                                    let route = document_browser_route(
                                        &normalize_document_library_sort(&value),
                                        review_mode.get_untracked(),
                                        &review_filters.get_untracked(),
                                    );
                                    sort_navigate(&route, Default::default());
                                }
                            >
                                {move || document_library_sort_options(sort.get()).into_iter().map(|(value, label, selected)| view! {
                                    <option value=value selected=selected>{label}</option>
                                }).collect_view()}
                            </select>
                        </div>
                    </div>
                    {move || {
                        let current = review_filters.get();
                        let search_navigate = navigate.clone();
                        let owner_navigate = navigate.clone();
                        let status_navigate = navigate.clone();
                        let source_navigate = navigate.clone();
                        let type_navigate = navigate.clone();
                        let customer_navigate = navigate.clone();
                        let carrier_navigate = navigate.clone();
                        let date_navigate = navigate.clone();
                        let age_navigate = navigate.clone();
                        view! {
                            <section class="document-review-filters" aria-label="Document search filters">
                                <input
                                    aria-label="Document search"
                                    placeholder="Search"
                                    value=current.q.clone()
                                    on:change=move |event| {
                                        let mut filters = review_filters.get_untracked();
                                        filters.q = event_target_value(&event);
                                        search_navigate(&document_browser_route(&sort.get_untracked(), review_mode.get_untracked(), &filters), Default::default());
                                    }
                                />
                                <input
                                    aria-label="Document type filter"
                                    placeholder="Document type"
                                    list="document-classifications"
                                    value=current.document_type.clone()
                                    on:change=move |event| {
                                        let mut filters = review_filters.get_untracked();
                                        filters.document_type = event_target_value(&event);
                                        type_navigate(&document_browser_route(&sort.get_untracked(), review_mode.get_untracked(), &filters), Default::default());
                                    }
                                />
                                <select
                                    aria-label="Review status filter"
                                    on:change=move |event| {
                                        let mut filters = review_filters.get_untracked();
                                        filters.status = event_target_value(&event);
                                        status_navigate(&document_browser_route(&sort.get_untracked(), review_mode.get_untracked(), &filters), Default::default());
                                    }
                                >
                                    {document_review_status_options(&current.status).into_iter().map(|(value, label, selected)| view! {
                                        <option value=value selected=selected>{label}</option>
                                    }).collect_view()}
                                </select>
                                <select
                                    aria-label="Source filter"
                                    on:change=move |event| {
                                        let mut filters = review_filters.get_untracked();
                                        filters.source = event_target_value(&event);
                                        source_navigate(&document_browser_route(&sort.get_untracked(), review_mode.get_untracked(), &filters), Default::default());
                                    }
                                >
                                    {document_review_source_options(&current.source).into_iter().map(|(value, label, selected)| view! {
                                        <option value=value selected=selected>{label}</option>
                                    }).collect_view()}
                                </select>
                                <details class="documents-more-filters">
                                    <summary>"More filters"</summary>
                                    <div class="documents-more-filters-panel">
                                        <input
                                            aria-label="Owner filter"
                                            placeholder="Owner"
                                            value=current.owner.clone()
                                            on:change=move |event| {
                                                let mut filters = review_filters.get_untracked();
                                                filters.owner = event_target_value(&event);
                                                owner_navigate(&document_browser_route(&sort.get_untracked(), review_mode.get_untracked(), &filters), Default::default());
                                            }
                                        />
                                        <input
                                            aria-label="Customer filter"
                                            placeholder="Customer"
                                            value=current.customer.clone()
                                            on:change=move |event| {
                                                let mut filters = review_filters.get_untracked();
                                                filters.customer = event_target_value(&event);
                                                customer_navigate(&document_browser_route(&sort.get_untracked(), review_mode.get_untracked(), &filters), Default::default());
                                            }
                                        />
                                        <input
                                            aria-label="Carrier filter"
                                            placeholder="Carrier"
                                            value=current.carrier.clone()
                                            on:change=move |event| {
                                                let mut filters = review_filters.get_untracked();
                                                filters.carrier = event_target_value(&event);
                                                carrier_navigate(&document_browser_route(&sort.get_untracked(), review_mode.get_untracked(), &filters), Default::default());
                                            }
                                        />
                                        <input
                                            aria-label="Upload date filter"
                                            placeholder="YYYY-MM-DD"
                                            value=current.date.clone()
                                            on:change=move |event| {
                                                let mut filters = review_filters.get_untracked();
                                                filters.date = event_target_value(&event);
                                                date_navigate(&document_browser_route(&sort.get_untracked(), review_mode.get_untracked(), &filters), Default::default());
                                            }
                                        />
                                        <select
                                            aria-label="Age filter"
                                            on:change=move |event| {
                                                let mut filters = review_filters.get_untracked();
                                                filters.age = event_target_value(&event);
                                                age_navigate(&document_browser_route(&sort.get_untracked(), review_mode.get_untracked(), &filters), Default::default());
                                            }
                                        >
                                            {document_review_age_options(&current.age).into_iter().map(|(value, label, selected)| view! {
                                                <option value=value selected=selected>{label}</option>
                                            }).collect_view()}
                                        </select>
                                    </div>
                                </details>
                            </section>
                        }.into_view()
                    }}
                    <div class="table-wrap documents-table-wrap">
                        <table class="documents-library-table">
                            <thead>
                                <tr>
                                    <th>"Document"</th>
                                    <th>{move || document_sort_link("Type", "type", &sort.get(), review_mode.get(), &review_filters.get()).into_view()}</th>
                                    <th>"Related Record"</th>
                                    <th>"Customer / Carrier"</th>
                                    <th>{move || document_sort_link("Status", "status", &sort.get(), review_mode.get(), &review_filters.get()).into_view()}</th>
                                    <th>{move || document_sort_link("Source", "source", &sort.get(), review_mode.get(), &review_filters.get()).into_view()}</th>
                                    <th>{move || document_sort_link("Uploaded", "uploaded", &sort.get(), review_mode.get(), &review_filters.get()).into_view()}</th>
                                    <th>"Next Action"</th>
                                </tr>
                            </thead>
                            <tbody>
                                <Suspense fallback=move || view! {
                                    <tr><td colspan="8" class="empty-row">"Loading"</td></tr>
                                }>
                                    {move || match documents.get() {
                                        Some(Ok(records)) if records.is_empty() => view! {
                                            <tr>
                                                <td colspan="8" class="empty-row documents-empty-row">
                                                    <div class="documents-empty-state">
                                                        <strong>"No documents yet"</strong>
                                                        <span>"PODs, rate confirmations, BOLs, invoices, and supporting files will appear here after upload or intake."</span>
                                                        <div class="documents-empty-state-types" aria-label="Expected document types">
                                                            <span>"PODs"</span>
                                                            <span>"Rate confirmations"</span>
                                                            <span>"BOLs"</span>
                                                            <span>"Invoices"</span>
                                                            <span>"Supporting files"</span>
                                                        </div>
                                                        <div class="documents-empty-state-actions" aria-label="Document empty state actions">
                                                            <a href="#document-upload">"Upload"</a>
                                                            <a href="/documents">"Clear filters"</a>
                                                        </div>
                                                    </div>
                                                </td>
                                            </tr>
                                        }.into_view(),
                                        Some(Ok(records)) => records.into_iter().map(|record| {
                                            let row = document_library_table_row(&record);
                                            let selected = selected_document_id.get().as_deref() == Some(row.id.as_str());
                                            let select_route = document_browser_route_with_selected(
                                                &sort.get_untracked(),
                                                review_mode.get_untracked(),
                                                &review_filters.get_untracked(),
                                                &row.id,
                                            );
                                            view! {
                                                <tr class:selected-document-row=selected>
                                                    <td><a href=format!("/documents/{}", row.id)>{row.document}</a></td>
                                                    <td>{row.document_type}</td>
                                                    <td>{row.related_record}</td>
                                                    <td>{row.customer_carrier}</td>
                                                    <td><span class="status-pill">{row.status_summary}</span></td>
                                                    <td>{row.source_summary}</td>
                                                    <td>{row.uploaded}</td>
                                                    <td>
                                                        <a
                                                            aria-label=format!("Inspect {}", row.id)
                                                            href=select_route
                                                        >
                                                            {row.next_action}
                                                        </a>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view().into_view(),
                                        Some(Err(message)) => view! {
                                            <tr><td colspan="8" class="empty-row">{message}</td></tr>
                                        }.into_view(),
                                        None => view! {
                                            <tr><td colspan="8" class="empty-row">"Loading"</td></tr>
                                        }.into_view(),
                                    }}
                                </Suspense>
                            </tbody>
                        </table>
                    </div>
                    <section
                        id="document-upload"
                        class="documents-focused-upload-panel document-upload-panel"
                        aria-label="Focused document upload"
                    >
                        <strong class="documents-focused-upload-title">"Upload document"</strong>
                        <select
                            aria-label="Attach target"
                            prop:value=move || upload_draft.get().linked_record_type
                            on:change=move |event| {
                                update_document_upload_draft(upload_draft, "linked_record_type", event_target_value(&event));
                            }
                        >
                            <option value="load">"Load"</option>
                            <option value="carrier">"Carrier"</option>
                            <option value="customer">"Customer"</option>
                            <option value="task">"Task"</option>
                            <option value="claim">"Claim"</option>
                            <option value="invoice">"Invoice"</option>
                            <option value="tracking_event">"Tracking event"</option>
                        </select>
                        <input
                            aria-label="Attach target ID"
                            placeholder="Record id"
                            prop:value=move || upload_draft.get().linked_record_id
                            on:input=move |event| update_document_upload_draft(upload_draft, "linked_record_id", event_target_value(&event))
                        />
                        <input
                            aria-label="Document type"
                            placeholder="Document type"
                            prop:value=move || upload_draft.get().document_type
                            on:input=move |event| update_document_upload_draft(upload_draft, "document_type", event_target_value(&event))
                            list="document-classifications"
                        />
                        <datalist id="document-classifications">
                            {DOCUMENT_CLASSIFICATIONS.iter().map(|(value, label)| view! {
                                <option value=*value label=*label></option>
                            }).collect_view()}
                        </datalist>
                        <input
                            aria-label="File"
                            placeholder="File name"
                            prop:value=move || upload_draft.get().file_name
                            on:input=move |event| update_document_upload_draft(upload_draft, "file_name", event_target_value(&event))
                        />
                        <button type="button" disabled=move || !document_ui_permissions(&permissions.get()).upload on:click=submit_upload>"Upload"</button>
                        <details class="documents-upload-support-details">
                            <summary>"Upload support details"</summary>
                            <div class="documents-upload-support-fields">
                                <select
                                    aria-label="File type"
                                    prop:value=move || upload_draft.get().content_type
                                    on:change=move |event| update_document_upload_draft(upload_draft, "content_type", event_target_value(&event))
                                >
                                    {APPROVED_DOCUMENT_CONTENT_TYPES.iter().map(|(value, label)| view! {
                                        <option value=*value>{*label}</option>
                                    }).collect_view()}
                                </select>
                                <input
                                    aria-label="File size"
                                    placeholder="Size bytes"
                                    inputmode="numeric"
                                    prop:value=move || upload_draft.get().file_size_bytes
                                    on:input=move |event| update_document_upload_draft(upload_draft, "file_size_bytes", event_target_value(&event))
                                />
                                <input
                                    aria-label="File hash"
                                    placeholder="File hash"
                                    prop:value=move || upload_draft.get().file_hash
                                    on:input=move |event| update_document_upload_draft(upload_draft, "file_hash", event_target_value(&event))
                                />
                                <select
                                    aria-label="Source"
                                    prop:value=move || upload_draft.get().source
                                    on:change=move |event| update_document_upload_draft(upload_draft, "source", event_target_value(&event))
                                >
                                    <option value="upload">"Upload"</option>
                                    <option value="email">"Email"</option>
                                    <option value="edi">"EDI"</option>
                                    <option value="stloads">"STLoads"</option>
                                    <option value="carrier_portal">"Carrier portal"</option>
                                    <option value="customer_portal">"Customer portal"</option>
                                    <option value="api">"API"</option>
                                    <option value="generated_template">"Generated template"</option>
                                </select>
                                <input
                                    aria-label="External source id"
                                    placeholder="External source ID"
                                    prop:value=move || upload_draft.get().external_source_id
                                    on:input=move |event| update_document_upload_draft(upload_draft, "external_source_id", event_target_value(&event))
                                />
                                <input
                                    aria-label="Received timestamp"
                                    placeholder="Received RFC3339"
                                    prop:value=move || upload_draft.get().received_at
                                    on:input=move |event| update_document_upload_draft(upload_draft, "received_at", event_target_value(&event))
                                />
                                <span class="document-upload-progress">{move || document_upload_progress_label(&upload_progress.get())}</span>
                            </div>
                        </details>
                    </section>
                </section>

                <aside class="inspector">
                    {move || {
                        let selected_id = selected_document_id.get();
                        let selected_record = documents
                            .get()
                            .and_then(Result::ok)
                            .and_then(|records| {
                                selected_id
                                    .as_ref()
                                    .and_then(|id| records.into_iter().find(|record| record.id == *id))
                            });
                        let versions = inspector_versions.get().unwrap_or_default();
                        let notes = inspector_notes.get().unwrap_or_default();
                        let rows = document_inspector_rows(
                            selected_record.as_ref(),
                            Some(versions.as_slice()),
                            Some(notes.as_slice()),
                        );
                        let actions = document_inspector_actions(
                            selected_record.as_ref(),
                            &permissions.get(),
                        );
                        let title = selected_record
                            .as_ref()
                            .map(|record| document_type_label(&record.document_type).to_string())
                            .unwrap_or_else(|| "No selection".to_string());
                        view! {
                            <div class="inspector-header">
                                <p class="eyebrow">"Inspector"</p>
                                <h2>{title}</h2>
                            </div>
                            {if rows.is_empty() {
                                view! { <div class="preview-message">"Select a document"</div> }.into_view()
                            } else {
                                view! {
                                    <dl class="inspector-list">
                                        {rows.into_iter().map(|(label, value)| view! {
                                            <div>
                                                <dt>{label}</dt>
                                                <dd>{value}</dd>
                                            </div>
                                        }).collect_view()}
                                    </dl>
                                }.into_view()
                            }}
                            {if actions.is_empty() {
                                view! { <div class="inspector-actions"></div> }.into_view()
                            } else {
                                view! {
                                    <div class="inspector-actions">
                                        {actions.into_iter().map(|action| view! {
                                            <a
                                                class=move || if action.enabled { "inspector-action" } else { "inspector-action disabled" }
                                                href=if action.enabled { action.route } else { "#".to_string() }
                                            >
                                                {action.label}
                                            </a>
                                        }).collect_view()}
                                    </div>
                                }.into_view()
                            }}
                        }.into_view()
                    }}
                </aside>
            </section>
        </section>
    }
}

#[component]
pub fn DocumentDetailPage() -> impl IntoView {
    let navigate = use_navigate();
    let params = use_params_map();
    let document_id = create_memo(move |_| {
        params
            .get()
            .get("document_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });
    let detail = create_rw_signal(None::<DocumentDetail>);
    let preview = create_rw_signal(None::<DocumentPreviewResponse>);
    let versions = create_rw_signal(Vec::<DocumentVersionRecord>::new());
    let text_extraction = create_rw_signal(None::<DocumentTextExtractionRecord>);
    let expiration = create_rw_signal(None::<DocumentExpirationRecord>);
    let retention = create_rw_signal(None::<DocumentRetentionRecord>);
    let legal_hold = create_rw_signal(None::<DocumentLegalHoldRecord>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let download_feedback = create_rw_signal(None::<String>);
    let review_draft = create_rw_signal(DocumentReviewDecisionDraft {
        action: "approve".to_string(),
        reason: String::new(),
    });
    let review_feedback = create_rw_signal(None::<String>);
    let link_draft = create_rw_signal(DocumentLinkDraft::default());
    let link_feedback = create_rw_signal(None::<String>);
    let version_draft = create_rw_signal(DocumentVersionDraft::default());
    let version_feedback = create_rw_signal(None::<String>);
    let text_draft = create_rw_signal(DocumentTextExtractionDraft::default());
    let text_feedback = create_rw_signal(None::<String>);
    let expiration_draft = create_rw_signal(DocumentExpirationDraft::default());
    let expiration_feedback = create_rw_signal(None::<String>);
    let retention_draft = create_rw_signal(DocumentRetentionDraft::default());
    let retention_feedback = create_rw_signal(None::<String>);
    let legal_hold_draft = create_rw_signal(DocumentLegalHoldDraft::default());
    let legal_hold_feedback = create_rw_signal(None::<String>);
    let lifecycle_draft = create_rw_signal(DocumentLifecycleDraft::default());
    let lifecycle_feedback = create_rw_signal(None::<String>);
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        let id = document_id.get();
        loading.set(true);
        error.set(None);
        detail.set(None);
        preview.set(None);
        versions.set(Vec::new());
        text_extraction.set(None);
        expiration.set(None);
        retention.set(None);
        legal_hold.set(None);
        download_feedback.set(None);
        link_feedback.set(None);
        version_feedback.set(None);
        text_feedback.set(None);
        expiration_feedback.set(None);
        retention_feedback.set(None);
        legal_hold_feedback.set(None);
        lifecycle_feedback.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(&format!("/api/documents/{id}")).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<DocumentDetail>().await {
                        Ok(record) => detail.set(Some(record)),
                        Err(_) => error.set(Some("Document unavailable".to_string())),
                    }
                    match Request::get(&document_preview_route(&id)).send().await {
                        Ok(response) if response.ok() => {
                            if let Ok(record) = response.json::<DocumentPreviewResponse>().await {
                                preview.set(Some(record));
                            }
                        }
                        _ => {}
                    }
                    match Request::get(&document_versions_route(&id)).send().await {
                        Ok(response) if response.ok() => {
                            if let Ok(record) = response.json::<DocumentVersionListResponse>().await
                            {
                                versions.set(record.versions);
                            }
                        }
                        _ => {}
                    }
                    match Request::get(&document_text_route(&id)).send().await {
                        Ok(response) if response.ok() => {
                            if let Ok(record) =
                                response.json::<DocumentTextExtractionResponse>().await
                            {
                                text_extraction.set(Some(record.extraction));
                            }
                        }
                        _ => {}
                    }
                    match Request::get(&document_expiration_route(&id)).send().await {
                        Ok(response) if response.ok() => {
                            if let Ok(record) = response.json::<DocumentExpirationResponse>().await
                            {
                                expiration.set(Some(record.expiration));
                            }
                        }
                        _ => {}
                    }
                    match Request::get(&document_retention_route(&id)).send().await {
                        Ok(response) if response.ok() => {
                            if let Ok(record) = response.json::<DocumentRetentionResponse>().await {
                                retention.set(Some(record.retention));
                            }
                        }
                        _ => {}
                    }
                    match Request::get(&document_legal_hold_route(&id)).send().await {
                        Ok(response) if response.ok() => {
                            if let Ok(record) = response.json::<DocumentLegalHoldResponse>().await {
                                legal_hold.set(Some(record.legal_hold));
                            }
                        }
                        _ => {}
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some(detail_error_message(status, "Document")));
                    }
                }
                Err(_) => error.set(Some("Document unavailable".to_string())),
            }

            loading.set(false);
        });
    });
    let submit_download = {
        let detail = detail.clone();
        let download_feedback = download_feedback.clone();
        move |_| {
            let Some(record) = detail.get_untracked() else {
                download_feedback.set(Some("Download unavailable".to_string()));
                return;
            };
            let reason = document_download_block_reason(Some(&record));
            if reason != "ready" {
                download_feedback.set(Some(
                    document_download_button_label(Some(reason)).to_string(),
                ));
                return;
            }

            download_feedback.set(Some("Preparing download".to_string()));
            spawn_local(async move {
                let route = document_download_route(&record.id);
                match Request::post(&route).send().await {
                    Ok(response) if response.ok() => {
                        download_feedback.set(Some("Download ready".to_string()));
                    }
                    Ok(response) => download_feedback.set(Some(detail_error_message(
                        response.status(),
                        "Document download",
                    ))),
                    Err(_) => {
                        download_feedback.set(Some("Document download unavailable".to_string()))
                    }
                }
            });
        }
    };
    let submit_review_decision = {
        let review_draft = review_draft.clone();
        let review_feedback = review_feedback.clone();
        move |_| {
            let id = document_id.get_untracked();
            let draft = review_draft.get_untracked();
            let errors = document_review_decision_errors(&draft);
            if !errors.is_empty() {
                review_feedback.set(Some(errors.join(", ")));
                return;
            }

            review_feedback.set(Some("Saving".to_string()));
            let detail = detail.clone();
            spawn_local(async move {
                let route = document_review_decision_route(&id);
                let request = Request::post(&route).json(&document_review_decision_payload(&draft));
                match request {
                    Ok(request) => match request.send().await {
                        Ok(response) if response.ok() => {
                            match response.json::<DocumentReviewDecisionResponse>().await {
                                Ok(review) => {
                                    detail.set(Some(review.document));
                                    review_feedback.set(Some("Review saved".to_string()));
                                }
                                Err(_) => {
                                    review_feedback.set(Some("Review unavailable".to_string()))
                                }
                            }
                        }
                        Ok(response) => review_feedback.set(Some(detail_error_message(
                            response.status(),
                            "Document review",
                        ))),
                        Err(_) => {
                            review_feedback.set(Some("Document review unavailable".to_string()))
                        }
                    },
                    Err(_) => review_feedback.set(Some("Document review unavailable".to_string())),
                }
            });
        }
    };
    let submit_document_link = {
        let link_draft = link_draft.clone();
        let link_feedback = link_feedback.clone();
        move |_| {
            let id = document_id.get_untracked();
            let draft = link_draft.get_untracked();
            let errors = document_link_draft_errors(&draft);
            if !errors.is_empty() {
                link_feedback.set(Some(errors.join(", ")));
                return;
            }

            link_feedback.set(Some("Linking".to_string()));
            spawn_local(async move {
                let route = document_link_route(&id);
                let request = Request::post(&route).json(&document_link_payload(&draft));
                match request {
                    Ok(request) => match request.send().await {
                        Ok(response) if response.ok() => {
                            link_feedback.set(Some("Document linked".to_string()));
                        }
                        Ok(response) => link_feedback.set(Some(detail_error_message(
                            response.status(),
                            "Document link",
                        ))),
                        Err(_) => link_feedback.set(Some("Document link unavailable".to_string())),
                    },
                    Err(_) => link_feedback.set(Some("Document link unavailable".to_string())),
                }
            });
        }
    };
    let submit_document_version = {
        let version_draft = version_draft.clone();
        let version_feedback = version_feedback.clone();
        move |_| {
            let id = document_id.get_untracked();
            let draft = version_draft.get_untracked();
            let errors = document_version_draft_errors(&draft);
            if !errors.is_empty() {
                version_feedback.set(Some(errors.join(", ")));
                return;
            }

            version_feedback.set(Some("Saving version".to_string()));
            let detail = detail.clone();
            let versions = versions.clone();
            spawn_local(async move {
                let route = document_versions_route(&id);
                let request = Request::post(&route).json(&document_version_payload(&draft));
                match request {
                    Ok(request) => match request.send().await {
                        Ok(response) if response.ok() => {
                            match response.json::<DocumentVersionCreateResponse>().await {
                                Ok(created) => {
                                    detail.set(Some(created.document));
                                    versions.update(|items| {
                                        items.iter_mut().for_each(|item| item.is_current = false);
                                        items.insert(0, created.version);
                                    });
                                    version_feedback.set(Some("Version saved".to_string()));
                                }
                                Err(_) => version_feedback
                                    .set(Some("Document version unavailable".to_string())),
                            }
                        }
                        Ok(response) => version_feedback.set(Some(detail_error_message(
                            response.status(),
                            "Document version",
                        ))),
                        Err(_) => {
                            version_feedback.set(Some("Document version unavailable".to_string()))
                        }
                    },
                    Err(_) => {
                        version_feedback.set(Some("Document version unavailable".to_string()))
                    }
                }
            });
        }
    };
    let submit_document_text_extraction = {
        let text_draft = text_draft.clone();
        let text_feedback = text_feedback.clone();
        move |_| {
            let id = document_id.get_untracked();
            let draft = text_draft.get_untracked();
            let errors = document_text_extraction_draft_errors(&draft);
            if !errors.is_empty() {
                text_feedback.set(Some(errors.join(", ")));
                return;
            }

            text_feedback.set(Some("Saving text".to_string()));
            let text_extraction = text_extraction.clone();
            spawn_local(async move {
                let route = document_text_extract_route(&id);
                let request = Request::post(&route).json(&document_text_extraction_payload(&draft));
                match request {
                    Ok(request) => match request.send().await {
                        Ok(response) if response.ok() => {
                            match response.json::<DocumentTextExtractionResponse>().await {
                                Ok(extraction) => {
                                    text_extraction.set(Some(extraction.extraction));
                                    text_feedback.set(Some("Text saved".to_string()));
                                }
                                Err(_) => {
                                    text_feedback.set(Some("Document text unavailable".to_string()))
                                }
                            }
                        }
                        Ok(response) => text_feedback.set(Some(detail_error_message(
                            response.status(),
                            "Document text",
                        ))),
                        Err(_) => text_feedback.set(Some("Document text unavailable".to_string())),
                    },
                    Err(_) => text_feedback.set(Some("Document text unavailable".to_string())),
                }
            });
        }
    };
    let submit_document_expiration = {
        let expiration_draft = expiration_draft.clone();
        let expiration_feedback = expiration_feedback.clone();
        move |_| {
            let id = document_id.get_untracked();
            let draft = expiration_draft.get_untracked();
            let errors = document_expiration_draft_errors(&draft);
            if !errors.is_empty() {
                expiration_feedback.set(Some(errors.join(", ")));
                return;
            }

            expiration_feedback.set(Some("Saving expiration".to_string()));
            let expiration = expiration.clone();
            spawn_local(async move {
                let route = document_expiration_route(&id);
                let request = Request::post(&route).json(&document_expiration_payload(&draft));
                match request {
                    Ok(request) => match request.send().await {
                        Ok(response) if response.ok() => {
                            match response.json::<DocumentExpirationResponse>().await {
                                Ok(updated) => {
                                    expiration.set(Some(updated.expiration));
                                    expiration_feedback.set(Some(if updated.task_created {
                                        "Expiration saved, task created".to_string()
                                    } else {
                                        "Expiration saved".to_string()
                                    }));
                                }
                                Err(_) => expiration_feedback
                                    .set(Some("Document expiration unavailable".to_string())),
                            }
                        }
                        Ok(response) => expiration_feedback.set(Some(detail_error_message(
                            response.status(),
                            "Document expiration",
                        ))),
                        Err(_) => expiration_feedback
                            .set(Some("Document expiration unavailable".to_string())),
                    },
                    Err(_) => {
                        expiration_feedback.set(Some("Document expiration unavailable".to_string()))
                    }
                }
            });
        }
    };
    let submit_document_retention = {
        let retention_draft = retention_draft.clone();
        let retention_feedback = retention_feedback.clone();
        move |_| {
            let id = document_id.get_untracked();
            let draft = retention_draft.get_untracked();
            let errors = document_retention_draft_errors(&draft);
            if !errors.is_empty() {
                retention_feedback.set(Some(errors.join(", ")));
                return;
            }

            retention_feedback.set(Some("Saving retention".to_string()));
            let retention = retention.clone();
            spawn_local(async move {
                let route = document_retention_route(&id);
                let request = Request::post(&route).json(&document_retention_payload(&draft));
                match request {
                    Ok(request) => match request.send().await {
                        Ok(response) if response.ok() => {
                            match response.json::<DocumentRetentionResponse>().await {
                                Ok(updated) => {
                                    retention.set(Some(updated.retention));
                                    retention_feedback.set(Some("Retention saved".to_string()));
                                }
                                Err(_) => retention_feedback
                                    .set(Some("Document retention unavailable".to_string())),
                            }
                        }
                        Ok(response) => retention_feedback.set(Some(detail_error_message(
                            response.status(),
                            "Document retention",
                        ))),
                        Err(_) => retention_feedback
                            .set(Some("Document retention unavailable".to_string())),
                    },
                    Err(_) => {
                        retention_feedback.set(Some("Document retention unavailable".to_string()))
                    }
                }
            });
        }
    };
    let submit_document_legal_hold = {
        let legal_hold_draft = legal_hold_draft.clone();
        let legal_hold_feedback = legal_hold_feedback.clone();
        move |_| {
            let id = document_id.get_untracked();
            let draft = legal_hold_draft.get_untracked();
            let errors = document_legal_hold_draft_errors(&draft);
            if !errors.is_empty() {
                legal_hold_feedback.set(Some(errors.join(", ")));
                return;
            }

            legal_hold_feedback.set(Some("Saving legal hold".to_string()));
            let legal_hold = legal_hold.clone();
            spawn_local(async move {
                let route = document_legal_hold_route(&id);
                let request = Request::put(&route).json(&document_legal_hold_payload(&draft));
                match request {
                    Ok(request) => match request.send().await {
                        Ok(response) if response.ok() => {
                            match response.json::<DocumentLegalHoldResponse>().await {
                                Ok(updated) => {
                                    legal_hold.set(Some(updated.legal_hold));
                                    legal_hold_feedback.set(Some("Legal hold saved".to_string()));
                                }
                                Err(_) => legal_hold_feedback
                                    .set(Some("Document legal hold unavailable".to_string())),
                            }
                        }
                        Ok(response) => legal_hold_feedback.set(Some(detail_error_message(
                            response.status(),
                            "Document legal hold",
                        ))),
                        Err(_) => legal_hold_feedback
                            .set(Some("Document legal hold unavailable".to_string())),
                    },
                    Err(_) => {
                        legal_hold_feedback.set(Some("Document legal hold unavailable".to_string()))
                    }
                }
            });
        }
    };
    let submit_document_lifecycle = {
        let lifecycle_draft = lifecycle_draft.clone();
        let lifecycle_feedback = lifecycle_feedback.clone();
        move |_| {
            let id = document_id.get_untracked();
            let draft = lifecycle_draft.get_untracked();
            let errors = document_lifecycle_draft_errors(&draft);
            if !errors.is_empty() {
                lifecycle_feedback.set(Some(errors.join(", ")));
                return;
            }

            lifecycle_feedback.set(Some("Saving lifecycle".to_string()));
            let detail = detail.clone();
            spawn_local(async move {
                let route = document_lifecycle_route(&id, &draft.action);
                let request = Request::post(&route).json(&document_lifecycle_payload(&draft));
                match request {
                    Ok(request) => match request.send().await {
                        Ok(response) if response.ok() => {
                            match response.json::<DocumentLifecycleResponse>().await {
                                Ok(updated) => {
                                    detail.set(Some(updated.document));
                                    lifecycle_feedback.set(Some(format!(
                                        "{} saved",
                                        document_lifecycle_action_label(&updated.action)
                                    )));
                                }
                                Err(_) => lifecycle_feedback
                                    .set(Some("Document lifecycle unavailable".to_string())),
                            }
                        }
                        Ok(response) => lifecycle_feedback.set(Some(detail_error_message(
                            response.status(),
                            "Document lifecycle",
                        ))),
                        Err(_) => lifecycle_feedback
                            .set(Some("Document lifecycle unavailable".to_string())),
                    },
                    Err(_) => {
                        lifecycle_feedback.set(Some("Document lifecycle unavailable".to_string()))
                    }
                }
            });
        }
    };

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>{move || detail.get().map(|record| record.file_name).unwrap_or_else(|| "Document".to_string())}</h1>
                </div>
                <button
                    class="primary-action"
                    type="button"
                    disabled=move || document_download_block_reason(detail.get().as_ref()) != "ready"
                    on:click=submit_download
                >
                    {move || document_download_button_label(Some(document_download_block_reason(detail.get().as_ref())))}
                </button>
            </header>
            <nav class="detail-subnav" aria-label="Document sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Entity"</a>
                <a href="#">"Audit"</a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Document Overview"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                {move || detail_panel(
                    loading.get(),
                    error.get(),
                    detail.get().map(|record| {
                        let download_label = document_download_button_label(Some(document_download_block_reason(Some(&record)))).to_string();
                        vec![
                            ("Type".to_string(), record.document_type),
                            ("Status".to_string(), record.status),
                            ("Scan".to_string(), document_scan_label(&record.virus_scan_status).to_string()),
                            ("External".to_string(), document_external_action_state(&record.virus_scan_status).to_string()),
                            ("Download".to_string(), download_label),
                            ("Source".to_string(), document_source_label(&record.source).to_string()),
                            ("External ID".to_string(), optional_value(record.external_source_id)),
                            ("Received".to_string(), compact_date(&record.received_at)),
                            ("Entity".to_string(), record.entity_type),
                            ("Entity ID".to_string(), optional_value(record.entity_id)),
                            ("Updated".to_string(), compact_date(&record.updated_at)),
                            ("ID".to_string(), record.id),
                        ]
                    }),
                )}
                <section class="document-download-panel" aria-label="Document download">
                    <span>{move || download_feedback.get().unwrap_or_default()}</span>
                </section>
                <section class="document-lifecycle-panel" aria-label="Document lifecycle">
                    <select
                        aria-label="Lifecycle action"
                        prop:value=move || lifecycle_draft.get().action
                        on:change=move |event| {
                            lifecycle_draft.update(|draft| draft.action = event_target_value(&event));
                        }
                    >
                        <option value="archive">"Archive"</option>
                        <option value="delete">"Delete"</option>
                        <option value="restore">"Restore"</option>
                    </select>
                    <input
                        aria-label="Lifecycle reason"
                        placeholder="Reason"
                        prop:value=move || lifecycle_draft.get().reason
                        on:input=move |event| {
                            lifecycle_draft.update(|draft| draft.reason = event_target_value(&event));
                        }
                    />
                    <button type="button" on:click=submit_document_lifecycle>"Save lifecycle"</button>
                    <span>{move || lifecycle_feedback.get().unwrap_or_default()}</span>
                </section>
                {move || document_preview_panel(preview.get())}
                <section class="document-legal-hold-panel" aria-label="Document legal hold">
                    <select
                        aria-label="Legal hold type"
                        prop:value=move || legal_hold_draft.get().hold_type
                        on:change=move |event| {
                            legal_hold_draft.update(|draft| draft.hold_type = event_target_value(&event));
                        }
                    >
                        <option value="legal">"Legal"</option>
                        <option value="audit">"Audit"</option>
                        <option value="claim">"Claim"</option>
                        <option value="billing">"Billing"</option>
                        <option value="customer_dispute">"Dispute"</option>
                    </select>
                    <label>
                        <input
                            type="checkbox"
                            prop:checked=move || legal_hold_draft.get().legal_hold
                            on:change=move |event| {
                                legal_hold_draft.update(|draft| draft.legal_hold = event_target_checked(&event));
                            }
                        />
                        <span>"Hold"</span>
                    </label>
                    <input
                        aria-label="Legal hold reason"
                        placeholder="Hold reason"
                        prop:value=move || legal_hold_draft.get().reason
                        on:input=move |event| {
                            legal_hold_draft.update(|draft| draft.reason = event_target_value(&event));
                        }
                    />
                    <input
                        aria-label="Legal hold release reason"
                        placeholder="Release reason"
                        prop:value=move || legal_hold_draft.get().release_reason
                        on:input=move |event| {
                            legal_hold_draft.update(|draft| draft.release_reason = event_target_value(&event));
                        }
                    />
                    <button type="button" on:click=submit_document_legal_hold>"Save hold"</button>
                    <span>{move || legal_hold_feedback.get().unwrap_or_default()}</span>
                    <div class="document-legal-hold-summary">
                        {move || document_legal_hold_summary(legal_hold.get()).into_view()}
                    </div>
                </section>
                <section class="document-expiration-panel" aria-label="Document expiration">
                    <input
                        aria-label="Expiration date"
                        placeholder="YYYY-MM-DD"
                        prop:value=move || expiration_draft.get().expiration_date
                        on:input=move |event| {
                            expiration_draft.update(|draft| draft.expiration_date = event_target_value(&event));
                        }
                    />
                    <input
                        aria-label="Expiration alert days"
                        placeholder="Alert days"
                        prop:value=move || expiration_draft.get().alert_days_before
                        on:input=move |event| {
                            expiration_draft.update(|draft| draft.alert_days_before = event_target_value(&event));
                        }
                    />
                    <label>
                        <input
                            type="checkbox"
                            prop:checked=move || expiration_draft.get().task_required
                            on:change=move |event| {
                                expiration_draft.update(|draft| draft.task_required = event_target_checked(&event));
                            }
                        />
                        <span>"Task"</span>
                    </label>
                    <input
                        aria-label="Expiration failure reason"
                        placeholder="Missing/invalid reason"
                        prop:value=move || expiration_draft.get().failure_reason
                        on:input=move |event| {
                            expiration_draft.update(|draft| draft.failure_reason = event_target_value(&event));
                        }
                    />
                    <button type="button" on:click=submit_document_expiration>"Save expiration"</button>
                    <span>{move || expiration_feedback.get().unwrap_or_default()}</span>
                    <div class="document-expiration-summary">
                        {move || document_expiration_summary(expiration.get()).into_view()}
                    </div>
                </section>
                <section class="document-retention-panel" aria-label="Document retention">
                    <select
                        aria-label="Retention class"
                        prop:value=move || retention_draft.get().retention_class
                        on:change=move |event| {
                            retention_draft.update(|draft| draft.retention_class = event_target_value(&event));
                        }
                    >
                        <option value="standard">"Standard"</option>
                        <option value="financial">"Financial"</option>
                        <option value="compliance">"Compliance"</option>
                        <option value="tax">"Tax"</option>
                        <option value="claim">"Claim"</option>
                        <option value="custom">"Custom"</option>
                    </select>
                    <input
                        aria-label="Retention until"
                        placeholder="YYYY-MM-DD"
                        prop:value=move || retention_draft.get().retention_until
                        on:input=move |event| {
                            retention_draft.update(|draft| draft.retention_until = event_target_value(&event));
                        }
                    />
                    <label>
                        <input
                            type="checkbox"
                            prop:checked=move || retention_draft.get().legal_hold
                            on:change=move |event| {
                                retention_draft.update(|draft| draft.legal_hold = event_target_checked(&event));
                            }
                        />
                        <span>"Hold"</span>
                    </label>
                    <input
                        aria-label="Retention policy reason"
                        placeholder="Policy reason"
                        prop:value=move || retention_draft.get().policy_reason
                        on:input=move |event| {
                            retention_draft.update(|draft| draft.policy_reason = event_target_value(&event));
                        }
                    />
                    <button type="button" on:click=submit_document_retention>"Save retention"</button>
                    <span>{move || retention_feedback.get().unwrap_or_default()}</span>
                    <div class="document-retention-summary">
                        {move || document_retention_summary(retention.get()).into_view()}
                    </div>
                </section>
                <section class="document-text-panel" aria-label="Document extracted text">
                    <textarea
                        aria-label="Extracted text"
                        placeholder="Extracted text"
                        prop:value=move || text_draft.get().extracted_text
                        on:input=move |event| {
                            text_draft.update(|draft| draft.extracted_text = event_target_value(&event));
                        }
                    ></textarea>
                    <select
                        aria-label="Text extraction status"
                        prop:value=move || text_draft.get().extraction_status
                        on:change=move |event| {
                            text_draft.update(|draft| draft.extraction_status = event_target_value(&event));
                        }
                    >
                        <option value="completed">"Completed"</option>
                        <option value="pending">"Pending"</option>
                        <option value="failed">"Failed"</option>
                    </select>
                    <input
                        aria-label="Text extraction failure reason"
                        placeholder="Failure reason"
                        prop:value=move || text_draft.get().failure_reason
                        on:input=move |event| {
                            text_draft.update(|draft| draft.failure_reason = event_target_value(&event));
                        }
                    />
                    <button type="button" on:click=submit_document_text_extraction>"Save text"</button>
                    <span>{move || text_feedback.get().unwrap_or_default()}</span>
                    <div class="document-text-output">
                        {move || document_text_extraction_summary(text_extraction.get()).into_view()}
                    </div>
                </section>
                <section class="document-link-panel" aria-label="Document link">
                    <select
                        aria-label="Link record type"
                        prop:value=move || link_draft.get().linked_record_type
                        on:change=move |event| {
                            link_draft.update(|draft| draft.linked_record_type = event_target_value(&event));
                        }
                    >
                        {DOCUMENT_LINK_RECORD_TYPES
                            .iter()
                            .map(|(value, label)| {
                                view! { <option value=*value>{*label}</option> }
                            })
                            .collect_view()}
                    </select>
                    <input
                        aria-label="Link record id"
                        placeholder="Record ID"
                        prop:value=move || link_draft.get().linked_record_id
                        on:input=move |event| {
                            link_draft.update(|draft| draft.linked_record_id = event_target_value(&event));
                        }
                    />
                    <input
                        aria-label="Link reason"
                        placeholder="Reason"
                        prop:value=move || link_draft.get().reason
                        on:input=move |event| {
                            link_draft.update(|draft| draft.reason = event_target_value(&event));
                        }
                    />
                    <button type="button" on:click=submit_document_link>"Link"</button>
                    <span>{move || link_feedback.get().unwrap_or_default()}</span>
                </section>
                <section class="document-version-panel" aria-label="Document versions">
                    <input
                        aria-label="Version file name"
                        placeholder="Corrected file name"
                        prop:value=move || version_draft.get().file_name
                        on:input=move |event| {
                            version_draft.update(|draft| draft.file_name = event_target_value(&event));
                        }
                    />
                    <select
                        aria-label="Version content type"
                        prop:value=move || version_draft.get().content_type
                        on:change=move |event| {
                            version_draft.update(|draft| draft.content_type = event_target_value(&event));
                        }
                    >
                        {APPROVED_DOCUMENT_CONTENT_TYPES
                            .iter()
                            .map(|(value, label)| view! { <option value=*value>{*label}</option> })
                            .collect_view()}
                    </select>
                    <input
                        aria-label="Version file size"
                        placeholder="Bytes"
                        prop:value=move || version_draft.get().file_size_bytes
                        on:input=move |event| {
                            version_draft.update(|draft| draft.file_size_bytes = event_target_value(&event));
                        }
                    />
                    <input
                        aria-label="Version reason"
                        placeholder="Reason"
                        prop:value=move || version_draft.get().reason
                        on:input=move |event| {
                            version_draft.update(|draft| draft.reason = event_target_value(&event));
                        }
                    />
                    <button type="button" on:click=submit_document_version>"Save version"</button>
                    <span>{move || version_feedback.get().unwrap_or_default()}</span>
                    <div class="document-version-history">
                        {move || document_version_history_rows(&document_id.get(), &versions.get()).into_view()}
                    </div>
                </section>
                <section class="document-review-panel" aria-label="Document review decision">
                    <select
                        aria-label="Review action"
                        prop:value=move || review_draft.get().action
                        on:change=move |event| {
                            review_draft.update(|draft| draft.action = event_target_value(&event));
                        }
                    >
                        <option value="approve">"Approve"</option>
                        <option value="reject">"Reject"</option>
                        <option value="request_correction">"Request correction"</option>
                        <option value="mark_duplicate">"Mark duplicate"</option>
                    </select>
                    <input
                        aria-label="Review reason"
                        placeholder="Reason"
                        prop:value=move || review_draft.get().reason
                        on:input=move |event| {
                            review_draft.update(|draft| draft.reason = event_target_value(&event));
                        }
                    />
                    <button type="button" on:click=submit_review_decision>"Save review"</button>
                    <span>{move || review_feedback.get().unwrap_or_default()}</span>
                </section>
            </section>
        </section>
    }
}

fn detail_error_message(status: u16, label: &str) -> String {
    if status == 404 {
        format!("{label} not found")
    } else {
        format!("{label} unavailable")
    }
}

fn optional_value(value: Option<String>) -> String {
    value
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn compact_date(value: &str) -> String {
    value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .replace('T', " ")
        .replace('Z', "")
}

fn document_library_route(sort: &str, filters: &DocumentReviewQueueFilters) -> String {
    document_documents_api_route(sort, false, filters)
}

fn document_preview_route(document_id: &str) -> String {
    format!(
        "/api/documents/{}/preview",
        encode_document_path_segment(document_id)
    )
}

fn document_download_route(document_id: &str) -> String {
    format!(
        "/api/documents/{}/download",
        encode_document_path_segment(document_id)
    )
}

fn document_duplicate_validate_route() -> &'static str {
    "/api/documents/duplicates/validate"
}

fn document_duplicate_mark_route(document_id: &str) -> String {
    format!(
        "/api/documents/{}/duplicates/mark",
        encode_document_path_segment(document_id)
    )
}

fn document_text_route(document_id: &str) -> String {
    format!(
        "/api/documents/{}/text",
        encode_document_path_segment(document_id)
    )
}

fn document_text_extract_route(document_id: &str) -> String {
    format!(
        "/api/documents/{}/text/extract",
        encode_document_path_segment(document_id)
    )
}

fn document_expiration_route(document_id: &str) -> String {
    format!(
        "/api/documents/{}/expiration",
        encode_document_path_segment(document_id)
    )
}

fn document_retention_route(document_id: &str) -> String {
    format!(
        "/api/documents/{}/retention",
        encode_document_path_segment(document_id)
    )
}

fn document_legal_hold_route(document_id: &str) -> String {
    format!(
        "/api/documents/{}/legal-hold",
        encode_document_path_segment(document_id)
    )
}

fn document_lifecycle_route(document_id: &str, action: &str) -> String {
    format!(
        "/api/documents/{}/{}",
        encode_document_path_segment(document_id),
        normalize_document_lifecycle_action(action).unwrap_or("archive")
    )
}

fn document_link_route(document_id: &str) -> String {
    format!(
        "/api/documents/{}/links",
        encode_document_path_segment(document_id)
    )
}

fn document_unlink_route(document_id: &str, link_id: &str) -> String {
    format!(
        "/api/documents/{}/links/{}",
        encode_document_path_segment(document_id),
        encode_document_path_segment(link_id)
    )
}

fn document_versions_route(document_id: &str) -> String {
    format!(
        "/api/documents/{}/versions",
        encode_document_path_segment(document_id)
    )
}

fn document_notes_route(document_id: &str) -> String {
    format!(
        "/api/documents/{}/notes",
        encode_document_path_segment(document_id)
    )
}

fn document_version_route(document_id: &str, version_id: &str) -> String {
    format!(
        "/api/documents/{}/versions/{}",
        encode_document_path_segment(document_id),
        encode_document_path_segment(version_id)
    )
}

fn document_browser_route(
    sort: &str,
    review_mode: bool,
    filters: &DocumentReviewQueueFilters,
) -> String {
    document_documents_api_route(sort, review_mode, filters).replace("/api/documents", "/documents")
}

fn document_browser_route_with_selected(
    sort: &str,
    review_mode: bool,
    filters: &DocumentReviewQueueFilters,
    selected_id: &str,
) -> String {
    format!(
        "{}&selected_id={}",
        document_browser_route(sort, review_mode, filters),
        encode_document_query_value(selected_id)
    )
}

#[allow(dead_code)]
fn document_review_browser_route(sort: &str, filters: &DocumentReviewQueueFilters) -> String {
    document_browser_route(sort, true, filters)
}

fn document_review_queue_route(sort: &str, filters: &DocumentReviewQueueFilters) -> String {
    document_documents_api_route(sort, true, filters)
}

fn document_builtin_saved_views() -> Vec<DocumentSavedView> {
    vec![
        document_saved_view("inbox", "Inbox", true, "uploaded_desc", |_filters| {}),
        document_saved_view(
            "needs_review",
            "Needs Review",
            true,
            "uploaded_desc",
            |filters| {
                filters.status = "needs_review".to_string();
            },
        ),
        document_saved_view("missing", "Missing", false, "uploaded_desc", |filters| {
            filters.status = "missing_data".to_string();
        }),
        document_saved_view("expiring", "Expiring", false, "uploaded_desc", |filters| {
            filters.status = "expiring".to_string();
        }),
        document_saved_view("rejected", "Rejected", false, "uploaded_desc", |filters| {
            filters.status = "rejected".to_string();
        }),
        document_saved_view("approved", "Approved", false, "uploaded_desc", |filters| {
            filters.status = "approved".to_string();
        }),
        document_saved_view(
            "billing_ready",
            "Billing Ready",
            false,
            "uploaded_desc",
            |filters| {
                filters.status = "billing_ready".to_string();
            },
        ),
        document_saved_view(
            "compliance_ready",
            "Compliance Ready",
            false,
            "uploaded_desc",
            |filters| {
                filters.status = "compliance_ready".to_string();
            },
        ),
        document_saved_view("claims", "Claims", false, "uploaded_desc", |filters| {
            filters.document_type = "claim_document".to_string();
        }),
        document_saved_view("archived", "Archived", false, "uploaded_desc", |filters| {
            filters.status = "archived".to_string();
        }),
        document_saved_view(
            "missing_required",
            "Missing Required",
            false,
            "uploaded_desc",
            |filters| {
                filters.status = "missing_required".to_string();
            },
        ),
        document_saved_view(
            "legal_hold",
            "Legal Hold",
            false,
            "uploaded_desc",
            |filters| {
                filters.status = "legal_hold".to_string();
            },
        ),
        document_saved_view(
            "billing_hold",
            "Billing Hold",
            false,
            "uploaded_desc",
            |filters| {
                filters.status = "billing_hold".to_string();
            },
        ),
        document_saved_view("compliance", "Compliance", false, "type_asc", |filters| {
            filters.q = "compliance".to_string();
        }),
        document_saved_view(
            "stloads_sync",
            "STLoads Sync",
            false,
            "uploaded_desc",
            |filters| {
                filters.source = "stloads".to_string();
            },
        ),
        document_saved_view(
            "email_intake",
            "Email Intake",
            true,
            "uploaded_desc",
            |filters| {
                filters.source = "email".to_string();
            },
        ),
    ]
}

fn document_saved_view(
    id: &'static str,
    label: &'static str,
    review_mode: bool,
    sort: &'static str,
    apply: impl FnOnce(&mut DocumentReviewQueueFilters),
) -> DocumentSavedView {
    let mut filters = DocumentReviewQueueFilters::default();
    apply(&mut filters);
    DocumentSavedView {
        id,
        label,
        sort,
        review_mode,
        filters,
    }
}

fn document_saved_view_by_id(id: &str) -> Option<DocumentSavedView> {
    let id = normalize_document_token(id);
    document_builtin_saved_views()
        .into_iter()
        .find(|saved_view| saved_view.id == id)
}

fn document_saved_view_browser_route(saved_view: &DocumentSavedView) -> String {
    document_browser_route(saved_view.sort, saved_view.review_mode, &saved_view.filters)
}

fn document_saved_view_api_route(saved_view: &DocumentSavedView) -> String {
    document_documents_api_route(saved_view.sort, saved_view.review_mode, &saved_view.filters)
}

fn document_saved_view_id_for_state(
    sort: &str,
    review_mode: bool,
    filters: &DocumentReviewQueueFilters,
) -> Option<&'static str> {
    let sort = normalize_document_library_sort(sort);
    document_builtin_saved_views()
        .into_iter()
        .find(|saved_view| {
            normalize_document_library_sort(saved_view.sort) == sort
                && saved_view.review_mode == review_mode
                && saved_view.filters == *filters
        })
        .map(|saved_view| saved_view.id)
}

fn document_saved_view_storage_key(user_email: &str) -> String {
    let scope = user_email.trim().to_ascii_lowercase();
    let scope = if scope.is_empty() {
        "workspace".to_string()
    } else {
        scope
    };
    format!("sabertms.documents.selected-view.{scope}")
}

fn read_document_selected_saved_view(user_email: &str) -> Option<String> {
    let value = read_document_local_storage_value(&document_saved_view_storage_key(user_email))?;
    document_saved_view_by_id(&value).map(|saved_view| saved_view.id.to_string())
}

fn write_document_selected_saved_view(user_email: &str, view_id: &str) {
    if document_saved_view_by_id(view_id).is_some() {
        write_document_local_storage_value(&document_saved_view_storage_key(user_email), view_id);
    }
}

#[cfg(target_arch = "wasm32")]
fn read_document_local_storage_value(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_document_local_storage_value(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_document_local_storage_value(key: &str, value: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, value);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_document_local_storage_value(_key: &str, _value: &str) {}

fn document_documents_api_route(
    sort: &str,
    review_mode: bool,
    filters: &DocumentReviewQueueFilters,
) -> String {
    let mut params = vec![format!("sort={}", normalize_document_library_sort(sort))];
    if review_mode {
        params.push("view=review".to_string());
    }

    append_review_filter(
        &mut params,
        "q",
        normalize_document_search_query(&filters.q).as_deref(),
    );

    append_review_filter(
        &mut params,
        "owner",
        normalize_document_review_owner(&filters.owner).as_deref(),
    );
    append_review_filter(
        &mut params,
        "status",
        normalize_document_review_status(&filters.status).as_deref(),
    );
    append_review_filter(
        &mut params,
        "source",
        normalize_document_review_source(&filters.source).as_deref(),
    );
    append_review_filter(
        &mut params,
        "type",
        normalize_document_classification(&filters.document_type),
    );
    append_review_filter(
        &mut params,
        "customer",
        normalize_document_review_text_filter(&filters.customer).as_deref(),
    );
    append_review_filter(
        &mut params,
        "carrier",
        normalize_document_review_text_filter(&filters.carrier).as_deref(),
    );
    append_review_filter(
        &mut params,
        "date",
        normalize_document_search_date(&filters.date).as_deref(),
    );
    append_review_filter(
        &mut params,
        "age",
        normalize_document_review_age(&filters.age).as_deref(),
    );

    format!("/api/documents?{}", params.join("&"))
}

fn document_review_decision_route(document_id: &str) -> String {
    format!(
        "/api/documents/{}/review",
        encode_document_path_segment(document_id)
    )
}

fn document_review_decision_payload(draft: &DocumentReviewDecisionDraft) -> serde_json::Value {
    let reason = draft
        .reason
        .trim()
        .is_empty()
        .then_some(serde_json::Value::Null)
        .unwrap_or_else(|| serde_json::Value::String(draft.reason.trim().to_string()));

    serde_json::json!({
        "action": normalize_document_review_decision_action(&draft.action).unwrap_or(""),
        "reason": reason
    })
}

fn document_review_decision_errors(draft: &DocumentReviewDecisionDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    let action = normalize_document_review_decision_action(&draft.action);
    if action.is_none() {
        errors.push("Invalid review action");
    }
    if matches!(action, Some("reject" | "request_correction")) && draft.reason.trim().is_empty() {
        errors.push("Reason required");
    }
    errors
}

fn document_link_payload(draft: &DocumentLinkDraft) -> DocumentLinkPayload {
    DocumentLinkPayload {
        linked_record_type: normalize_document_link_record_type(&draft.linked_record_type)
            .unwrap_or("load")
            .to_string(),
        linked_record_id: non_empty_trimmed(&draft.linked_record_id),
        reason: non_empty_trimmed(&draft.reason),
    }
}

fn document_link_draft_errors(draft: &DocumentLinkDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if normalize_document_link_record_type(&draft.linked_record_type).is_none() {
        errors.push("Invalid link type");
    }
    if draft.linked_record_id.trim().is_empty() {
        errors.push("Record ID required");
    }
    errors
}

fn document_version_payload(draft: &DocumentVersionDraft) -> DocumentVersionPayload {
    DocumentVersionPayload {
        document_type: normalize_document_classification(&draft.document_type).map(str::to_string),
        file_name: draft.file_name.trim().to_string(),
        content_type: draft.content_type.trim().to_ascii_lowercase(),
        file_size_bytes: draft.file_size_bytes.trim().parse::<i64>().ok(),
        reason: draft.reason.trim().to_string(),
        source: normalize_document_source(&draft.source).to_string(),
    }
}

fn document_version_draft_errors(draft: &DocumentVersionDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if !draft.document_type.trim().is_empty()
        && normalize_document_classification(&draft.document_type).is_none()
    {
        errors.push("Invalid document type");
    }
    if draft.file_name.trim().is_empty() {
        errors.push("File required");
    }
    if !APPROVED_DOCUMENT_CONTENT_TYPES
        .iter()
        .any(|(value, _)| *value == draft.content_type.trim().to_ascii_lowercase())
    {
        errors.push("Unsupported file type");
    }
    match draft.file_size_bytes.trim().parse::<i64>() {
        Ok(size) if size > 0 && size <= MAX_DOCUMENT_UPLOAD_BYTES => {}
        Ok(size) if size > MAX_DOCUMENT_UPLOAD_BYTES => errors.push("File too large"),
        _ => errors.push("File size required"),
    }
    if draft.reason.trim().is_empty() {
        errors.push("Reason required");
    }
    errors
}

fn document_version_history_rows(document_id: &str, versions: &[DocumentVersionRecord]) -> View {
    if versions.is_empty() {
        return view! { <p>"No versions"</p> }.into_view();
    }

    versions
        .iter()
        .map(|version| {
            let route = document_version_route(document_id, &version.id);
            let label = format!(
                "v{} {}",
                version.version_number,
                if version.is_current {
                    "Current"
                } else {
                    "Prior"
                }
            );
            let meta = format!(
                "{} - {} - {}",
                compact_date(&version.created_at),
                document_source_label(&version.source),
                version.created_by_email
            );
            let reason = optional_value(version.reason.clone());
            view! {
                <a class="document-version-row" href=route>
                    <strong>{label}</strong>
                    <span>{version.file_name.clone()}</span>
                    <span>{meta}</span>
                    <span>{reason}</span>
                </a>
            }
        })
        .collect_view()
}

fn normalize_document_link_record_type(value: &str) -> Option<&'static str> {
    match normalize_document_token(value).as_str() {
        "load" => Some("load"),
        "ltl" | "ltl_order" | "ltl_orders" | "ltl_shipment" => Some("ltl_order"),
        "carrier" => Some("carrier"),
        "customer" => Some("customer"),
        "shipper" => Some("shipper"),
        "location" => Some("location"),
        "asset" => Some("asset"),
        "task" => Some("task"),
        "invoice" => Some("invoice"),
        "claim" => Some("claim"),
        "tracking" | "load_event" | "tracking_event" => Some("tracking_event"),
        "edi" | "tender" | "edi_tender" | "customer_tender" | "customer_tenders" => {
            Some("edi_tender")
        }
        _ => None,
    }
}

fn non_empty_trimmed(value: &str) -> Option<String> {
    value
        .trim()
        .is_empty()
        .then_some(None)
        .unwrap_or_else(|| Some(value.trim().to_string()))
}

fn normalize_document_review_decision_action(value: &str) -> Option<&'static str> {
    match normalize_document_token(value).as_str() {
        "approve" | "approved" => Some("approve"),
        "reject" | "rejected" => Some("reject"),
        "request_correction" | "correction" | "correction_requested" => Some("request_correction"),
        "mark_duplicate" | "duplicate" => Some("mark_duplicate"),
        _ => None,
    }
}

fn encode_document_path_segment(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' => (byte as char).to_string(),
            _ => String::new(),
        })
        .collect()
}

fn append_review_filter(params: &mut Vec<String>, key: &str, value: Option<&str>) {
    if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
        params.push(format!("{key}={}", encode_document_query_value(value)));
    }
}

fn document_review_queue_filters_from_query(
    query: &leptos_router::ParamsMap,
) -> DocumentReviewQueueFilters {
    DocumentReviewQueueFilters {
        q: query.get("q").cloned().unwrap_or_default(),
        owner: query.get("owner").cloned().unwrap_or_default(),
        status: query.get("status").cloned().unwrap_or_default(),
        source: query.get("source").cloned().unwrap_or_default(),
        document_type: query.get("type").cloned().unwrap_or_default(),
        customer: query.get("customer").cloned().unwrap_or_default(),
        carrier: query.get("carrier").cloned().unwrap_or_default(),
        date: query.get("date").cloned().unwrap_or_default(),
        age: query.get("age").cloned().unwrap_or_default(),
    }
}

fn normalize_document_review_owner(value: &str) -> Option<String> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("unassigned") {
        Some("unassigned".to_string())
    } else {
        normalize_document_review_text_filter(value)
    }
}

fn normalize_document_review_text_filter(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty()
        || value.len() > 80
        || !value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, ' ' | '.' | '&'))
    {
        None
    } else {
        Some(value.to_string())
    }
}

fn normalize_document_search_query(value: &str) -> Option<String> {
    let value = value.trim();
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

fn normalize_document_review_status(value: &str) -> Option<String> {
    let token = normalize_document_token(value);
    if DOCUMENT_REVIEW_STATUSES.contains(&token.as_str())
        || (!token.is_empty()
            && token.len() <= 40
            && token
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '_'))
    {
        Some(token)
    } else {
        None
    }
}

fn normalize_document_review_source(value: &str) -> Option<String> {
    match normalize_document_token(value).as_str() {
        "upload" | "email" | "edi" | "stloads" | "carrier_portal" | "customer_portal" | "api"
        | "generated_template" => Some(normalize_document_token(value)),
        _ => None,
    }
}

fn normalize_document_source(value: &str) -> &'static str {
    match normalize_document_token(value).as_str() {
        "email" => "email",
        "edi" => "edi",
        "stloads" => "stloads",
        "carrier_portal" => "carrier_portal",
        "customer_portal" => "customer_portal",
        "api" => "api",
        "generated_template" => "generated_template",
        _ => "upload",
    }
}

fn document_source_label(value: &str) -> &'static str {
    match normalize_document_token(value).as_str() {
        "email" => "Email",
        "edi" => "EDI",
        "stloads" => "STLoads",
        "carrier_portal" => "Carrier portal",
        "customer_portal" => "Customer portal",
        "api" => "API",
        "generated_template" => "Generated template",
        "existing_document" => "Existing document",
        _ => "Upload",
    }
}

fn normalize_document_review_age(value: &str) -> Option<String> {
    let token = normalize_document_token(value);
    if DOCUMENT_REVIEW_AGES.contains(&token.as_str()) {
        Some(token)
    } else {
        None
    }
}

fn normalize_document_search_date(value: &str) -> Option<String> {
    let value = value.trim();
    let mut parts = value.split('-');
    let year = parts.next()?.parse::<u16>().ok()?;
    let month = parts.next()?.parse::<u8>().ok()?;
    let day = parts.next()?.parse::<u8>().ok()?;
    if parts.next().is_none()
        && (2020..=2100).contains(&year)
        && (1..=12).contains(&month)
        && (1..=31).contains(&day)
    {
        Some(format!("{year:04}-{month:02}-{day:02}"))
    } else {
        None
    }
}

fn encode_document_query_value(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.' => {
                (byte as char).to_string()
            }
            b' ' => "%20".to_string(),
            b'&' => "%26".to_string(),
            _ => String::new(),
        })
        .collect()
}

fn normalize_document_library_sort(sort: &str) -> String {
    if DOCUMENT_LIBRARY_SORTS.contains(&sort) {
        sort.to_string()
    } else {
        "uploaded_desc".to_string()
    }
}

fn document_library_table_row(record: &DocumentLibraryRecord) -> DocumentLibraryRow {
    let document_type = document_type_label(&record.document_type).to_string();
    let load = optional_value(
        record
            .load_number
            .clone()
            .or_else(|| record.load_id.clone()),
    );
    let customer = optional_value(record.customer.clone());
    let carrier = optional_value(record.carrier.clone());
    let status = labelize(&record.status);
    let owner = record
        .owner
        .clone()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "Unassigned".to_string());
    let uploaded_by = record.uploaded_by.clone();
    let upload_time = compact_date(&record.upload_time);
    let source = document_source_label(&record.source).to_string();
    let external_source = optional_value(record.external_source_id.clone());
    let received_at = compact_date(&record.received_at);
    let scan_status = document_scan_label(&record.virus_scan_status).to_string();
    let external_action_state =
        document_external_action_state(&record.virus_scan_status).to_string();
    let review_state = labelize(&record.review_state);
    let health_state = document_health_state_label(&record.health_state).to_string();

    DocumentLibraryRow {
        id: record.id.clone(),
        document: document_table_document_summary(&record.id, &document_type),
        related_record: document_table_related_record(&load, &customer, &carrier),
        customer_carrier: document_table_customer_carrier(&customer, &carrier),
        status_summary: document_table_status_summary(&status, &scan_status, &review_state),
        uploaded: document_table_uploaded_summary(&upload_time, &uploaded_by),
        source_summary: document_table_source_summary(&source, &external_source),
        next_action: document_table_next_action(&review_state, &health_state),
        document_type,
        load,
        customer,
        carrier,
        status,
        owner,
        uploaded_by,
        upload_time,
        source,
        external_source,
        received_at,
        scan_status,
        external_action_state,
        review_state,
        health_state,
    }
}

fn document_table_document_summary(id: &str, document_type: &str) -> String {
    format!("{document_type} - {id}")
}

fn document_table_related_record(load: &str, customer: &str, carrier: &str) -> String {
    if load != "-" {
        format!("Load {load}")
    } else if customer != "-" {
        format!("Customer {customer}")
    } else if carrier != "-" {
        format!("Carrier {carrier}")
    } else {
        "-".to_string()
    }
}

fn document_table_customer_carrier(customer: &str, carrier: &str) -> String {
    match (customer == "-", carrier == "-") {
        (false, false) => format!("{customer} / {carrier}"),
        (false, true) => customer.to_string(),
        (true, false) => carrier.to_string(),
        (true, true) => "-".to_string(),
    }
}

fn document_table_status_summary(status: &str, scan_status: &str, review_state: &str) -> String {
    format!("{status} - {scan_status} - {review_state}")
}

fn document_table_uploaded_summary(upload_time: &str, uploaded_by: &str) -> String {
    format!("{upload_time} - {uploaded_by}")
}

fn document_table_source_summary(source: &str, external_source: &str) -> String {
    if external_source == "-" {
        source.to_string()
    } else {
        format!("{source} - {external_source}")
    }
}

fn document_table_next_action(review_state: &str, health_state: &str) -> String {
    let review = normalize_document_token(review_state);
    let health = normalize_document_token(health_state);
    if matches!(review.as_str(), "needs_review" | "pending") {
        "Review".to_string()
    } else if matches!(
        health.as_str(),
        "scan_pending" | "scan_failed" | "missing_data"
    ) {
        "Resolve".to_string()
    } else {
        "Inspect".to_string()
    }
}

fn document_inspector_rows(
    record: Option<&DocumentLibraryRecord>,
    versions: Option<&[DocumentVersionRecord]>,
    notes: Option<&[DocumentNoteRecord]>,
) -> Vec<(String, String)> {
    let Some(record) = record else {
        return Vec::new();
    };
    let row = document_library_table_row(record);
    vec![
        ("Document".to_string(), row.document_type),
        ("File".to_string(), row.id.clone()),
        ("Status".to_string(), row.status),
        ("Health".to_string(), row.health_state),
        ("Scan".to_string(), row.scan_status),
        (
            "Linked record".to_string(),
            document_inspector_linked_record(record),
        ),
        ("Customer".to_string(), row.customer),
        ("Carrier".to_string(), row.carrier),
        ("Owner".to_string(), row.owner),
        ("Source".to_string(), row.source),
        ("External ID".to_string(), row.external_source),
        ("Received".to_string(), row.received_at),
        (
            "Version history".to_string(),
            document_inspector_version_summary(versions.unwrap_or_default()),
        ),
        (
            "Review history".to_string(),
            document_inspector_note_summary(notes.unwrap_or_default()),
        ),
        (
            "Audit".to_string(),
            format!("Updated {}", compact_date(&record.upload_time)),
        ),
    ]
}

fn document_inspector_actions(
    record: Option<&DocumentLibraryRecord>,
    permissions: &[String],
) -> Vec<DocumentInspectorAction> {
    let Some(record) = record else {
        return Vec::new();
    };
    let permissions = document_ui_permissions(permissions);
    if !permissions.view {
        return Vec::new();
    }
    let mut actions = vec![DocumentInspectorAction {
        label: "Open detail".to_string(),
        route: format!("/documents/{}", encode_document_path_segment(&record.id)),
        enabled: true,
    }];
    actions.push(DocumentInspectorAction {
        label: "Review".to_string(),
        route: document_review_decision_route(&record.id),
        enabled: (permissions.approve || permissions.reject)
            && !matches!(
                normalize_document_token(&record.status).as_str(),
                "archived" | "deleted" | "purged"
            ),
    });
    actions.push(DocumentInspectorAction {
        label: "Download".to_string(),
        route: document_download_route(&record.id),
        enabled: permissions.download
            && document_scan_allows_external_action(&record.virus_scan_status),
    });
    actions.push(DocumentInspectorAction {
        label: "Archive".to_string(),
        route: document_lifecycle_route(&record.id, "archive"),
        enabled: permissions.archive
            && !matches!(
                normalize_document_token(&record.status).as_str(),
                "archived" | "deleted" | "purged"
            ),
    });
    actions
}

fn document_inspector_linked_record(record: &DocumentLibraryRecord) -> String {
    record
        .load_number
        .clone()
        .or_else(|| record.load_id.clone())
        .or_else(|| record.customer.clone())
        .or_else(|| record.carrier.clone())
        .unwrap_or_else(|| optional_value(None::<String>))
}

fn document_inspector_version_summary(versions: &[DocumentVersionRecord]) -> String {
    match versions.len() {
        0 => "No versions".to_string(),
        1 => "1 version".to_string(),
        count => format!("{count} versions"),
    }
}

fn document_inspector_note_summary(notes: &[DocumentNoteRecord]) -> String {
    match notes.len() {
        0 => "No review notes".to_string(),
        1 => "1 review note".to_string(),
        count => format!("{count} review notes"),
    }
}

fn document_has_permission(permissions: &[String], permission: &str) -> bool {
    permissions.iter().any(|value| {
        value.trim().eq_ignore_ascii_case(permission)
            || (permission != "search.admin" && value.trim().eq_ignore_ascii_case("search.admin"))
    })
}

fn document_ui_permissions(permissions: &[String]) -> DocumentUiPermissions {
    let admin = document_has_permission(permissions, DOCUMENT_PERMISSION_ADMIN)
        || document_has_permission(permissions, "search.admin");
    let has = |permission| admin || document_has_permission(permissions, permission);
    DocumentUiPermissions {
        view: has(DOCUMENT_PERMISSION_VIEW)
            || document_has_permission(permissions, "search.documents"),
        upload: has(DOCUMENT_PERMISSION_UPLOAD),
        preview: has(DOCUMENT_PERMISSION_PREVIEW),
        download: has(DOCUMENT_PERMISSION_DOWNLOAD),
        approve: has(DOCUMENT_PERMISSION_APPROVE),
        reject: has(DOCUMENT_PERMISSION_REJECT),
        delete: has(DOCUMENT_PERMISSION_DELETE),
        archive: has(DOCUMENT_PERMISSION_ARCHIVE),
        restore: has(DOCUMENT_PERMISSION_RESTORE),
        purge: has(DOCUMENT_PERMISSION_PURGE),
        ocr: has(DOCUMENT_PERMISSION_OCR),
        link: has(DOCUMENT_PERMISSION_LINK),
        export: has(DOCUMENT_PERMISSION_EXPORT),
        admin,
    }
}

fn document_scan_allows_external_action(virus_scan_status: &str) -> bool {
    virus_scan_status.trim().eq_ignore_ascii_case("clean")
}

fn document_scan_label(virus_scan_status: &str) -> &'static str {
    match virus_scan_status.trim().to_ascii_lowercase().as_str() {
        "clean" => "Scan clean",
        "failed" | "infected" => "Scan failed",
        _ => "Scan pending",
    }
}

fn document_health_state_label(health_state: &str) -> &'static str {
    match normalize_document_token(health_state).as_str() {
        "ready" => "Ready",
        "needs_review" => "Needs review",
        "missing_data" => "Missing data",
        "scan_pending" => "Scan pending",
        "scan_failed" => "Scan failed",
        "rejected" => "Rejected",
        "expired" => "Expired",
        "legal_hold" | "legalhold" | "hold" => "Legal hold",
        "archived" => "Archived",
        "deleted" | "purged" => "Deleted",
        _ => "Needs review",
    }
}

fn document_external_action_state(virus_scan_status: &str) -> &'static str {
    if document_scan_allows_external_action(virus_scan_status) {
        "Available"
    } else {
        "Blocked until scan clean"
    }
}

fn document_download_block_reason(record: Option<&DocumentDetail>) -> &'static str {
    let Some(record) = record else {
        return "unavailable";
    };
    let status = normalize_document_token(&record.status);
    if matches!(status.as_str(), "legal_hold" | "legalhold" | "hold") {
        return "legal_hold";
    }
    if matches!(
        status.as_str(),
        "retention_expired" | "retention_blocked" | "expired" | "purged" | "deleted"
    ) {
        return "retention_blocked";
    }
    if !document_scan_allows_external_action(&record.virus_scan_status) {
        return "scan_not_clean";
    }
    "ready"
}

fn document_download_button_label(reason: Option<&str>) -> &'static str {
    match reason {
        Some("ready") => "Download",
        Some("scan_not_clean") => "Download blocked: scan pending",
        Some("retention_blocked") => "Download blocked: retention",
        Some("legal_hold") => "Download blocked: legal hold",
        _ => "Download unavailable",
    }
}

fn document_preview_status(preview: Option<&DocumentPreviewResponse>) -> &'static str {
    let Some(preview) = preview else {
        return "Preview unavailable";
    };
    if !preview.available {
        return match preview.unavailable_reason.as_deref() {
            Some("scan_not_clean") => "Preview unavailable until scan clean",
            Some("unsupported_preview_type") => "Preview unavailable for this file type",
            _ => "Preview unavailable",
        };
    }
    match preview.preview_kind.as_str() {
        "pdf" => "PDF preview",
        "image" => "Image preview",
        _ => "Preview unavailable for this file type",
    }
}

fn document_preview_panel(preview: Option<DocumentPreviewResponse>) -> impl IntoView {
    match preview {
        Some(preview) if preview.available && preview.preview_kind == "pdf" => view! {
            <section class="document-preview-panel" aria-label="Document preview">
                <div class="document-preview-frame document-preview-frame-pdf">{document_preview_status(Some(&preview))}</div>
                {document_redaction_summary_view(&preview.redaction)}
            </section>
        }
        .into_view(),
        Some(preview) if preview.available && preview.preview_kind == "image" => view! {
            <section class="document-preview-panel" aria-label="Document preview">
                <div class="document-preview-frame document-preview-frame-image">{document_preview_status(Some(&preview))}</div>
                {document_redaction_summary_view(&preview.redaction)}
            </section>
        }
        .into_view(),
        Some(preview) => view! {
            <section class="document-preview-panel" aria-label="Document preview">
                <div class="preview-message">{document_preview_status(Some(&preview))}</div>
                {document_redaction_summary_view(&preview.redaction)}
            </section>
        }
        .into_view(),
        None => view! {
            <section class="document-preview-panel" aria-label="Document preview">
                <div class="preview-message">"Preview unavailable"</div>
            </section>
        }
        .into_view(),
    }
}

fn normalize_document_classification(value: &str) -> Option<&'static str> {
    match normalize_document_token(value).as_str() {
        "bol" | "bill_of_lading" => Some("bol"),
        "pod" | "proof_of_delivery" => Some("pod"),
        "rate_confirmation" | "rate_confirm" | "ratecon" => Some("rate_confirmation"),
        "invoice" => Some("invoice"),
        "label" | "labels" | "shipping_label" | "shipping_labels" => Some("label"),
        "lumper_receipt" | "lumper" => Some("lumper_receipt"),
        "scale_ticket" | "scale" => Some("scale_ticket"),
        "accessorial_proof" | "accessorial" => Some("accessorial_proof"),
        "carrier_packet" => Some("carrier_packet"),
        "insurance" | "insurance_certificate" => Some("insurance"),
        "authority" | "carrier_authority" | "operating_authority" => Some("authority"),
        "w_9" | "w9" => Some("w_9"),
        "claim_document" | "claim" | "claim_evidence" => Some("claim_document"),
        "claim_form" | "claims_form" => Some("claim_form"),
        "inspection_note" | "inspection_notes" | "inspection" => Some("inspection_note"),
        "carrier_notice" | "carrier_notices" => Some("carrier_notice"),
        "customer_evidence" | "customer_claim_evidence" => Some("customer_evidence"),
        "compliance_document" | "compliance_doc" | "compliance_docs" => Some("compliance_document"),
        "photo" | "image" => Some("photo"),
        "osd_photo" | "os_d_photo" | "os_and_d_photo" | "damage_photo" => Some("photo"),
        "photo_evidence" | "claim_photo" | "claim_photos" => Some("photo_evidence"),
        "invoice_packet" | "invoice_package" => Some("invoice_packet"),
        "pod_checklist" | "proof_of_delivery_checklist" => Some("pod_checklist"),
        "claim_packet" | "claims_packet" => Some("claim_packet"),
        "compliance_packet" => Some("compliance_packet"),
        "pickup_document" | "pickup_documents" | "pickup_docs" => Some("pickup_document"),
        "customer_required_document" | "customer_required_documents" | "customer_docs" => {
            Some("customer_required_document")
        }
        "carrier_required_document" | "carrier_required_documents" | "carrier_docs" => {
            Some("carrier_required_document")
        }
        "internal_review" | "review_request" | "review" => Some("internal_review"),
        "email_attachment" | "email" => Some("email_attachment"),
        "custom" | "custom_document" | "custom_documents" => Some("custom"),
        _ => None,
    }
}

fn document_type_label(value: &str) -> String {
    normalize_document_classification(value)
        .and_then(|classification| {
            DOCUMENT_CLASSIFICATIONS
                .iter()
                .find(|(value, _)| *value == classification)
                .map(|(_, label)| (*label).to_string())
        })
        .unwrap_or_else(|| labelize(value))
}

fn scan_state_class(virus_scan_status: &str) -> &'static str {
    match virus_scan_status.trim().to_ascii_lowercase().as_str() {
        "clean" => "scan-state scan-state-clean",
        "failed" | "infected" => "scan-state scan-state-failed",
        _ => "scan-state scan-state-pending",
    }
}

fn labelize(value: &str) -> String {
    let value = value.trim().replace(['_', '-'], " ");
    if value.is_empty() {
        return "-".to_string();
    }
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str().to_lowercase()),
        None => "-".to_string(),
    }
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

fn document_sort_link(
    label: &'static str,
    key: &'static str,
    current_sort: &str,
    review_mode: bool,
    filters: &DocumentReviewQueueFilters,
) -> impl IntoView {
    let current_prefix = current_sort
        .strip_suffix("_asc")
        .or_else(|| current_sort.strip_suffix("_desc"))
        .unwrap_or_default();
    let direction = if current_prefix == key && current_sort.ends_with("_asc") {
        "desc"
    } else {
        "asc"
    };
    let next_sort = format!("{key}_{direction}");
    view! { <a class="table-sort-link" href=document_browser_route(&next_sort, review_mode, filters)>{label}</a> }
}

fn document_library_sort_options(selected: String) -> Vec<(&'static str, &'static str, bool)> {
    [
        (
            "uploaded_desc",
            "Newest upload",
            selected == "uploaded_desc",
        ),
        ("uploaded_asc", "Oldest upload", selected == "uploaded_asc"),
        ("type_asc", "Type A-Z", selected == "type_asc"),
        ("type_desc", "Type Z-A", selected == "type_desc"),
        ("status_asc", "Status A-Z", selected == "status_asc"),
        ("status_desc", "Status Z-A", selected == "status_desc"),
        ("owner_asc", "Owner A-Z", selected == "owner_asc"),
        ("owner_desc", "Owner Z-A", selected == "owner_desc"),
        ("source_asc", "Source A-Z", selected == "source_asc"),
        ("source_desc", "Source Z-A", selected == "source_desc"),
    ]
    .to_vec()
}

fn document_review_status_options(selected: &str) -> Vec<(&'static str, &'static str, bool)> {
    [
        ("", "All review statuses"),
        ("missing_data", "Missing"),
        ("missing_required", "Missing required"),
        ("needs_review", "Needs review"),
        ("expiring", "Expiring"),
        ("rejected", "Rejected"),
        ("approved", "Approved"),
        ("billing_ready", "Billing ready"),
        ("compliance_ready", "Compliance ready"),
        ("claims", "Claims"),
        ("archived", "Archived"),
        ("correction_requested", "Correction requested"),
        ("approval_required", "Approval required"),
        ("rejection_required", "Rejection required"),
        ("owner_assignment", "Owner assignment"),
        ("scan_pending", "Scan pending"),
        ("scan_failed", "Scan failed"),
    ]
    .into_iter()
    .map(|(value, label)| (value, label, selected == value))
    .collect()
}

fn document_review_source_options(selected: &str) -> Vec<(&'static str, &'static str, bool)> {
    [
        ("", "All sources"),
        ("upload", "Upload"),
        ("email", "Email"),
        ("edi", "EDI"),
        ("stloads", "STLoads"),
        ("carrier_portal", "Carrier portal"),
        ("customer_portal", "Customer portal"),
        ("api", "API"),
        ("generated_template", "Generated template"),
    ]
    .into_iter()
    .map(|(value, label)| (value, label, selected == value))
    .collect()
}

fn document_review_age_options(selected: &str) -> Vec<(&'static str, &'static str, bool)> {
    [
        ("", "Any age"),
        ("today", "Today"),
        ("over_1_day", "Over 1 day"),
        ("over_3_days", "Over 3 days"),
        ("over_7_days", "Over 7 days"),
        ("over_30_days", "Over 30 days"),
    ]
    .into_iter()
    .map(|(value, label)| (value, label, selected == value))
    .collect()
}

fn document_upload_draft_errors(draft: &DocumentUploadDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if draft.document_type.trim().is_empty() {
        errors.push("Document type required");
    } else if normalize_document_classification(&draft.document_type).is_none() {
        errors.push("Invalid document type");
    }
    if draft.linked_record_id.trim().is_empty() {
        errors.push("Linked record required");
    }
    if draft.file_name.trim().is_empty() {
        errors.push("File required");
    }
    if !draft.file_hash.trim().is_empty() && optional_document_file_hash(&draft.file_hash).is_none()
    {
        errors.push("Invalid file hash");
    }
    if !draft.external_source_id.trim().is_empty()
        && !document_external_source_id_is_valid(&draft.external_source_id)
    {
        errors.push("Invalid external source ID");
    }
    if !draft.received_at.trim().is_empty()
        && !document_rfc3339_timestamp_is_valid(&draft.received_at)
    {
        errors.push("Invalid received timestamp");
    }
    let content_type = draft.content_type.trim().to_ascii_lowercase();
    if content_type.is_empty() {
        errors.push("File type required");
    } else if !APPROVED_DOCUMENT_CONTENT_TYPES
        .iter()
        .any(|(approved, _)| *approved == content_type)
    {
        errors.push("Unsupported file type");
    }

    let file_size = draft.file_size_bytes.trim();
    if file_size.is_empty() {
        errors.push("File size required");
    } else {
        match file_size.parse::<i64>() {
            Ok(value) if value <= 0 => errors.push("Invalid file size"),
            Ok(value) if value > MAX_DOCUMENT_UPLOAD_BYTES => errors.push("File too large"),
            Ok(_) => {}
            Err(_) => errors.push("Invalid file size"),
        }
    }
    errors
}

fn document_external_source_id_is_valid(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value.len() <= 200
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.' | '/' | '#'))
}

fn document_rfc3339_timestamp_is_valid(value: &str) -> bool {
    let value = value.trim();
    value.len() >= 20
        && value.contains('T')
        && (value.ends_with('Z')
            || value.contains('+')
            || value.rfind('-').is_some_and(|idx| idx > 10))
}

fn document_upload_progress_label(progress: &DocumentUploadProgress) -> String {
    match progress.state {
        DocumentUploadProgressState::Ready => "Ready".to_string(),
        DocumentUploadProgressState::Uploading => format!("Uploading {}%", progress.percent),
        DocumentUploadProgressState::Received => "Upload received".to_string(),
        DocumentUploadProgressState::Failed => progress
            .error
            .clone()
            .unwrap_or_else(|| "Upload failed".to_string()),
    }
}

fn update_document_upload_draft(
    draft: RwSignal<DocumentUploadDraft>,
    field: &'static str,
    value: String,
) {
    draft.update(|draft| match field {
        "document_type" => draft.document_type = value,
        "linked_record_type" => draft.linked_record_type = value,
        "linked_record_id" => draft.linked_record_id = value,
        "file_name" => draft.file_name = value,
        "content_type" => draft.content_type = value,
        "file_size_bytes" => draft.file_size_bytes = value,
        "file_hash" => draft.file_hash = value,
        "source" => draft.source = value,
        "external_source_id" => draft.external_source_id = value,
        "received_at" => draft.received_at = value,
        _ => {}
    });
}

fn optional_document_file_hash(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let hash = value.to_ascii_lowercase();
    ((32..=128).contains(&hash.len())
        && hash
            .chars()
            .all(|ch| ch.is_ascii_hexdigit() || matches!(ch, ':' | '-' | '_')))
    .then_some(hash)
}

fn document_duplicate_warning(response: &DocumentDuplicateValidationResponse) -> String {
    let Some(first) = response.candidates.first() else {
        return "No duplicate detected".to_string();
    };
    format!(
        "Possible duplicate: {} ({})",
        first.file_name,
        first.match_reasons.join(", ")
    )
}

fn document_text_extraction_payload(
    draft: &DocumentTextExtractionDraft,
) -> DocumentTextExtractionPayload {
    DocumentTextExtractionPayload {
        extraction_status: normalize_document_text_extraction_status(&draft.extraction_status)
            .unwrap_or("completed")
            .to_string(),
        extracted_text: non_empty_trimmed(&draft.extracted_text),
        failure_reason: non_empty_trimmed(&draft.failure_reason),
        extraction_source: normalize_document_text_extraction_source(&draft.extraction_source)
            .to_string(),
    }
}

fn document_text_extraction_draft_errors(draft: &DocumentTextExtractionDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    let status = normalize_document_text_extraction_status(&draft.extraction_status);
    if status.is_none() {
        errors.push("Invalid text status");
    }
    if matches!(status, Some("completed")) && draft.extracted_text.trim().is_empty() {
        errors.push("Extracted text required");
    }
    if matches!(status, Some("failed")) && draft.failure_reason.trim().is_empty() {
        errors.push("Failure reason required");
    }
    errors
}

fn normalize_document_text_extraction_status(value: &str) -> Option<&'static str> {
    match normalize_document_token(value).as_str() {
        "pending" => Some("pending"),
        "completed" | "complete" | "extracted" => Some("completed"),
        "failed" | "error" => Some("failed"),
        _ => None,
    }
}

fn normalize_document_text_extraction_source(value: &str) -> &'static str {
    match normalize_document_token(value).as_str() {
        "manual" => "manual",
        "api" => "api",
        "import" => "import",
        _ => "ocr",
    }
}

fn document_text_extraction_summary(extraction: Option<DocumentTextExtractionRecord>) -> View {
    match extraction {
        Some(extraction) if extraction.extraction_status == "completed" => {
            let text = extraction.redacted_text.unwrap_or_default();
            view! {
                <div>
                    <strong>"Completed"</strong>
                    <p>{text}</p>
                </div>
            }
            .into_view()
        }
        Some(extraction) if extraction.extraction_status == "failed" => view! {
            <div>
                <strong>"Failed"</strong>
                <p>{optional_value(extraction.failure_reason)}</p>
            </div>
        }
        .into_view(),
        Some(_) => view! {
            <div>
                <strong>"Pending"</strong>
                <p>"Text extraction pending"</p>
            </div>
        }
        .into_view(),
        None => view! {
            <div>
                <strong>"Not extracted"</strong>
                <p>"No extracted text"</p>
            </div>
        }
        .into_view(),
    }
}

fn document_expiration_payload(draft: &DocumentExpirationDraft) -> DocumentExpirationPayload {
    DocumentExpirationPayload {
        expiration_date: non_empty_trimmed(&draft.expiration_date),
        alert_days_before: draft.alert_days_before.trim().parse::<i32>().ok(),
        task_required: draft.task_required,
        failure_reason: non_empty_trimmed(&draft.failure_reason),
    }
}

fn document_expiration_draft_errors(draft: &DocumentExpirationDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    let date = draft.expiration_date.trim();
    if !date.is_empty() && !document_iso_date_is_valid(date) {
        errors.push("Invalid expiration date");
    }
    match draft.alert_days_before.trim().parse::<i32>() {
        Ok(value) if (0..=365).contains(&value) => {}
        _ => errors.push("Invalid alert days"),
    }
    if date.is_empty() && draft.failure_reason.trim().is_empty() {
        errors.push("Reason required");
    }
    errors
}

fn document_iso_date_is_valid(value: &str) -> bool {
    let mut parts = value.split('-');
    let Some(year) = parts.next() else {
        return false;
    };
    let Some(month) = parts.next() else {
        return false;
    };
    let Some(day) = parts.next() else {
        return false;
    };
    parts.next().is_none()
        && year.len() == 4
        && month.len() == 2
        && day.len() == 2
        && year.chars().all(|ch| ch.is_ascii_digit())
        && month
            .parse::<u8>()
            .is_ok_and(|value| (1..=12).contains(&value))
        && day
            .parse::<u8>()
            .is_ok_and(|value| (1..=31).contains(&value))
}

fn document_expiration_summary(expiration: Option<DocumentExpirationRecord>) -> View {
    match expiration {
        Some(expiration) => view! {
            <div>
                <strong>{document_expiration_status_label(&expiration.expiration_status)}</strong>
                <p>{format!(
                    "{} | alert {} days | task {}",
                    optional_value(expiration.expiration_date),
                    expiration.alert_days_before,
                    optional_value(expiration.task_created_id),
                )}</p>
            </div>
        }
        .into_view(),
        None => view! {
            <div>
                <strong>"Not tracked"</strong>
                <p>"No expiration metadata"</p>
            </div>
        }
        .into_view(),
    }
}

fn document_expiration_status_label(value: &str) -> &'static str {
    match normalize_document_token(value).as_str() {
        "expired" => "Expired",
        "expiring" => "Expiring soon",
        "valid" => "Valid",
        "missing" => "Missing expiration",
        _ => "Unknown expiration",
    }
}

fn document_retention_payload(draft: &DocumentRetentionDraft) -> DocumentRetentionPayload {
    DocumentRetentionPayload {
        retention_class: normalize_document_retention_class(&draft.retention_class)
            .map(str::to_string),
        retention_until: non_empty_trimmed(&draft.retention_until),
        legal_hold: draft.legal_hold,
        policy_reason: non_empty_trimmed(&draft.policy_reason),
    }
}

fn document_retention_draft_errors(draft: &DocumentRetentionDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if normalize_document_retention_class(&draft.retention_class).is_none() {
        errors.push("Invalid retention class");
    }
    let date = draft.retention_until.trim();
    if !date.is_empty() && !document_iso_date_is_valid(date) {
        errors.push("Invalid retention date");
    }
    if draft.legal_hold && draft.policy_reason.trim().is_empty() {
        errors.push("Hold reason required");
    }
    errors
}

fn normalize_document_retention_class(value: &str) -> Option<&'static str> {
    match normalize_document_token(value).as_str() {
        "standard" => Some("standard"),
        "financial" | "billing" | "accounting" => Some("financial"),
        "compliance" | "authority" | "certificate" => Some("compliance"),
        "tax" | "w_9" | "w9" => Some("tax"),
        "claim" | "claims" | "claim_document" => Some("claim"),
        "custom" => Some("custom"),
        _ => None,
    }
}

fn document_retention_summary(retention: Option<DocumentRetentionRecord>) -> View {
    match retention {
        Some(retention) => view! {
            <div>
                <strong>{document_retention_state_label(&retention)}</strong>
                <p>{format!(
                    "{} until {} | purge {}",
                    labelize(&retention.retention_class),
                    retention.retention_until,
                    if retention.purge_allowed {
                        "allowed".to_string()
                    } else {
                        optional_value(retention.purge_block_reason)
                    },
                )}</p>
            </div>
        }
        .into_view(),
        None => view! {
            <div>
                <strong>"Not tracked"</strong>
                <p>"No retention policy"</p>
            </div>
        }
        .into_view(),
    }
}

fn document_retention_state_label(retention: &DocumentRetentionRecord) -> &'static str {
    if retention.legal_hold {
        "Legal hold"
    } else if retention.purge_allowed {
        "Retention satisfied"
    } else {
        "Retention active"
    }
}

fn document_legal_hold_payload(draft: &DocumentLegalHoldDraft) -> DocumentLegalHoldPayload {
    DocumentLegalHoldPayload {
        legal_hold: draft.legal_hold,
        reason: non_empty_trimmed(&draft.reason),
        release_reason: non_empty_trimmed(&draft.release_reason),
        hold_type: normalize_document_legal_hold_type(&draft.hold_type).map(str::to_string),
    }
}

fn document_legal_hold_draft_errors(draft: &DocumentLegalHoldDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if normalize_document_legal_hold_type(&draft.hold_type).is_none() {
        errors.push("Invalid hold type");
    }
    if draft.legal_hold && draft.reason.trim().is_empty() {
        errors.push("Hold reason required");
    }
    if !draft.legal_hold && draft.release_reason.trim().is_empty() {
        errors.push("Release reason required");
    }
    errors
}

fn normalize_document_legal_hold_type(value: &str) -> Option<&'static str> {
    match normalize_document_token(value).as_str() {
        "legal" | "litigation" | "lawsuit" => Some("legal"),
        "audit" | "regulatory" | "compliance" => Some("audit"),
        "claim" | "claims" => Some("claim"),
        "billing" | "invoice" | "payment" => Some("billing"),
        "customer_dispute" | "dispute" | "customer" => Some("customer_dispute"),
        _ => None,
    }
}

fn document_legal_hold_summary(legal_hold: Option<DocumentLegalHoldRecord>) -> View {
    match legal_hold {
        Some(legal_hold) => view! {
            <div>
                <strong>{document_legal_hold_state_label(&legal_hold)}</strong>
                <p>{format!(
                    "{} | {} | {}",
                    labelize(&legal_hold.hold_type),
                    optional_value(legal_hold.reason),
                    optional_value(legal_hold.release_reason),
                )}</p>
            </div>
        }
        .into_view(),
        None => view! {
            <div>
                <strong>"No legal hold"</strong>
                <p>"No hold record"</p>
            </div>
        }
        .into_view(),
    }
}

fn document_legal_hold_state_label(legal_hold: &DocumentLegalHoldRecord) -> &'static str {
    if legal_hold.legal_hold {
        "Legal hold active"
    } else {
        "Legal hold released"
    }
}

fn document_lifecycle_payload(draft: &DocumentLifecycleDraft) -> DocumentLifecyclePayload {
    DocumentLifecyclePayload {
        reason: draft.reason.trim().chars().take(500).collect(),
    }
}

fn document_lifecycle_draft_errors(draft: &DocumentLifecycleDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if normalize_document_lifecycle_action(&draft.action).is_none() {
        errors.push("Invalid lifecycle action");
    }
    if draft.reason.trim().is_empty() {
        errors.push("Reason required");
    }
    errors
}

fn normalize_document_lifecycle_action(value: &str) -> Option<&'static str> {
    match normalize_document_token(value).as_str() {
        "archive" | "archived" => Some("archive"),
        "delete" | "deleted" | "remove" => Some("delete"),
        "restore" | "restored" | "unarchive" => Some("restore"),
        _ => None,
    }
}

fn document_lifecycle_action_label(value: &str) -> &'static str {
    match normalize_document_lifecycle_action(value) {
        Some("archive") => "Archive",
        Some("delete") => "Delete",
        Some("restore") => "Restore",
        _ => "Lifecycle",
    }
}

fn document_redaction_summary_view(redaction: &DocumentRedactionSummary) -> View {
    if !redaction.required {
        return view! { <span class="document-redaction-summary">"Standard visibility"</span> }
            .into_view();
    }

    view! {
        <span class="document-redaction-summary">
            {format!(
                "Redacted by {}: {}",
                document_redaction_policy_label(&redaction.policy),
                redaction.fields_redacted.join(", ")
            )}
        </span>
    }
    .into_view()
}

fn document_redaction_policy_label(value: &str) -> &'static str {
    match normalize_document_token(value).as_str() {
        "restricted_tax_document" => "tax policy",
        "restricted_compliance_document" => "compliance policy",
        "payment_details_redacted" => "payment policy",
        "claim_private_data_redacted" => "claim policy",
        "sensitive_metadata_redacted" => "metadata policy",
        "extracted_text_redacted" => "text policy",
        _ => "standard policy",
    }
}

fn detail_panel(
    loading: bool,
    error: Option<String>,
    rows: Option<Vec<(String, String)>>,
) -> impl IntoView {
    if loading {
        view! { <div class="preview-message">"Loading"</div> }.into_view()
    } else if let Some(message) = error {
        view! { <div class="search-alert">{message}</div> }.into_view()
    } else if let Some(rows) = rows {
        view! { <dl class="inspector-list">{rows.into_iter().map(|(label, value)| view! { <div><dt>{label}</dt><dd>{value}</dd></div> }).collect_view()}</dl> }.into_view()
    } else {
        view! { <div class="preview-message">"No record"</div> }.into_view()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_detail_error_message_handles_not_found() {
        assert_eq!(detail_error_message(404, "Document"), "Document not found");
        assert_eq!(
            detail_error_message(500, "Document"),
            "Document unavailable"
        );
    }

    #[test]
    fn document_inspector_rows_include_metadata_relationships_history_and_permissioned_actions() {
        let record = DocumentLibraryRecord {
            id: "doc-123".to_string(),
            document_type: "pod".to_string(),
            load_id: Some("load-123".to_string()),
            load_number: Some("SBR-1001".to_string()),
            customer: Some("Acme Foods".to_string()),
            carrier: Some("Blue Line".to_string()),
            status: "needs_review".to_string(),
            owner: Some("Ops Lead".to_string()),
            uploaded_by: "ops@saber.example".to_string(),
            upload_time: "2026-05-31T12:00:00Z".to_string(),
            source: "email".to_string(),
            external_source_id: Some("msg-1:pod.pdf".to_string()),
            received_at: "2026-05-31T11:58:00Z".to_string(),
            virus_scan_status: "clean".to_string(),
            review_state: "needs_review".to_string(),
            health_state: "needs_review".to_string(),
        };
        let versions = vec![DocumentVersionRecord {
            id: "version-1".to_string(),
            document_id: "doc-123".to_string(),
            version_number: 1,
            file_name: "pod.pdf".to_string(),
            document_type: "pod".to_string(),
            status: "needs_review".to_string(),
            content_type: "application/pdf".to_string(),
            file_size_bytes: 2048,
            source: "email".to_string(),
            reason: Some("Initial upload".to_string()),
            created_by_email: "ops@saber.example".to_string(),
            created_at: "2026-05-31T12:00:00Z".to_string(),
            is_current: true,
        }];
        let notes = vec![DocumentNoteRecord {
            id: "note-1".to_string(),
            document_id: "doc-123".to_string(),
            note_text: "Review appointment".to_string(),
            redacted_note_text: "Review appointment".to_string(),
            visibility: "review".to_string(),
            external_visible: false,
            created_by_email: "reviewer@saber.example".to_string(),
            updated_by_email: None,
            created_at: "2026-05-31T12:05:00Z".to_string(),
            updated_at: "2026-05-31T12:05:00Z".to_string(),
            deleted_at: None,
        }];

        let rows = document_inspector_rows(Some(&record), Some(&versions), Some(&notes));
        assert!(rows.contains(&("Document".to_string(), "POD".to_string())));
        assert!(rows.contains(&("Health".to_string(), "Needs review".to_string())));
        assert!(rows.contains(&("Linked record".to_string(), "SBR-1001".to_string())));
        assert!(rows.contains(&("Version history".to_string(), "1 version".to_string())));
        assert!(rows.contains(&("Review history".to_string(), "1 review note".to_string())));
        assert!(rows.contains(&(
            "Audit".to_string(),
            "Updated 2026-05-31 12:00:00".to_string()
        )));

        let actions = document_inspector_actions(
            Some(&record),
            &[
                DOCUMENT_PERMISSION_VIEW.to_string(),
                DOCUMENT_PERMISSION_DOWNLOAD.to_string(),
                DOCUMENT_PERMISSION_APPROVE.to_string(),
                DOCUMENT_PERMISSION_ARCHIVE.to_string(),
            ],
        );
        assert!(actions.contains(&DocumentInspectorAction {
            label: "Open detail".to_string(),
            route: "/documents/doc-123".to_string(),
            enabled: true,
        }));
        assert!(actions
            .iter()
            .any(|action| action.label == "Download" && action.enabled));
        assert!(document_inspector_actions(Some(&record), &[]).is_empty());
        assert!(document_inspector_rows(None, None, None).is_empty());
    }

    #[test]
    fn document_permission_model_gates_upload_and_inspector_actions() {
        let view_only = document_ui_permissions(&[DOCUMENT_PERMISSION_VIEW.to_string()]);
        assert!(view_only.view);
        assert!(!view_only.upload);
        assert!(!view_only.download);
        assert!(!view_only.archive);

        let admin = document_ui_permissions(&[DOCUMENT_PERMISSION_ADMIN.to_string()]);
        assert!(admin.view);
        assert!(admin.upload);
        assert!(admin.preview);
        assert!(admin.download);
        assert!(admin.approve);
        assert!(admin.reject);
        assert!(admin.delete);
        assert!(admin.archive);
        assert!(admin.restore);
        assert!(admin.purge);
        assert!(admin.ocr);
        assert!(admin.link);
        assert!(admin.export);
        assert!(admin.admin);

        let legacy_view = document_ui_permissions(&["search.documents".to_string()]);
        assert!(legacy_view.view);
        assert!(!legacy_view.upload);

        let record = DocumentLibraryRecord {
            id: "doc-123".to_string(),
            document_type: "pod".to_string(),
            load_id: Some("load-123".to_string()),
            load_number: Some("SBR-1001".to_string()),
            customer: Some("Acme Foods".to_string()),
            carrier: Some("Blue Line".to_string()),
            status: "needs_review".to_string(),
            owner: Some("Ops Lead".to_string()),
            uploaded_by: "ops@saber.example".to_string(),
            upload_time: "2026-05-31T12:00:00Z".to_string(),
            source: "email".to_string(),
            external_source_id: Some("msg-1:pod.pdf".to_string()),
            received_at: "2026-05-31T11:58:00Z".to_string(),
            virus_scan_status: "clean".to_string(),
            review_state: "needs_review".to_string(),
            health_state: "ready".to_string(),
        };
        let actions =
            document_inspector_actions(Some(&record), &[DOCUMENT_PERMISSION_VIEW.to_string()]);
        assert!(actions
            .iter()
            .any(|action| action.label == "Review" && !action.enabled));
        assert!(actions
            .iter()
            .any(|action| action.label == "Download" && !action.enabled));
        assert!(actions
            .iter()
            .any(|action| action.label == "Archive" && !action.enabled));
    }

    #[test]
    fn document_library_route_supports_required_sort_tokens() {
        let filters = DocumentReviewQueueFilters::default();
        assert_eq!(
            document_library_route("type_asc", &filters),
            "/api/documents?sort=type_asc"
        );
        assert_eq!(
            document_library_route("uploaded_desc", &filters),
            "/api/documents?sort=uploaded_desc"
        );
        assert_eq!(
            document_library_route("unsupported", &filters),
            "/api/documents?sort=uploaded_desc"
        );
    }

    #[test]
    fn document_review_queue_route_preserves_safe_filters() {
        let filters = DocumentReviewQueueFilters {
            q: "SBR-1001 POD".to_string(),
            owner: "unassigned".to_string(),
            status: "needs_review".to_string(),
            source: "email".to_string(),
            document_type: "pod".to_string(),
            customer: "Acme Foods".to_string(),
            carrier: "Blue Line".to_string(),
            date: "2026-05-23".to_string(),
            age: "over_7_days".to_string(),
        };

        assert_eq!(
            document_review_queue_route("owner_asc", &filters),
            "/api/documents?sort=owner_asc&view=review&q=SBR-1001%20POD&owner=unassigned&status=needs_review&source=email&type=pod&customer=Acme%20Foods&carrier=Blue%20Line&date=2026-05-23&age=over_7_days"
        );
        assert_eq!(
            document_library_route("source_desc", &filters),
            "/api/documents?sort=source_desc&q=SBR-1001%20POD&owner=unassigned&status=needs_review&source=email&type=pod&customer=Acme%20Foods&carrier=Blue%20Line&date=2026-05-23&age=over_7_days"
        );

        let unsafe_filters = DocumentReviewQueueFilters {
            q: "x'; drop table documents; --".to_string(),
            owner: "ops@example.com';--".to_string(),
            status: "ready;delete".to_string(),
            source: "wire".to_string(),
            document_type: "wire instructions".to_string(),
            customer: " ".to_string(),
            carrier: " ".to_string(),
            date: "05/23/2026".to_string(),
            age: "forever".to_string(),
        };

        assert_eq!(
            document_review_queue_route("unknown", &unsafe_filters),
            "/api/documents?sort=uploaded_desc&view=review"
        );
    }

    #[test]
    fn document_saved_views_cover_required_queues_and_user_scoped_state() {
        let views = document_builtin_saved_views();
        let ids = views.iter().map(|view| view.id).collect::<Vec<_>>();
        assert_eq!(
            ids,
            vec![
                "inbox",
                "needs_review",
                "missing",
                "expiring",
                "rejected",
                "approved",
                "billing_ready",
                "compliance_ready",
                "claims",
                "archived",
                "missing_required",
                "legal_hold",
                "billing_hold",
                "compliance",
                "stloads_sync",
                "email_intake",
            ]
        );

        let inbox = document_saved_view_by_id("inbox").expect("inbox view");
        assert_eq!(
            document_saved_view_browser_route(&inbox),
            "/documents?sort=uploaded_desc&view=review"
        );

        let stloads = document_saved_view_by_id("stloads_sync").expect("stloads view");
        assert_eq!(
            document_saved_view_browser_route(&stloads),
            "/documents?sort=uploaded_desc&source=stloads"
        );
        assert_eq!(
            document_saved_view_api_route(&stloads),
            "/api/documents?sort=uploaded_desc&source=stloads"
        );

        let needs_review = document_saved_view_by_id("needs_review").expect("review view");
        assert_eq!(
            document_saved_view_browser_route(&needs_review),
            "/documents?sort=uploaded_desc&view=review&status=needs_review"
        );

        let claims = document_saved_view_by_id("claims").expect("claims view");
        assert_eq!(
            document_saved_view_api_route(&claims),
            "/api/documents?sort=uploaded_desc&type=claim_document"
        );

        assert_eq!(
            document_saved_view_storage_key("Ops@Saber.Example"),
            "sabertms.documents.selected-view.ops@saber.example"
        );
        assert_eq!(
            document_saved_view_storage_key(""),
            "sabertms.documents.selected-view.workspace"
        );
        assert!(document_saved_view_by_id("demo").is_none());
    }

    #[test]
    fn document_review_decision_request_requires_reason_for_blocking_actions() {
        let approve = DocumentReviewDecisionDraft {
            action: "approve".to_string(),
            reason: String::new(),
        };
        assert!(document_review_decision_errors(&approve).is_empty());
        assert_eq!(
            document_review_decision_route("doc-123"),
            "/api/documents/doc-123/review"
        );
        assert_eq!(
            document_review_decision_payload(&approve),
            serde_json::json!({
                "action": "approve",
                "reason": null
            })
        );

        let reject = DocumentReviewDecisionDraft {
            action: "reject".to_string(),
            reason: String::new(),
        };
        assert_eq!(
            document_review_decision_errors(&reject),
            vec!["Reason required"]
        );

        let correction = DocumentReviewDecisionDraft {
            action: "request_correction".to_string(),
            reason: "Missing signature".to_string(),
        };
        assert!(document_review_decision_errors(&correction).is_empty());
        assert_eq!(
            document_review_decision_payload(&correction),
            serde_json::json!({
                "action": "request_correction",
                "reason": "Missing signature"
            })
        );

        let duplicate = DocumentReviewDecisionDraft {
            action: "mark_duplicate".to_string(),
            reason: String::new(),
        };
        assert!(document_review_decision_errors(&duplicate).is_empty());
    }

    #[test]
    fn document_link_routes_and_payload_support_allowed_workflow_targets() {
        assert_eq!(
            document_link_route("doc-123"),
            "/api/documents/doc-123/links"
        );
        assert_eq!(
            document_unlink_route("doc-123", "link-456"),
            "/api/documents/doc-123/links/link-456"
        );

        let draft = DocumentLinkDraft {
            linked_record_type: "tracking".to_string(),
            linked_record_id: " event-123 ".to_string(),
            reason: " POD belongs to tracking stop ".to_string(),
        };
        assert!(document_link_draft_errors(&draft).is_empty());
        assert_eq!(
            document_link_payload(&draft),
            DocumentLinkPayload {
                linked_record_type: "tracking_event".to_string(),
                linked_record_id: Some("event-123".to_string()),
                reason: Some("POD belongs to tracking stop".to_string()),
            }
        );
        assert_eq!(
            normalize_document_link_record_type("ltl order"),
            Some("ltl_order")
        );
        assert_eq!(
            normalize_document_link_record_type("edi tender"),
            Some("edi_tender")
        );
        assert_eq!(
            normalize_document_link_record_type("shipper"),
            Some("shipper")
        );

        let invalid = DocumentLinkDraft {
            linked_record_type: "vendor".to_string(),
            linked_record_id: String::new(),
            reason: String::new(),
        };
        assert_eq!(
            document_link_draft_errors(&invalid),
            vec!["Invalid link type", "Record ID required"]
        );
    }

    #[test]
    fn document_version_routes_and_payload_require_file_reason_and_safe_metadata() {
        assert_eq!(
            document_versions_route("doc-123"),
            "/api/documents/doc-123/versions"
        );
        assert_eq!(
            document_version_route("doc-123", "version-2"),
            "/api/documents/doc-123/versions/version-2"
        );

        let draft = DocumentVersionDraft {
            document_type: "proof of delivery".to_string(),
            file_name: " corrected-pod.pdf ".to_string(),
            content_type: "application/pdf".to_string(),
            file_size_bytes: "2048".to_string(),
            reason: " Corrected signed copy ".to_string(),
            source: "email".to_string(),
        };
        assert!(document_version_draft_errors(&draft).is_empty());
        assert_eq!(
            document_version_payload(&draft),
            DocumentVersionPayload {
                document_type: Some("pod".to_string()),
                file_name: "corrected-pod.pdf".to_string(),
                content_type: "application/pdf".to_string(),
                file_size_bytes: Some(2048),
                reason: "Corrected signed copy".to_string(),
                source: "email".to_string(),
            }
        );

        let invalid = DocumentVersionDraft {
            document_type: "wire instructions".to_string(),
            file_name: String::new(),
            content_type: "application/x-msdownload".to_string(),
            file_size_bytes: String::new(),
            reason: String::new(),
            source: "wire".to_string(),
        };
        assert_eq!(
            document_version_draft_errors(&invalid),
            vec![
                "Invalid document type",
                "File required",
                "Unsupported file type",
                "File size required",
                "Reason required"
            ]
        );
        assert_eq!(
            document_source_label("existing_document"),
            "Existing document"
        );
    }

    #[test]
    fn document_preview_route_and_status_support_pdf_image_and_unavailable_states() {
        assert_eq!(
            document_preview_route("doc-123"),
            "/api/documents/doc-123/preview"
        );

        let pdf = DocumentPreviewResponse {
            document_id: "doc-123".to_string(),
            file_name: "pod.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            preview_kind: "pdf".to_string(),
            available: true,
            unavailable_reason: None,
            redaction: DocumentRedactionSummary {
                required: false,
                policy: "standard".to_string(),
                fields_redacted: Vec::new(),
            },
        };
        assert_eq!(document_preview_status(Some(&pdf)), "PDF preview");

        let image = DocumentPreviewResponse {
            preview_kind: "image".to_string(),
            content_type: "image/png".to_string(),
            ..pdf.clone()
        };
        assert_eq!(document_preview_status(Some(&image)), "Image preview");

        let scan_pending = DocumentPreviewResponse {
            available: false,
            unavailable_reason: Some("scan_not_clean".to_string()),
            ..pdf.clone()
        };
        assert_eq!(
            document_preview_status(Some(&scan_pending)),
            "Preview unavailable until scan clean"
        );

        let unsupported = DocumentPreviewResponse {
            available: false,
            preview_kind: "unsupported".to_string(),
            unavailable_reason: Some("unsupported_preview_type".to_string()),
            ..pdf
        };
        assert_eq!(
            document_preview_status(Some(&unsupported)),
            "Preview unavailable for this file type"
        );
        assert_eq!(
            document_redaction_policy_label("restricted_tax_document"),
            "tax policy"
        );
        assert_eq!(
            document_redaction_policy_label("payment_details_redacted"),
            "payment policy"
        );
    }

    #[test]
    fn document_download_route_and_status_block_unsafe_downloads() {
        assert_eq!(
            document_download_route("doc-123"),
            "/api/documents/doc-123/download"
        );
        assert_eq!(document_download_button_label(Some("ready")), "Download");
        assert_eq!(
            document_download_button_label(Some("scan_not_clean")),
            "Download blocked: scan pending"
        );
        assert_eq!(
            document_download_button_label(Some("retention_blocked")),
            "Download blocked: retention"
        );
        assert_eq!(
            document_download_button_label(Some("legal_hold")),
            "Download blocked: legal hold"
        );
        assert_eq!(document_download_button_label(None), "Download unavailable");
    }

    #[test]
    fn document_library_rows_are_compact_and_readable() {
        let record = DocumentLibraryRecord {
            id: "doc-1".to_string(),
            document_type: "rate_confirmation".to_string(),
            load_id: Some("load-1".to_string()),
            load_number: Some("SBR-1001".to_string()),
            customer: Some("Acme Foods".to_string()),
            carrier: Some("Blue Line".to_string()),
            status: "needs_review".to_string(),
            owner: None,
            uploaded_by: "ops@saber.example".to_string(),
            upload_time: "2026-05-23T01:00:00Z".to_string(),
            source: "email".to_string(),
            external_source_id: Some("message-123".to_string()),
            received_at: "2026-05-23T00:45:00Z".to_string(),
            virus_scan_status: "pending".to_string(),
            review_state: "pending".to_string(),
            health_state: "scan_pending".to_string(),
        };

        let row = document_library_table_row(&record);

        assert_eq!(row.document, "Rate confirmation - doc-1");
        assert_eq!(row.document_type, "Rate confirmation");
        assert_eq!(row.related_record, "Load SBR-1001");
        assert_eq!(row.customer_carrier, "Acme Foods / Blue Line");
        assert_eq!(row.load, "SBR-1001");
        assert_eq!(row.customer, "Acme Foods");
        assert_eq!(row.carrier, "Blue Line");
        assert_eq!(row.status, "Needs review");
        assert_eq!(row.status_summary, "Needs review - Scan pending - Pending");
        assert_eq!(row.owner, "Unassigned");
        assert_eq!(row.uploaded_by, "ops@saber.example");
        assert_eq!(row.upload_time, "2026-05-23 01:00:00");
        assert_eq!(row.uploaded, "2026-05-23 01:00:00 - ops@saber.example");
        assert_eq!(row.source, "Email");
        assert_eq!(row.source_summary, "Email - message-123");
        assert_eq!(row.external_source, "message-123");
        assert_eq!(row.scan_status, "Scan pending");
        assert_eq!(row.external_action_state, "Blocked until scan clean");
        assert_eq!(row.review_state, "Pending");
        assert_eq!(row.health_state, "Scan pending");
        assert_eq!(row.next_action, "Review");
    }

    #[test]
    fn document_scan_state_labels_block_external_actions_until_clean() {
        assert_eq!(document_scan_label("clean"), "Scan clean");
        assert_eq!(document_scan_label("pending"), "Scan pending");
        assert_eq!(document_scan_label("failed"), "Scan failed");
        assert_eq!(document_scan_label("infected"), "Scan failed");
        assert_eq!(document_scan_label("unknown"), "Scan pending");
        assert_eq!(document_health_state_label("ready"), "Ready");
        assert_eq!(document_health_state_label("missing_data"), "Missing data");
        assert_eq!(document_health_state_label("scan_failed"), "Scan failed");
        assert_eq!(document_health_state_label("legal-hold"), "Legal hold");
        assert_eq!(document_health_state_label("deleted"), "Deleted");

        assert_eq!(document_external_action_state("clean"), "Available");
        assert_eq!(
            document_external_action_state("pending"),
            "Blocked until scan clean"
        );
        assert_eq!(
            document_external_action_state("failed"),
            "Blocked until scan clean"
        );
    }

    #[test]
    fn document_upload_draft_requires_type_link_and_file() {
        let mut draft = DocumentUploadDraft {
            document_type: "pod".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: "load-1".to_string(),
            file_name: "pod.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            file_size_bytes: "1024".to_string(),
            file_hash: String::new(),
            source: "upload".to_string(),
            external_source_id: String::new(),
            received_at: String::new(),
        };
        assert!(document_upload_draft_errors(&draft).is_empty());

        draft.document_type.clear();
        assert_eq!(
            document_upload_draft_errors(&draft),
            vec!["Document type required"]
        );

        draft.document_type = "pod".to_string();
        draft.linked_record_id.clear();
        assert_eq!(
            document_upload_draft_errors(&draft),
            vec!["Linked record required"]
        );

        draft.linked_record_id = "load-1".to_string();
        draft.file_name.clear();
        assert_eq!(document_upload_draft_errors(&draft), vec!["File required"]);
    }

    #[test]
    fn document_upload_draft_blocks_unsupported_files_before_upload() {
        let mut draft = DocumentUploadDraft {
            document_type: "pod".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: "load-1".to_string(),
            file_name: "pod.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            file_size_bytes: "1024".to_string(),
            file_hash: String::new(),
            source: "upload".to_string(),
            external_source_id: String::new(),
            received_at: String::new(),
        };
        assert!(document_upload_draft_errors(&draft).is_empty());

        draft.content_type = "application/x-msdownload".to_string();
        assert_eq!(
            document_upload_draft_errors(&draft),
            vec!["Unsupported file type"]
        );

        draft.content_type = "application/pdf".to_string();
        draft.file_size_bytes = "52428801".to_string();
        assert_eq!(document_upload_draft_errors(&draft), vec!["File too large"]);

        draft.file_size_bytes.clear();
        assert_eq!(
            document_upload_draft_errors(&draft),
            vec!["File size required"]
        );

        draft.file_size_bytes = "1024".to_string();
        draft.file_hash = "not a hash!".to_string();
        assert_eq!(
            document_upload_draft_errors(&draft),
            vec!["Invalid file hash"]
        );

        draft.file_hash.clear();
        draft.external_source_id = "bad source id!".to_string();
        draft.received_at = "05/23/2026".to_string();
        assert_eq!(
            document_upload_draft_errors(&draft),
            vec!["Invalid external source ID", "Invalid received timestamp"]
        );
    }

    #[test]
    fn document_duplicate_routes_hash_and_warning_are_stable_before_upload() {
        assert_eq!(
            document_duplicate_validate_route(),
            "/api/documents/duplicates/validate"
        );
        assert_eq!(
            document_duplicate_mark_route("doc-123"),
            "/api/documents/doc-123/duplicates/mark"
        );
        assert_eq!(
            optional_document_file_hash(" ABCDEF1234567890ABCDEF1234567890 "),
            Some("abcdef1234567890abcdef1234567890".to_string())
        );
        assert_eq!(optional_document_file_hash("not a hash!"), None);

        let response = DocumentDuplicateValidationResponse {
            duplicate_state: "possible_duplicate".to_string(),
            candidates: vec![DocumentDuplicateCandidate {
                id: "doc-1".to_string(),
                file_name: "pod.pdf".to_string(),
                document_type: "pod".to_string(),
                status: "uploaded".to_string(),
                entity_type: "load".to_string(),
                entity_id: Some("load-1".to_string()),
                created_at: "2026-05-23T01:00:00Z".to_string(),
                match_reasons: vec![
                    "file_hash".to_string(),
                    "load_document_type_file_name".to_string(),
                ],
            }],
        };
        assert_eq!(
            document_duplicate_warning(&response),
            "Possible duplicate: pod.pdf (file_hash, load_document_type_file_name)"
        );
    }

    #[test]
    fn document_text_extraction_routes_and_payload_require_status_specific_fields() {
        assert_eq!(
            document_text_route("doc-123"),
            "/api/documents/doc-123/text"
        );
        assert_eq!(
            document_text_extract_route("doc-123"),
            "/api/documents/doc-123/text/extract"
        );

        let draft = DocumentTextExtractionDraft {
            extracted_text: " POD signed by Jane ".to_string(),
            extraction_status: "extracted".to_string(),
            failure_reason: String::new(),
            extraction_source: "api".to_string(),
        };
        assert!(document_text_extraction_draft_errors(&draft).is_empty());
        assert_eq!(
            document_text_extraction_payload(&draft),
            DocumentTextExtractionPayload {
                extraction_status: "completed".to_string(),
                extracted_text: Some("POD signed by Jane".to_string()),
                failure_reason: None,
                extraction_source: "api".to_string(),
            }
        );

        let missing_text = DocumentTextExtractionDraft {
            extracted_text: String::new(),
            extraction_status: "completed".to_string(),
            failure_reason: String::new(),
            extraction_source: "ocr".to_string(),
        };
        assert_eq!(
            document_text_extraction_draft_errors(&missing_text),
            vec!["Extracted text required"]
        );

        let failed = DocumentTextExtractionDraft {
            extraction_status: "failed".to_string(),
            ..missing_text
        };
        assert_eq!(
            document_text_extraction_draft_errors(&failed),
            vec!["Failure reason required"]
        );
    }

    #[test]
    fn document_expiration_route_payload_and_labels_track_task_state() {
        assert_eq!(
            document_expiration_route("doc-123"),
            "/api/documents/doc-123/expiration"
        );

        let draft = DocumentExpirationDraft {
            expiration_date: "2026-06-15".to_string(),
            alert_days_before: "30".to_string(),
            task_required: true,
            failure_reason: String::new(),
        };
        assert!(document_expiration_draft_errors(&draft).is_empty());
        assert_eq!(
            document_expiration_payload(&draft),
            DocumentExpirationPayload {
                expiration_date: Some("2026-06-15".to_string()),
                alert_days_before: Some(30),
                task_required: true,
                failure_reason: None,
            }
        );
        assert_eq!(document_expiration_status_label("expired"), "Expired");
        assert_eq!(
            document_expiration_status_label("expiring"),
            "Expiring soon"
        );
        assert!(document_iso_date_is_valid("2026-06-15"));
        assert!(!document_iso_date_is_valid("06/15/2026"));

        let missing = DocumentExpirationDraft {
            expiration_date: String::new(),
            alert_days_before: "400".to_string(),
            task_required: false,
            failure_reason: String::new(),
        };
        assert_eq!(
            document_expiration_draft_errors(&missing),
            vec!["Invalid alert days", "Reason required"]
        );
    }

    #[test]
    fn document_retention_route_payload_and_labels_block_purge_until_clear() {
        assert_eq!(
            document_retention_route("doc-123"),
            "/api/documents/doc-123/retention"
        );

        let draft = DocumentRetentionDraft {
            retention_class: "tax".to_string(),
            retention_until: "2030-01-01".to_string(),
            legal_hold: true,
            policy_reason: "Legal review".to_string(),
        };
        assert!(document_retention_draft_errors(&draft).is_empty());
        assert_eq!(
            document_retention_payload(&draft),
            DocumentRetentionPayload {
                retention_class: Some("tax".to_string()),
                retention_until: Some("2030-01-01".to_string()),
                legal_hold: true,
                policy_reason: Some("Legal review".to_string()),
            }
        );
        assert_eq!(
            normalize_document_retention_class("billing"),
            Some("financial")
        );

        let retention = DocumentRetentionRecord {
            document_id: "doc-123".to_string(),
            retention_class: "tax".to_string(),
            retention_until: "2030-01-01".to_string(),
            legal_hold: true,
            purge_allowed: false,
            purge_block_reason: Some("legal_hold".to_string()),
            policy_reason: Some("Legal review".to_string()),
            updated_by_email: "retention@saber.example".to_string(),
            updated_at: "2026-05-30T13:00:00Z".to_string(),
        };
        assert_eq!(document_retention_state_label(&retention), "Legal hold");

        let invalid = DocumentRetentionDraft {
            retention_class: "mystery".to_string(),
            retention_until: "01/01/2030".to_string(),
            legal_hold: true,
            policy_reason: String::new(),
        };
        assert_eq!(
            document_retention_draft_errors(&invalid),
            vec![
                "Invalid retention class",
                "Invalid retention date",
                "Hold reason required"
            ]
        );
    }

    #[test]
    fn document_legal_hold_route_payload_and_labels_require_reasons() {
        assert_eq!(
            document_legal_hold_route("doc-123"),
            "/api/documents/doc-123/legal-hold"
        );

        let draft = DocumentLegalHoldDraft {
            legal_hold: true,
            hold_type: "litigation".to_string(),
            reason: "Claim review".to_string(),
            release_reason: String::new(),
        };
        assert!(document_legal_hold_draft_errors(&draft).is_empty());
        assert_eq!(
            document_legal_hold_payload(&draft),
            DocumentLegalHoldPayload {
                legal_hold: true,
                reason: Some("Claim review".to_string()),
                release_reason: None,
                hold_type: Some("legal".to_string()),
            }
        );
        assert_eq!(
            normalize_document_legal_hold_type("customer dispute"),
            Some("customer_dispute")
        );

        let active = DocumentLegalHoldRecord {
            document_id: "doc-123".to_string(),
            legal_hold: true,
            reason: Some("Claim review".to_string()),
            release_reason: None,
            hold_type: "legal".to_string(),
            updated_by_email: "legal@saber.example".to_string(),
            updated_at: "2026-05-30T13:00:00Z".to_string(),
        };
        assert_eq!(
            document_legal_hold_state_label(&active),
            "Legal hold active"
        );

        let invalid = DocumentLegalHoldDraft {
            legal_hold: false,
            hold_type: "mystery".to_string(),
            reason: String::new(),
            release_reason: String::new(),
        };
        assert_eq!(
            document_legal_hold_draft_errors(&invalid),
            vec!["Invalid hold type", "Release reason required"]
        );
    }

    #[test]
    fn document_lifecycle_route_payload_and_validation_require_reason() {
        assert_eq!(
            document_lifecycle_route("doc-123", "archive"),
            "/api/documents/doc-123/archive"
        );
        assert_eq!(
            document_lifecycle_route("doc-123", "remove"),
            "/api/documents/doc-123/delete"
        );
        assert_eq!(
            document_lifecycle_route("doc-123", "restore"),
            "/api/documents/doc-123/restore"
        );

        let draft = DocumentLifecycleDraft {
            action: "archive".to_string(),
            reason: " Billing complete ".to_string(),
        };
        assert!(document_lifecycle_draft_errors(&draft).is_empty());
        assert_eq!(
            document_lifecycle_payload(&draft),
            DocumentLifecyclePayload {
                reason: "Billing complete".to_string(),
            }
        );
        assert_eq!(document_lifecycle_action_label("delete"), "Delete");

        let invalid = DocumentLifecycleDraft {
            action: "mystery".to_string(),
            reason: String::new(),
        };
        assert_eq!(
            document_lifecycle_draft_errors(&invalid),
            vec!["Invalid lifecycle action", "Reason required"]
        );
    }

    #[test]
    fn document_classification_labels_and_blocks_unknown_upload_types() {
        assert_eq!(document_type_label("bol"), "BOL");
        assert_eq!(document_type_label("pod"), "POD");
        assert_eq!(document_type_label("w_9"), "W-9");
        assert_eq!(
            document_type_label("rate_confirmation"),
            "Rate confirmation"
        );
        assert_eq!(document_type_label("authority"), "Authority");
        assert_eq!(document_type_label("photo_evidence"), "Photo evidence");
        assert_eq!(document_type_label("invoice_packet"), "Invoice packet");
        assert_eq!(
            normalize_document_classification("claim evidence"),
            Some("claim_document")
        );
        assert_eq!(
            normalize_document_classification("customer-required document"),
            Some("customer_required_document")
        );
        assert_eq!(
            normalize_document_classification("custom document"),
            Some("custom")
        );
        assert_eq!(normalize_document_classification("wire instructions"), None);

        let mut draft = DocumentUploadDraft {
            document_type: "BOL".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: "load-1".to_string(),
            file_name: "bol.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            file_size_bytes: "1024".to_string(),
            file_hash: String::new(),
            source: "upload".to_string(),
            external_source_id: String::new(),
            received_at: String::new(),
        };
        assert!(document_upload_draft_errors(&draft).is_empty());

        draft.document_type = "wire instructions".to_string();
        assert_eq!(
            document_upload_draft_errors(&draft),
            vec!["Invalid document type"]
        );
    }

    #[test]
    fn document_upload_progress_preserves_failure_state() {
        let idle = DocumentUploadProgress::default();
        assert_eq!(document_upload_progress_label(&idle), "Ready");

        let uploading = DocumentUploadProgress {
            percent: 42,
            state: DocumentUploadProgressState::Uploading,
            error: None,
        };
        assert_eq!(document_upload_progress_label(&uploading), "Uploading 42%");

        let failed = DocumentUploadProgress {
            percent: 42,
            state: DocumentUploadProgressState::Failed,
            error: Some("document_upload_failed".to_string()),
        };
        assert_eq!(
            document_upload_progress_label(&failed),
            "document_upload_failed"
        );
    }

    #[test]
    fn documents_visual_accessibility_and_smoke_contract_assets_are_wired() {
        let source = include_str!("documents.rs");
        let styles = include_str!("../../styles.css").to_ascii_lowercase();
        let visual =
            include_str!("../../../docs/documents-visual-contract.md").to_ascii_lowercase();
        let accessibility =
            include_str!("../../../docs/documents-accessibility-pass.md").to_ascii_lowercase();
        let smoke =
            include_str!("../../../docs/documents-post-deploy-smoke.md").to_ascii_lowercase();
        let acceptance =
            include_str!("../../../docs/documents-final-production-acceptance-gate.md")
                .to_ascii_lowercase();
        let package_json = include_str!("../../../package.json").to_ascii_lowercase();

        for selector in [
            ".documents-page",
            ".documents-library-layout",
            ".documents-library-table",
            ".document-upload-panel",
            ".document-review-panel",
            ".document-preview-panel",
            ".document-preview-frame",
            ".document-download-panel",
            ".document-retention-panel",
            ".document-legal-hold-panel",
            ".documents-workspace-header",
            ".documents-workspace-switcher",
            ".documents-operational-worklist",
            ".documents-focused-upload-panel",
            ".documents-empty-state",
            ".documents-empty-state-types",
            ".documents-empty-state-actions",
            ".documents-compact-tabs",
            ".documents-more-filters",
            ".documents-upload-support-details",
        ] {
            assert!(
                styles.contains(selector),
                "documents stylesheet missing selector {selector}"
            );
            assert!(
                visual.contains(selector),
                "documents visual contract missing selector {selector}"
            );
        }
        assert!(source.contains("Documents Workspace"));
        assert!(source.contains("documents-workspace-header"));
        assert!(source.contains("documents-workspace-switcher"));
        assert!(source.contains("href=\"/document-templates\""));
        assert!(source.contains("documents-operational-worklist"));
        assert!(source.contains("queue-tabs documents-compact-tabs"));
        assert!(source.contains("Operational Document Worklist"));
        assert!(source.contains("documents-focused-upload-panel document-upload-panel"));
        assert!(source.contains("documents-focused-upload-title"));
        assert!(source.contains("documents-upload-support-details"));
        let documents_table = source
            .split("class=\"documents-library-table\"")
            .nth(1)
            .unwrap()
            .split("</table>")
            .next()
            .unwrap();
        let table_head = documents_table
            .split("<thead>")
            .nth(1)
            .unwrap()
            .split("</thead>")
            .next()
            .unwrap();
        let mut document_column_position = 0;
        for column in [
            ">\"Document\"<",
            "document_sort_link(\"Type\"",
            ">\"Related Record\"<",
            ">\"Customer / Carrier\"<",
            "document_sort_link(\"Status\"",
            "document_sort_link(\"Source\"",
            "document_sort_link(\"Uploaded\"",
            ">\"Next Action\"<",
        ] {
            let next_position = table_head[document_column_position..].find(column).unwrap();
            document_column_position += next_position + column.len();
        }
        for removed_column in [
            ">\"Load\"<",
            ">\"Customer\"<",
            ">\"Carrier\"<",
            "document_sort_link(\"Owner\"",
            ">\"Uploaded by\"<",
            ">\"External ID\"<",
            ">\"Scan\"<",
            ">\"External\"<",
            ">\"Review\"<",
            ">\"Health\"<",
            ">\"Inspect\"<",
        ] {
            assert!(
                !table_head.contains(removed_column),
                "documents table still exposes old bulk column {removed_column}"
            );
        }
        assert!(documents_table.contains("colspan=\"8\""));
        assert!(documents_table.contains("{row.document}"));
        assert!(documents_table.contains("{row.related_record}"));
        assert!(documents_table.contains("{row.customer_carrier}"));
        assert!(documents_table.contains("{row.status_summary}"));
        assert!(documents_table.contains("{row.source_summary}"));
        assert!(documents_table.contains("{row.uploaded}"));
        assert!(documents_table.contains("{row.next_action}"));
        let documents_empty_state = documents_table
            .split("class=\"empty-row documents-empty-row\"")
            .nth(1)
            .unwrap()
            .split("</td>")
            .next()
            .unwrap();
        for empty_marker in [
            "No documents yet",
            "PODs",
            "rate confirmations",
            "BOLs",
            "invoices",
            "supporting files",
            "documents-empty-state-types",
            "documents-empty-state-actions",
            "aria-label=\"Document empty state actions\"",
            "href=\"#document-upload\"",
            ">\"Upload\"<",
            "href=\"/documents\"",
            ">\"Clear filters\"<",
        ] {
            assert!(
                documents_empty_state.contains(empty_marker),
                "documents empty state missing {empty_marker}"
            );
        }
        assert!(source.contains("id=\"document-upload\""));
        let document_tabs = source
            .split("aria-label=\"Document queues\"")
            .nth(1)
            .unwrap()
            .split("</nav>")
            .next()
            .unwrap();
        let mut tab_position = 0;
        for tab in [
            ">\"Library\"<",
            ">\"Review\"<",
            ">\"Checklist\"<",
            ">\"Sources\"<",
        ] {
            let next_position = document_tabs[tab_position..].find(tab).unwrap();
            tab_position += next_position + tab.len();
        }
        let document_filters = source
            .split("class=\"document-review-filters\"")
            .nth(1)
            .unwrap()
            .split("</section>")
            .next()
            .unwrap();
        let mut filter_position = 0;
        for filter in [
            "aria-label=\"Document search\"",
            "aria-label=\"Document type filter\"",
            "aria-label=\"Review status filter\"",
            "aria-label=\"Source filter\"",
            ">\"More filters\"<",
        ] {
            let next_position = document_filters[filter_position..].find(filter).unwrap();
            filter_position += next_position + filter.len();
        }
        let more_position = document_filters.find(">\"More filters\"<").unwrap();
        for advanced_filter in [
            "aria-label=\"Owner filter\"",
            "aria-label=\"Customer filter\"",
            "aria-label=\"Carrier filter\"",
            "aria-label=\"Upload date filter\"",
            "aria-label=\"Age filter\"",
        ] {
            assert!(document_filters.find(advanced_filter).unwrap() > more_position);
        }
        let focused_upload_panel = source
            .split("class=\"documents-focused-upload-panel document-upload-panel\"")
            .nth(1)
            .unwrap()
            .split("</section>")
            .next()
            .unwrap();
        let mut upload_position = 0;
        for upload_marker in [
            "Upload document",
            "aria-label=\"Attach target\"",
            "aria-label=\"Attach target ID\"",
            "aria-label=\"Document type\"",
            "aria-label=\"File\"",
            ">\"Upload\"<",
            "documents-upload-support-details",
        ] {
            let next_position = focused_upload_panel[upload_position..]
                .find(upload_marker)
                .unwrap();
            upload_position += next_position + upload_marker.len();
        }
        let upload_support_details = focused_upload_panel
            .split("class=\"documents-upload-support-details\"")
            .nth(1)
            .unwrap()
            .split("</details>")
            .next()
            .unwrap();
        for support_detail in [
            "aria-label=\"File type\"",
            "aria-label=\"File size\"",
            "aria-label=\"File hash\"",
            "aria-label=\"External source id\"",
            "aria-label=\"Received timestamp\"",
            "document-upload-progress",
        ] {
            assert!(upload_support_details.contains(support_detail));
        }
        assert!(
            source.find("class=\"document-review-filters\"").unwrap()
                < source
                    .find("class=\"table-wrap documents-table-wrap\"")
                    .unwrap()
        );
        assert!(
            source
                .find("class=\"table-wrap documents-table-wrap\"")
                .unwrap()
                < source
                    .find("class=\"documents-focused-upload-panel document-upload-panel\"")
                    .unwrap()
        );

        for term in [
            "keyboard-only workflow",
            "focus order",
            "focus traps",
            "accessible names",
            "semantic table labels",
            "screen-reader status messages",
            "disabled states",
            "no inaccessible actions",
        ] {
            assert!(
                accessibility.contains(term),
                "documents accessibility contract missing {term}"
            );
        }

        for term in [
            "documents_post_deploy_smoke_passed",
            "documents_post_deploy_smoke_blocked",
            "environment",
            "image tag",
            "tested user",
            "route coverage",
            "no blank screen",
        ] {
            assert!(
                smoke.contains(term),
                "documents smoke contract missing {term}"
            );
        }

        for term in [
            "route documentation",
            "permission tests",
            "storage evidence",
            "scan-state evidence",
            "generated documents",
            "package readiness",
            "export verification",
            "visual contract evidence",
            "accessibility evidence",
            "no demo data",
            "no raw api labels",
            "owner approval",
        ] {
            assert!(
                acceptance.contains(term),
                "documents final gate missing {term}"
            );
        }

        assert!(package_json.contains("test:documents:failure-matrix"));
        assert!(package_json.contains("test:documents:production-gates"));
    }

    #[test]
    fn documents_batch07_governance_and_type_gate_contract_assets_are_wired() {
        let governance =
            include_str!("../../../docs/documents-extended-governance.md").to_ascii_lowercase();
        let packet =
            include_str!("../../../docs/documents-packet-url-data-quality.md").to_ascii_lowercase();
        let type_gate = include_str!("../../../docs/documents-document-type-acceptance-gates.md")
            .to_ascii_lowercase();
        let routes = include_str!("../../../apiroutes.md").to_ascii_lowercase();
        let package_json = include_str!("../../../package.json").to_ascii_lowercase();

        assert_eq!(
            document_preview_route("doc-123"),
            "/api/documents/doc-123/preview"
        );
        assert_eq!(
            document_download_route("doc-123"),
            "/api/documents/doc-123/download"
        );
        assert_eq!(
            document_expiration_route("doc-123"),
            "/api/documents/doc-123/expiration"
        );
        assert_eq!(
            document_retention_route("doc-123"),
            "/api/documents/doc-123/retention"
        );
        assert_eq!(
            document_legal_hold_route("doc-123"),
            "/api/documents/doc-123/legal-hold"
        );
        assert_eq!(
            document_duplicate_validate_route(),
            "/api/documents/duplicates/validate"
        );

        for required in [
            "template governance",
            "stale-source detection",
            "correction approval",
            "chain of custody",
            "visibility preview",
            "malware quarantine",
            "duplicate resolution",
            "expiration renewal",
            "source_data_snapshot",
            "source_snapshot_redacted",
            "manager_review_required",
            "recipient scope",
            "keep_separate",
            "renewal_owner",
        ] {
            assert!(
                governance.contains(required),
                "documents extended governance doc missing {required}"
            );
        }

        for required in [
            "packet pdf assembly rules",
            "signed url",
            "session_scoped_15m",
            "data quality dashboard",
            "billing packet",
            "claims packet",
            "compliance packet",
            "customer packet",
            "carrier packet",
            "load packet",
            "ltl packet",
            "missing_source",
            "low_ocr_confidence",
            "signed_url_policy_drift",
        ] {
            assert!(
                packet.contains(required),
                "documents packet/url/data-quality doc missing {required}"
            );
        }

        for required in [
            "bol",
            "pod",
            "rate_confirmation",
            "invoice_packet",
            "claim_packet",
            "compliance_packet",
            "carrier_packet",
            "customer_packet",
            "ltl_packet",
            "route documentation",
            "generation or upload evidence",
            "package inclusion evidence",
            "permission evidence",
            "route documentation mismatch",
            "unresolved blocker state",
        ] {
            assert!(
                type_gate.contains(required),
                "documents document-type gate doc missing {required}"
            );
        }

        for required in [
            "docs/documents-extended-governance.md",
            "docs/documents-packet-url-data-quality.md",
            "docs/documents-document-type-acceptance-gates.md",
            "scripts/documents-extended-governance-check.ps1",
            "scripts/documents-type-gates-check.ps1",
            "test:documents:extended-governance",
            "test:documents:type-gates",
        ] {
            assert!(
                routes.contains(required),
                "apiroutes missing documents batch 07 frontend contract {required}"
            );
            assert!(
                package_json.contains(required) || routes.contains(required),
                "documents batch 07 frontend contract missing package or route reference {required}"
            );
        }

        assert!(package_json.contains("test:documents:extended-governance"));
        assert!(package_json.contains("test:documents:type-gates"));
    }
}
