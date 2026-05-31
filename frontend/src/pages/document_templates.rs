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
    "Ownership",
    "Last updated",
    "Usage",
];
const SORTABLE_DOCUMENT_TEMPLATE_COLUMNS: [(&str, TemplateSort); 5] = [
    ("Category", TemplateSort::DocumentTypeAsc),
    ("Status", TemplateSort::StatusAsc),
    ("Owner", TemplateSort::OwnerAsc),
    ("Last updated", TemplateSort::UpdatedDesc),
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
const DOCUMENT_TEMPLATE_PERMISSIONS: [(&str, &str); 7] = [
    ("view", "document_templates.view"),
    ("create", "document_templates.create"),
    ("edit", "document_templates.edit"),
    ("approve", "document_templates.approve"),
    ("publish", "document_templates.publish"),
    ("archive", "document_templates.archive"),
    ("generate", "document_templates.generate"),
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
    version: String,
    owner: Option<String>,
    backup_owner: Option<String>,
    reviewer: Option<String>,
    approver: Option<String>,
    updated_at: String,
    usage_count: u32,
}

struct DocumentTemplateRow {
    template_name: String,
    category: String,
    status: String,
    version: String,
    owner: String,
    ownership_summary: String,
    updated_at: String,
    usage_count: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct DocumentTemplateEditorDraft {
    template_type: String,
    template_body: String,
    header: String,
    footer: String,
    logo_url: String,
    signature_blocks: String,
    page_settings: String,
    terms: String,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplatePreviewRequest {
    load_id: String,
    template_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    template_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    generation_context: Option<String>,
    #[serde(default)]
    internal_only: bool,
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
    header: String,
    footer: String,
    logo_url: Option<String>,
    signature_blocks: Vec<DocumentTemplatePreviewSignatureBlock>,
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
struct DocumentTemplateGeneratedDocumentMetadata {
    file_name: String,
    content_type: String,
    status: String,
    #[allow(dead_code)]
    watermarks: Vec<DocumentTemplateAppliedWatermark>,
    #[allow(dead_code)]
    quality_check: Option<DocumentTemplateQualityCheckResult>,
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentTemplateDocxExportResponse {
    file_name: String,
    content_type: String,
    disposition: String,
    #[allow(dead_code)]
    watermarks: Vec<DocumentTemplateAppliedWatermark>,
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
    branding: Option<DocumentTemplateBrandingRecord>,
    recipient_controls: Option<DocumentTemplateRecipientControls>,
    required_document_mappings: Option<Vec<DocumentTemplateRequiredDocumentMapping>>,
    reason: Option<String>,
    replacement_template_id: Option<String>,
    approved_deprecation_exception: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct DocumentTemplateApprovalRequest {
    template_type: String,
    note: Option<String>,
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

fn document_template_library_route(sort: TemplateSort) -> String {
    format!("/api/document-templates?sort={}", template_sort_query(sort))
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

fn document_template_assignment_specificity_fields() -> Vec<&'static str> {
    vec![
        "customer_id",
        "carrier_id",
        "load_type",
        "mode",
        "equipment",
        "branch",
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
            generation_context: None,
            internal_only: false,
            recipient_mode: None,
            recipient_controls: None,
            draft: DocumentTemplatePreviewDraft {
                template_type,
                template_body: draft.template_body.clone(),
                header: draft.header.clone(),
                footer: draft.footer.clone(),
                logo_url: if draft.logo_url.trim().is_empty() {
                    None
                } else {
                    Some(draft.logo_url.trim().to_string())
                },
                signature_blocks: Vec::new(),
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
        branding: None,
        recipient_controls: None,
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
        note: note
            .trim()
            .is_empty()
            .then(|| None)
            .unwrap_or_else(|| Some(note.trim().to_string())),
    }
}

fn document_template_table_row(record: &DocumentTemplateRecord) -> DocumentTemplateRow {
    DocumentTemplateRow {
        template_name: non_empty(&record.template_name, "Untitled template"),
        category: document_template_category_label(&record.category),
        status: operator_label(&record.status),
        version: non_empty(&record.version, "v1"),
        owner: record
            .owner
            .as_ref()
            .map(|value| non_empty(value, "Unassigned"))
            .unwrap_or_else(|| "Unassigned".to_string()),
        ownership_summary: document_template_ownership_summary(record),
        updated_at: compact_date(&record.updated_at),
        usage_count: record.usage_count.to_string(),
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
    let templates = create_rw_signal(Vec::<DocumentTemplateRecord>::new());
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let active_template_id = create_rw_signal("new".to_string());
    let editor_draft = create_rw_signal(load_document_template_editor_draft("new"));
    let preview_load_id = create_rw_signal(String::new());
    let preview_body = create_rw_signal(None::<String>);
    let preview_missing_messages = create_rw_signal(Vec::<String>::new());
    let preview_error = create_rw_signal(None::<String>);
    let generated_pdf = create_rw_signal(None::<String>);
    let pdf_error = create_rw_signal(None::<String>);
    let exported_docx = create_rw_signal(None::<String>);
    let docx_error = create_rw_signal(None::<String>);

    create_effect(move |_| {
        let sort = selected_sort.get();
        loading.set(true);
        error.set(None);

        spawn_local(async move {
            match Request::get(&document_template_library_route(sort))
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
        <section class="feature-page document-templates-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Document Templates"</h1>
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
                                                    </td>
                                                    <td>{row.category}</td>
                                                    <td><span class="document-template-status">{row.status}</span></td>
                                                    <td>{row.version}</td>
                                                    <td>{row.owner}</td>
                                                    <td>{row.ownership_summary}</td>
                                                    <td>{row.updated_at}</td>
                                                    <td class="document-template-usage">{row.usage_count}</td>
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
                    <div class="inspector-header">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>"No selection"</h2>
                    </div>
                    <dl class="inspector-list">
                        {INSPECTOR.iter().map(|field| view! {
                            <div>
                                <dt>{*field}</dt>
                                <dd>"-"</dd>
                            </div>
                        }).collect_view()}
                    </dl>
                    <section class="document-template-editor" aria-label="Template editor">
                        <div class="document-template-preview-controls">
                            <label>
                                <span>"Load ID"</span>
                                <input
                                    prop:value=move || preview_load_id.get()
                                    on:input=move |event| preview_load_id.set(event_target_value(&event))
                                />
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
                                    let (route, request) = document_template_preview_request(&template_id, &load_id, &draft);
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
                                                        preview_body.set(Some(body.rendered_body));
                                                        preview_missing_messages.set(
                                                            body.missing_fields
                                                                .into_iter()
                                                                .map(|field| field.message)
                                                                .collect(),
                                                        );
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
                                    let (route, request) = document_template_pdf_generation_request(&template_id, &load_id, &draft);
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
                                                        "{} · {} · {}",
                                                        body.document.file_name,
                                                        body.document.content_type,
                                                        body.document.status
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
                                    let (route, request) = document_template_docx_export_request(&template_id, &load_id, &draft);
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
                                                        "{} · {} · {}",
                                                        body.file_name,
                                                        body.content_type,
                                                        body.disposition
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
                            <p class="document-template-generated-pdf">{message}</p>
                        })}
                        {move || exported_docx.get().map(|message| view! {
                            <p class="document-template-generated-pdf">{message}</p>
                        })}
                        {move || preview_body.get().map(|body| view! {
                            <div class="document-template-preview-result" aria-label="Template preview">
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
                "Ownership",
                "Last updated",
                "Usage"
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
    fn document_template_rows_are_dense_and_operator_readable() {
        let record = DocumentTemplateRecord {
            id: "tmpl-1".to_string(),
            template_name: "Carrier Rate Confirmation".to_string(),
            category: "rate_confirmation".to_string(),
            document_type: "rate_confirmation".to_string(),
            status: "active".to_string(),
            version: "v3".to_string(),
            owner: None,
            backup_owner: None,
            reviewer: None,
            approver: None,
            updated_at: "2026-05-27T22:10:00Z".to_string(),
            usage_count: 42,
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
            version: "v4".to_string(),
            owner: Some("owner@saber.test".to_string()),
            backup_owner: Some("backup@saber.test".to_string()),
            reviewer: Some("reviewer@saber.test".to_string()),
            approver: Some("approver@saber.test".to_string()),
            updated_at: "2026-05-31T12:00:00Z".to_string(),
            usage_count: 17,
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
            header: "Header".to_string(),
            footer: "Footer".to_string(),
            logo_url: "/logo.png".to_string(),
            signature_blocks: "Carrier Signature".to_string(),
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
            header: "Header".to_string(),
            footer: "Footer".to_string(),
            logo_url: "/assets/company-logo.png".to_string(),
            signature_blocks: "Customer Signature".to_string(),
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
    fn document_template_permission_route_and_action_gate_cover_expected_actions() {
        assert_eq!(
            document_template_permissions_route(),
            "/api/document-templates/permissions"
        );
        assert_eq!(
            document_template_permission_actions(),
            vec!["view", "create", "edit", "approve", "publish", "archive", "generate"]
        );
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
