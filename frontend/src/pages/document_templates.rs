use gloo_net::http::Request;
use leptos::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

const TABS: &[&str] = &[
    "Templates",
    "Rate Confirmations",
    "Invoices",
    "BOL",
    "Email",
];
const DOCUMENT_TEMPLATE_LIBRARY_COLUMNS: [&str; 8] = [
    "Template",
    "Category",
    "Status",
    "Version",
    "Owner",
    "Usage",
    "Updated",
    "Next Action",
];
const SORTABLE_DOCUMENT_TEMPLATE_COLUMNS: [(&str, TemplateSort); 5] = [
    ("Category", TemplateSort::DocumentTypeAsc),
    ("Status", TemplateSort::StatusAsc),
    ("Owner", TemplateSort::OwnerAsc),
    ("Updated", TemplateSort::UpdatedDesc),
    ("Usage", TemplateSort::UsageDesc),
];
const INSPECTOR: &[&str] = &[
    "Template",
    "Type",
    "Ownership",
    "Fields",
    "Version",
    "Audit",
];
const DOCUMENT_TEMPLATE_CATEGORIES: [(&str, &str); 11] = [
    ("bol", "BOL"),
    ("rate_confirmation", "Rate Confirmation"),
    ("invoice", "Invoice"),
    ("pod_request", "POD Request"),
    ("carrier_packet", "Carrier Packet"),
    ("customer_quote", "Customer Quote"),
    ("load_tender", "Load Tender"),
    ("accessorial_notice", "Accessorial Notice"),
    ("detention_notice", "Detention Notice"),
    ("claims_notice", "Claims Notice"),
    ("custom", "Custom"),
];
const DOCUMENT_TEMPLATE_EDITOR_CONTROLS: [&str; 7] = [
    "Body",
    "Header",
    "Footer",
    "Logo",
    "Signatures",
    "Page",
    "Terms",
];
const DOCUMENT_TEMPLATE_PREVIEW_RECIPIENT_MODES: [(&str, &str); 6] = [
    ("internal", "Internal"),
    ("customer", "Customer"),
    ("carrier", "Carrier"),
    ("driver", "Driver"),
    ("accounting", "Accounting"),
    ("compliance", "Compliance"),
];
const DOCUMENT_TEMPLATE_MERGE_FIELDS: [(&str, &str, &str); 30] = [
    ("Load", "load.number", "Load Number"),
    ("Load", "load.status", "Load Status"),
    ("Load", "load.mode", "Mode"),
    ("Stop", "stop.pickup_city", "Pickup City"),
    ("Stop", "stop.delivery_city", "Delivery City"),
    ("Stop", "stop.appointment_time", "Appointment Time"),
    ("Customer", "customer.name", "Customer Name"),
    ("Customer", "customer.reference", "Customer Reference"),
    ("Customer", "customer.contact_email", "Customer Email"),
    ("Carrier", "carrier.name", "Carrier Name"),
    ("Carrier", "carrier.mc_number", "Carrier MC Number"),
    ("Carrier", "carrier.contact_email", "Carrier Email"),
    ("Driver", "driver.name", "Driver Name"),
    ("Driver", "driver.phone", "Driver Phone"),
    ("Driver", "driver.license_number", "Driver License"),
    ("Equipment", "equipment.type", "Equipment Type"),
    ("Equipment", "equipment.trailer_number", "Trailer Number"),
    (
        "Equipment",
        "equipment.temperature_range",
        "Temperature Range",
    ),
    ("Pricing", "pricing.linehaul", "Linehaul"),
    ("Pricing", "pricing.fuel_surcharge", "Fuel Surcharge"),
    ("Pricing", "pricing.total_rate", "Total Rate"),
    (
        "Accessorial",
        "accessorial.description",
        "Accessorial Description",
    ),
    ("Accessorial", "accessorial.amount", "Accessorial Amount"),
    ("Accessorial", "accessorial.total", "Accessorial Total"),
    ("Document", "document.name", "Document Name"),
    ("Document", "document.type", "Document Type"),
    ("Document", "document.generated_at", "Generated At"),
    ("Company", "company.legal_name", "Company Legal Name"),
    ("Company", "company.mc_number", "Company MC Number"),
    ("Company", "company.remittance_email", "Remittance Email"),
];
const DOCUMENT_TEMPLATE_PERMISSIONS: [(&str, &str); 15] = [
    ("view", "document_templates.view"),
    ("create", "document_templates.create"),
    ("edit", "document_templates.edit"),
    ("approve", "document_templates.approve"),
    ("publish", "document_templates.publish"),
    ("disable", "document_templates.disable"),
    ("archive", "document_templates.archive"),
    ("use", "document_templates.use"),
    ("test_render", "document_templates.test_render"),
    ("import", "document_templates.import"),
    ("export", "document_templates.export"),
    ("rollback", "document_templates.rollback"),
    ("analytics", "document_templates.analytics"),
    ("generate", "document_templates.generate"),
    ("admin", "document_templates.admin"),
];

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplateListResponse {
    templates: Vec<DocumentTemplateRecord>,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplateRecord {
    id: String,
    template_name: String,
    category: String,
    #[allow(dead_code)]
    document_type: String,
    status: String,
    #[serde(default)]
    health_status: Option<String>,
    version: String,
    owner: Option<String>,
    backup_owner: Option<String>,
    reviewer: Option<String>,
    approver: Option<String>,
    updated_at: String,
    usage_count: u32,
    #[serde(default)]
    assignment_health: Option<DocumentTemplateAssignmentHealth>,
}

struct DocumentTemplateRow {
    template_name: String,
    category: String,
    status: String,
    health_status: String,
    version: String,
    owner: String,
    ownership_summary: String,
    updated_at: String,
    usage_count: String,
    assignment_health: String,
    next_action: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct DocumentTemplateAssignmentHealth {
    broken: bool,
    reason: Option<String>,
    route: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplateSessionResponse {
    user: Option<DocumentTemplateSessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplateSessionUser {
    permissions: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentTemplateInspectorSection {
    label: String,
    value: String,
    route: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentTemplateInspectorAction {
    label: String,
    action: &'static str,
    route: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentTemplateInspectorState {
    title: String,
    empty_message: Option<String>,
    empty_guidance: Vec<&'static str>,
    sections: Vec<DocumentTemplateInspectorSection>,
    actions: Vec<DocumentTemplateInspectorAction>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentTemplateBulkActionOption {
    label: &'static str,
    action: &'static str,
    required_action: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct DocumentTemplateBulkTemplateInput {
    template_id: String,
    template_name: String,
    status: String,
    template_type: String,
    owner: Option<String>,
    approval_status: Option<String>,
    usage_count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct DocumentTemplateBulkActionRequest {
    action: String,
    templates: Vec<DocumentTemplateBulkTemplateInput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    owner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateBulkActionResult {
    template_id: String,
    template_name: String,
    status: String,
    operation: String,
    error: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateBulkActionSummary {
    total: usize,
    succeeded: usize,
    failed: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateBulkActionResponse {
    action: String,
    summary: DocumentTemplateBulkActionSummary,
    results: Vec<DocumentTemplateBulkActionResult>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateValidationDashboardIssue {
    kind: String,
    message: String,
    route: String,
    blocks_publish: bool,
    blocks_generation: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateApprovalSlaState {
    approval_age_minutes: Option<u64>,
    assigned_approver: Option<String>,
    sla_minutes: Option<u64>,
    sla_breached: bool,
    alert_required: bool,
    task_owner: Option<String>,
    message: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateValidationDashboardCard {
    template_id: String,
    template_name: String,
    status: String,
    health_status: Option<DocumentTemplateHealthStatus>,
    #[serde(default)]
    approval_sla: Option<DocumentTemplateApprovalSlaState>,
    publish_blocked: bool,
    generation_blocked: bool,
    issues: Vec<DocumentTemplateValidationDashboardIssue>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct DocumentTemplateValidationDashboardSummary {
    total_templates: usize,
    blocked_templates: usize,
    publish_blocked: usize,
    generation_blocked: usize,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct DocumentTemplateValidationDashboardResponse {
    summary: DocumentTemplateValidationDashboardSummary,
    templates: Vec<DocumentTemplateValidationDashboardCard>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentTemplateValidationDashboardViewCard {
    title: String,
    badge: String,
    health_status: String,
    issue_links: Vec<(String, String)>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateHealthStatus {
    code: String,
    label: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct DocumentTemplateEditorDraft {
    template_type: String,
    template_body: String,
    expires_at: String,
    header: String,
    footer: String,
    logo_url: String,
    signature_blocks: String,
    legal_sections: Vec<DocumentTemplateEditorLegalSection>,
    page_settings: String,
    terms: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct DocumentTemplateEditorLegalSection {
    section_type: String,
    label: String,
    body: String,
    version: String,
    approval_status: Option<String>,
    expires_at: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplatePreviewRequest {
    load_id: String,
    template_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    template_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    allow_expired_generation: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    generation_context: Option<String>,
    #[serde(default)]
    internal_only: bool,
    #[serde(default)]
    sample_data: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    recipient_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    recipient_controls: Option<DocumentTemplateRecipientControls>,
    draft: DocumentTemplatePreviewDraft,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
struct DocumentTemplateRecipientControls {
    customer: bool,
    carrier: bool,
    driver: bool,
    internal_users: bool,
    accounting: bool,
    compliance: bool,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplatePreviewDraft {
    template_type: String,
    template_body: String,
    expires_at: Option<String>,
    header: String,
    footer: String,
    logo_url: Option<String>,
    signature_blocks: Vec<DocumentTemplatePreviewSignatureBlock>,
    legal_sections: Vec<DocumentTemplateEditorLegalSection>,
    page_settings: DocumentTemplatePreviewPageSettings,
    terms: String,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplatePreviewSignatureBlock {
    role: String,
    label: String,
    required: bool,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplatePreviewPageSettings {
    page_size: String,
    orientation: String,
    margin_top: u16,
    margin_right: u16,
    margin_bottom: u16,
    margin_left: u16,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplatePreviewResponse {
    rendered_body: String,
    missing_fields: Vec<DocumentTemplatePreviewMissingField>,
    #[serde(default)]
    sample_preview: bool,
    #[serde(default)]
    sample_notice: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplatePreviewMissingField {
    message: String,
}

type DocumentTemplatePdfGenerationRequest = DocumentTemplatePreviewRequest;
type DocumentTemplateDocxExportRequest = DocumentTemplatePreviewRequest;

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateGenerationQueueRequest {
    template_id: String,
    template_version: String,
    load_ids: Vec<String>,
    output_format: String,
    requested_by: String,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplateGenerationQueueJob {
    status: String,
    failure_reason: Option<String>,
    retry_count: u32,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplateGenerationQueueResponse {
    queue_state: String,
    jobs: Vec<DocumentTemplateGenerationQueueJob>,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateAttachmentBundleRequest {
    load_id: String,
    package_name: String,
    requested_by: String,
    items: Vec<DocumentTemplateAttachmentBundleItemRequest>,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateAttachmentBundleItemRequest {
    package_order: u32,
    item_type: String,
    template_id: Option<String>,
    template_version: Option<String>,
    document_id: String,
    file_name: String,
    document_type: String,
    content_type: String,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplateAttachmentBundleItem {
    #[allow(dead_code)]
    package_order: u32,
    #[allow(dead_code)]
    document_id: String,
    file_name: String,
    #[allow(dead_code)]
    document_type: String,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplateAttachmentBundleResponse {
    package_name: String,
    item_count: usize,
    items: Vec<DocumentTemplateAttachmentBundleItem>,
}

#[derive(Clone, Debug)]
struct DocumentTemplateObservabilitySnapshot {
    generation_failures: u32,
    render_time_ms: u32,
    approval_delay_minutes: u32,
    usage_count: u32,
    output_validation_failures: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentTemplateObservabilityAlert {
    signal: &'static str,
    severity: &'static str,
    message: String,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplateQualityCheckResult {
    passed: bool,
    readable_font_size: bool,
    margins_valid: bool,
    contrast_valid: bool,
    page_header_valid: bool,
    print_layout_valid: bool,
    pdf_print_clean: bool,
    document_type_qa_valid: bool,
    issues: Vec<DocumentTemplateQualityIssue>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct DocumentTemplateQualityIssue {
    code: String,
    message: String,
    field: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplatePdfGenerationResponse {
    document: DocumentTemplateGeneratedDocumentMetadata,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplateAppliedWatermark {
    #[allow(dead_code)]
    code: String,
    label: String,
    blocks_external_send: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct DocumentTemplateGeneratedDocumentMetadata {
    file_name: String,
    content_type: String,
    status: String,
    storage_policy: Option<DocumentTemplateOutputStoragePolicy>,
    immutable_snapshot: Option<DocumentTemplateImmutableGeneratedSnapshot>,
    regeneration_policy: Option<DocumentTemplateRegenerationPolicy>,
    external_send_policy: Option<DocumentTemplateExternalSendPolicy>,
    email_body_policy: Option<DocumentTemplateEmailBodyPolicy>,
    #[allow(dead_code)]
    watermarks: Vec<DocumentTemplateAppliedWatermark>,
    #[allow(dead_code)]
    quality_check: Option<DocumentTemplateQualityCheckResult>,
    performance_limits: Option<DocumentTemplatePerformanceAssessment>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct DocumentTemplateDocxExportResponse {
    file_name: String,
    content_type: String,
    disposition: String,
    storage_policy: Option<DocumentTemplateOutputStoragePolicy>,
    immutable_snapshot: Option<DocumentTemplateImmutableGeneratedSnapshot>,
    regeneration_policy: Option<DocumentTemplateRegenerationPolicy>,
    external_send_policy: Option<DocumentTemplateExternalSendPolicy>,
    email_body_policy: Option<DocumentTemplateEmailBodyPolicy>,
    #[allow(dead_code)]
    watermarks: Vec<DocumentTemplateAppliedWatermark>,
    performance_limits: Option<DocumentTemplatePerformanceAssessment>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateRenderFailureFallback {
    output_format: String,
    operator_state: String,
    operator_message: String,
    failure_reason: String,
    correlation_id: Option<String>,
    retry_available: bool,
    retry_count: u32,
    metadata_recorded: bool,
    generated_document_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplatePerformanceLimitIssue {
    code: String,
    message: String,
    blocks_generation: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplatePerformanceAssessment {
    complexity_score: usize,
    repeat_depth: usize,
    estimated_output_file_size_bytes: usize,
    estimated_generation_time_ms: usize,
    generation_blocked: bool,
    issues: Vec<DocumentTemplatePerformanceLimitIssue>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateOutputStorageLink {
    record_type: String,
    record_id: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateOutputStoragePolicy {
    storage_scope: String,
    storage_state: String,
    content_type: String,
    retention_policy: String,
    purge_policy: String,
    legal_hold_state: String,
    purge_blocked: bool,
    linked_records: Vec<DocumentTemplateOutputStorageLink>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateImmutableGeneratedSnapshot {
    immutable: bool,
    template_id: String,
    template_version: String,
    data_snapshot_hash: String,
    generated_file_hash: String,
    actor: String,
    generated_at: String,
    edit_policy: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateRegenerationPolicy {
    allowed_actions: Vec<String>,
    reason_required_actions: Vec<String>,
    audit_required: bool,
    preserve_original_document: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateExternalSendPolicy {
    allowed_recipients: Vec<String>,
    delivery_states: Vec<String>,
    message_id_required: bool,
    audit_required: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateExternalSendRecord {
    generated_document_id: String,
    recipient_type: String,
    recipient: String,
    delivery_state: String,
    sent_at: String,
    actor: String,
    message_id: String,
    audit_required: bool,
    audit_operation: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateEmailBodyPolicy {
    separate_template_required: bool,
    approval_required: bool,
    document_body_reuse_blocked: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateEmailBodyTemplateSelection {
    template_id: String,
    recipient_type: String,
    document_type: String,
    subject: String,
    approved: bool,
    approval_status: String,
    approved_by: Option<String>,
    approved_at: Option<String>,
    document_body_reuse_blocked: bool,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateSecurityReview {
    reviewer: String,
    reviewed_at: String,
    findings: Vec<String>,
    approval_state: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateSecurityReviewRequirement {
    required: bool,
    categories: Vec<String>,
    reviewer: Option<String>,
    reviewed_at: Option<String>,
    findings: Vec<String>,
    approval_state: Option<String>,
    blocks_publish: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct DocumentTemplateAdminSettings {
    page_size: String,
    orientation: String,
    allowed_file_types: Vec<String>,
    retention_policy: String,
    watermark_defaults: Vec<String>,
    approval_required_template_types: Vec<String>,
    max_generation_time_ms: u64,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateVersionCompareRequest {
    from_version: String,
    to_version: String,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateStateChangeRequest {
    current_status: String,
    target_status: String,
    template_type: Option<String>,
    approval_status: Option<String>,
    last_reviewed_at: Option<String>,
    next_review_due_at: Option<String>,
    review_cycle_days: Option<u16>,
    branding: Option<DocumentTemplateBrandingRecord>,
    recipient_controls: Option<DocumentTemplateRecipientControls>,
    draft: Option<DocumentTemplateEditorDraft>,
    security_review: Option<DocumentTemplateSecurityReview>,
    required_document_mappings: Option<Vec<DocumentTemplateRequiredDocumentMapping>>,
    reason: Option<String>,
    replacement_template_id: Option<String>,
    approved_deprecation_exception: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateApprovalRequest {
    template_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    action: Option<String>,
    note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    change_request_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    author_response: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    resolution_note: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateBrandingRecord {
    logo_url: String,
    legal_name: String,
    address: String,
    phone: String,
    email: String,
    mc_number: String,
    dot_number: String,
    remittance_name: String,
    remittance_email: String,
    remittance_address: String,
    identity_status: String,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateAssignmentCriteria {
    customer_id: Option<String>,
    carrier_id: Option<String>,
    load_type: Option<String>,
    mode: Option<String>,
    equipment: Option<String>,
    branch: Option<String>,
    service_type: Option<String>,
    commodity: Option<String>,
    lane: Option<String>,
    compliance_profile: Option<String>,
    effective_date: Option<String>,
    document_type: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateAssignmentSaveRequest {
    template_id: String,
    criteria: DocumentTemplateAssignmentCriteria,
    reason: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateCloneRequest {
    new_template_name: String,
    source_draft: DocumentTemplateEditorDraft,
    branding: Option<DocumentTemplateBrandingRecord>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateRequiredDocumentMapping {
    mapping_id: String,
    workflow_id: String,
    workflow_name: String,
    template_id: String,
    load_status: String,
    customer_rule: Option<String>,
    document_type: String,
    required: bool,
    active: bool,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateRequiredDocumentMappingSaveRequest {
    workflow_id: String,
    workflow_name: String,
    template_id: String,
    load_status: String,
    customer_rule: Option<String>,
    document_type: String,
    required: bool,
    active: bool,
    reason: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateUsageRecordRequest {
    load_id: String,
    generated_document_id: String,
    template_version: String,
    document_type: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TemplateSort {
    DocumentTypeAsc,
    StatusAsc,
    OwnerAsc,
    UpdatedDesc,
    UsageDesc,
}

fn template_sort_query(sort: TemplateSort) -> &'static str {
    match sort {
        TemplateSort::DocumentTypeAsc => "document_type_asc",
        TemplateSort::StatusAsc => "status_asc",
        TemplateSort::OwnerAsc => "owner_asc",
        TemplateSort::UpdatedDesc => "updated_desc",
        TemplateSort::UsageDesc => "usage_desc",
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DocumentTemplateLibraryFilters {
    query: String,
    template_type: String,
    status: String,
    owner: String,
    customer: String,
    carrier: String,
    branch: String,
    usage: String,
    approval_state: String,
    updated: String,
}

fn encode_document_template_query_value(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.trim().bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char)
            }
            b' ' => encoded.push_str("%20"),
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

fn push_document_template_filter_param(params: &mut Vec<String>, key: &str, value: &str) {
    let value = value.trim();
    if !value.is_empty() {
        params.push(format!(
            "{key}={}",
            encode_document_template_query_value(value)
        ));
    }
}

fn document_template_library_query_params(
    sort: TemplateSort,
    filters: &DocumentTemplateLibraryFilters,
) -> String {
    let mut params = vec![format!("sort={}", template_sort_query(sort))];
    push_document_template_filter_param(&mut params, "q", &filters.query);
    push_document_template_filter_param(&mut params, "type", &filters.template_type);
    push_document_template_filter_param(&mut params, "status", &filters.status);
    push_document_template_filter_param(&mut params, "owner", &filters.owner);
    push_document_template_filter_param(&mut params, "customer", &filters.customer);
    push_document_template_filter_param(&mut params, "carrier", &filters.carrier);
    push_document_template_filter_param(&mut params, "branch", &filters.branch);
    push_document_template_filter_param(&mut params, "usage", &filters.usage);
    push_document_template_filter_param(&mut params, "approval_state", &filters.approval_state);
    push_document_template_filter_param(&mut params, "updated", &filters.updated);
    params.join("&")
}

fn document_template_library_route(sort: TemplateSort) -> String {
    document_template_library_route_with_filters(sort, &DocumentTemplateLibraryFilters::default())
}

fn document_template_library_route_with_filters(
    sort: TemplateSort,
    filters: &DocumentTemplateLibraryFilters,
) -> String {
    format!(
        "/api/document-templates?{}",
        document_template_library_query_params(sort, filters)
    )
}

fn document_template_library_browser_route_with_filters(
    sort: TemplateSort,
    filters: &DocumentTemplateLibraryFilters,
) -> String {
    format!(
        "/document-templates?{}",
        document_template_library_query_params(sort, filters)
    )
}

fn decode_document_template_query_value(value: &str) -> String {
    let mut decoded = String::new();
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(hex) = u8::from_str_radix(&value[index + 1..index + 3], 16) {
                decoded.push(hex as char);
                index += 3;
                continue;
            }
        }
        decoded.push(if bytes[index] == b'+' {
            ' '
        } else {
            bytes[index] as char
        });
        index += 1;
    }
    decoded
}

fn document_template_library_filters_from_query(search: &str) -> DocumentTemplateLibraryFilters {
    let mut filters = DocumentTemplateLibraryFilters::default();
    for pair in search.trim_start_matches('?').split('&') {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        let value = decode_document_template_query_value(value);
        match key {
            "q" => filters.query = value,
            "type" => filters.template_type = value,
            "status" => filters.status = value,
            "owner" => filters.owner = value,
            "customer" => filters.customer = value,
            "carrier" => filters.carrier = value,
            "branch" => filters.branch = value,
            "usage" => filters.usage = value,
            "approval_state" => filters.approval_state = value,
            "updated" => filters.updated = value,
            _ => {}
        }
    }
    filters
}

fn document_template_selected_id_from_query(search: &str) -> Option<String> {
    search
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find_map(|(key, value)| {
            (key == "selected_id")
                .then(|| decode_document_template_query_value(value))
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        })
}

fn read_document_template_library_filters_from_url() -> DocumentTemplateLibraryFilters {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .map(|search| document_template_library_filters_from_query(&search))
        .unwrap_or_default()
}

fn read_document_template_selected_id_from_url() -> Option<String> {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .and_then(|search| document_template_selected_id_from_query(&search))
}

fn update_document_template_library_browser_url(
    sort: TemplateSort,
    filters: &DocumentTemplateLibraryFilters,
) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(history) = window.history() else {
        return;
    };
    let route = document_template_library_browser_route_with_filters(sort, filters);
    let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&route));
}

fn document_template_permissions_route() -> &'static str {
    "/api/document-templates/permissions"
}

fn document_template_assignments_route() -> &'static str {
    "/api/document-templates/assignments"
}

fn document_template_assignment_resolve_route() -> &'static str {
    "/api/document-templates/assignments/resolve"
}

fn document_template_required_document_mappings_route() -> &'static str {
    "/api/document-templates/required-documents"
}

fn document_template_detail_route(template_id: &str) -> String {
    format!("/api/document-templates/{}", template_id.trim())
}

fn document_template_detail_browser_route(template_id: &str) -> String {
    format!("/document-templates?selected_id={}", template_id.trim())
}

fn document_template_required_documents_route(template_id: &str) -> String {
    format!(
        "/api/document-templates/{}/required-documents",
        template_id.trim()
    )
}

fn document_template_archive_dependency_route(template_id: &str) -> String {
    format!(
        "/api/document-templates/{}/archive-check",
        template_id.trim()
    )
}

fn document_template_usage_route(template_id: &str) -> String {
    format!("/api/document-templates/{}/usage", template_id.trim())
}

fn document_template_analytics_route(template_id: &str) -> String {
    format!("/api/document-templates/{}/analytics", template_id.trim())
}

fn document_template_impact_review_route(template_id: &str) -> String {
    format!(
        "/api/document-templates/{}/impact-review",
        template_id.trim()
    )
}

fn document_template_clauses_route() -> &'static str {
    "/api/document-templates/clauses"
}

fn document_template_clause_insert_route(template_id: &str) -> String {
    format!(
        "/api/document-templates/{}/clauses/insert",
        template_id.trim()
    )
}

fn document_template_condition_governance_route(template_id: &str) -> String {
    format!(
        "/api/document-templates/{}/conditions/validate",
        template_id.trim()
    )
}

fn document_template_signature_governance_route(template_id: &str) -> String {
    format!(
        "/api/document-templates/{}/signatures/validate",
        template_id.trim()
    )
}

fn document_template_preview_compare_route(template_id: &str) -> String {
    format!(
        "/api/document-templates/{}/preview/compare",
        template_id.trim()
    )
}

fn document_template_dependency_map_route(template_id: &str) -> String {
    format!(
        "/api/document-templates/{}/dependency-map",
        template_id.trim()
    )
}

fn document_template_deprecation_route(template_id: &str) -> String {
    format!("/api/document-templates/{}/deprecation", template_id.trim())
}

fn document_template_migration_route(template_id: &str) -> String {
    format!("/api/document-templates/{}/migration", template_id.trim())
}

fn document_template_render_performance_route(template_id: &str) -> String {
    format!(
        "/api/document-templates/{}/render-performance/validate",
        template_id.trim()
    )
}

fn document_template_data_quality_route() -> &'static str {
    "/api/document-templates/data-quality"
}

fn document_template_data_quality_bulk_review_route() -> &'static str {
    "/api/document-templates/data-quality/bulk-review"
}

fn document_template_type_gates_route() -> &'static str {
    "/api/document-templates/type-gates"
}

fn document_template_type_gate_validate_route(template_type: &str) -> String {
    format!(
        "/api/document-templates/type-gates/{}/validate",
        template_type.trim()
    )
}

fn document_template_duplicate_candidates_route() -> &'static str {
    "/api/document-templates/duplicate-candidates"
}

fn document_template_legal_brand_route(template_id: &str) -> String {
    format!(
        "/api/document-templates/{}/legal-brand/validate",
        template_id.trim()
    )
}

fn document_template_localization_route(template_id: &str) -> String {
    format!(
        "/api/document-templates/{}/localization/preview",
        template_id.trim()
    )
}

fn document_template_failure_matrix_route() -> &'static str {
    "/api/document-templates/failure-matrix"
}

fn document_template_visual_contract_route() -> &'static str {
    "/api/document-templates/visual-contract"
}

fn document_template_accessibility_route() -> &'static str {
    "/api/document-templates/accessibility"
}

fn document_template_post_deploy_smoke_route() -> &'static str {
    "/api/document-templates/post-deploy-smoke"
}

fn document_template_production_gate_route() -> &'static str {
    "/api/document-templates/production-gate"
}

fn document_template_bulk_route() -> &'static str {
    "/api/document-templates/bulk"
}

fn document_template_validation_dashboard_route() -> &'static str {
    "/api/document-templates/validation-dashboard"
}

fn document_template_admin_settings_route() -> &'static str {
    "/api/document-templates/settings"
}

fn document_template_assignment_specificity_fields() -> Vec<&'static str> {
    vec![
        "customer_id",
        "carrier_id",
        "load_type",
        "mode",
        "equipment",
        "branch",
        "service_type",
        "commodity",
        "lane",
        "compliance_profile",
        "effective_date",
        "document_type",
    ]
}

fn document_template_permission_actions() -> Vec<&'static str> {
    DOCUMENT_TEMPLATE_PERMISSIONS
        .iter()
        .map(|(action, _)| *action)
        .collect()
}

fn document_template_permission_for_action(action: &str) -> Option<&'static str> {
    DOCUMENT_TEMPLATE_PERMISSIONS
        .iter()
        .find(|(candidate, _)| *candidate == action.trim())
        .map(|(_, permission)| *permission)
}

fn document_template_action_enabled(user_permissions: &[String], action: &str) -> bool {
    let Some(required) = document_template_permission_for_action(action) else {
        return false;
    };
    if action.trim() == "admin" {
        return user_permissions.iter().any(|permission| {
            let permission = permission.trim();
            permission.eq_ignore_ascii_case(required)
                || permission.eq_ignore_ascii_case("search.admin")
        });
    }
    user_permissions
        .iter()
        .any(|permission| permission.trim().eq_ignore_ascii_case(required))
        || user_permissions
            .iter()
            .any(|permission| permission.trim().eq_ignore_ascii_case("search.documents"))
}

fn document_template_preview_route(template_id: &str) -> String {
    format!("/api/document-templates/{}/preview", template_id.trim())
}

fn document_template_pdf_generation_route(template_id: &str) -> String {
    format!(
        "/api/document-templates/{}/generate/pdf",
        template_id.trim()
    )
}

fn document_template_docx_export_route(template_id: &str) -> String {
    format!("/api/document-templates/{}/export/docx", template_id.trim())
}

fn document_template_versions_route(template_id: &str) -> String {
    format!("/api/document-templates/{}/versions", template_id.trim())
}

fn document_template_version_compare_route(template_id: &str) -> String {
    format!(
        "/api/document-templates/{}/versions/compare",
        template_id.trim()
    )
}

fn document_template_clone_route(template_id: &str) -> String {
    format!("/api/document-templates/{}/clone", template_id.trim())
}

fn document_template_state_route(template_id: &str) -> String {
    format!("/api/document-templates/{}/state", template_id.trim())
}

fn document_template_branding_route(template_id: &str) -> String {
    format!("/api/document-templates/{}/branding", template_id.trim())
}

fn document_template_branding_required_fields() -> Vec<&'static str> {
    vec![
        "logo_url",
        "legal_name",
        "address",
        "phone",
        "email",
        "mc_number",
        "dot_number",
        "remittance_name",
        "remittance_email",
        "remittance_address",
    ]
}

fn document_template_approval_route(template_id: &str) -> String {
    format!("/api/document-templates/{}/approval", template_id.trim())
}

fn document_template_preview_missing_message(label: &str) -> String {
    format!("{label} is missing for the selected load.")
}

fn document_template_preview_recipient_modes() -> Vec<(&'static str, &'static str)> {
    DOCUMENT_TEMPLATE_PREVIEW_RECIPIENT_MODES.to_vec()
}

fn document_template_preview_request(
    template_id: &str,
    load_id: &str,
    draft: &DocumentTemplateEditorDraft,
) -> (String, DocumentTemplatePreviewRequest) {
    let template_type = non_empty(&draft.template_type, "custom");
    (
        document_template_preview_route(template_id),
        DocumentTemplatePreviewRequest {
            load_id: load_id.trim().to_string(),
            template_type: template_type.clone(),
            template_status: None,
            allow_expired_generation: None,
            generation_context: None,
            internal_only: false,
            sample_data: false,
            recipient_mode: None,
            recipient_controls: None,
            draft: DocumentTemplatePreviewDraft {
                template_type,
                template_body: draft.template_body.clone(),
                expires_at: document_template_optional_trimmed(&draft.expires_at),
                header: draft.header.clone(),
                footer: draft.footer.clone(),
                logo_url: if draft.logo_url.trim().is_empty() {
                    None
                } else {
                    Some(draft.logo_url.trim().to_string())
                },
                signature_blocks: Vec::new(),
                legal_sections: draft.legal_sections.clone(),
                page_settings: DocumentTemplatePreviewPageSettings {
                    page_size: "letter".to_string(),
                    orientation: "portrait".to_string(),
                    margin_top: 36,
                    margin_right: 36,
                    margin_bottom: 36,
                    margin_left: 36,
                },
                terms: draft.terms.clone(),
            },
        },
    )
}

fn document_template_preview_request_for_recipient(
    template_id: &str,
    load_id: &str,
    draft: &DocumentTemplateEditorDraft,
    recipient_mode: &str,
) -> (String, DocumentTemplatePreviewRequest) {
    let (route, mut request) = document_template_preview_request(template_id, load_id, draft);
    request.recipient_mode = Some(recipient_mode.trim().to_ascii_lowercase().replace(' ', "_"));
    (route, request)
}

fn document_template_preview_blocked_messages(rendered_text: &str) -> Vec<String> {
    let mut messages = Vec::new();
    let mut rest = rendered_text;
    while let Some(start) = rest.find("[Redacted: ") {
        let after_start = &rest[start + "[Redacted: ".len()..];
        let Some(end) = after_start.find(']') else {
            break;
        };
        let label = after_start[..end].trim();
        if !label.is_empty() {
            let message = format!("{label} is blocked for the selected recipient.");
            if !messages.contains(&message) {
                messages.push(message);
            }
        }
        rest = &after_start[end + 1..];
    }
    messages
}

fn document_template_sample_preview_notice() -> &'static str {
    "Sample preview only. Not valid for generation, send, or audit."
}

fn document_template_sample_preview_request(
    template_id: &str,
    draft: &DocumentTemplateEditorDraft,
) -> (String, DocumentTemplatePreviewRequest) {
    let (route, mut request) =
        document_template_preview_request(template_id, "sample-design-preview", draft);
    request.generation_context = Some("sample".to_string());
    request.sample_data = true;
    (route, request)
}

fn document_template_preview_sample_messages(
    response: &DocumentTemplatePreviewResponse,
) -> Vec<String> {
    response
        .sample_preview
        .then(|| {
            response
                .sample_notice
                .clone()
                .unwrap_or_else(|| document_template_sample_preview_notice().to_string())
        })
        .into_iter()
        .collect()
}

fn document_template_generation_allowed_for_preview(
    response: &DocumentTemplatePreviewResponse,
) -> bool {
    !response.sample_preview
}

fn document_template_pdf_generation_request(
    template_id: &str,
    load_id: &str,
    draft: &DocumentTemplateEditorDraft,
) -> (String, DocumentTemplatePdfGenerationRequest) {
    let (_, request) = document_template_preview_request(template_id, load_id, draft);
    (document_template_pdf_generation_route(template_id), request)
}

fn document_template_pdf_generation_request_with_watermarks(
    template_id: &str,
    load_id: &str,
    draft: &DocumentTemplateEditorDraft,
    template_status: Option<&str>,
    generation_context: Option<&str>,
    internal_only: bool,
    recipient_mode: Option<&str>,
) -> (String, DocumentTemplatePdfGenerationRequest) {
    let (route, mut request) =
        document_template_pdf_generation_request(template_id, load_id, draft);
    request.template_status = template_status
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    request.generation_context = generation_context
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    request.internal_only = internal_only;
    request.recipient_mode = recipient_mode
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    (route, request)
}

fn document_template_pdf_generation_request_for_recipient(
    template_id: &str,
    load_id: &str,
    draft: &DocumentTemplateEditorDraft,
    recipient_mode: &str,
    recipient_controls: DocumentTemplateRecipientControls,
) -> (String, DocumentTemplatePdfGenerationRequest) {
    let (route, mut request) =
        document_template_pdf_generation_request(template_id, load_id, draft);
    request.recipient_mode = Some(recipient_mode.trim().to_string());
    request.recipient_controls = Some(recipient_controls);
    (route, request)
}

fn document_template_recipient_controls_summary(
    controls: &DocumentTemplateRecipientControls,
) -> String {
    let labels = [
        (controls.customer, "Customer"),
        (controls.carrier, "Carrier"),
        (controls.driver, "Driver"),
        (controls.internal_users, "Internal"),
        (controls.accounting, "Accounting"),
        (controls.compliance, "Compliance"),
    ]
    .into_iter()
    .filter_map(|(enabled, label)| enabled.then_some(label))
    .collect::<Vec<_>>();
    if labels.is_empty() {
        "No recipients".to_string()
    } else {
        labels.join(", ")
    }
}

fn document_template_generation_queue_request(
    template_id: &str,
    template_version: &str,
    load_ids: &[&str],
    output_format: &str,
    requested_by: &str,
) -> DocumentTemplateGenerationQueueRequest {
    DocumentTemplateGenerationQueueRequest {
        template_id: template_id.trim().to_string(),
        template_version: template_version.trim().to_string(),
        load_ids: load_ids
            .iter()
            .map(|load_id| load_id.trim())
            .filter(|load_id| !load_id.is_empty())
            .map(str::to_string)
            .collect(),
        output_format: output_format.trim().to_ascii_lowercase(),
        requested_by: requested_by.trim().to_string(),
    }
}

fn document_template_generation_queue_summary(
    response: &DocumentTemplateGenerationQueueResponse,
) -> String {
    let failed = response
        .jobs
        .iter()
        .filter(|job| job.status == "failed")
        .count();
    let retrying = response
        .jobs
        .iter()
        .filter(|job| job.status == "retrying")
        .count();
    let retries = response.jobs.iter().map(|job| job.retry_count).sum::<u32>();
    let latest_failure = response
        .jobs
        .iter()
        .filter_map(|job| job.failure_reason.as_deref())
        .next()
        .unwrap_or("No failures");
    format!(
        "{}: {} jobs, {} retrying, {} failed, {} retries. {}",
        operator_label(&response.queue_state),
        response.jobs.len(),
        retrying,
        failed,
        retries,
        latest_failure
    )
}

fn document_template_attachment_bundle_route() -> &'static str {
    "/api/document-templates/attachment-bundles"
}

fn document_template_attachment_bundle_request(
    load_id: &str,
    package_name: &str,
    requested_by: &str,
    mut items: Vec<DocumentTemplateAttachmentBundleItemRequest>,
) -> (String, DocumentTemplateAttachmentBundleRequest) {
    items.sort_by_key(|item| item.package_order);
    (
        document_template_attachment_bundle_route().to_string(),
        DocumentTemplateAttachmentBundleRequest {
            load_id: load_id.trim().to_string(),
            package_name: package_name.trim().to_string(),
            requested_by: requested_by.trim().to_string(),
            items,
        },
    )
}

fn document_template_attachment_bundle_summary(
    response: &DocumentTemplateAttachmentBundleResponse,
) -> String {
    let first = response
        .items
        .first()
        .map(|item| item.file_name.as_str())
        .unwrap_or("No attachments");
    format!(
        "{}: {} attachments, starts with {}",
        response.package_name, response.item_count, first
    )
}

fn document_template_observability_metric_names() -> Vec<&'static str> {
    vec![
        "document_templates_generation_failures_total",
        "document_templates_render_time_ms",
        "document_templates_approval_delay_minutes",
        "document_templates_usage_count",
        "document_templates_output_validation_failures_total",
    ]
}

fn document_template_observability_summary(
    snapshot: &DocumentTemplateObservabilitySnapshot,
) -> String {
    format!(
        "{} failures, {}ms render, {}m approval delay, {} uses, {} validation failures",
        snapshot.generation_failures,
        snapshot.render_time_ms,
        snapshot.approval_delay_minutes,
        snapshot.usage_count,
        snapshot.output_validation_failures
    )
}

fn document_template_observability_alerts(
    snapshot: &DocumentTemplateObservabilitySnapshot,
) -> Vec<DocumentTemplateObservabilityAlert> {
    let mut alerts = Vec::new();
    if snapshot.generation_failures >= 3 {
        alerts.push(DocumentTemplateObservabilityAlert {
            signal: "repeated_generation_failures",
            severity: "warning",
            message: "Repeated generation failures".to_string(),
        });
    }
    if snapshot.render_time_ms >= 3000 {
        alerts.push(DocumentTemplateObservabilityAlert {
            signal: "slow_render_time",
            severity: "warning",
            message: "Render time above threshold".to_string(),
        });
    }
    if snapshot.output_validation_failures >= 5 {
        alerts.push(DocumentTemplateObservabilityAlert {
            signal: "output_validation_failures",
            severity: "warning",
            message: "Output validation failures above threshold".to_string(),
        });
    }
    alerts
}

fn document_template_output_storage_summary(
    policy: Option<&DocumentTemplateOutputStoragePolicy>,
) -> String {
    let Some(policy) = policy else {
        return "Storage policy unavailable".to_string();
    };
    let storage_scope = if policy.storage_scope.trim().is_empty() {
        "storage"
    } else {
        policy.storage_scope.trim()
    };
    let link_label = match policy.linked_records.len() {
        1 => "1 link".to_string(),
        count => format!("{count} links"),
    };
    let purge_label = if policy.legal_hold_state == "legal_hold" {
        "Purge blocked by legal hold"
    } else if policy.purge_blocked {
        "Purge blocked by policy"
    } else {
        "Purge eligible"
    };

    let storage_state = match policy.storage_state.trim() {
        "linked" => "Linked",
        "stored" => "Stored",
        "pending" => "Pending",
        _ => "Tracked",
    };

    format!(
        "{} in {} | {} | Retention {} | {}",
        storage_state,
        storage_scope,
        link_label,
        policy.retention_policy.trim(),
        purge_label
    )
}

fn document_template_generated_document_immutability_summary(
    snapshot: Option<&DocumentTemplateImmutableGeneratedSnapshot>,
) -> String {
    let Some(snapshot) = snapshot else {
        return "Immutability snapshot unavailable".to_string();
    };
    if !snapshot.immutable {
        return "Generated document is mutable".to_string();
    }

    format!(
        "Immutable | Template {} {} | Data {} | File {} | {} at {}",
        snapshot.template_id.trim(),
        snapshot.template_version.trim(),
        short_document_template_hash(&snapshot.data_snapshot_hash),
        short_document_template_hash(&snapshot.generated_file_hash),
        snapshot.actor.trim(),
        snapshot.generated_at.trim()
    )
}

fn short_document_template_hash(value: &str) -> String {
    value.trim().chars().take(12).collect()
}

fn document_template_regeneration_policy_summary(
    policy: Option<&DocumentTemplateRegenerationPolicy>,
) -> String {
    let Some(policy) = policy else {
        return "Regeneration policy unavailable".to_string();
    };
    let action_label = match policy.allowed_actions.len() {
        1 => "1 action".to_string(),
        count => format!("{count} actions"),
    };
    let reason_label = if policy.reason_required_actions.is_empty() {
        "Reasons: optional".to_string()
    } else {
        format!("Reasons: {}", policy.reason_required_actions.join(", "))
    };
    let audit_label = if policy.audit_required {
        "Audit required"
    } else {
        "Audit optional"
    };
    let preservation_label = if policy.preserve_original_document {
        "Original preserved"
    } else {
        "Original mutable"
    };

    format!("{action_label} | {reason_label} | {audit_label} | {preservation_label}")
}

fn document_template_external_send_policy_summary(
    policy: Option<&DocumentTemplateExternalSendPolicy>,
) -> String {
    let Some(policy) = policy else {
        return "External send policy unavailable".to_string();
    };
    let recipients = if policy.allowed_recipients.is_empty() {
        "No recipients".to_string()
    } else {
        policy.allowed_recipients.join(", ")
    };
    let message_label = if policy.message_id_required {
        "Message id required"
    } else {
        "Message id optional"
    };
    let audit_label = if policy.audit_required {
        "Audit required"
    } else {
        "Audit optional"
    };

    format!("Send to {recipients} | {message_label} | {audit_label}")
}

fn document_template_external_send_summary(
    record: Option<&DocumentTemplateExternalSendRecord>,
) -> String {
    let Some(record) = record else {
        return "No external send recorded".to_string();
    };
    let audit_label = if record.audit_required {
        "Audit required"
    } else {
        "Audit optional"
    };
    format!(
        "{} to {} {} | {} | {} at {} | {}",
        capitalize_document_template_token(&record.delivery_state),
        record.recipient_type.trim(),
        record.recipient.trim(),
        record.message_id.trim(),
        record.actor.trim(),
        record.sent_at.trim(),
        audit_label
    )
}

fn capitalize_document_template_token(value: &str) -> String {
    let value = value.trim();
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

fn document_template_email_body_policy_summary(
    policy: Option<&DocumentTemplateEmailBodyPolicy>,
) -> String {
    let Some(policy) = policy else {
        return "Email body policy unavailable".to_string();
    };
    let separation = if policy.separate_template_required {
        "Separate email template required"
    } else {
        "Document template body allowed"
    };
    let approval = if policy.approval_required {
        "Approval required"
    } else {
        "Approval optional"
    };
    let reuse = if policy.document_body_reuse_blocked {
        "Document body reuse blocked"
    } else {
        "Document body reuse allowed"
    };

    format!("{separation} | {approval} | {reuse}")
}

fn document_template_email_body_template_summary(
    selection: Option<&DocumentTemplateEmailBodyTemplateSelection>,
) -> String {
    let Some(selection) = selection else {
        return "Email body template unavailable".to_string();
    };
    let approval = if selection.approved {
        format!(
            "Approved by {}",
            selection.approved_by.as_deref().unwrap_or("unknown")
        )
    } else {
        format!("Approval {}", selection.approval_status)
    };
    let reuse = if selection.document_body_reuse_blocked {
        "Document body reuse blocked"
    } else {
        "Document body reuse allowed"
    };
    format!(
        "Email body {} | {} {} | {} | {}",
        selection.template_id.trim(),
        selection.recipient_type.trim(),
        selection.document_type.trim(),
        approval,
        reuse
    )
}

fn document_template_security_review_summary(
    review: Option<&DocumentTemplateSecurityReviewRequirement>,
) -> String {
    let Some(review) = review else {
        return "Security review not required".to_string();
    };
    let categories = if review.categories.is_empty() {
        "none".to_string()
    } else {
        review.categories.join(", ")
    };
    if review.blocks_publish {
        return format!("Security review required | {categories} | Publish blocked");
    }
    let reviewer = review.reviewer.as_deref().unwrap_or("unassigned");
    let finding_label = match review.findings.len() {
        1 => "1 finding".to_string(),
        count => format!("{count} findings"),
    };
    format!("Security reviewed | {categories} | {reviewer} | {finding_label}")
}

fn document_template_render_failure_summary(
    fallback: Option<&DocumentTemplateRenderFailureFallback>,
) -> String {
    let Some(fallback) = fallback else {
        return "No render failure".to_string();
    };
    let format_label = fallback.output_format.trim().to_ascii_uppercase();
    let retry_label = if fallback.retry_available {
        "Retry available"
    } else {
        "Retry unavailable"
    };
    let correlation = fallback
        .correlation_id
        .as_deref()
        .unwrap_or("no correlation id");
    format!(
        "{} render failed | {} | {} | {}",
        format_label,
        retry_label,
        correlation,
        fallback.failure_reason.trim()
    )
}

fn document_template_performance_limits_summary(
    assessment: Option<&DocumentTemplatePerformanceAssessment>,
) -> String {
    let Some(assessment) = assessment else {
        return "Performance limits unavailable".to_string();
    };
    let state = if assessment.generation_blocked {
        "Generation blocked"
    } else {
        "Generation allowed"
    };
    let warnings = assessment
        .issues
        .iter()
        .filter(|issue| !issue.blocks_generation)
        .count();
    let blockers = assessment
        .issues
        .iter()
        .filter(|issue| issue.blocks_generation)
        .count();
    format!(
        "{} | Complexity {} | Repeat depth {} | Output {} bytes | Estimate {} ms | {} | {}",
        state,
        assessment.complexity_score,
        assessment.repeat_depth,
        assessment.estimated_output_file_size_bytes,
        assessment.estimated_generation_time_ms,
        document_template_count_label(warnings, "warning"),
        document_template_count_label(blockers, "blocker")
    )
}

fn document_template_admin_settings_summary(
    settings: Option<&DocumentTemplateAdminSettings>,
) -> String {
    let Some(settings) = settings else {
        return "Admin settings unavailable".to_string();
    };
    format!(
        "{} {} | {} | Retention {} | {} | {} | Generation {} ms",
        settings.page_size.trim().to_ascii_uppercase(),
        settings.orientation.trim(),
        document_template_count_label(settings.allowed_file_types.len(), "file type"),
        settings.retention_policy.trim(),
        document_template_count_label(settings.watermark_defaults.len(), "watermark"),
        document_template_count_label(
            settings.approval_required_template_types.len(),
            "approval type"
        ),
        settings.max_generation_time_ms
    )
}

fn document_template_count_label(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

fn document_template_quality_summary(result: &DocumentTemplateQualityCheckResult) -> String {
    if result.passed {
        return "Passed QA".to_string();
    }
    let failed = document_template_quality_failed_labels(result);
    if failed.is_empty() {
        "Needs QA".to_string()
    } else {
        format!("Needs QA: {}", failed.join(", "))
    }
}

fn document_template_quality_failed_labels(
    result: &DocumentTemplateQualityCheckResult,
) -> Vec<&'static str> {
    let mut labels = Vec::new();
    if !result.readable_font_size {
        labels.push("font size");
    }
    if !result.margins_valid {
        labels.push("margins");
    }
    if !result.contrast_valid {
        labels.push("contrast");
    }
    if !result.page_header_valid {
        labels.push("page header");
    }
    if !result.print_layout_valid {
        labels.push("print layout");
    }
    if !result.pdf_print_clean {
        labels.push("clean PDF output");
    }
    if !result.document_type_qa_valid {
        labels.push("document-type QA");
    }
    labels
}

fn document_template_quality_issue_labels(
    result: &DocumentTemplateQualityCheckResult,
) -> Vec<&'static str> {
    result
        .issues
        .iter()
        .map(|issue| match issue.code.as_str() {
            "document_template_font_size_too_small" => "Font size",
            "document_template_margin_too_small" => "Margins",
            "document_template_contrast_too_low" => "Contrast",
            "document_template_page_header_required" => "Page header",
            "document_template_print_layout_marker_unresolved" => "Print layout",
            "document_template_pdf_print_not_clean" => "Clean PDF output",
            "document_template_common_type_qa_failed" => "Document-type QA",
            _ => "Quality check",
        })
        .collect()
}

fn document_template_generation_watermark_summary(
    watermarks: &[DocumentTemplateAppliedWatermark],
) -> String {
    let labels = watermarks
        .iter()
        .map(|watermark| watermark.label.trim())
        .filter(|label| !label.is_empty())
        .collect::<Vec<_>>();
    let mut summary = if labels.is_empty() {
        "No watermark".to_string()
    } else {
        labels.join(", ")
    };
    if watermarks
        .iter()
        .any(|watermark| watermark.blocks_external_send)
    {
        summary.push_str(". External send blocked.");
    }
    summary
}

fn document_template_docx_export_request(
    template_id: &str,
    load_id: &str,
    draft: &DocumentTemplateEditorDraft,
) -> (String, DocumentTemplateDocxExportRequest) {
    let (_, request) = document_template_preview_request(template_id, load_id, draft);
    (document_template_docx_export_route(template_id), request)
}

fn document_template_version_compare_request(
    from_version: &str,
    to_version: &str,
) -> DocumentTemplateVersionCompareRequest {
    DocumentTemplateVersionCompareRequest {
        from_version: from_version.trim().to_string(),
        to_version: to_version.trim().to_string(),
    }
}

fn document_template_state_request(
    current_status: &str,
    target_status: &str,
    reason: &str,
) -> DocumentTemplateStateChangeRequest {
    document_template_retirement_state_request(current_status, target_status, reason, "", "")
}

fn document_template_retirement_state_request(
    current_status: &str,
    target_status: &str,
    reason: &str,
    replacement_template_id: &str,
    approved_exception: &str,
) -> DocumentTemplateStateChangeRequest {
    DocumentTemplateStateChangeRequest {
        current_status: current_status.trim().to_string(),
        target_status: target_status.trim().to_string(),
        template_type: None,
        approval_status: None,
        last_reviewed_at: None,
        next_review_due_at: None,
        review_cycle_days: None,
        branding: None,
        recipient_controls: None,
        draft: None,
        security_review: None,
        required_document_mappings: None,
        reason: reason
            .trim()
            .is_empty()
            .then(|| None)
            .unwrap_or_else(|| Some(reason.trim().to_string())),
        replacement_template_id: replacement_template_id
            .trim()
            .is_empty()
            .then(|| None)
            .unwrap_or_else(|| Some(replacement_template_id.trim().to_string())),
        approved_deprecation_exception: approved_exception
            .trim()
            .is_empty()
            .then(|| None)
            .unwrap_or_else(|| Some(approved_exception.trim().to_string())),
    }
}

fn document_template_apply_scheduled_review(
    request: &mut DocumentTemplateStateChangeRequest,
    last_reviewed_at: &str,
    next_review_due_at: &str,
    review_cycle_days: u16,
) {
    request.last_reviewed_at = document_template_optional_trimmed(last_reviewed_at);
    request.next_review_due_at = document_template_optional_trimmed(next_review_due_at);
    request.review_cycle_days = (review_cycle_days > 0).then_some(review_cycle_days);
}

fn document_template_scheduled_review_label(
    next_review_due_at: Option<&str>,
    overdue: bool,
) -> String {
    let next_review_due_at = next_review_due_at
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Not scheduled");
    if overdue {
        format!("Review overdue: {next_review_due_at}")
    } else {
        format!("Next review: {next_review_due_at}")
    }
}

fn document_template_expiration_notice(expires_at: Option<&str>, expired: bool) -> String {
    let expires_at = expires_at
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Not scheduled");
    if expired {
        format!("Expired: {expires_at}")
    } else {
        format!("Expires: {expires_at}")
    }
}

fn document_template_bulk_action_options(
    user_permissions: &[String],
) -> Vec<DocumentTemplateBulkActionOption> {
    [
        DocumentTemplateBulkActionOption {
            label: "Archive",
            action: "archive",
            required_action: "archive",
        },
        DocumentTemplateBulkActionOption {
            label: "Assign owner",
            action: "assign_owner",
            required_action: "edit",
        },
        DocumentTemplateBulkActionOption {
            label: "Request approval",
            action: "request_approval",
            required_action: "edit",
        },
        DocumentTemplateBulkActionOption {
            label: "Export",
            action: "export",
            required_action: "export",
        },
        DocumentTemplateBulkActionOption {
            label: "Retire",
            action: "retire",
            required_action: "archive",
        },
        DocumentTemplateBulkActionOption {
            label: "Validate",
            action: "validate",
            required_action: "view",
        },
    ]
    .into_iter()
    .filter(|option| document_template_action_enabled(user_permissions, option.required_action))
    .collect()
}

fn document_template_bulk_template_input(
    record: &DocumentTemplateRecord,
) -> DocumentTemplateBulkTemplateInput {
    DocumentTemplateBulkTemplateInput {
        template_id: record.id.trim().to_string(),
        template_name: record.template_name.trim().to_string(),
        status: record.status.trim().to_string(),
        template_type: record.document_type.trim().to_string(),
        owner: record.owner.clone(),
        approval_status: record.approver.as_ref().map(|value| {
            if value.trim().is_empty() {
                "pending"
            } else {
                "assigned"
            }
            .to_string()
        }),
        usage_count: record.usage_count,
    }
}

fn document_template_bulk_action_request(
    action: &str,
    selected: &[DocumentTemplateRecord],
    owner: Option<&str>,
    reason: Option<&str>,
) -> (String, DocumentTemplateBulkActionRequest) {
    (
        document_template_bulk_route().to_string(),
        DocumentTemplateBulkActionRequest {
            action: action.trim().to_string(),
            templates: selected
                .iter()
                .map(document_template_bulk_template_input)
                .collect(),
            owner: owner
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
            reason: reason
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
        },
    )
}

fn document_template_bulk_result_message(response: &DocumentTemplateBulkActionResponse) -> String {
    let label = document_template_bulk_action_options(&["search.documents".to_string()])
        .into_iter()
        .find(|option| option.action == response.action)
        .map(|option| option.label)
        .unwrap_or("Bulk action");
    if response.summary.failed == 0 {
        format!(
            "{label} completed for {} of {} templates.",
            response.summary.succeeded, response.summary.total
        )
    } else {
        format!(
            "{label} completed for {} of {} templates; {} needs attention.",
            response.summary.succeeded, response.summary.total, response.summary.failed
        )
    }
}

fn document_template_validation_dashboard_summary(
    dashboard: &DocumentTemplateValidationDashboardResponse,
) -> String {
    format!(
        "{} of {} templates blocked | {} publish blockers | {} generation blockers",
        dashboard.summary.blocked_templates,
        dashboard.summary.total_templates,
        dashboard.summary.publish_blocked,
        dashboard.summary.generation_blocked
    )
}

fn document_template_validation_approval_count(
    dashboard: &DocumentTemplateValidationDashboardResponse,
) -> usize {
    dashboard
        .templates
        .iter()
        .filter(|card| {
            card.approval_sla.is_some()
                || card
                    .issues
                    .iter()
                    .any(|issue| issue.kind.trim().eq_ignore_ascii_case("approval"))
        })
        .count()
}

fn document_template_active_count(records: &[DocumentTemplateRecord]) -> usize {
    records
        .iter()
        .filter(|record| {
            matches!(
                record.status.trim().to_ascii_lowercase().as_str(),
                "active" | "published"
            )
        })
        .count()
}

fn document_template_review_needed_count(records: &[DocumentTemplateRecord]) -> usize {
    records
        .iter()
        .filter(|record| {
            let status = record.status.trim().to_ascii_lowercase();
            let health = record
                .health_status
                .as_deref()
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            matches!(status.as_str(), "draft" | "needs_review")
                || matches!(health.as_str(), "needs_approval" | "needs_review")
        })
        .count()
}

fn document_template_generation_ready_count(
    dashboard: &DocumentTemplateValidationDashboardResponse,
    records: &[DocumentTemplateRecord],
) -> usize {
    let total = if dashboard.summary.total_templates == 0 {
        records.len()
    } else {
        dashboard.summary.total_templates
    };

    total.saturating_sub(dashboard.summary.generation_blocked)
}

fn document_template_validation_dashboard_badge(
    card: &DocumentTemplateValidationDashboardCard,
) -> &'static str {
    match (card.publish_blocked, card.generation_blocked) {
        (true, true) => "Publish and generation blocked",
        (true, false) => "Publish blocked",
        (false, true) => "Generation blocked",
        (false, false) => "Needs review",
    }
}

fn document_template_validation_dashboard_cards(
    dashboard: &DocumentTemplateValidationDashboardResponse,
) -> Vec<DocumentTemplateValidationDashboardViewCard> {
    dashboard
        .templates
        .iter()
        .map(|card| DocumentTemplateValidationDashboardViewCard {
            title: card.template_name.clone(),
            badge: document_template_validation_dashboard_badge(card).to_string(),
            health_status: card
                .health_status
                .as_ref()
                .map(|health| operator_label(&health.label))
                .unwrap_or_else(|| operator_label(&card.status)),
            issue_links: card
                .issues
                .iter()
                .map(|issue| (issue.message.clone(), issue.route.clone()))
                .collect(),
        })
        .collect()
}

fn document_template_company_branding_request(
    logo_url: &str,
    legal_name: &str,
    address: &str,
    phone: &str,
    email: &str,
    mc_number: &str,
    dot_number: &str,
    remittance_name: &str,
    remittance_email: &str,
    remittance_address: &str,
) -> DocumentTemplateBrandingRecord {
    DocumentTemplateBrandingRecord {
        logo_url: logo_url.trim().to_string(),
        legal_name: legal_name.trim().to_string(),
        address: address.trim().to_string(),
        phone: phone.trim().to_string(),
        email: email.trim().to_string(),
        mc_number: mc_number.trim().to_string(),
        dot_number: dot_number.trim().to_string(),
        remittance_name: remittance_name.trim().to_string(),
        remittance_email: remittance_email.trim().to_string(),
        remittance_address: remittance_address.trim().to_string(),
        identity_status: "current".to_string(),
    }
}

fn document_template_assignment_request(
    template_id: &str,
    document_type: &str,
    branch: Option<&str>,
) -> DocumentTemplateAssignmentSaveRequest {
    DocumentTemplateAssignmentSaveRequest {
        template_id: template_id.trim().to_string(),
        criteria: DocumentTemplateAssignmentCriteria {
            customer_id: None,
            carrier_id: None,
            load_type: None,
            mode: None,
            equipment: None,
            branch: branch
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
            service_type: None,
            commodity: None,
            lane: None,
            compliance_profile: None,
            effective_date: None,
            document_type: document_type
                .trim()
                .is_empty()
                .then(|| None)
                .unwrap_or_else(|| Some(document_type.trim().to_string())),
        },
        reason: None,
    }
}

fn document_template_clone_request(
    new_template_name: &str,
    source_draft: &DocumentTemplateEditorDraft,
    branding: Option<DocumentTemplateBrandingRecord>,
) -> DocumentTemplateCloneRequest {
    DocumentTemplateCloneRequest {
        new_template_name: new_template_name.trim().to_string(),
        source_draft: source_draft.clone(),
        branding,
        reason: None,
    }
}

fn document_template_required_document_mapping_request(
    template_id: &str,
    workflow_id: &str,
    workflow_name: &str,
    load_status: &str,
    customer_rule: Option<&str>,
    document_type: &str,
) -> DocumentTemplateRequiredDocumentMappingSaveRequest {
    DocumentTemplateRequiredDocumentMappingSaveRequest {
        workflow_id: workflow_id.trim().to_string(),
        workflow_name: workflow_name.trim().to_string(),
        template_id: template_id.trim().to_string(),
        load_status: load_status.trim().to_string(),
        customer_rule: customer_rule
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        document_type: document_type.trim().to_string(),
        required: true,
        active: true,
        reason: None,
    }
}

fn document_template_usage_record_request(
    load_id: &str,
    generated_document_id: &str,
    template_version: &str,
    document_type: &str,
) -> DocumentTemplateUsageRecordRequest {
    DocumentTemplateUsageRecordRequest {
        load_id: load_id.trim().to_string(),
        generated_document_id: generated_document_id.trim().to_string(),
        template_version: template_version.trim().to_string(),
        document_type: document_type.trim().to_string(),
    }
}

fn document_template_approval_request(
    template_type: &str,
    note: &str,
) -> DocumentTemplateApprovalRequest {
    DocumentTemplateApprovalRequest {
        template_type: template_type.trim().to_string(),
        action: None,
        note: note
            .trim()
            .is_empty()
            .then(|| None)
            .unwrap_or_else(|| Some(note.trim().to_string())),
        change_request_id: None,
        author_response: None,
        resolution_note: None,
    }
}

fn document_template_change_request_request(
    template_type: &str,
    note: &str,
    author_response: Option<&str>,
    resolution_note: Option<&str>,
) -> DocumentTemplateApprovalRequest {
    DocumentTemplateApprovalRequest {
        template_type: template_type.trim().to_string(),
        action: Some("request_changes".to_string()),
        note: document_template_optional_trimmed(note),
        change_request_id: None,
        author_response: author_response.and_then(document_template_optional_trimmed),
        resolution_note: resolution_note.and_then(document_template_optional_trimmed),
    }
}

fn document_template_optional_trimmed(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn document_template_approval_discussion_summary(status: &str, entry_count: usize) -> String {
    format!(
        "{} | {} discussion {}",
        operator_label(status),
        entry_count,
        if entry_count == 1 { "entry" } else { "entries" }
    )
}

fn document_template_minutes_label(minutes: u64) -> String {
    let hours = minutes / 60;
    let remaining_minutes = minutes % 60;
    match (hours, remaining_minutes) {
        (0, minutes) => format!("{minutes}m"),
        (hours, 0) => format!("{hours}h"),
        (hours, minutes) => format!("{hours}h {minutes}m"),
    }
}

fn document_template_approval_sla_summary(
    state: Option<&DocumentTemplateApprovalSlaState>,
) -> String {
    let Some(state) = state else {
        return "No approval SLA tracking".to_string();
    };
    let mut parts = Vec::new();
    if let Some(age) = state.approval_age_minutes {
        parts.push(format!(
            "Approval waiting {}",
            document_template_minutes_label(age)
        ));
    }
    if let Some(approver) = state
        .assigned_approver
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("Approver {approver}"));
    }
    if state.sla_breached {
        parts.push("SLA breached".to_string());
    } else if state.alert_required {
        parts.push("SLA alert".to_string());
    }
    if let Some(owner) = state
        .task_owner
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("Task owner {owner}"));
    }
    if parts.is_empty() {
        "No approval SLA tracking".to_string()
    } else {
        parts.join(" | ")
    }
}

fn document_template_table_row(record: &DocumentTemplateRecord) -> DocumentTemplateRow {
    DocumentTemplateRow {
        template_name: non_empty(&record.template_name, "Untitled template"),
        category: document_template_category_label(&record.category),
        status: operator_label(&record.status),
        health_status: document_template_health_status_label(record),
        version: non_empty(&record.version, "v1"),
        owner: record
            .owner
            .as_ref()
            .map(|value| non_empty(value, "Unassigned"))
            .unwrap_or_else(|| "Unassigned".to_string()),
        ownership_summary: document_template_ownership_summary(record),
        updated_at: compact_date(&record.updated_at),
        usage_count: record.usage_count.to_string(),
        assignment_health: document_template_assignment_health_label(record),
        next_action: document_template_next_action_label(record).to_string(),
    }
}

fn document_template_next_action_label(record: &DocumentTemplateRecord) -> &'static str {
    let status = record.status.trim().to_ascii_lowercase();
    let health_status = record
        .health_status
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let assignment_broken = record
        .assignment_health
        .as_ref()
        .map(|health| health.broken)
        .unwrap_or(false);

    if assignment_broken
        || matches!(
            health_status.as_str(),
            "blocked" | "broken_assignment" | "expired"
        )
    {
        "Resolve"
    } else if matches!(status.as_str(), "draft" | "pending_review" | "needs_review")
        || matches!(health_status.as_str(), "draft" | "needs_approval")
    {
        "Review"
    } else {
        "Inspect"
    }
}

fn document_template_health_status_label(record: &DocumentTemplateRecord) -> String {
    record
        .health_status
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| match value {
            "ready" => "Ready".to_string(),
            "draft" => "Draft".to_string(),
            "needs_approval" => "Needs Approval".to_string(),
            "blocked" => "Blocked".to_string(),
            "broken_assignment" => "Broken Assignment".to_string(),
            "deprecated" => "Deprecated".to_string(),
            "expired" => "Expired".to_string(),
            _ => operator_label(value),
        })
        .unwrap_or_else(|| operator_label(&record.status))
}

fn document_template_assignment_health_label(record: &DocumentTemplateRecord) -> String {
    match record.assignment_health.as_ref() {
        Some(health) if health.broken => "Broken assignment".to_string(),
        Some(_) => "Assignment OK".to_string(),
        None => "Not checked".to_string(),
    }
}

fn document_template_ownership_summary(record: &DocumentTemplateRecord) -> String {
    let mut parts = Vec::new();
    if let Some(backup_owner) = record
        .backup_owner
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("Backup {backup_owner}"));
    }
    if let Some(reviewer) = record
        .reviewer
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("Reviewer {reviewer}"));
    }
    if let Some(approver) = record
        .approver
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("Approver {approver}"));
    }

    if parts.is_empty() {
        "No backup, reviewer, or approver assigned".to_string()
    } else {
        parts.join(" | ")
    }
}

fn document_template_inspector_section(
    label: &str,
    value: impl Into<String>,
    route: Option<String>,
) -> DocumentTemplateInspectorSection {
    DocumentTemplateInspectorSection {
        label: label.to_string(),
        value: value.into(),
        route,
    }
}

fn document_template_usage_summary(usage_count: u32) -> String {
    match usage_count {
        1 => "1 generated document".to_string(),
        count => format!("{count} generated documents"),
    }
}

fn push_document_template_inspector_action(
    actions: &mut Vec<DocumentTemplateInspectorAction>,
    user_permissions: &[String],
    label: &str,
    action: &'static str,
    route: String,
) {
    if document_template_action_enabled(user_permissions, action) {
        actions.push(DocumentTemplateInspectorAction {
            label: label.to_string(),
            action,
            route,
        });
    }
}

fn document_template_inspector_actions(
    record: &DocumentTemplateRecord,
    user_permissions: &[String],
) -> Vec<DocumentTemplateInspectorAction> {
    let mut actions = Vec::new();
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Detail",
        "view",
        document_template_detail_route(&record.id),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Preview",
        "view",
        document_template_preview_route(&record.id),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Edit",
        "edit",
        document_template_detail_browser_route(&record.id),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Generate PDF",
        "generate",
        document_template_pdf_generation_route(&record.id),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Analytics",
        "analytics",
        document_template_analytics_route(&record.id),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Impact Review",
        "rollback",
        document_template_impact_review_route(&record.id),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Clause Library",
        "edit",
        document_template_clauses_route().to_string(),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Preview Compare",
        "view",
        document_template_preview_compare_route(&record.id),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Deprecation",
        "archive",
        document_template_deprecation_route(&record.id),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Migration",
        "rollback",
        document_template_migration_route(&record.id),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Performance Guard",
        "test_render",
        document_template_render_performance_route(&record.id),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Data Quality",
        "analytics",
        document_template_data_quality_route().to_string(),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Type Gates",
        "publish",
        document_template_type_gates_route().to_string(),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Duplicate Review",
        "edit",
        document_template_duplicate_candidates_route().to_string(),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Legal Brand",
        "publish",
        document_template_legal_brand_route(&record.id),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Production Gate",
        "publish",
        document_template_production_gate_route().to_string(),
    );
    if !record.status.trim().eq_ignore_ascii_case("active") {
        push_document_template_inspector_action(
            &mut actions,
            user_permissions,
            "Publish",
            "publish",
            document_template_state_route(&record.id),
        );
    }
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Archive",
        "archive",
        document_template_state_route(&record.id),
    );
    push_document_template_inspector_action(
        &mut actions,
        user_permissions,
        "Clone",
        "create",
        document_template_clone_route(&record.id),
    );
    actions
}

fn document_template_inspector_state(
    selected: Option<&DocumentTemplateRecord>,
    user_permissions: &[String],
) -> DocumentTemplateInspectorState {
    let Some(record) = selected else {
        return DocumentTemplateInspectorState {
            title: "Select a template".to_string(),
            empty_message: Some(
                "Choose a template from the library to inspect governance, output readiness, and operator actions before editing or generation."
                    .to_string(),
            ),
            empty_guidance: vec![
                "Versions",
                "Dependencies",
                "Assignments",
                "Usage",
                "Approvals",
                "Audit",
                "Preview",
                "Exports",
            ],
            sections: Vec::new(),
            actions: Vec::new(),
        };
    };

    let row = document_template_table_row(record);
    let sections = vec![
        document_template_inspector_section("Template", row.template_name, None),
        document_template_inspector_section("Type", row.category, None),
        document_template_inspector_section("Status", row.status, None),
        document_template_inspector_section("Owner", row.owner, None),
        document_template_inspector_section("Ownership", row.ownership_summary, None),
        document_template_inspector_section(
            "Versions",
            record.version.clone(),
            Some(document_template_versions_route(&record.id)),
        ),
        document_template_inspector_section(
            "Dependencies",
            "Required document and shared component checks",
            Some(document_template_archive_dependency_route(&record.id)),
        ),
        document_template_inspector_section(
            "Assignments",
            record
                .assignment_health
                .as_ref()
                .and_then(|health| health.reason.clone())
                .unwrap_or_else(|| "Default assignment rules".to_string()),
            Some(document_template_assignments_route().to_string()),
        ),
        document_template_inspector_section(
            "Assignment health",
            record
                .assignment_health
                .as_ref()
                .and_then(|health| health.reason.clone())
                .unwrap_or_else(|| document_template_assignment_health_label(record)),
            record
                .assignment_health
                .as_ref()
                .and_then(|health| health.route.clone()),
        ),
        document_template_inspector_section(
            "Usage",
            document_template_usage_summary(record.usage_count),
            Some(document_template_usage_route(&record.id)),
        ),
        document_template_inspector_section(
            "Analytics",
            "Usage trends, render failures, stale templates, and override frequency",
            Some(document_template_analytics_route(&record.id)),
        ),
        document_template_inspector_section(
            "Rollback impact",
            "Generated documents, active flows, packets, customers, carriers, and scheduled jobs",
            Some(document_template_impact_review_route(&record.id)),
        ),
        document_template_inspector_section(
            "Clause library",
            "Reusable legal, operational, billing, claims, compliance, and signature clauses",
            Some(document_template_clauses_route().to_string()),
        ),
        document_template_inspector_section(
            "Clause insertion",
            "Approved, compatible, current, and audited clause insertion",
            Some(document_template_clause_insert_route(&record.id)),
        ),
        document_template_inspector_section(
            "Conditional governance",
            "Safe rules, sample data, selected records, fallback behavior, and render output",
            Some(document_template_condition_governance_route(&record.id)),
        ),
        document_template_inspector_section(
            "Signature governance",
            "Signer roles, required signatures, optional signatures, order, date rules, and audit",
            Some(document_template_signature_governance_route(&record.id)),
        ),
        document_template_inspector_section(
            "Preview compare",
            "Changed clauses, variables, redactions, page count, signatures, terms, layout, and risk",
            Some(document_template_preview_compare_route(&record.id)),
        ),
        document_template_inspector_section(
            "Dependency map",
            "Packets, customers, carriers, lanes, document types, workflows, jobs, and rules",
            Some(document_template_dependency_map_route(&record.id)),
        ),
        document_template_inspector_section(
            "Deprecation workflow",
            "Replacement, effective date, owner, affected workflows, migration, and lineage",
            Some(document_template_deprecation_route(&record.id)),
        ),
        document_template_inspector_section(
            "Migration tool",
            "Preview, affected records, rollback plan, approval, audit history, and lineage",
            Some(document_template_migration_route(&record.id)),
        ),
        document_template_inspector_section(
            "Performance guard",
            "Timeouts, payload limits, page limits, asset limits, and safe degraded states",
            Some(document_template_render_performance_route(&record.id)),
        ),
        document_template_inspector_section(
            "Data quality",
            "Approvals, variables, legal terms, duplicates, render failures, rules, deprecation, and lineage",
            Some(document_template_data_quality_route().to_string()),
        ),
        document_template_inspector_section(
            "Type gates",
            "BOL, labels, rate confirmation, invoice, claim, compliance, customer, carrier, LTL, and custom gates",
            Some(document_template_type_gates_route().to_string()),
        ),
        document_template_inspector_section(
            "Duplicate review",
            "Names, scopes, variables, and selection rules",
            Some(document_template_duplicate_candidates_route().to_string()),
        ),
        document_template_inspector_section(
            "Legal brand",
            "Logo, legal terms, footer, disclaimers, signatures, and customer language",
            Some(document_template_legal_brand_route(&record.id)),
        ),
        document_template_inspector_section(
            "Localization",
            "Date, time, currency, unit, address, timezone, and phone formatting",
            Some(document_template_localization_route(&record.id)),
        ),
        document_template_inspector_section(
            "Failure matrix",
            "Empty, loading, degraded, unauthorized, forbidden, conflict, render failure, unavailable, and stale-source states",
            Some(document_template_failure_matrix_route().to_string()),
        ),
        document_template_inspector_section(
            "Visual contract",
            "List, editor, preview, validation, versions, approval, usage, and actions",
            Some(document_template_visual_contract_route().to_string()),
        ),
        document_template_inspector_section(
            "Accessibility",
            "Keyboard, focus, contrast, labels, reduced motion, and validation announcements",
            Some(document_template_accessibility_route().to_string()),
        ),
        document_template_inspector_section(
            "Post-deploy smoke",
            "Deployed route coverage and release evidence",
            Some(document_template_post_deploy_smoke_route().to_string()),
        ),
        document_template_inspector_section(
            "Production gate",
            "Final production acceptance evidence",
            Some(document_template_production_gate_route().to_string()),
        ),
        document_template_inspector_section(
            "Approvals",
            format!(
                "Reviewer {} | Approver {}",
                record.reviewer.as_deref().unwrap_or("Unassigned"),
                record.approver.as_deref().unwrap_or("Unassigned")
            ),
            Some(document_template_approval_route(&record.id)),
        ),
        document_template_inspector_section(
            "Audit",
            format!("Updated {}", row.updated_at),
            Some(document_template_detail_browser_route(&record.id)),
        ),
    ];

    DocumentTemplateInspectorState {
        title: record.template_name.clone(),
        empty_message: None,
        empty_guidance: Vec::new(),
        sections,
        actions: document_template_inspector_actions(record, user_permissions),
    }
}

fn document_template_category_label(value: &str) -> String {
    DOCUMENT_TEMPLATE_CATEGORIES
        .iter()
        .find(|(category, _)| *category == value.trim())
        .map(|(_, label)| (*label).to_string())
        .unwrap_or_else(|| "Unknown".to_string())
}

fn non_empty(value: &str, fallback: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        fallback.to_string()
    } else {
        value.to_string()
    }
}

fn operator_label(value: &str) -> String {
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

fn compact_date(value: &str) -> String {
    value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .replace('T', " ")
        .replace('Z', "")
}

fn document_template_editor_storage_key(template_id: &str) -> String {
    let template_id = template_id.trim();
    let template_id = if template_id.is_empty() {
        "new"
    } else {
        template_id
    };
    format!("sabertms.document-templates.editor-draft.{template_id}")
}

fn encode_document_template_editor_draft(draft: &DocumentTemplateEditorDraft) -> String {
    serde_json::to_string(draft).unwrap_or_else(|_| "{}".to_string())
}

fn decode_document_template_editor_draft(value: &str) -> Option<DocumentTemplateEditorDraft> {
    serde_json::from_str(value).ok()
}

fn document_template_editor_is_empty(draft: &DocumentTemplateEditorDraft) -> bool {
    [
        &draft.template_body,
        &draft.header,
        &draft.footer,
        &draft.logo_url,
        &draft.signature_blocks,
        &draft.page_settings,
        &draft.terms,
    ]
    .iter()
    .all(|value| value.trim().is_empty())
}

fn save_document_template_editor_draft(template_id: &str, draft: &DocumentTemplateEditorDraft) {
    let Some(storage) = web_sys::window()
        .and_then(|window| window.session_storage().ok())
        .flatten()
    else {
        return;
    };

    let key = document_template_editor_storage_key(template_id);
    if document_template_editor_is_empty(draft) {
        let _ = storage.remove_item(&key);
    } else {
        let _ = storage.set_item(&key, &encode_document_template_editor_draft(draft));
    }
}

fn load_document_template_editor_draft(template_id: &str) -> DocumentTemplateEditorDraft {
    web_sys::window()
        .and_then(|window| window.session_storage().ok())
        .flatten()
        .and_then(|storage| {
            storage
                .get_item(&document_template_editor_storage_key(template_id))
                .ok()
        })
        .flatten()
        .and_then(|value| decode_document_template_editor_draft(&value))
        .unwrap_or_default()
}

fn document_template_merge_field_groups() -> Vec<&'static str> {
    let mut groups = Vec::new();
    for (group, _, _) in DOCUMENT_TEMPLATE_MERGE_FIELDS {
        if !groups.contains(&group) {
            groups.push(group);
        }
    }
    groups
}

fn document_template_merge_field_insert_token(value: &str) -> Option<String> {
    DOCUMENT_TEMPLATE_MERGE_FIELDS
        .iter()
        .any(|(_, field_value, _)| *field_value == value.trim())
        .then(|| format!("{{{{{}}}}}", value.trim()))
}

fn document_template_merge_field_validation_messages(
    draft: &DocumentTemplateEditorDraft,
) -> Vec<String> {
    let fields = document_template_merge_fields_used(draft);
    let mut messages = Vec::new();

    for field in required_merge_fields_for_template_type(&draft.template_type) {
        if !fields.iter().any(|used| used == field) {
            messages.push(format!(
                "{} is required for {} templates.",
                document_template_merge_field_label(field),
                document_template_category_label(&draft.template_type)
            ));
        }
    }

    for field in &fields {
        if !DOCUMENT_TEMPLATE_MERGE_FIELDS
            .iter()
            .any(|(_, value, _)| *value == field)
        {
            messages.push(format!("Merge field {field} is not approved."));
        }
    }

    messages
}

fn document_template_merge_fields_used(draft: &DocumentTemplateEditorDraft) -> Vec<String> {
    [
        draft.template_body.as_str(),
        draft.header.as_str(),
        draft.footer.as_str(),
        draft.terms.as_str(),
    ]
    .iter()
    .flat_map(|text| document_template_text_merge_fields(text))
    .collect()
}

fn document_template_text_merge_fields(text: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let after_start = &rest[start + 2..];
        let Some(end) = after_start.find("}}") else {
            fields.push(after_start.trim().to_string());
            break;
        };
        fields.push(after_start[..end].trim().to_string());
        rest = &after_start[end + 2..];
    }
    fields
}

fn required_merge_fields_for_template_type(template_type: &str) -> &'static [&'static str] {
    match template_type {
        "rate_confirmation" => &["load.number", "carrier.name", "pricing.total_rate"],
        "bol" => &[
            "load.number",
            "stop.pickup_city",
            "stop.delivery_city",
            "customer.name",
        ],
        "invoice" => &[
            "load.number",
            "customer.name",
            "pricing.total_rate",
            "company.legal_name",
        ],
        "pod_request" => &["load.number", "customer.name"],
        _ => &[],
    }
}

fn document_template_merge_field_label(field: &str) -> String {
    DOCUMENT_TEMPLATE_MERGE_FIELDS
        .iter()
        .find(|(_, value, _)| *value == field)
        .map(|(_, _, label)| (*label).to_string())
        .unwrap_or_else(|| field.to_string())
}

#[component]
pub fn DocumentTemplatesPage() -> impl IntoView {
    let selected_sort = create_rw_signal(TemplateSort::UpdatedDesc);
    let library_filters = create_rw_signal(read_document_template_library_filters_from_url());
    let user_permissions = create_rw_signal(Vec::<String>::new());
    let selected_template_ids = create_rw_signal(Vec::<String>::new());
    let bulk_action = create_rw_signal("validate".to_string());
    let bulk_owner = create_rw_signal(String::new());
    let bulk_reason = create_rw_signal(String::new());
    let bulk_result = create_rw_signal(None::<String>);
    let validation_dashboard =
        create_rw_signal(DocumentTemplateValidationDashboardResponse::default());
    let templates = create_rw_signal(Vec::<DocumentTemplateRecord>::new());
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let initial_template_id =
        read_document_template_selected_id_from_url().unwrap_or_else(|| "new".to_string());
    let active_template_id = create_rw_signal(initial_template_id.clone());
    let editor_draft = create_rw_signal(load_document_template_editor_draft(&initial_template_id));
    let preview_load_id = create_rw_signal(String::new());
    let preview_recipient_mode = create_rw_signal("internal".to_string());
    let preview_body = create_rw_signal(None::<String>);
    let preview_missing_messages = create_rw_signal(Vec::<String>::new());
    let preview_error = create_rw_signal(None::<String>);
    let generated_pdf = create_rw_signal(None::<String>);
    let pdf_error = create_rw_signal(None::<String>);
    let exported_docx = create_rw_signal(None::<String>);
    let docx_error = create_rw_signal(None::<String>);

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get("/api/auth/session").send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<DocumentTemplateSessionResponse>().await {
                        user_permissions.try_set(
                            session
                                .user
                                .map(|user| user.permissions)
                                .unwrap_or_default(),
                        );
                    }
                }
            }
        });
    });

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get(document_template_validation_dashboard_route())
                .send()
                .await
            {
                if response.ok() {
                    if let Ok(body) = response
                        .json::<DocumentTemplateValidationDashboardResponse>()
                        .await
                    {
                        validation_dashboard.set(body);
                    }
                }
            }
        });
    });

    create_effect(move |_| {
        let sort = selected_sort.get();
        let filters = library_filters.get();
        loading.set(true);
        error.set(None);
        update_document_template_library_browser_url(sort, &filters);

        spawn_local(async move {
            match Request::get(&document_template_library_route_with_filters(
                sort, &filters,
            ))
            .send()
            .await
            {
                Ok(response) if response.ok() => {
                    match response.json::<DocumentTemplateListResponse>().await {
                        Ok(body) => templates.set(body.templates),
                        Err(_) => error.set(Some("Template library unavailable".to_string())),
                    }
                }
                Ok(response) => error.set(Some(if response.status() == 403 {
                    "Template library not permitted".to_string()
                } else {
                    "Template library unavailable".to_string()
                })),
                Err(_) => error.set(Some("Template library unavailable".to_string())),
            }

            loading.set(false);
        });
    });

    view! {
        <section class="feature-page enterprise-route-shell phase5-route-aligned phase5-documents-route document-templates-page">
            <header class="feature-header documents-workspace-header">
                <div>
                    <p class="eyebrow">"Documents Workspace"</p>
                    <h1>"Document Templates"</h1>
                    <p class="documents-workspace-subtitle">"Reusable document language, merge fields, approvals, generation checks, and customer-ready packets."</p>
                    <nav class="documents-workspace-switcher" aria-label="Documents workspace sections">
                        <a href="/documents">"Library"</a>
                        <a class="active" href="/document-templates" aria-current="page">"Templates"</a>
                    </nav>
                </div>
                <button class="primary-action" type="button">"New Template"</button>
            </header>

            <section class="feature-layout">
                <section class="work-area">
                    <nav class="queue-tabs" aria-label="Document template libraries">
                        {TABS.iter().enumerate().map(|(index, tab)| view! {
                            <button type="button" class:active=move || index == 0>{*tab}</button>
                        }).collect_view()}
                    </nav>
                    <section class="document-template-state-strip" aria-label="Template library state summary">
                        <article class="document-template-state-card document-template-state-card-active">
                            <span>"Active templates"</span>
                            <strong>{move || document_template_active_count(&templates.get())}</strong>
                        </article>
                        <article class="document-template-state-card document-template-state-card-blocked">
                            <span>"Blocked templates"</span>
                            <strong>{move || validation_dashboard.get().summary.blocked_templates}</strong>
                        </article>
                        <article class="document-template-state-card document-template-state-card-review">
                            <span>"Review needed"</span>
                            <strong>{move || document_template_review_needed_count(&templates.get())}</strong>
                        </article>
                        <article class="document-template-state-card document-template-state-card-ready">
                            <span>"Generation ready"</span>
                            <strong>{move || {
                                let dashboard = validation_dashboard.get();
                                let records = templates.get();
                                document_template_generation_ready_count(&dashboard, &records)
                            }}</strong>
                        </article>
                    </section>
                    <div class="document-template-filter-bar" aria-label="Template filters">
                        <input
                            type="search"
                            aria-label="Search templates"
                            placeholder="Search templates"
                            prop:value=move || library_filters.get().query
                            on:input=move |event| {
                                let value = event_target_value(&event);
                                library_filters.update(|filters| filters.query = value);
                            }
                        />
                        <select
                            aria-label="Template type"
                            prop:value=move || library_filters.get().template_type
                            on:change=move |event| {
                                let value = event_target_value(&event);
                                library_filters.update(|filters| filters.template_type = value);
                            }
                        >
                            <option value="">"All types"</option>
                            {DOCUMENT_TEMPLATE_CATEGORIES.iter().map(|(value, label)| view! {
                                <option value=*value>{*label}</option>
                            }).collect_view()}
                        </select>
                        <select
                            aria-label="Template status"
                            prop:value=move || library_filters.get().status
                            on:change=move |event| {
                                let value = event_target_value(&event);
                                library_filters.update(|filters| filters.status = value);
                            }
                        >
                            <option value="">"All statuses"</option>
                            <option value="draft">"Draft"</option>
                            <option value="active">"Active"</option>
                            <option value="published">"Published"</option>
                            <option value="archived">"Archived"</option>
                            <option value="retired">"Retired"</option>
                        </select>
                        <input
                            type="text"
                            aria-label="Template owner"
                            placeholder="Owner"
                            prop:value=move || library_filters.get().owner
                            on:input=move |event| {
                                let value = event_target_value(&event);
                                library_filters.update(|filters| filters.owner = value);
                            }
                        />
                        <input
                            type="text"
                            aria-label="Template customer"
                            placeholder="Customer"
                            prop:value=move || library_filters.get().customer
                            on:input=move |event| {
                                let value = event_target_value(&event);
                                library_filters.update(|filters| filters.customer = value);
                            }
                        />
                        <details class="document-template-more-filters">
                            <summary>"More filters"</summary>
                            <div class="document-template-more-filters-panel">
                                <input
                                    type="text"
                                    aria-label="Template carrier"
                                    placeholder="Carrier"
                                    prop:value=move || library_filters.get().carrier
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        library_filters.update(|filters| filters.carrier = value);
                                    }
                                />
                                <input
                                    type="text"
                                    aria-label="Template branch"
                                    placeholder="Branch"
                                    prop:value=move || library_filters.get().branch
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        library_filters.update(|filters| filters.branch = value);
                                    }
                                />
                                <select
                                    aria-label="Template usage"
                                    prop:value=move || library_filters.get().usage
                                    on:change=move |event| {
                                        let value = event_target_value(&event);
                                        library_filters.update(|filters| filters.usage = value);
                                    }
                                >
                                    <option value="">"Any usage"</option>
                                    <option value="used">"Used"</option>
                                    <option value="unused">"Unused"</option>
                                </select>
                                <select
                                    aria-label="Template approval state"
                                    prop:value=move || library_filters.get().approval_state
                                    on:change=move |event| {
                                        let value = event_target_value(&event);
                                        library_filters.update(|filters| filters.approval_state = value);
                                    }
                                >
                                    <option value="">"Any approval"</option>
                                    <option value="approved">"Approved"</option>
                                    <option value="pending">"Pending"</option>
                                    <option value="required">"Required"</option>
                                    <option value="rejected">"Rejected"</option>
                                    <option value="not_required">"Not required"</option>
                                </select>
                                <select
                                    aria-label="Template updated time"
                                    prop:value=move || library_filters.get().updated
                                    on:change=move |event| {
                                        let value = event_target_value(&event);
                                        library_filters.update(|filters| filters.updated = value);
                                    }
                                >
                                    <option value="">"Any update"</option>
                                    <option value="today">"Today"</option>
                                    <option value="last_7_days">"Last 7 days"</option>
                                    <option value="last_30_days">"Last 30 days"</option>
                                    <option value="older_30_days">"Older than 30 days"</option>
                                </select>
                            </div>
                        </details>
                    </div>
                    <div class="grid-header">
                        <h2>"Template Library"</h2>
                        <div class="grid-tools">
                            {SORTABLE_DOCUMENT_TEMPLATE_COLUMNS.iter().map(|(label, sort)| {
                                let sort = *sort;
                                view! {
                                    <button
                                        type="button"
                                        class:active=move || selected_sort.get() == sort
                                        on:click=move |_| selected_sort.set(sort)
                                    >
                                        {*label}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                    <section class="document-template-validation-dashboard document-template-validation-strip" aria-label="Template validation status strip">
                        <article class="document-template-validation-strip-card">
                            <span>"Templates"</span>
                            <strong>{move || validation_dashboard.get().summary.total_templates}</strong>
                        </article>
                        <article class="document-template-validation-strip-card document-template-validation-strip-card-publish">
                            <span>"Publish Blockers"</span>
                            <strong>{move || validation_dashboard.get().summary.publish_blocked}</strong>
                        </article>
                        <article class="document-template-validation-strip-card document-template-validation-strip-card-generation">
                            <span>"Generation Blockers"</span>
                            <strong>{move || validation_dashboard.get().summary.generation_blocked}</strong>
                        </article>
                        <article class="document-template-validation-strip-card document-template-validation-strip-card-approval">
                            <span>"Approvals"</span>
                            <strong>{move || document_template_validation_approval_count(&validation_dashboard.get())}</strong>
                        </article>
                    </section>
                    <div class="document-template-bulk-bar" aria-label="Bulk template actions">
                        {move || {
                            let selected_count = selected_template_ids.get().len();
                            if selected_count == 0 {
                                view! {
                                    <span class="document-template-selection-empty">"Select templates to enable bulk actions"</span>
                                }.into_view()
                            } else {
                                view! {
                                    <div class="document-template-selection-actions document-template-selection-actions-ready">
                                        <span>{format!("{selected_count} selected")}</span>
                                        <select
                                            aria-label="Bulk action"
                                            prop:value=move || bulk_action.get()
                                            on:change=move |event| bulk_action.set(event_target_value(&event))
                                        >
                                            {move || document_template_bulk_action_options(&user_permissions.get())
                                                .into_iter()
                                                .map(|option| view! {
                                                    <option value=option.action>{option.label}</option>
                                                })
                                                .collect_view()}
                                        </select>
                                        <input
                                            type="text"
                                            aria-label="Bulk owner"
                                            placeholder="Owner"
                                            prop:value=move || bulk_owner.get()
                                            on:input=move |event| bulk_owner.set(event_target_value(&event))
                                        />
                                        <input
                                            type="text"
                                            aria-label="Bulk reason"
                                            placeholder="Reason"
                                            prop:value=move || bulk_reason.get()
                                            on:input=move |event| bulk_reason.set(event_target_value(&event))
                                        />
                                        <button
                                            type="button"
                                            on:click=move |_| {
                                                let selected_ids = selected_template_ids.get();
                                                let selected = templates
                                                    .get()
                                                    .into_iter()
                                                    .filter(|template| selected_ids.iter().any(|id| id == &template.id))
                                                    .collect::<Vec<_>>();
                                                if selected.is_empty() {
                                                    bulk_result.set(Some("Select templates before running a bulk action.".to_string()));
                                                    return;
                                                }
                                                let (route, request) = document_template_bulk_action_request(
                                                    &bulk_action.get(),
                                                    &selected,
                                                    Some(&bulk_owner.get()),
                                                    Some(&bulk_reason.get()),
                                                );
                                                spawn_local(async move {
                                                    let builder = match Request::post(&route).json(&request) {
                                                        Ok(builder) => builder,
                                                        Err(_) => {
                                                            bulk_result.set(Some("Bulk action unavailable".to_string()));
                                                            return;
                                                        }
                                                    };
                                                    match builder.send().await {
                                                        Ok(response) if response.ok() => {
                                                            match response.json::<DocumentTemplateBulkActionResponse>().await {
                                                                Ok(body) => bulk_result.set(Some(document_template_bulk_result_message(&body))),
                                                                Err(_) => bulk_result.set(Some("Bulk action unavailable".to_string())),
                                                            }
                                                        }
                                                        Ok(_) => bulk_result.set(Some("Bulk action unavailable".to_string())),
                                                        Err(_) => bulk_result.set(Some("Bulk action unavailable".to_string())),
                                                    }
                                                });
                                            }
                                        >
                                            "Run"
                                        </button>
                                    </div>
                                }.into_view()
                            }
                        }}
                        {move || bulk_result.get().map(|message| view! {
                            <span class="document-template-bulk-result">{message}</span>
                        })}
                    </div>
                    <div class="table-wrap document-template-library-wrap">
                        <table class="document-template-library-table">
                            <thead>
                                <tr>
                                    {DOCUMENT_TEMPLATE_LIBRARY_COLUMNS.iter().map(|column| view! {
                                        <th>{*column}</th>
                                    }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    if loading.get() {
                                        view! {
                                            <tr>
                                                <td colspan=DOCUMENT_TEMPLATE_LIBRARY_COLUMNS.len().to_string() class="empty-row">"Loading templates"</td>
                                            </tr>
                                        }.into_view()
                                    } else if let Some(message) = error.get() {
                                        view! {
                                            <tr>
                                                <td colspan=DOCUMENT_TEMPLATE_LIBRARY_COLUMNS.len().to_string() class="empty-row">{message}</td>
                                            </tr>
                                        }.into_view()
                                    } else if templates.get().is_empty() {
                                        view! {
                                            <tr>
                                                <td colspan=DOCUMENT_TEMPLATE_LIBRARY_COLUMNS.len().to_string() class="empty-row">"No templates"</td>
                                            </tr>
                                        }.into_view()
                                    } else {
                                        templates.get().into_iter().map(|record| {
                                            let row = document_template_table_row(&record);
                                            let record_id = record.id.clone();
                                            view! {
                                                <tr data-template-id=record_id.clone()>
                                                    <td class="document-template-name">
                                                        <div class="document-template-table-primary-cell">
                                                            <input
                                                                type="checkbox"
                                                                aria-label=format!("Select {}", row.template_name)
                                                                prop:checked={
                                                                    let checked_record_id = record_id.clone();
                                                                    move || selected_template_ids.get().iter().any(|id| id == &checked_record_id)
                                                                }
                                                                on:change={
                                                                    let record_id = record_id.clone();
                                                                    move |event| {
                                                                        let checked = event_target_checked(&event);
                                                                        selected_template_ids.update(|ids| {
                                                                            if checked {
                                                                                if !ids.iter().any(|id| id == &record_id) {
                                                                                    ids.push(record_id.clone());
                                                                                }
                                                                            } else {
                                                                                ids.retain(|id| id != &record_id);
                                                                            }
                                                                        });
                                                                    }
                                                                }
                                                            />
                                                            <button
                                                                type="button"
                                                                class="document-template-row-button"
                                                                on:click={
                                                                    let record_id = record_id.clone();
                                                                    move |_| {
                                                                        active_template_id.set(record_id.clone());
                                                                        editor_draft.set(load_document_template_editor_draft(&record_id));
                                                                    }
                                                                }
                                                            >
                                                                {row.template_name}
                                                            </button>
                                                        </div>
                                                    </td>
                                                    <td>{row.category}</td>
                                                    <td><span class="document-template-status">{row.status}</span></td>
                                                    <td>{row.version}</td>
                                                    <td>{row.owner}</td>
                                                    <td class="document-template-usage">{row.usage_count}</td>
                                                    <td>{row.updated_at}</td>
                                                    <td>
                                                        <button
                                                            type="button"
                                                            class="document-template-next-action"
                                                            on:click={
                                                                let record_id = record_id.clone();
                                                                move |_| {
                                                                    active_template_id.set(record_id.clone());
                                                                    editor_draft.set(load_document_template_editor_draft(&record_id));
                                                                }
                                                            }
                                                        >
                                                            {row.next_action}
                                                        </button>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view().into_view()
                                    }
                                }}
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector">
                    {move || {
                        let selected = templates
                            .get()
                            .into_iter()
                            .find(|template| template.id == active_template_id.get());
                        let inspector = document_template_inspector_state(
                            selected.as_ref(),
                            &user_permissions.get(),
                        );

                        view! {
                            <div class="document-template-inspector-panel">
                                <div class="inspector-header">
                                    <p class="eyebrow">"Inspector"</p>
                                    <h2>{inspector.title.clone()}</h2>
                                </div>
                                {if let Some(message) = inspector.empty_message.clone() {
                                    view! {
                                        <div class="document-template-inspector-empty">
                                            <p>{message}</p>
                                            <div class="document-template-inspector-empty-guide" aria-label="Template selection guidance">
                                                {inspector.empty_guidance.iter().map(|item| view! {
                                                    <span>{*item}</span>
                                                }).collect_view()}
                                            </div>
                                        </div>
                                    }.into_view()
                                } else {
                                    view! {
                                        <dl class="inspector-list document-template-inspector-list">
                                            {inspector.sections.iter().map(|section| {
                                                let route = section.route.clone();
                                                view! {
                                                    <div>
                                                        <dt>{section.label.clone()}</dt>
                                                        <dd>
                                                            {if let Some(route) = route {
                                                                view! {
                                                                    <a href=route>{section.value.clone()}</a>
                                                                }.into_view()
                                                            } else {
                                                                view! {
                                                                    <span>{section.value.clone()}</span>
                                                                }.into_view()
                                                            }}
                                                        </dd>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </dl>
                                    }.into_view()
                                }}
                                {if inspector.actions.is_empty() {
                                    view! {}.into_view()
                                } else {
                                    view! {
                                        <div class="document-template-inspector-actions" aria-label="Template actions">
                                            {inspector.actions.iter().map(|action| view! {
                                                <a href=action.route.clone() data-action=action.action>{action.label.clone()}</a>
                                            }).collect_view()}
                                        </div>
                                    }.into_view()
                                }}
                            </div>
                        }
                    }}
                    <section class="document-template-editor" aria-label="Template editor">
                        {move || {
                            if active_template_id.get().trim().is_empty() {
                                view! {
                                    <div class="document-template-editor-empty" aria-label="Template editor waiting for selection">
                                        <p class="eyebrow">"Template workspace"</p>
                                        <h3>"Select a template to edit or generate"</h3>
                                        <p>
                                            "Preview, PDF generation, DOCX export, body, header, footer, terms, and merge-field controls stay hidden until a template is selected."
                                        </p>
                                    </div>
                                }.into_view()
                            } else {
                                view! {
                                    <div class="document-template-selected-workflow">
                        <section class="document-template-editor-parts" aria-label="Template parts">
                            <div>
                                <p class="eyebrow">"Template parts"</p>
                                <h3>"Editor sections"</h3>
                                <span>"Metadata, body, branding, signatures, page setup, and legal terms stay with the selected template."</span>
                            </div>
                            <div class="document-template-editor-bar" aria-label="Template editor controls">
                                {DOCUMENT_TEMPLATE_EDITOR_CONTROLS.iter().map(|control| view! {
                                    <button type="button">{*control}</button>
                                }).collect_view()}
                                <select
                                    aria-label="Insert merge field"
                                    on:change=move |event| {
                                        let value = event_target_value(&event);
                                        if let Some(token) = document_template_merge_field_insert_token(&value) {
                                            editor_draft.update(|draft| {
                                                if !draft.template_body.ends_with(' ') && !draft.template_body.is_empty() {
                                                    draft.template_body.push(' ');
                                                }
                                                draft.template_body.push_str(&token);
                                            });
                                            save_document_template_editor_draft(&active_template_id.get(), &editor_draft.get());
                                        }
                                    }
                                >
                                    <option value="">"Merge field"</option>
                                    {DOCUMENT_TEMPLATE_MERGE_FIELDS.iter().map(|(group, value, label)| view! {
                                        <option value=*value>{format!("{group} / {label}")}</option>
                                    }).collect_view()}
                                </select>
                            </div>
                            <div class="document-template-editor-metadata" aria-label="Template metadata">
                                <span>"Metadata"</span>
                                <span>{move || active_template_id.get()}</span>
                            </div>
                        </section>
                        <div class="document-template-preview-controls">
                            <label>
                                <span>"Load ID"</span>
                                <input
                                    prop:value=move || preview_load_id.get()
                                    on:input=move |event| preview_load_id.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Recipient"</span>
                                <select
                                    aria-label="Preview recipient"
                                    prop:value=move || preview_recipient_mode.get()
                                    on:change=move |event| preview_recipient_mode.set(event_target_value(&event))
                                >
                                    {DOCUMENT_TEMPLATE_PREVIEW_RECIPIENT_MODES.iter().map(|(value, label)| view! {
                                        <option value=*value>{*label}</option>
                                    }).collect_view()}
                                </select>
                            </label>
                            <button
                                type="button"
                                on:click=move |_| {
                                    let load_id = preview_load_id.get();
                                    if load_id.trim().is_empty() {
                                        preview_error.set(Some("Select a load before previewing".to_string()));
                                        preview_body.set(None);
                                        preview_missing_messages.set(Vec::new());
                                        return;
                                    }

                                    let template_id = active_template_id.get();
                                    let draft = editor_draft.get();
                                    let recipient_mode = preview_recipient_mode.get();
                                    let (route, request) = document_template_preview_request_for_recipient(&template_id, &load_id, &draft, &recipient_mode);
                                    preview_error.set(None);

                                    spawn_local(async move {
                                        let builder = match Request::post(&route).json(&request) {
                                            Ok(builder) => builder,
                                            Err(_) => {
                                                preview_error.set(Some("Preview unavailable".to_string()));
                                                return;
                                            }
                                        };

                                        match builder.send().await {
                                            Ok(response) if response.ok() => {
                                                match response.json::<DocumentTemplatePreviewResponse>().await {
                                                    Ok(body) => {
                                                        let sample_messages = document_template_preview_sample_messages(&body);
                                                        let rendered_body = body.rendered_body;
                                                        let mut messages = body.missing_fields
                                                                .into_iter()
                                                                .map(|field| field.message)
                                                                .collect::<Vec<_>>();
                                                        messages.extend(document_template_preview_blocked_messages(&rendered_body));
                                                        messages.extend(sample_messages);
                                                        preview_body.set(Some(rendered_body));
                                                        preview_missing_messages.set(messages);
                                                    }
                                                    Err(_) => preview_error.set(Some("Preview unavailable".to_string())),
                                                }
                                            }
                                            Ok(_) => preview_error.set(Some("Preview unavailable".to_string())),
                                            Err(_) => preview_error.set(Some("Preview unavailable".to_string())),
                                        }
                                    });
                                }
                            >
                                "Preview"
                            </button>
                            <button
                                type="button"
                                on:click=move |_| {
                                    let load_id = preview_load_id.get();
                                    if load_id.trim().is_empty() {
                                        pdf_error.set(Some("Select a load before generating PDF".to_string()));
                                        generated_pdf.set(None);
                                        return;
                                    }

                                    let template_id = active_template_id.get();
                                    let draft = editor_draft.get();
                                    let recipient_mode = preview_recipient_mode.get();
                                    let (route, request) = document_template_pdf_generation_request_with_watermarks(
                                        &template_id,
                                        &load_id,
                                        &draft,
                                        None,
                                        None,
                                        false,
                                        Some(&recipient_mode),
                                    );
                                    pdf_error.set(None);

                                    spawn_local(async move {
                                        let builder = match Request::post(&route).json(&request) {
                                            Ok(builder) => builder,
                                            Err(_) => {
                                                pdf_error.set(Some("PDF generation unavailable".to_string()));
                                                return;
                                            }
                                        };

                                        match builder.send().await {
                                            Ok(response) if response.ok() => {
                                                match response.json::<DocumentTemplatePdfGenerationResponse>().await {
                                                    Ok(body) => generated_pdf.set(Some(format!(
                                                        "{} · {} · {} · {} · {} · {} · {} · {}",
                                                        body.document.file_name,
                                                        body.document.content_type,
                                                        body.document.status,
                                                        document_template_output_storage_summary(
                                                            body.document.storage_policy.as_ref()
                                                        ),
                                                        document_template_generated_document_immutability_summary(
                                                            body.document.immutable_snapshot.as_ref()
                                                        ),
                                                        document_template_regeneration_policy_summary(
                                                            body.document.regeneration_policy.as_ref()
                                                        ),
                                                        document_template_external_send_policy_summary(
                                                            body.document.external_send_policy.as_ref()
                                                        ),
                                                        document_template_email_body_policy_summary(
                                                            body.document.email_body_policy.as_ref()
                                                        )
                                                    ))),
                                                    Err(_) => pdf_error.set(Some("PDF generation unavailable".to_string())),
                                                }
                                            }
                                            Ok(_) => pdf_error.set(Some("PDF generation unavailable".to_string())),
                                            Err(_) => pdf_error.set(Some("PDF generation unavailable".to_string())),
                                        }
                                    });
                                }
                            >
                                "Generate PDF"
                            </button>
                            <button
                                type="button"
                                on:click=move |_| {
                                    let load_id = preview_load_id.get();
                                    if load_id.trim().is_empty() {
                                        docx_error.set(Some("Select a load before exporting DOCX".to_string()));
                                        exported_docx.set(None);
                                        return;
                                    }

                                    let template_id = active_template_id.get();
                                    let draft = editor_draft.get();
                                    let recipient_mode = preview_recipient_mode.get();
                                    let (route, mut request) = document_template_docx_export_request(&template_id, &load_id, &draft);
                                    request.recipient_mode = Some(recipient_mode);
                                    docx_error.set(None);

                                    spawn_local(async move {
                                        let builder = match Request::post(&route).json(&request) {
                                            Ok(builder) => builder,
                                            Err(_) => {
                                                docx_error.set(Some("DOCX export unavailable".to_string()));
                                                return;
                                            }
                                        };

                                        match builder.send().await {
                                            Ok(response) if response.ok() => {
                                                match response.json::<DocumentTemplateDocxExportResponse>().await {
                                                    Ok(body) => exported_docx.set(Some(format!(
                                                        "{} · {} · {} · {} · {} · {} · {} · {}",
                                                        body.file_name,
                                                        body.content_type,
                                                        body.disposition,
                                                        document_template_output_storage_summary(
                                                            body.storage_policy.as_ref()
                                                        ),
                                                        document_template_generated_document_immutability_summary(
                                                            body.immutable_snapshot.as_ref()
                                                        ),
                                                        document_template_regeneration_policy_summary(
                                                            body.regeneration_policy.as_ref()
                                                        ),
                                                        document_template_external_send_policy_summary(
                                                            body.external_send_policy.as_ref()
                                                        ),
                                                        document_template_email_body_policy_summary(
                                                            body.email_body_policy.as_ref()
                                                        )
                                                    ))),
                                                    Err(_) => docx_error.set(Some("DOCX export unavailable".to_string())),
                                                }
                                            }
                                            Ok(_) => docx_error.set(Some("DOCX export unavailable".to_string())),
                                            Err(_) => docx_error.set(Some("DOCX export unavailable".to_string())),
                                        }
                                    });
                                }
                            >
                                "Export DOCX"
                            </button>
                        </div>
                        {move || preview_error.get().map(|message| view! {
                            <p class="document-template-preview-error">{message}</p>
                        })}
                        {move || pdf_error.get().map(|message| view! {
                            <p class="document-template-preview-error">{message}</p>
                        })}
                        {move || docx_error.get().map(|message| view! {
                            <p class="document-template-preview-error">{message}</p>
                        })}
                        {move || generated_pdf.get().map(|message| view! {
                            <div class="document-template-generated-pdf document-template-paper-output enterprise-paper-export" aria-label="Generated output">
                                <span>"Generated output"</span>
                                <p>{message}</p>
                            </div>
                        })}
                        {move || exported_docx.get().map(|message| view! {
                            <div class="document-template-generated-pdf document-template-paper-output enterprise-paper-export" aria-label="Generated output">
                                <span>"Generated output"</span>
                                <p>{message}</p>
                            </div>
                        })}
                        {move || preview_body.get().map(|body| view! {
                            <div class="document-template-preview-result document-template-paper-output enterprise-paper-export" aria-label="Template preview">
                                <span>"Document preview"</span>
                                <p>{body}</p>
                                <ul>
                                    {preview_missing_messages.get().into_iter().map(|message| view! {
                                        <li>{message}</li>
                                    }).collect_view()}
                                </ul>
                            </div>
                        })}
                        <div class="document-template-editor-grid">
                            <label>
                                <span>"Body"</span>
                                <textarea
                                    prop:value=move || editor_draft.get().template_body
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        editor_draft.update(|draft| draft.template_body = value);
                                        save_document_template_editor_draft(&active_template_id.get(), &editor_draft.get());
                                    }
                                ></textarea>
                            </label>
                            <label>
                                <span>"Header"</span>
                                <input
                                    prop:value=move || editor_draft.get().header
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        editor_draft.update(|draft| draft.header = value);
                                        save_document_template_editor_draft(&active_template_id.get(), &editor_draft.get());
                                    }
                                />
                            </label>
                            <label>
                                <span>"Footer"</span>
                                <input
                                    prop:value=move || editor_draft.get().footer
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        editor_draft.update(|draft| draft.footer = value);
                                        save_document_template_editor_draft(&active_template_id.get(), &editor_draft.get());
                                    }
                                />
                            </label>
                            <label>
                                <span>"Logo"</span>
                                <input
                                    prop:value=move || editor_draft.get().logo_url
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        editor_draft.update(|draft| draft.logo_url = value);
                                        save_document_template_editor_draft(&active_template_id.get(), &editor_draft.get());
                                    }
                                />
                            </label>
                            <label>
                                <span>"Signatures"</span>
                                <input
                                    prop:value=move || editor_draft.get().signature_blocks
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        editor_draft.update(|draft| draft.signature_blocks = value);
                                        save_document_template_editor_draft(&active_template_id.get(), &editor_draft.get());
                                    }
                                />
                            </label>
                            <label>
                                <span>"Page"</span>
                                <input
                                    prop:value=move || editor_draft.get().page_settings
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        editor_draft.update(|draft| draft.page_settings = value);
                                        save_document_template_editor_draft(&active_template_id.get(), &editor_draft.get());
                                    }
                                />
                            </label>
                            <label>
                                <span>"Terms"</span>
                                <textarea
                                    prop:value=move || editor_draft.get().terms
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        editor_draft.update(|draft| draft.terms = value);
                                        save_document_template_editor_draft(&active_template_id.get(), &editor_draft.get());
                                    }
                                ></textarea>
                            </label>
                        </div>
                                    </div>
                                }.into_view()
                            }
                        }}
                    </section>
                </aside>
            </section>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_template_library_sort_tokens_cover_task_one_columns() {
        assert_eq!(
            template_sort_query(TemplateSort::DocumentTypeAsc),
            "document_type_asc"
        );
        assert_eq!(template_sort_query(TemplateSort::StatusAsc), "status_asc");
        assert_eq!(template_sort_query(TemplateSort::OwnerAsc), "owner_asc");
        assert_eq!(
            template_sort_query(TemplateSort::UpdatedDesc),
            "updated_desc"
        );
        assert_eq!(template_sort_query(TemplateSort::UsageDesc), "usage_desc");
    }

    #[test]
    fn document_template_library_columns_match_task_one() {
        assert_eq!(
            DOCUMENT_TEMPLATE_LIBRARY_COLUMNS,
            [
                "Template",
                "Category",
                "Status",
                "Version",
                "Owner",
                "Usage",
                "Updated",
                "Next Action"
            ]
        );
    }

    #[test]
    fn document_template_library_route_uses_selected_sort() {
        assert_eq!(
            document_template_library_route(TemplateSort::UsageDesc),
            "/api/document-templates?sort=usage_desc"
        );
    }

    #[test]
    fn document_template_library_route_preserves_search_and_filters_in_query_state() {
        let filters = DocumentTemplateLibraryFilters {
            query: "rate acme".to_string(),
            template_type: "rate_confirmation".to_string(),
            status: "active".to_string(),
            owner: "ops@saber.test".to_string(),
            customer: "Acme Foods".to_string(),
            carrier: "Blue Line Trucking".to_string(),
            branch: "Dallas".to_string(),
            usage: "used".to_string(),
            approval_state: "approved".to_string(),
            updated: "last_7_days".to_string(),
        };

        assert_eq!(
            document_template_library_route_with_filters(TemplateSort::UsageDesc, &filters),
            "/api/document-templates?sort=usage_desc&q=rate%20acme&type=rate_confirmation&status=active&owner=ops%40saber.test&customer=Acme%20Foods&carrier=Blue%20Line%20Trucking&branch=Dallas&usage=used&approval_state=approved&updated=last_7_days"
        );

        let empty = DocumentTemplateLibraryFilters::default();
        assert_eq!(
            document_template_library_route_with_filters(TemplateSort::UpdatedDesc, &empty),
            "/api/document-templates?sort=updated_desc"
        );
    }

    #[test]
    fn document_template_batch08_detail_routes_and_selected_id_are_reload_safe() {
        assert_eq!(
            document_template_detail_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123"
        );
        assert_eq!(
            document_template_detail_browser_route(" tmpl-123 "),
            "/document-templates?selected_id=tmpl-123"
        );
        assert_eq!(
            document_template_selected_id_from_query(
                "?sort=updated_desc&selected_id=tmpl-rate%20confirmation"
            )
            .as_deref(),
            Some("tmpl-rate confirmation")
        );
        assert_eq!(
            document_template_selected_id_from_query("?sort=updated_desc"),
            None
        );

        let record = DocumentTemplateRecord {
            id: "tmpl-inspector".to_string(),
            template_name: "Invoice".to_string(),
            category: "invoice".to_string(),
            document_type: "invoice".to_string(),
            status: "draft".to_string(),
            health_status: Some("needs_approval".to_string()),
            version: "v2".to_string(),
            owner: Some("ops@saber.test".to_string()),
            backup_owner: None,
            reviewer: Some("legal@saber.test".to_string()),
            approver: Some("approver@saber.test".to_string()),
            updated_at: "2026-06-01T12:00:00Z".to_string(),
            usage_count: 2,
            assignment_health: None,
        };
        let actions = document_template_inspector_actions(
            &record,
            &[
                "document_templates.view".to_string(),
                "document_templates.edit".to_string(),
            ],
        );

        assert!(actions.iter().any(|action| {
            action.label == "Detail" && action.route == "/api/document-templates/tmpl-inspector"
        }));
        assert!(actions.iter().any(|action| {
            action.label == "Edit"
                && action.route == "/document-templates?selected_id=tmpl-inspector"
        }));

        let inspector = document_template_inspector_state(
            Some(&record),
            &["document_templates.view".to_string()],
        );
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Audit"
                && section.route.as_deref()
                    == Some("/document-templates?selected_id=tmpl-inspector")
        }));
    }

    #[test]
    fn document_template_batch08_contract_assets_are_wired() {
        let source = include_str!("document_templates.rs");
        let styles = include_str!("../../styles.css").to_ascii_lowercase();
        let contract = include_str!("../../../docs/document-templates-batch08-core-contract.md")
            .to_ascii_lowercase();
        let routes = include_str!("../../../apiroutes.md").to_ascii_lowercase();
        let package_json = include_str!("../../../package.json").to_ascii_lowercase();

        assert!(source.contains("Documents Workspace"));
        assert!(source.contains("documents-workspace-header"));
        assert!(source.contains("documents-workspace-switcher"));
        assert!(source.contains("href=\"/documents\""));
        assert!(styles.contains(".documents-workspace-header"));
        assert!(styles.contains(".documents-workspace-switcher"));
        assert!(source.contains("document-template-state-strip"));
        assert!(source.contains("Active templates"));
        assert!(source.contains("Blocked templates"));
        assert!(source.contains("Review needed"));
        assert!(source.contains("Generation ready"));
        assert!(styles.contains(".document-template-state-strip"));
        assert!(styles.contains(".document-template-state-card-blocked"));
        assert!(
            source.find("document-template-state-strip").unwrap()
                < source.find("document-template-filter-bar").unwrap()
        );
        assert!(
            source.find("document-template-state-strip").unwrap()
                < source.find("document-template-library-wrap").unwrap()
        );
        let template_filter_bar = source
            .split("class=\"document-template-filter-bar\"")
            .nth(1)
            .unwrap()
            .split("</details>")
            .next()
            .unwrap();
        let compact_filter_surface = template_filter_bar
            .split("<details class=\"document-template-more-filters\"")
            .next()
            .unwrap();
        let mut filter_position = 0;
        for filter in [
            "aria-label=\"Search templates\"",
            "aria-label=\"Template type\"",
            "aria-label=\"Template status\"",
            "aria-label=\"Template owner\"",
            "aria-label=\"Template customer\"",
            ">\"More filters\"<",
        ] {
            let next_position = template_filter_bar[filter_position..].find(filter).unwrap();
            filter_position += next_position + filter.len();
        }
        for advanced_filter in [
            "aria-label=\"Template carrier\"",
            "aria-label=\"Template branch\"",
            "aria-label=\"Template usage\"",
            "aria-label=\"Template approval state\"",
            "aria-label=\"Template updated time\"",
        ] {
            assert!(
                !compact_filter_surface.contains(advanced_filter),
                "advanced template filter still appears before More filters: {advanced_filter}"
            );
            assert!(
                template_filter_bar.contains(advanced_filter),
                "advanced template filter missing from More filters: {advanced_filter}"
            );
        }
        assert!(template_filter_bar.contains("document-template-more-filters"));
        assert!(template_filter_bar.contains("document-template-more-filters-panel"));
        assert!(styles.contains(".document-template-more-filters"));
        assert!(styles.contains(".document-template-more-filters-panel"));
        let validation_strip = source
            .split("class=\"document-template-validation-dashboard document-template-validation-strip\"")
            .nth(1)
            .unwrap()
            .split("</section>")
            .next()
            .unwrap();
        for marker in [
            "aria-label=\"Template validation status strip\"",
            ">\"Templates\"<",
            ">\"Publish Blockers\"<",
            ">\"Generation Blockers\"<",
            ">\"Approvals\"<",
            "document_template_validation_approval_count",
        ] {
            assert!(
                validation_strip.contains(marker),
                "validation strip missing {marker}"
            );
        }
        for old_marker in [
            "Validation Dashboard",
            "document-template-validation-cards",
            "document-template-validation-card",
            "No publish or generation blockers",
        ] {
            assert!(
                !validation_strip.contains(old_marker),
                "validation strip still contains old bulky dashboard marker {old_marker}"
            );
        }
        assert!(styles.contains(".document-template-validation-strip"));
        assert!(styles.contains(".document-template-validation-strip-card"));
        let bulk_bar_source = source
            .split("class=\"document-template-bulk-bar\"")
            .nth(1)
            .unwrap()
            .split("<div class=\"table-wrap document-template-library-wrap\"")
            .next()
            .unwrap();
        assert!(bulk_bar_source.contains("document-template-selection-empty"));
        assert!(bulk_bar_source.contains("Select templates to enable bulk actions"));
        assert!(bulk_bar_source.contains(
            "document-template-selection-actions document-template-selection-actions-ready"
        ));
        assert!(!bulk_bar_source.contains("0 selected"));
        let selected_actions_source = bulk_bar_source
            .split("class=\"document-template-selection-actions document-template-selection-actions-ready\"")
            .nth(1)
            .unwrap()
            .split("</div>")
            .next()
            .unwrap();
        for action_marker in [
            "format!(\"{selected_count} selected\")",
            "aria-label=\"Bulk action\"",
            "document_template_bulk_action_options",
            "aria-label=\"Bulk owner\"",
            "placeholder=\"Owner\"",
            "aria-label=\"Bulk reason\"",
            "placeholder=\"Reason\"",
            "\"Run\"",
        ] {
            assert!(
                selected_actions_source.contains(action_marker),
                "selected bulk actions missing {action_marker}"
            );
        }
        assert!(source.contains("label: \"Archive\""));
        assert!(styles.contains(".document-template-selection-empty"));
        assert!(styles.contains(".document-template-selection-actions"));
        assert!(styles.contains(".document-template-selection-actions-ready"));
        let template_columns = source
            .split("const DOCUMENT_TEMPLATE_LIBRARY_COLUMNS: [&str; 8] = [")
            .nth(1)
            .unwrap()
            .split("];")
            .next()
            .unwrap();
        let mut column_position = 0;
        for column in [
            "\"Template\"",
            "\"Category\"",
            "\"Status\"",
            "\"Version\"",
            "\"Owner\"",
            "\"Usage\"",
            "\"Updated\"",
            "\"Next Action\"",
        ] {
            let next_position = template_columns[column_position..].find(column).unwrap();
            column_position += next_position + column.len();
        }
        for removed_column in ["\"Ownership\"", "\"Assignment\"", "\"Last updated\""] {
            assert!(
                !template_columns.contains(removed_column),
                "Document Templates table still exposes redundant column {removed_column}"
            );
        }
        let template_library_table = source
            .split("class=\"document-template-library-table\"")
            .nth(1)
            .unwrap()
            .split("</table>")
            .next()
            .unwrap();
        assert!(!template_library_table.contains("<th>\"Select\"</th>"));
        assert!(template_library_table.contains("document-template-table-primary-cell"));
        assert!(
            template_library_table.contains("aria-label=format!(\"Select {}\", row.template_name)")
        );
        assert!(template_library_table.contains("document-template-next-action"));
        assert!(template_library_table.contains("{row.next_action}"));
        assert!(source.contains("fn document_template_next_action_label"));
        assert!(styles.contains(".document-template-table-primary-cell"));
        assert!(styles.contains(".document-template-next-action"));
        for containment_selector in [
            ".document-templates-page {",
            ".document-templates-page .feature-layout {",
            ".document-templates-page .work-area {",
            ".document-templates-page .inspector {",
        ] {
            assert!(
                styles.contains(containment_selector),
                "Document Templates page missing horizontal containment selector {containment_selector}"
            );
        }
        let page_containment = styles
            .split(".document-templates-page {")
            .nth(1)
            .unwrap()
            .split("}")
            .next()
            .unwrap();
        assert!(page_containment.contains("max-width: 100%;"));
        assert!(page_containment.contains("min-width: 0;"));
        assert!(page_containment.contains("overflow-x: clip;"));
        let template_table_scroll = styles
            .split(".document-template-library-wrap {")
            .nth(1)
            .unwrap()
            .split("}")
            .next()
            .unwrap();
        assert!(template_table_scroll.contains("max-width: 100%;"));
        assert!(template_table_scroll.contains("min-width: 0;"));
        assert!(template_table_scroll.contains("overflow-x: auto;"));
        let template_filter_bar_styles = styles
            .split(".document-template-filter-bar {")
            .nth(1)
            .unwrap()
            .split("}")
            .next()
            .unwrap();
        assert!(!template_filter_bar_styles.contains("overflow-x: auto;"));
        assert!(template_filter_bar_styles.contains("overflow-x: clip;"));
        assert!(template_filter_bar_styles.contains("repeat(auto-fit"));
        let template_editor_bar_styles = styles
            .split(".document-template-editor-bar {")
            .nth(1)
            .unwrap()
            .split("}")
            .next()
            .unwrap();
        assert!(!template_editor_bar_styles.contains("overflow-x: auto;"));
        assert!(template_editor_bar_styles.contains("overflow-x: clip;"));
        assert!(template_editor_bar_styles.contains("flex-wrap: wrap;"));
        let template_inspector_panel = source
            .split("<div class=\"document-template-inspector-panel\">")
            .nth(1)
            .unwrap()
            .split("<section class=\"document-template-editor\"")
            .next()
            .unwrap();
        assert!(template_inspector_panel.contains("document-template-inspector-empty"));
        assert!(template_inspector_panel.contains("document-template-inspector-empty-guide"));
        assert!(template_inspector_panel.contains("Template selection guidance"));
        assert!(template_inspector_panel.contains("Select a template"));
        for guide_item in [
            "\"Versions\"",
            "\"Dependencies\"",
            "\"Assignments\"",
            "\"Usage\"",
            "\"Approvals\"",
            "\"Audit\"",
            "\"Preview\"",
            "\"Exports\"",
        ] {
            assert!(
                source.contains(guide_item),
                "empty template inspector guidance missing {guide_item}"
            );
        }
        assert!(styles.contains(".document-template-inspector-empty-guide"));
        let editor_source = source
            .split("<section class=\"document-template-editor\" aria-label=\"Template editor\">")
            .nth(1)
            .unwrap()
            .split("</aside>")
            .next()
            .unwrap();
        assert!(editor_source.contains("if active_template_id.get().trim().is_empty()"));
        assert!(editor_source.contains("document-template-editor-empty"));
        assert!(editor_source.contains("Template editor waiting for selection"));
        assert!(editor_source.contains("Select a template to edit or generate"));
        assert!(editor_source.contains("document-template-selected-workflow"));
        assert!(
            editor_source
                .find("document-template-editor-empty")
                .unwrap()
                < editor_source
                    .find("document-template-selected-workflow")
                    .unwrap()
        );
        for focused_control in [
            "document-template-preview-controls",
            "\"Generate PDF\"",
            "\"Export DOCX\"",
            "\"Body\"",
            "\"Header\"",
            "\"Footer\"",
            "\"Terms\"",
        ] {
            assert!(
                editor_source
                    .split("document-template-selected-workflow")
                    .nth(1)
                    .unwrap()
                    .contains(focused_control),
                "focused template workflow missing {focused_control}"
            );
        }
        let selected_workflow_source = editor_source
            .split("document-template-selected-workflow")
            .nth(1)
            .unwrap();
        for paper_marker in [
            "document-template-paper-output",
            "enterprise-paper-export",
            "Document preview",
            "Generated output",
        ] {
            assert!(
                selected_workflow_source.contains(paper_marker),
                "selected template workflow missing paper output marker {paper_marker}"
            );
        }
        let preview_paper_style = styles
            .rsplit(".document-template-preview-result {")
            .next()
            .unwrap()
            .split("}")
            .next()
            .unwrap();
        assert!(preview_paper_style.contains("background: var(--ops-export-paper-bg);"));
        assert!(preview_paper_style.contains("color: var(--ops-export-paper-fg);"));
        assert!(preview_paper_style.contains("border: 1px solid var(--ops-export-paper-border);"));
        assert!(styles.contains(".document-template-paper-output"));
        assert!(styles.contains(".document-template-paper-output span"));
        assert!(styles.contains(".document-template-editor-empty"));
        assert!(styles.contains(".document-template-selected-workflow"));
        let work_area_source = source
            .split("<section class=\"work-area\"")
            .nth(1)
            .unwrap()
            .split("<aside class=\"inspector\"")
            .next()
            .unwrap();
        for part in [
            ">\"Body\"<",
            ">\"Header\"<",
            ">\"Footer\"<",
            ">\"Logo\"<",
            ">\"Signatures\"<",
            ">\"Page\"<",
            ">\"Terms\"<",
        ] {
            assert!(
                !work_area_source.contains(part),
                "template part control still appears in the library work area: {part}"
            );
        }
        let inspector_source = source
            .split("<aside class=\"inspector\"")
            .nth(1)
            .unwrap()
            .split("</aside>")
            .next()
            .unwrap();
        assert!(inspector_source.contains("document-template-editor-parts"));
        assert!(inspector_source.contains("aria-label=\"Template parts\""));
        assert!(inspector_source.contains(">\"Template parts\"<"));
        assert!(inspector_source.contains(">\"Editor sections\"<"));
        assert!(inspector_source
            .contains("Metadata, body, branding, signatures, page setup, and legal terms"));
        assert!(inspector_source.contains("aria-label=\"Template metadata\""));
        assert!(inspector_source.contains("document-template-editor-bar"));
        assert!(inspector_source.contains("aria-label=\"Insert merge field\""));
        for part in [
            ">\"Body\"<",
            ">\"Header\"<",
            ">\"Footer\"<",
            ">\"Logo\"<",
            ">\"Signatures\"<",
            ">\"Page\"<",
            ">\"Terms\"<",
        ] {
            assert!(
                inspector_source.contains(part),
                "template part control missing from selected-template editor area: {part}"
            );
        }
        assert!(
            source.find("document-template-filter-bar").unwrap()
                < source.find("document-template-library-wrap").unwrap()
        );
        assert!(
            source.find("document-template-library-wrap").unwrap()
                < source.find("document-template-editor-parts").unwrap()
        );
        assert!(styles.contains(".document-template-editor-parts"));
        assert!(styles.contains(".document-template-editor-metadata"));

        for required in [
            "v1 production surface",
            "reload-safe detail route",
            "structured editor",
            "variable registry",
            "data-source contracts",
            "versioning",
            "approval workflow",
            "test render",
            "get /api/document-templates/:template_id",
            "post /api/document-templates/:template_id/preview",
            "post /api/document-templates/:template_id/generate/pdf",
            "active",
            "draft",
            "needs_review",
            "approved",
            "rejected",
            "disabled",
            "archived",
            "no placeholder rows",
            "no demo rows",
            "sample_preview",
            "layout warnings",
        ] {
            assert!(
                contract.contains(required),
                "doc templates batch 08 contract missing {required}"
            );
        }

        for required in [
            "docs/document-templates-batch08-core-contract.md",
            "scripts/document-templates-batch08-check.ps1",
            "test:document-templates:batch08",
            "get /api/document-templates/:template_id",
        ] {
            assert!(
                routes.contains(required),
                "apiroutes missing doc templates batch 08 reference {required}"
            );
        }

        assert!(package_json.contains("test:document-templates:batch08"));
    }

    #[test]
    fn document_template_rows_are_dense_and_operator_readable() {
        let record = DocumentTemplateRecord {
            id: "tmpl-1".to_string(),
            template_name: "Carrier Rate Confirmation".to_string(),
            category: "rate_confirmation".to_string(),
            document_type: "rate_confirmation".to_string(),
            status: "active".to_string(),
            health_status: None,
            version: "v3".to_string(),
            owner: None,
            backup_owner: None,
            reviewer: None,
            approver: None,
            updated_at: "2026-05-27T22:10:00Z".to_string(),
            usage_count: 42,
            assignment_health: None,
        };

        let row = document_template_table_row(&record);

        assert_eq!(row.template_name, "Carrier Rate Confirmation");
        assert_eq!(row.category, "Rate Confirmation");
        assert_eq!(row.status, "Active");
        assert_eq!(row.version, "v3");
        assert_eq!(row.owner, "Unassigned");
        assert_eq!(
            row.ownership_summary,
            "No backup, reviewer, or approver assigned"
        );
        assert_eq!(row.updated_at, "2026-05-27 22:10:00");
        assert_eq!(row.usage_count, "42");
    }

    #[test]
    fn document_template_rows_show_full_ownership_chain_for_library_and_inspector() {
        let record = DocumentTemplateRecord {
            id: "tmpl-ownership".to_string(),
            template_name: "Customer Invoice".to_string(),
            category: "invoice".to_string(),
            document_type: "invoice".to_string(),
            status: "active".to_string(),
            health_status: None,
            version: "v4".to_string(),
            owner: Some("owner@saber.test".to_string()),
            backup_owner: Some("backup@saber.test".to_string()),
            reviewer: Some("reviewer@saber.test".to_string()),
            approver: Some("approver@saber.test".to_string()),
            updated_at: "2026-05-31T12:00:00Z".to_string(),
            usage_count: 17,
            assignment_health: None,
        };

        let row = document_template_table_row(&record);

        assert_eq!(row.owner, "owner@saber.test");
        assert_eq!(
            row.ownership_summary,
            "Backup backup@saber.test | Reviewer reviewer@saber.test | Approver approver@saber.test"
        );
        assert!(INSPECTOR.contains(&"Ownership"));
    }

    #[test]
    fn document_template_inspector_hydrates_selected_template_sections_without_placeholders() {
        let record = DocumentTemplateRecord {
            id: "tmpl-inspector".to_string(),
            template_name: "Customer Invoice".to_string(),
            category: "invoice".to_string(),
            document_type: "invoice".to_string(),
            status: "active".to_string(),
            health_status: None,
            version: "v4".to_string(),
            owner: Some("owner@saber.test".to_string()),
            backup_owner: Some("backup@saber.test".to_string()),
            reviewer: Some("reviewer@saber.test".to_string()),
            approver: Some("approver@saber.test".to_string()),
            updated_at: "2026-05-31T12:00:00Z".to_string(),
            usage_count: 17,
            assignment_health: None,
        };

        let inspector = document_template_inspector_state(
            Some(&record),
            &[
                "document_templates.view".to_string(),
                "document_templates.edit".to_string(),
                "document_templates.generate".to_string(),
            ],
        );

        assert_eq!(inspector.title, "Customer Invoice");
        assert_eq!(inspector.empty_message, None);
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Versions"
                && section.value == "v4"
                && section.route
                    == Some("/api/document-templates/tmpl-inspector/versions".to_string())
        }));
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Dependencies"
                && section.route
                    == Some("/api/document-templates/tmpl-inspector/archive-check".to_string())
        }));
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Assignments"
                && section.route == Some("/api/document-templates/assignments".to_string())
        }));
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Usage"
                && section.value == "17 generated documents"
                && section.route == Some("/api/document-templates/tmpl-inspector/usage".to_string())
        }));
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Legal brand"
                && section.route
                    == Some(
                        "/api/document-templates/tmpl-inspector/legal-brand/validate".to_string(),
                    )
        }));
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Clause library"
                && section.route == Some("/api/document-templates/clauses".to_string())
        }));
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Conditional governance"
                && section.route
                    == Some(
                        "/api/document-templates/tmpl-inspector/conditions/validate".to_string(),
                    )
        }));
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Dependency map"
                && section.route
                    == Some("/api/document-templates/tmpl-inspector/dependency-map".to_string())
        }));
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Type gates"
                && section.route == Some("/api/document-templates/type-gates".to_string())
        }));
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Failure matrix"
                && section.route == Some("/api/document-templates/failure-matrix".to_string())
        }));
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Production gate"
                && section.route == Some("/api/document-templates/production-gate".to_string())
        }));
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Approvals" && section.value.contains("Approver approver@saber.test")
        }));
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Audit" && section.value == "Updated 2026-05-31 12:00:00"
        }));
        assert!(!inspector
            .sections
            .iter()
            .any(|section| section.value.trim() == "-"));
    }

    #[test]
    fn document_template_inspector_actions_are_permission_gated() {
        let record = DocumentTemplateRecord {
            id: "tmpl-actions".to_string(),
            template_name: "Rate Confirmation".to_string(),
            category: "rate_confirmation".to_string(),
            document_type: "rate_confirmation".to_string(),
            status: "draft".to_string(),
            health_status: None,
            version: "v1".to_string(),
            owner: Some("owner@saber.test".to_string()),
            backup_owner: None,
            reviewer: None,
            approver: None,
            updated_at: "2026-05-31T12:00:00Z".to_string(),
            usage_count: 0,
            assignment_health: None,
        };

        let view_only = document_template_inspector_state(
            Some(&record),
            &["document_templates.view".to_string()],
        );
        assert_eq!(
            view_only
                .actions
                .iter()
                .map(|action| action.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Detail", "Preview", "Preview Compare"]
        );

        let publisher = document_template_inspector_state(
            Some(&record),
            &[
                "document_templates.view".to_string(),
                "document_templates.publish".to_string(),
                "document_templates.archive".to_string(),
                "document_templates.create".to_string(),
            ],
        );
        assert_eq!(
            publisher
                .actions
                .iter()
                .map(|action| action.label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Detail",
                "Preview",
                "Preview Compare",
                "Deprecation",
                "Type Gates",
                "Legal Brand",
                "Production Gate",
                "Publish",
                "Archive",
                "Clone"
            ]
        );

        let operator = document_template_inspector_state(
            Some(&record),
            &[
                "document_templates.view".to_string(),
                "document_templates.analytics".to_string(),
                "document_templates.rollback".to_string(),
            ],
        );
        assert!(operator
            .actions
            .iter()
            .any(|action| action.label == "Analytics"
                && action.route == "/api/document-templates/tmpl-actions/analytics"));
        assert!(operator
            .actions
            .iter()
            .any(|action| action.label == "Impact Review"
                && action.route == "/api/document-templates/tmpl-actions/impact-review"));
        assert!(operator.actions.iter().any(|action| {
            action.label == "Migration"
                && action.route == "/api/document-templates/tmpl-actions/migration"
        }));
        assert!(operator.actions.iter().any(|action| {
            action.label == "Data Quality" && action.route == "/api/document-templates/data-quality"
        }));

        let editor = document_template_inspector_state(
            Some(&record),
            &[
                "document_templates.view".to_string(),
                "document_templates.edit".to_string(),
            ],
        );
        assert!(editor.actions.iter().any(|action| {
            action.label == "Duplicate Review"
                && action.route == "/api/document-templates/duplicate-candidates"
        }));
        assert!(editor.actions.iter().any(|action| {
            action.label == "Clause Library" && action.route == "/api/document-templates/clauses"
        }));
    }

    #[test]
    fn document_template_inspector_empty_state_avoids_placeholder_rows() {
        let inspector = document_template_inspector_state(None, &[]);

        assert_eq!(inspector.title, "Select a template");
        assert_eq!(
            inspector.empty_message.as_deref(),
            Some(
                "Choose a template from the library to inspect governance, output readiness, and operator actions before editing or generation."
            )
        );
        assert_eq!(
            inspector.empty_guidance,
            vec![
                "Versions",
                "Dependencies",
                "Assignments",
                "Usage",
                "Approvals",
                "Audit",
                "Preview",
                "Exports"
            ]
        );
        assert!(inspector.sections.is_empty());
        assert!(inspector.actions.is_empty());
    }

    #[test]
    fn document_template_bulk_action_request_preserves_selection_and_payload() {
        let selected = vec![
            DocumentTemplateRecord {
                id: "tmpl-1".to_string(),
                template_name: "Invoice".to_string(),
                category: "invoice".to_string(),
                document_type: "invoice".to_string(),
                status: "active".to_string(),
                health_status: None,
                version: "v2".to_string(),
                owner: Some("ops@saber.test".to_string()),
                backup_owner: None,
                reviewer: None,
                approver: Some("approver@saber.test".to_string()),
                updated_at: "2026-05-31T12:00:00Z".to_string(),
                usage_count: 4,
                assignment_health: None,
            },
            DocumentTemplateRecord {
                id: "tmpl-2".to_string(),
                template_name: "BOL".to_string(),
                category: "bol".to_string(),
                document_type: "bol".to_string(),
                status: "draft".to_string(),
                health_status: None,
                version: "v1".to_string(),
                owner: None,
                backup_owner: None,
                reviewer: None,
                approver: None,
                updated_at: "2026-05-30T12:00:00Z".to_string(),
                usage_count: 0,
                assignment_health: None,
            },
        ];

        let (route, request) = document_template_bulk_action_request(
            " assign_owner ",
            &selected,
            Some("new-owner@saber.test"),
            Some("Rebalance ownership"),
        );

        assert_eq!(route, "/api/document-templates/bulk");
        assert_eq!(request.action, "assign_owner");
        assert_eq!(request.templates.len(), 2);
        assert_eq!(request.templates[0].template_id, "tmpl-1");
        assert_eq!(
            request.templates[0].approval_status.as_deref(),
            Some("assigned")
        );
        assert_eq!(request.owner.as_deref(), Some("new-owner@saber.test"));
        assert_eq!(request.reason.as_deref(), Some("Rebalance ownership"));
    }

    #[test]
    fn document_template_bulk_actions_are_permission_gated_and_report_partial_results() {
        let user_permissions = vec![
            "document_templates.view".to_string(),
            "document_templates.export".to_string(),
            "document_templates.archive".to_string(),
        ];
        let actions = document_template_bulk_action_options(&user_permissions);

        assert!(actions.iter().any(|action| action.action == "archive"));
        assert!(actions.iter().any(|action| action.action == "export"));
        assert!(!actions.iter().any(|action| action.action == "assign_owner"));

        let summary = document_template_bulk_result_message(&DocumentTemplateBulkActionResponse {
            action: "archive".to_string(),
            summary: DocumentTemplateBulkActionSummary {
                total: 3,
                succeeded: 2,
                failed: 1,
            },
            results: vec![
                DocumentTemplateBulkActionResult {
                    template_id: "tmpl-1".to_string(),
                    template_name: "Invoice".to_string(),
                    status: "succeeded".to_string(),
                    operation: "document_template_bulk_archived".to_string(),
                    error: None,
                },
                DocumentTemplateBulkActionResult {
                    template_id: "tmpl-2".to_string(),
                    template_name: "BOL".to_string(),
                    status: "failed".to_string(),
                    operation: "document_template_bulk_archived".to_string(),
                    error: Some("document_template_retired_state_final".to_string()),
                },
            ],
        });

        assert_eq!(
            summary,
            "Archive completed for 2 of 3 templates; 1 needs attention."
        );
    }

    #[test]
    fn document_template_validation_dashboard_cards_explain_blockers_and_links() {
        let dashboard = DocumentTemplateValidationDashboardResponse {
            summary: DocumentTemplateValidationDashboardSummary {
                total_templates: 2,
                blocked_templates: 1,
                publish_blocked: 1,
                generation_blocked: 1,
            },
            templates: vec![DocumentTemplateValidationDashboardCard {
                template_id: "tmpl-invoice".to_string(),
                template_name: "Customer Invoice".to_string(),
                status: "draft".to_string(),
                health_status: None,
                approval_sla: None,
                publish_blocked: true,
                generation_blocked: true,
                issues: vec![
                    DocumentTemplateValidationDashboardIssue {
                        kind: "approval".to_string(),
                        message: "Approval is required before publish.".to_string(),
                        route: "/api/document-templates/tmpl-invoice/approval".to_string(),
                        blocks_publish: true,
                        blocks_generation: false,
                    },
                    DocumentTemplateValidationDashboardIssue {
                        kind: "output".to_string(),
                        message: "Rendered body still contains unresolved template output."
                            .to_string(),
                        route: "/document-templates?selected_id=tmpl-invoice&field=body"
                            .to_string(),
                        blocks_publish: false,
                        blocks_generation: true,
                    },
                ],
            }],
        };

        let cards = document_template_validation_dashboard_cards(&dashboard);

        assert_eq!(
            document_template_validation_dashboard_summary(&dashboard),
            "1 of 2 templates blocked | 1 publish blockers | 1 generation blockers"
        );
        assert_eq!(document_template_validation_approval_count(&dashboard), 1);
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].title, "Customer Invoice");
        assert_eq!(cards[0].badge, "Publish and generation blocked");
        assert_eq!(
            cards[0].issue_links,
            vec![
                (
                    "Approval is required before publish.".to_string(),
                    "/api/document-templates/tmpl-invoice/approval".to_string()
                ),
                (
                    "Rendered body still contains unresolved template output.".to_string(),
                    "/document-templates?selected_id=tmpl-invoice&field=body".to_string()
                ),
            ]
        );
    }

    #[test]
    fn document_template_state_strip_counts_key_library_states() {
        let records = vec![
            DocumentTemplateRecord {
                id: "tmpl-active".to_string(),
                template_name: "Active BOL".to_string(),
                category: "bol".to_string(),
                document_type: "bol".to_string(),
                status: "active".to_string(),
                health_status: Some("ready".to_string()),
                version: "v2".to_string(),
                owner: Some("ops@saber.test".to_string()),
                backup_owner: None,
                reviewer: None,
                approver: None,
                updated_at: "2026-05-31T12:00:00Z".to_string(),
                usage_count: 12,
                assignment_health: None,
            },
            DocumentTemplateRecord {
                id: "tmpl-review".to_string(),
                template_name: "Review Rate Con".to_string(),
                category: "rate_confirmation".to_string(),
                document_type: "rate_confirmation".to_string(),
                status: "needs_review".to_string(),
                health_status: Some("needs_approval".to_string()),
                version: "v1".to_string(),
                owner: Some("docs@saber.test".to_string()),
                backup_owner: None,
                reviewer: None,
                approver: None,
                updated_at: "2026-05-31T12:00:00Z".to_string(),
                usage_count: 0,
                assignment_health: None,
            },
        ];
        let dashboard = DocumentTemplateValidationDashboardResponse {
            summary: DocumentTemplateValidationDashboardSummary {
                total_templates: 2,
                blocked_templates: 1,
                publish_blocked: 1,
                generation_blocked: 1,
            },
            templates: Vec::new(),
        };

        assert_eq!(document_template_active_count(&records), 1);
        assert_eq!(document_template_review_needed_count(&records), 1);
        assert_eq!(
            document_template_generation_ready_count(&dashboard, &records),
            1
        );
    }

    #[test]
    fn document_template_broken_assignment_badges_surface_in_library_and_inspector() {
        let record = DocumentTemplateRecord {
            id: "tmpl-broken".to_string(),
            template_name: "Invoice".to_string(),
            category: "invoice".to_string(),
            document_type: "invoice".to_string(),
            status: "active".to_string(),
            health_status: Some("broken_assignment".to_string()),
            version: "v2".to_string(),
            owner: Some("ops@saber.test".to_string()),
            backup_owner: None,
            reviewer: None,
            approver: Some("approver@saber.test".to_string()),
            updated_at: "2026-05-31T12:00:00Z".to_string(),
            usage_count: 4,
            assignment_health: Some(DocumentTemplateAssignmentHealth {
                broken: true,
                reason: Some("Default assignment points to an archived template.".to_string()),
                route: Some("/api/document-templates/assignments".to_string()),
            }),
        };

        let row = document_template_table_row(&record);
        let inspector = document_template_inspector_state(
            Some(&record),
            &["document_templates.view".to_string()],
        );

        assert_eq!(row.assignment_health, "Broken assignment");
        assert_eq!(row.health_status, "Broken Assignment");
        assert!(inspector.sections.iter().any(|section| {
            section.label == "Assignment health"
                && section.value == "Default assignment points to an archived template."
                && section.route == Some("/api/document-templates/assignments".to_string())
        }));
    }

    #[test]
    fn document_template_health_status_labels_library_rows() {
        let mut record = DocumentTemplateRecord {
            id: "tmpl-health".to_string(),
            template_name: "Invoice".to_string(),
            category: "invoice".to_string(),
            document_type: "invoice".to_string(),
            status: "active".to_string(),
            health_status: Some("ready".to_string()),
            version: "v1".to_string(),
            owner: Some("ops@saber.test".to_string()),
            backup_owner: None,
            reviewer: None,
            approver: None,
            updated_at: "2026-05-30T12:00:00Z".to_string(),
            usage_count: 5,
            assignment_health: None,
        };

        assert_eq!(document_template_health_status_label(&record), "Ready");
        record.health_status = Some("broken_assignment".to_string());
        assert_eq!(
            document_template_health_status_label(&record),
            "Broken Assignment"
        );
        record.health_status = None;
        record.status = "draft".to_string();
        assert_eq!(document_template_health_status_label(&record), "Draft");
    }

    #[test]
    fn document_template_category_labels_match_api_contract() {
        assert_eq!(
            DOCUMENT_TEMPLATE_CATEGORIES,
            [
                ("bol", "BOL"),
                ("rate_confirmation", "Rate Confirmation"),
                ("invoice", "Invoice"),
                ("pod_request", "POD Request"),
                ("carrier_packet", "Carrier Packet"),
                ("customer_quote", "Customer Quote"),
                ("load_tender", "Load Tender"),
                ("accessorial_notice", "Accessorial Notice"),
                ("detention_notice", "Detention Notice"),
                ("claims_notice", "Claims Notice"),
                ("custom", "Custom"),
            ]
        );
        assert_eq!(document_template_category_label("custom"), "Custom");
        assert_eq!(document_template_category_label("unknown"), "Unknown");
    }

    #[test]
    fn document_template_editor_controls_cover_task_one_sections() {
        assert_eq!(
            DOCUMENT_TEMPLATE_EDITOR_CONTROLS,
            [
                "Body",
                "Header",
                "Footer",
                "Logo",
                "Signatures",
                "Page",
                "Terms"
            ]
        );
    }

    #[test]
    fn document_template_editor_draft_recovers_with_stable_storage_key() {
        let draft = DocumentTemplateEditorDraft {
            template_type: "custom".to_string(),
            template_body: "Body".to_string(),
            expires_at: String::new(),
            header: "Header".to_string(),
            footer: "Footer".to_string(),
            logo_url: "/logo.png".to_string(),
            signature_blocks: "Carrier Signature".to_string(),
            legal_sections: Vec::new(),
            page_settings: "letter portrait 36".to_string(),
            terms: "Terms".to_string(),
        };

        let encoded = encode_document_template_editor_draft(&draft);
        let recovered =
            decode_document_template_editor_draft(&encoded).expect("draft should decode");

        assert_eq!(recovered.template_body, "Body");
        assert_eq!(recovered.header, "Header");
        assert_eq!(recovered.footer, "Footer");
        assert_eq!(recovered.logo_url, "/logo.png");
        assert_eq!(recovered.signature_blocks, "Carrier Signature");
        assert_eq!(recovered.page_settings, "letter portrait 36");
        assert_eq!(recovered.terms, "Terms");
        assert_eq!(
            document_template_editor_storage_key(" tmpl-123 "),
            "sabertms.document-templates.editor-draft.tmpl-123"
        );
    }

    #[test]
    fn document_template_merge_field_menu_covers_required_groups() {
        assert_eq!(
            document_template_merge_field_groups(),
            vec![
                "Load",
                "Stop",
                "Customer",
                "Carrier",
                "Driver",
                "Equipment",
                "Pricing",
                "Accessorial",
                "Document",
                "Company",
            ]
        );
        assert_eq!(
            document_template_merge_field_insert_token("carrier.name"),
            Some("{{carrier.name}}".to_string())
        );
        assert_eq!(
            document_template_merge_field_insert_token("load.margin"),
            None
        );
    }

    #[test]
    fn document_template_merge_field_validation_messages_are_operator_facing() {
        let draft = DocumentTemplateEditorDraft {
            template_type: "rate_confirmation".to_string(),
            template_body: "{{load.number}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let messages = document_template_merge_field_validation_messages(&draft);

        assert_eq!(
            messages,
            vec![
                "Carrier Name is required for Rate Confirmation templates.".to_string(),
                "Total Rate is required for Rate Confirmation templates.".to_string(),
            ]
        );
    }

    #[test]
    fn document_template_preview_route_uses_template_and_load() {
        let draft = DocumentTemplateEditorDraft {
            template_type: "custom".to_string(),
            template_body: "Load {{load.number}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let (route, request) = document_template_preview_request(
            " tmpl-123 ",
            " 00000000-0000-0000-0000-000000000101 ",
            &draft,
        );

        assert_eq!(route, "/api/document-templates/tmpl-123/preview");
        assert_eq!(request.load_id, "00000000-0000-0000-0000-000000000101");
        assert_eq!(request.template_type, "custom");
        assert_eq!(request.draft.template_body, "Load {{load.number}}");
    }

    #[test]
    fn document_template_preview_recipient_modes_cover_supported_recipients() {
        assert_eq!(
            document_template_preview_recipient_modes(),
            vec![
                ("internal", "Internal"),
                ("customer", "Customer"),
                ("carrier", "Carrier"),
                ("driver", "Driver"),
                ("accounting", "Accounting"),
                ("compliance", "Compliance"),
            ]
        );
    }

    #[test]
    fn document_template_preview_request_includes_selected_recipient_mode() {
        let draft = DocumentTemplateEditorDraft {
            template_type: "invoice".to_string(),
            template_body: "Load {{load.number}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let (_, request) = document_template_preview_request_for_recipient(
            "tmpl-invoice",
            "load-1",
            &draft,
            " customer ",
        );

        assert_eq!(request.recipient_mode.as_deref(), Some("customer"));
    }

    #[test]
    fn document_template_preview_blocked_messages_hide_field_tokens() {
        let messages = document_template_preview_blocked_messages(
            "Total [Redacted: Internal Cost] and [Redacted: Credential]",
        );

        assert_eq!(
            messages,
            vec![
                "Internal Cost is blocked for the selected recipient.".to_string(),
                "Credential is blocked for the selected recipient.".to_string(),
            ]
        );
        assert!(!messages
            .iter()
            .any(|message| message.contains("accounting.")));
    }

    #[test]
    fn document_template_preview_missing_data_message_is_operator_safe() {
        let message = document_template_preview_missing_message("Driver Phone");

        assert_eq!(message, "Driver Phone is missing for the selected load.");
        assert!(!message.contains("driver.phone"));
    }

    #[test]
    fn document_template_pdf_generation_route_uses_template_and_load() {
        let draft = DocumentTemplateEditorDraft {
            template_type: "bol".to_string(),
            template_body: "{{load.number}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let (route, request) = document_template_pdf_generation_request(
            " tmpl-123 ",
            " 00000000-0000-0000-0000-000000000101 ",
            &draft,
        );

        assert_eq!(route, "/api/document-templates/tmpl-123/generate/pdf");
        assert_eq!(request.load_id, "00000000-0000-0000-0000-000000000101");
        assert_eq!(request.template_type, "bol");
        assert_eq!(request.draft.template_body, "{{load.number}}");
    }

    #[test]
    fn document_template_generation_queue_request_and_summary_cover_states_and_retries() {
        let request = document_template_generation_queue_request(
            " tmpl-123 ",
            " v4 ",
            &[" load-1 ", "", "load-2"],
            " PDF ",
            " ops@saber.test ",
        );
        assert_eq!(request.template_id, "tmpl-123");
        assert_eq!(request.template_version, "v4");
        assert_eq!(request.load_ids, vec!["load-1", "load-2"]);
        assert_eq!(request.output_format, "pdf");
        assert_eq!(request.requested_by, "ops@saber.test");

        let summary =
            document_template_generation_queue_summary(&DocumentTemplateGenerationQueueResponse {
                queue_state: "retrying".to_string(),
                jobs: vec![
                    DocumentTemplateGenerationQueueJob {
                        status: "complete".to_string(),
                        failure_reason: None,
                        retry_count: 0,
                    },
                    DocumentTemplateGenerationQueueJob {
                        status: "retrying".to_string(),
                        failure_reason: Some("render worker timeout".to_string()),
                        retry_count: 2,
                    },
                    DocumentTemplateGenerationQueueJob {
                        status: "failed".to_string(),
                        failure_reason: Some("missing carrier data".to_string()),
                        retry_count: 1,
                    },
                ],
            });

        assert_eq!(
            summary,
            "Retrying: 3 jobs, 1 retrying, 1 failed, 3 retries. render worker timeout"
        );
    }

    #[test]
    fn document_template_generation_watermark_request_and_summary_cover_internal_only_blocking() {
        let draft = DocumentTemplateEditorDraft {
            template_type: "bol".to_string(),
            template_body: "{{load.number}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let (_, request) = document_template_pdf_generation_request_with_watermarks(
            "tmpl-bol",
            "load-1",
            &draft,
            Some("draft"),
            Some("duplicate sample"),
            true,
            Some("customer"),
        );

        assert_eq!(request.template_status.as_deref(), Some("draft"));
        assert_eq!(
            request.generation_context.as_deref(),
            Some("duplicate sample")
        );
        assert!(request.internal_only);
        assert_eq!(request.recipient_mode.as_deref(), Some("customer"));
        assert_eq!(
            document_template_generation_watermark_summary(&[
                DocumentTemplateAppliedWatermark {
                    code: "draft".to_string(),
                    label: "DRAFT".to_string(),
                    blocks_external_send: false,
                },
                DocumentTemplateAppliedWatermark {
                    code: "internal_only".to_string(),
                    label: "INTERNAL ONLY".to_string(),
                    blocks_external_send: true,
                },
                DocumentTemplateAppliedWatermark {
                    code: "sample".to_string(),
                    label: "SAMPLE".to_string(),
                    blocks_external_send: false,
                },
            ]),
            "DRAFT, INTERNAL ONLY, SAMPLE. External send blocked."
        );
    }

    #[test]
    fn document_template_sample_preview_request_marks_design_only_sample_data() {
        let draft = DocumentTemplateEditorDraft {
            template_type: "custom".to_string(),
            template_body: "Preview {{load.number}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let (_, request) = document_template_sample_preview_request("tmpl-sample", &draft);

        assert_eq!(request.load_id, "sample-design-preview");
        assert_eq!(request.generation_context.as_deref(), Some("sample"));
        assert!(request.sample_data);
        assert_eq!(
            document_template_sample_preview_notice(),
            "Sample preview only. Not valid for generation, send, or audit."
        );
    }

    #[test]
    fn document_template_sample_preview_response_surfaces_notice_and_blocks_actions() {
        let response = DocumentTemplatePreviewResponse {
            rendered_body: "Preview SAMPLE-LOAD".to_string(),
            missing_fields: Vec::new(),
            sample_preview: true,
            sample_notice: Some(
                "Sample preview only. Not valid for generation, send, or audit.".to_string(),
            ),
        };

        assert_eq!(
            document_template_preview_sample_messages(&response),
            vec!["Sample preview only. Not valid for generation, send, or audit.".to_string()]
        );
        assert!(!document_template_generation_allowed_for_preview(&response));
    }

    #[test]
    fn document_template_recipient_controls_request_and_summary_cover_external_send() {
        let controls = DocumentTemplateRecipientControls {
            customer: true,
            carrier: false,
            driver: true,
            internal_users: true,
            accounting: false,
            compliance: true,
        };
        let draft = DocumentTemplateEditorDraft {
            template_type: "customer_quote".to_string(),
            template_body: "{{load.number}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let (_, request) = document_template_pdf_generation_request_for_recipient(
            "tmpl-quote",
            "load-1",
            &draft,
            "customer",
            controls.clone(),
        );

        assert_eq!(request.recipient_mode.as_deref(), Some("customer"));
        assert_eq!(request.recipient_controls.as_ref(), Some(&controls));
        assert_eq!(
            document_template_recipient_controls_summary(&controls),
            "Customer, Driver, Internal, Compliance"
        );

        let mut publish = document_template_state_request("draft", "active", "Ready");
        publish.template_type = Some("customer_quote".to_string());
        publish.approval_status = Some("approved".to_string());
        publish.recipient_controls = Some(controls);
        assert!(publish
            .recipient_controls
            .as_ref()
            .is_some_and(|value| value.customer));
    }

    #[test]
    fn document_template_publish_request_includes_scheduled_review_cycle() {
        let mut request = document_template_state_request("draft", "active", "Ready");
        document_template_apply_scheduled_review(&mut request, "2026-05-01", "2026-05-31", 30);

        assert_eq!(request.last_reviewed_at.as_deref(), Some("2026-05-01"));
        assert_eq!(request.next_review_due_at.as_deref(), Some("2026-05-31"));
        assert_eq!(request.review_cycle_days, Some(30));
        assert_eq!(
            document_template_scheduled_review_label(Some("2026-05-31"), true),
            "Review overdue: 2026-05-31"
        );
        assert_eq!(
            document_template_scheduled_review_label(Some("2026-06-30"), false),
            "Next review: 2026-06-30"
        );
    }

    #[test]
    fn document_template_generation_request_includes_expiration_policy() {
        let draft = DocumentTemplateEditorDraft {
            template_type: "invoice".to_string(),
            template_body: "Invoice".to_string(),
            expires_at: "2026-06-30".to_string(),
            legal_sections: vec![DocumentTemplateEditorLegalSection {
                section_type: "payment_terms".to_string(),
                label: "Payment terms".to_string(),
                body: "Pay within 30 days.".to_string(),
                version: "v1".to_string(),
                approval_status: Some("approved".to_string()),
                expires_at: Some("2026-06-15".to_string()),
            }],
            ..Default::default()
        };
        let (_, mut request) =
            document_template_pdf_generation_request("tmpl-invoice", "load-1", &draft);
        request.allow_expired_generation = Some(true);

        assert_eq!(request.draft.expires_at.as_deref(), Some("2026-06-30"));
        assert_eq!(
            request.draft.legal_sections[0].expires_at.as_deref(),
            Some("2026-06-15")
        );
        assert_eq!(request.allow_expired_generation, Some(true));
        assert_eq!(
            document_template_expiration_notice(Some("2026-06-30"), true),
            "Expired: 2026-06-30"
        );
    }

    #[test]
    fn document_template_output_storage_summary_surfaces_links_and_retention() {
        let policy = DocumentTemplateOutputStoragePolicy {
            storage_scope: "documents".to_string(),
            storage_state: "linked".to_string(),
            content_type: "application/pdf".to_string(),
            retention_policy: "standard_document_retention".to_string(),
            purge_policy: "purge_after_retention_unless_legal_hold".to_string(),
            legal_hold_state: "not_on_hold".to_string(),
            purge_blocked: true,
            linked_records: vec![
                DocumentTemplateOutputStorageLink {
                    record_type: "document".to_string(),
                    record_id: "doc-1".to_string(),
                },
                DocumentTemplateOutputStorageLink {
                    record_type: "load".to_string(),
                    record_id: "load-1".to_string(),
                },
                DocumentTemplateOutputStorageLink {
                    record_type: "customer".to_string(),
                    record_id: "Acme Foods".to_string(),
                },
            ],
        };

        assert_eq!(
            document_template_output_storage_summary(Some(&policy)),
            "Linked in documents | 3 links | Retention standard_document_retention | Purge blocked by policy"
        );
        assert_eq!(
            document_template_output_storage_summary(None),
            "Storage policy unavailable"
        );
    }

    #[test]
    fn document_template_generated_document_immutability_summary_surfaces_snapshot_evidence() {
        let snapshot = DocumentTemplateImmutableGeneratedSnapshot {
            immutable: true,
            template_id: "tmpl-invoice".to_string(),
            template_version: "draft".to_string(),
            data_snapshot_hash: "dt-data-abc123456789".to_string(),
            generated_file_hash: "dt-file-def987654321".to_string(),
            actor: "ops@saber.test".to_string(),
            generated_at: "2026-05-31T12:00:00Z".to_string(),
            edit_policy: "append_only_generated_document".to_string(),
        };

        assert_eq!(
            document_template_generated_document_immutability_summary(Some(&snapshot)),
            "Immutable | Template tmpl-invoice draft | Data dt-data-abc1 | File dt-file-def9 | ops@saber.test at 2026-05-31T12:00:00Z"
        );
        assert_eq!(
            document_template_generated_document_immutability_summary(None),
            "Immutability snapshot unavailable"
        );
    }

    #[test]
    fn document_template_regeneration_policy_summary_surfaces_reason_and_audit_rules() {
        let policy = DocumentTemplateRegenerationPolicy {
            allowed_actions: vec![
                "regenerate".to_string(),
                "revise".to_string(),
                "void".to_string(),
                "supersede".to_string(),
                "duplicate".to_string(),
            ],
            reason_required_actions: vec![
                "revise".to_string(),
                "void".to_string(),
                "supersede".to_string(),
            ],
            audit_required: true,
            preserve_original_document: true,
        };

        assert_eq!(
            document_template_regeneration_policy_summary(Some(&policy)),
            "5 actions | Reasons: revise, void, supersede | Audit required | Original preserved"
        );
        assert_eq!(
            document_template_regeneration_policy_summary(None),
            "Regeneration policy unavailable"
        );
    }

    #[test]
    fn document_template_external_send_summary_surfaces_delivery_audit_evidence() {
        let record = DocumentTemplateExternalSendRecord {
            generated_document_id: "doc-1".to_string(),
            recipient_type: "customer".to_string(),
            recipient: "billing@acme.test".to_string(),
            delivery_state: "sent".to_string(),
            sent_at: "2026-05-31T12:00:00Z".to_string(),
            actor: "ops@saber.test".to_string(),
            message_id: "msg-123".to_string(),
            audit_required: true,
            audit_operation: "document_template_external_sent".to_string(),
        };

        assert_eq!(
            document_template_external_send_summary(Some(&record)),
            "Sent to customer billing@acme.test | msg-123 | ops@saber.test at 2026-05-31T12:00:00Z | Audit required"
        );
        assert_eq!(
            document_template_external_send_summary(None),
            "No external send recorded"
        );
    }

    #[test]
    fn document_template_email_body_template_summary_surfaces_approval_and_separation() {
        let selection = DocumentTemplateEmailBodyTemplateSelection {
            template_id: "email-customer-invoice".to_string(),
            recipient_type: "customer".to_string(),
            document_type: "invoice".to_string(),
            subject: "Invoice is ready".to_string(),
            approved: true,
            approval_status: "approved".to_string(),
            approved_by: Some("manager@saber.test".to_string()),
            approved_at: Some("2026-05-31T12:00:00Z".to_string()),
            document_body_reuse_blocked: true,
        };

        assert_eq!(
            document_template_email_body_template_summary(Some(&selection)),
            "Email body email-customer-invoice | customer invoice | Approved by manager@saber.test | Document body reuse blocked"
        );
        assert_eq!(
            document_template_email_body_template_summary(None),
            "Email body template unavailable"
        );
    }

    #[test]
    fn document_template_security_review_summary_surfaces_findings_and_publish_block() {
        let review = DocumentTemplateSecurityReviewRequirement {
            required: true,
            categories: vec![
                "financial".to_string(),
                "legal".to_string(),
                "restricted".to_string(),
            ],
            reviewer: Some("security@saber.test".to_string()),
            reviewed_at: Some("2026-05-31T12:00:00Z".to_string()),
            findings: vec!["Credentials field requires redaction".to_string()],
            approval_state: Some("approved".to_string()),
            blocks_publish: false,
        };

        assert_eq!(
            document_template_security_review_summary(Some(&review)),
            "Security reviewed | financial, legal, restricted | security@saber.test | 1 finding"
        );

        let blocked = DocumentTemplateSecurityReviewRequirement {
            reviewer: None,
            reviewed_at: None,
            findings: Vec::new(),
            approval_state: None,
            blocks_publish: true,
            ..review
        };
        assert_eq!(
            document_template_security_review_summary(Some(&blocked)),
            "Security review required | financial, legal, restricted | Publish blocked"
        );
        assert_eq!(
            document_template_security_review_summary(None),
            "Security review not required"
        );
    }

    #[test]
    fn document_template_render_failure_summary_surfaces_retry_and_correlation() {
        let fallback = DocumentTemplateRenderFailureFallback {
            output_format: "pdf".to_string(),
            operator_state: "render_failed".to_string(),
            operator_message: "PDF render failed. Try again later.".to_string(),
            failure_reason: "Chromium renderer timed out".to_string(),
            correlation_id: Some("corr-render-77".to_string()),
            retry_available: true,
            retry_count: 1,
            metadata_recorded: false,
            generated_document_id: None,
        };

        assert_eq!(
            document_template_render_failure_summary(Some(&fallback)),
            "PDF render failed | Retry available | corr-render-77 | Chromium renderer timed out"
        );

        let blocked = DocumentTemplateRenderFailureFallback {
            retry_available: false,
            retry_count: 3,
            correlation_id: None,
            ..fallback
        };
        assert_eq!(
            document_template_render_failure_summary(Some(&blocked)),
            "PDF render failed | Retry unavailable | no correlation id | Chromium renderer timed out"
        );
        assert_eq!(
            document_template_render_failure_summary(None),
            "No render failure"
        );
    }

    #[test]
    fn document_template_performance_limits_summary_surfaces_warnings_and_blocks() {
        let assessment = DocumentTemplatePerformanceAssessment {
            complexity_score: 765,
            repeat_depth: 2,
            estimated_output_file_size_bytes: 1_028,
            estimated_generation_time_ms: 1_658,
            generation_blocked: true,
            issues: vec![
                DocumentTemplatePerformanceLimitIssue {
                    code: "document_template_complexity_limit_warning".to_string(),
                    message: "Template complexity score 765 is near limit 900.".to_string(),
                    blocks_generation: false,
                },
                DocumentTemplatePerformanceLimitIssue {
                    code: "document_template_repeating_depth_limit_exceeded".to_string(),
                    message: "Nested repeating section depth 2 is above limit 1.".to_string(),
                    blocks_generation: true,
                },
            ],
        };

        assert_eq!(
            document_template_performance_limits_summary(Some(&assessment)),
            "Generation blocked | Complexity 765 | Repeat depth 2 | Output 1028 bytes | Estimate 1658 ms | 1 warning | 1 blocker"
        );
        assert_eq!(
            document_template_performance_limits_summary(None),
            "Performance limits unavailable"
        );
    }

    #[test]
    fn document_template_admin_settings_summary_surfaces_defaults_and_admin_gate() {
        let settings = DocumentTemplateAdminSettings {
            page_size: "a4".to_string(),
            orientation: "landscape".to_string(),
            allowed_file_types: vec![
                "application/pdf".to_string(),
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
                    .to_string(),
            ],
            retention_policy: "standard_document_retention".to_string(),
            watermark_defaults: vec!["draft".to_string(), "internal_only".to_string()],
            approval_required_template_types: vec![
                "invoice".to_string(),
                "carrier_packet".to_string(),
            ],
            max_generation_time_ms: 8_000,
        };

        assert_eq!(
            document_template_admin_settings_route(),
            "/api/document-templates/settings"
        );
        assert_eq!(
            document_template_admin_settings_summary(Some(&settings)),
            "A4 landscape | 2 file types | Retention standard_document_retention | 2 watermarks | 2 approval types | Generation 8000 ms"
        );
        assert_eq!(
            document_template_admin_settings_summary(None),
            "Admin settings unavailable"
        );
        assert!(document_template_action_enabled(
            &["document_templates.admin".to_string()],
            "admin"
        ));
        assert!(document_template_action_enabled(
            &["search.admin".to_string()],
            "admin"
        ));
        assert!(!document_template_action_enabled(
            &["document_templates.edit".to_string()],
            "admin"
        ));
        assert!(!document_template_action_enabled(
            &["search.documents".to_string()],
            "admin"
        ));
    }

    #[test]
    fn document_template_attachment_bundle_request_and_summary_preserve_order() {
        let (route, request) = document_template_attachment_bundle_request(
            " load-7788 ",
            " Driver settlement packet ",
            " ops@saber.test ",
            vec![
                DocumentTemplateAttachmentBundleItemRequest {
                    package_order: 20,
                    item_type: "existing_document".to_string(),
                    template_id: None,
                    template_version: None,
                    document_id: "doc-bol".to_string(),
                    file_name: "BOL.pdf".to_string(),
                    document_type: "bol".to_string(),
                    content_type: "application/pdf".to_string(),
                },
                DocumentTemplateAttachmentBundleItemRequest {
                    package_order: 10,
                    item_type: "generated_template".to_string(),
                    template_id: Some("tmpl-rate".to_string()),
                    template_version: Some("v4".to_string()),
                    document_id: "doc-rate".to_string(),
                    file_name: "Rate Confirmation.pdf".to_string(),
                    document_type: "rate_confirmation".to_string(),
                    content_type: "application/pdf".to_string(),
                },
            ],
        );

        assert_eq!(route, "/api/document-templates/attachment-bundles");
        assert_eq!(request.load_id, "load-7788");
        assert_eq!(request.package_name, "Driver settlement packet");
        assert_eq!(request.requested_by, "ops@saber.test");
        assert_eq!(request.items[0].document_id, "doc-rate");
        assert_eq!(request.items[1].document_id, "doc-bol");
        assert_eq!(
            document_template_attachment_bundle_summary(
                &DocumentTemplateAttachmentBundleResponse {
                    package_name: "Driver settlement packet".to_string(),
                    item_count: 2,
                    items: vec![
                        DocumentTemplateAttachmentBundleItem {
                            package_order: 10,
                            document_id: "doc-rate".to_string(),
                            file_name: "Rate Confirmation.pdf".to_string(),
                            document_type: "rate_confirmation".to_string(),
                        },
                        DocumentTemplateAttachmentBundleItem {
                            package_order: 20,
                            document_id: "doc-bol".to_string(),
                            file_name: "BOL.pdf".to_string(),
                            document_type: "bol".to_string(),
                        },
                    ],
                }
            ),
            "Driver settlement packet: 2 attachments, starts with Rate Confirmation.pdf"
        );
    }

    #[test]
    fn document_template_observability_summary_covers_metrics_and_alerts() {
        let snapshot = DocumentTemplateObservabilitySnapshot {
            generation_failures: 3,
            render_time_ms: 3450,
            approval_delay_minutes: 95,
            usage_count: 42,
            output_validation_failures: 5,
        };

        let metrics = document_template_observability_metric_names();
        for required in [
            "document_templates_generation_failures_total",
            "document_templates_render_time_ms",
            "document_templates_approval_delay_minutes",
            "document_templates_usage_count",
            "document_templates_output_validation_failures_total",
        ] {
            assert!(metrics.contains(&required), "missing metric {required}");
        }
        assert_eq!(
            document_template_observability_summary(&snapshot),
            "3 failures, 3450ms render, 95m approval delay, 42 uses, 5 validation failures"
        );
        assert_eq!(
            document_template_observability_alerts(&snapshot)
                .iter()
                .map(|alert| alert.signal)
                .collect::<Vec<_>>(),
            vec![
                "repeated_generation_failures",
                "slow_render_time",
                "output_validation_failures"
            ]
        );
    }

    #[test]
    fn document_template_quality_summary_covers_accessibility_print_and_common_type_alerts() {
        let result = DocumentTemplateQualityCheckResult {
            passed: false,
            readable_font_size: false,
            margins_valid: true,
            contrast_valid: false,
            page_header_valid: true,
            print_layout_valid: false,
            pdf_print_clean: false,
            document_type_qa_valid: false,
            issues: vec![
                DocumentTemplateQualityIssue {
                    code: "document_template_font_size_too_small".to_string(),
                    message: "Minimum font size is below 10px.".to_string(),
                    field: Some("body".to_string()),
                },
                DocumentTemplateQualityIssue {
                    code: "document_template_contrast_too_low".to_string(),
                    message: "Contrast is below 4.5:1.".to_string(),
                    field: Some("body".to_string()),
                },
                DocumentTemplateQualityIssue {
                    code: "document_template_pdf_print_not_clean".to_string(),
                    message: "Rendered PDF still contains unresolved output.".to_string(),
                    field: Some("terms".to_string()),
                },
                DocumentTemplateQualityIssue {
                    code: "document_template_common_type_qa_failed".to_string(),
                    message: "BOL quality checks require pickup and delivery details.".to_string(),
                    field: Some("body".to_string()),
                },
            ],
        };

        assert_eq!(
            document_template_quality_summary(&result),
            "Needs QA: font size, contrast, print layout, clean PDF output, document-type QA"
        );
        assert_eq!(
            document_template_quality_issue_labels(&result),
            vec![
                "Font size",
                "Contrast",
                "Clean PDF output",
                "Document-type QA"
            ]
        );
    }

    #[test]
    fn document_template_docx_export_route_uses_template_and_load() {
        let draft = DocumentTemplateEditorDraft {
            template_type: "custom".to_string(),
            template_body: "{{load.number}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let (route, request) = document_template_docx_export_request(
            " tmpl-123 ",
            " 00000000-0000-0000-0000-000000000101 ",
            &draft,
        );

        assert_eq!(route, "/api/document-templates/tmpl-123/export/docx");
        assert_eq!(request.load_id, "00000000-0000-0000-0000-000000000101");
        assert_eq!(request.template_type, "custom");
    }

    #[test]
    fn document_template_version_routes_use_template_and_versions() {
        assert_eq!(
            document_template_versions_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/versions"
        );
        assert_eq!(
            document_template_version_compare_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/versions/compare"
        );

        let request = document_template_version_compare_request("v1", "v2");
        assert_eq!(request.from_version, "v1");
        assert_eq!(request.to_version, "v2");
    }

    #[test]
    fn document_template_state_route_uses_template_and_target_status() {
        assert_eq!(
            document_template_state_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/state"
        );

        let request = document_template_state_request("draft", "active", "Ready");
        assert_eq!(request.current_status, "draft");
        assert_eq!(request.target_status, "active");
        assert_eq!(request.reason.as_deref(), Some("Ready"));
    }

    #[test]
    fn document_template_retirement_state_request_carries_deprecation_plan() {
        let request = document_template_retirement_state_request(
            "active",
            "retired",
            "Retiring outdated wording",
            " tmpl-v2 ",
            "",
        );

        assert_eq!(request.current_status, "active");
        assert_eq!(request.target_status, "retired");
        assert_eq!(request.replacement_template_id.as_deref(), Some("tmpl-v2"));
        assert_eq!(request.approved_deprecation_exception, None);
    }

    #[test]
    fn document_template_branding_route_and_required_fields_cover_company_identity() {
        assert_eq!(
            document_template_branding_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/branding"
        );
        assert_eq!(
            document_template_branding_required_fields(),
            vec![
                "logo_url",
                "legal_name",
                "address",
                "phone",
                "email",
                "mc_number",
                "dot_number",
                "remittance_name",
                "remittance_email",
                "remittance_address"
            ]
        );

        let branding = document_template_company_branding_request(
            "/assets/company-logo.png",
            "Saber Logistics LLC",
            "100 Main St, Chicago, IL 60601",
            "312-555-0101",
            "ops@sabertms.com",
            "MC-123456",
            "DOT-654321",
            "Saber Logistics Remittance",
            "remit@sabertms.com",
            "PO Box 100, Chicago, IL 60601",
        );

        assert_eq!(branding.identity_status, "current");
        assert_eq!(branding.legal_name, "Saber Logistics LLC");
        assert_eq!(branding.remittance_email, "remit@sabertms.com");
    }

    #[test]
    fn document_template_assignment_routes_and_specificity_fields_cover_defaults() {
        assert_eq!(
            document_template_assignments_route(),
            "/api/document-templates/assignments"
        );
        assert_eq!(
            document_template_assignment_resolve_route(),
            "/api/document-templates/assignments/resolve"
        );
        assert_eq!(
            document_template_assignment_specificity_fields(),
            vec![
                "customer_id",
                "carrier_id",
                "load_type",
                "mode",
                "equipment",
                "branch",
                "service_type",
                "commodity",
                "lane",
                "compliance_profile",
                "effective_date",
                "document_type"
            ]
        );

        let request =
            document_template_assignment_request(" tmpl-1 ", " invoice ", Some(" chicago "));
        assert_eq!(request.template_id, "tmpl-1");
        assert_eq!(request.criteria.document_type.as_deref(), Some("invoice"));
        assert_eq!(request.criteria.branch.as_deref(), Some("chicago"));
    }

    #[test]
    fn document_template_clone_route_and_request_preserve_draft_and_branding() {
        assert_eq!(
            document_template_clone_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/clone"
        );

        let draft = DocumentTemplateEditorDraft {
            template_type: "invoice".to_string(),
            template_body: "Invoice {{load.number}}".to_string(),
            expires_at: String::new(),
            header: "Header".to_string(),
            footer: "Footer".to_string(),
            logo_url: "/assets/company-logo.png".to_string(),
            signature_blocks: "Customer Signature".to_string(),
            legal_sections: Vec::new(),
            page_settings: "letter portrait 48 36 48 36".to_string(),
            terms: "Terms".to_string(),
        };
        let branding = document_template_company_branding_request(
            "/assets/company-logo.png",
            "Saber Logistics LLC",
            "100 Main St, Chicago, IL 60601",
            "312-555-0101",
            "ops@sabertms.com",
            "MC-123456",
            "DOT-654321",
            "Saber Logistics Remittance",
            "remit@sabertms.com",
            "PO Box 100, Chicago, IL 60601",
        );

        let request = document_template_clone_request(" Invoice copy ", &draft, Some(branding));

        assert_eq!(request.new_template_name, "Invoice copy");
        assert_eq!(
            request.source_draft.template_body,
            "Invoice {{load.number}}"
        );
        assert_eq!(
            request
                .branding
                .as_ref()
                .map(|branding| branding.legal_name.as_str()),
            Some("Saber Logistics LLC")
        );
    }

    #[test]
    fn document_template_required_document_mapping_routes_cover_workflow_dependencies() {
        assert_eq!(
            document_template_required_documents_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/required-documents"
        );
        assert_eq!(
            document_template_required_document_mappings_route(),
            "/api/document-templates/required-documents"
        );
        assert_eq!(
            document_template_archive_dependency_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/archive-check"
        );

        let request = document_template_required_document_mapping_request(
            " tmpl-invoice ",
            " wf-billing ",
            " Billing packet ",
            " delivered ",
            Some(" customer:acme "),
            " invoice ",
        );

        assert_eq!(request.template_id, "tmpl-invoice");
        assert_eq!(request.workflow_id, "wf-billing");
        assert_eq!(request.load_status, "delivered");
        assert_eq!(request.customer_rule.as_deref(), Some("customer:acme"));
        assert_eq!(request.document_type, "invoice");
        assert!(request.required);
        assert!(request.active);
    }

    #[test]
    fn document_template_usage_routes_and_request_support_inspector_history() {
        assert_eq!(
            document_template_usage_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/usage"
        );
        assert_eq!(
            document_template_analytics_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/analytics"
        );
        assert_eq!(
            document_template_impact_review_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/impact-review"
        );
        assert_eq!(
            document_template_clauses_route(),
            "/api/document-templates/clauses"
        );
        assert_eq!(
            document_template_clause_insert_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/clauses/insert"
        );
        assert_eq!(
            document_template_condition_governance_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/conditions/validate"
        );
        assert_eq!(
            document_template_signature_governance_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/signatures/validate"
        );
        assert_eq!(
            document_template_preview_compare_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/preview/compare"
        );
        assert_eq!(
            document_template_dependency_map_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/dependency-map"
        );
        assert_eq!(
            document_template_deprecation_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/deprecation"
        );
        assert_eq!(
            document_template_migration_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/migration"
        );
        assert_eq!(
            document_template_render_performance_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/render-performance/validate"
        );
        assert_eq!(
            document_template_data_quality_route(),
            "/api/document-templates/data-quality"
        );
        assert_eq!(
            document_template_data_quality_bulk_review_route(),
            "/api/document-templates/data-quality/bulk-review"
        );
        assert_eq!(
            document_template_type_gates_route(),
            "/api/document-templates/type-gates"
        );
        assert_eq!(
            document_template_type_gate_validate_route(" bol "),
            "/api/document-templates/type-gates/bol/validate"
        );
        assert_eq!(
            document_template_duplicate_candidates_route(),
            "/api/document-templates/duplicate-candidates"
        );
        assert_eq!(
            document_template_legal_brand_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/legal-brand/validate"
        );
        assert_eq!(
            document_template_localization_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/localization/preview"
        );
        assert_eq!(
            document_template_failure_matrix_route(),
            "/api/document-templates/failure-matrix"
        );
        assert_eq!(
            document_template_visual_contract_route(),
            "/api/document-templates/visual-contract"
        );
        assert_eq!(
            document_template_accessibility_route(),
            "/api/document-templates/accessibility"
        );
        assert_eq!(
            document_template_post_deploy_smoke_route(),
            "/api/document-templates/post-deploy-smoke"
        );
        assert_eq!(
            document_template_production_gate_route(),
            "/api/document-templates/production-gate"
        );

        let request = document_template_usage_record_request(
            " 00000000-0000-0000-0000-000000000101 ",
            " 00000000-0000-0000-0000-000000000202 ",
            " v3 ",
            " invoice ",
        );

        assert_eq!(request.load_id, "00000000-0000-0000-0000-000000000101");
        assert_eq!(
            request.generated_document_id,
            "00000000-0000-0000-0000-000000000202"
        );
        assert_eq!(request.template_version, "v3");
        assert_eq!(request.document_type, "invoice");
    }

    #[test]
    fn document_template_approval_route_uses_template_type_and_note() {
        assert_eq!(
            document_template_approval_route(" tmpl-123 "),
            "/api/document-templates/tmpl-123/approval"
        );

        let request = document_template_approval_request(" invoice ", " Approved ");
        assert_eq!(request.template_type, "invoice");
        assert_eq!(request.note.as_deref(), Some("Approved"));
    }

    #[test]
    fn document_template_change_request_payload_tracks_response_and_resolution() {
        let request = document_template_change_request_request(
            " invoice ",
            " Update payment terms. ",
            Some(" Terms updated. "),
            Some(" Changes verified. "),
        );

        assert_eq!(request.template_type, "invoice");
        assert_eq!(request.action.as_deref(), Some("request_changes"));
        assert_eq!(request.note.as_deref(), Some("Update payment terms."));
        assert_eq!(request.author_response.as_deref(), Some("Terms updated."));
        assert_eq!(
            request.resolution_note.as_deref(),
            Some("Changes verified.")
        );
        assert_eq!(
            document_template_approval_discussion_summary("changes_requested", 3),
            "Changes requested | 3 discussion entries"
        );
    }

    #[test]
    fn document_template_approval_sla_summary_shows_age_approver_and_alert() {
        let state = DocumentTemplateApprovalSlaState {
            approval_age_minutes: Some(210),
            assigned_approver: Some("approver@saber.test".to_string()),
            sla_minutes: Some(120),
            sla_breached: true,
            alert_required: true,
            task_owner: Some("owner@saber.test".to_string()),
            message: Some(
                "Approval SLA breached: waiting 210 minutes for approver@saber.test.".to_string(),
            ),
        };

        assert_eq!(
            document_template_approval_sla_summary(Some(&state)),
            "Approval waiting 3h 30m | Approver approver@saber.test | SLA breached | Task owner owner@saber.test"
        );
        assert_eq!(
            document_template_approval_sla_summary(None),
            "No approval SLA tracking"
        );
    }

    #[test]
    fn document_template_permission_route_and_action_gate_cover_expected_actions() {
        assert_eq!(
            document_template_permissions_route(),
            "/api/document-templates/permissions"
        );
        assert_eq!(
            document_template_permission_actions(),
            vec![
                "view",
                "create",
                "edit",
                "approve",
                "publish",
                "disable",
                "archive",
                "use",
                "test_render",
                "import",
                "export",
                "rollback",
                "analytics",
                "generate",
                "admin"
            ]
        );
        assert!(document_template_action_enabled(
            &["document_templates.export".to_string()],
            "export"
        ));
        assert!(document_template_action_enabled(
            &["document_templates.analytics".to_string()],
            "analytics"
        ));
        assert!(document_template_action_enabled(
            &["document_templates.generate".to_string()],
            "generate"
        ));
        assert!(document_template_action_enabled(
            &["search.documents".to_string()],
            "archive"
        ));
        assert!(!document_template_action_enabled(
            &["search.loads".to_string()],
            "publish"
        ));
    }
}
