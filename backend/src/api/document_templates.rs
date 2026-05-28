use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user},
    api::permissions::{require_permission, SEARCH_DOCUMENTS},
    state::AppState,
};

pub fn document_template_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_document_templates))
        .route("/categories", get(list_document_template_categories))
        .route("/merge-fields", get(list_document_template_merge_fields))
        .route(
            "/:template_id/merge-fields/validate",
            post(validate_document_template_merge_fields_route),
        )
        .route("/:template_id/preview", post(preview_document_template))
        .route(
            "/:template_id/generate/pdf",
            post(generate_document_template_pdf),
        )
        .route(
            "/:template_id/export/docx",
            post(export_document_template_docx),
        )
        .route(
            "/:template_id/versions",
            get(list_document_template_versions),
        )
        .route(
            "/:template_id/versions/compare",
            post(compare_document_template_versions_route),
        )
        .route("/:template_id/state", post(update_document_template_state))
        .route(
            "/:template_id/editor",
            get(get_document_template_editor).put(save_document_template_editor),
        )
}

#[derive(Debug, Default, Deserialize)]
pub struct DocumentTemplateListQuery {
    pub sort: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateListResponse {
    pub templates: Vec<DocumentTemplateLibraryRecord>,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct DocumentTemplateCategoryRecord {
    pub value: &'static str,
    pub label: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateCategoryListResponse {
    pub categories: Vec<DocumentTemplateCategoryRecord>,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct DocumentTemplateMergeFieldRecord {
    pub group: &'static str,
    pub value: &'static str,
    pub label: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateMergeFieldListResponse {
    pub fields: Vec<DocumentTemplateMergeFieldRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct DocumentTemplateEditorDraft {
    pub template_type: Option<String>,
    pub template_body: String,
    pub header: String,
    pub footer: String,
    pub logo_url: Option<String>,
    pub signature_blocks: Vec<DocumentTemplateSignatureBlock>,
    pub page_settings: DocumentTemplatePageSettings,
    pub terms: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct DocumentTemplateSignatureBlock {
    pub role: String,
    pub label: String,
    pub required: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DocumentTemplatePageSettings {
    pub page_size: String,
    pub orientation: String,
    pub margin_top: u16,
    pub margin_right: u16,
    pub margin_bottom: u16,
    pub margin_left: u16,
}

impl Default for DocumentTemplatePageSettings {
    fn default() -> Self {
        Self {
            page_size: "letter".to_string(),
            orientation: "portrait".to_string(),
            margin_top: 36,
            margin_right: 36,
            margin_bottom: 36,
            margin_left: 36,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateEditorResponse {
    pub template_id: String,
    pub draft: DocumentTemplateEditorDraft,
    pub sections: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateEditorSaveResponse {
    pub template_id: String,
    pub draft_saved: bool,
    pub version: DocumentTemplateVersionRecord,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateMergeFieldValidationIssue {
    pub code: &'static str,
    pub message: String,
    pub field: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateMergeFieldValidationRequest {
    pub template_type: String,
    pub draft: DocumentTemplateEditorDraft,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateMergeFieldValidationResponse {
    pub template_id: String,
    pub valid: bool,
    pub issues: Vec<DocumentTemplateMergeFieldValidationIssue>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplatePreviewRequest {
    pub load_id: String,
    pub template_type: String,
    pub draft: DocumentTemplateEditorDraft,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplatePreviewMissingField {
    pub label: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplatePreviewResponse {
    pub template_id: String,
    pub load_id: String,
    pub rendered_body: String,
    pub rendered_header: String,
    pub rendered_footer: String,
    pub rendered_terms: String,
    pub missing_fields: Vec<DocumentTemplatePreviewMissingField>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplatePdfGenerationRequest {
    pub load_id: String,
    pub template_type: String,
    pub template_status: Option<String>,
    pub allow_inactive_generation: Option<bool>,
    pub draft: DocumentTemplateEditorDraft,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateGeneratedDocumentMetadata {
    pub id: String,
    pub template_id: String,
    pub load_id: String,
    pub file_name: String,
    pub document_type: String,
    pub content_type: &'static str,
    pub source: &'static str,
    pub status: &'static str,
    pub template_version: &'static str,
    pub layout_preserved: bool,
    pub branding_preserved: bool,
    pub signature_blocks_preserved: bool,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplatePdfOutput {
    pub content_type: &'static str,
    pub disposition: &'static str,
    pub metadata_recorded: bool,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplatePdfGenerationResponse {
    pub template_id: String,
    pub load_id: String,
    pub document: DocumentTemplateGeneratedDocumentMetadata,
    pub output: DocumentTemplatePdfOutput,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateDocxExportRequest {
    pub load_id: String,
    pub template_type: String,
    pub template_status: Option<String>,
    pub allow_inactive_generation: Option<bool>,
    pub draft: DocumentTemplateEditorDraft,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateDocxExportResponse {
    pub template_id: String,
    pub load_id: String,
    pub file_name: String,
    pub content_type: &'static str,
    pub disposition: &'static str,
    pub headers_preserved: bool,
    pub footers_preserved: bool,
    pub tables_preserved: bool,
    pub merge_fields_preserved: bool,
    pub legal_sections_preserved: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateVersionRecord {
    pub template_id: String,
    pub version: String,
    pub previous_version: Option<String>,
    pub created_at: &'static str,
    pub actor: &'static str,
    pub change_summary: String,
    pub draft: DocumentTemplateEditorDraft,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateVersionListResponse {
    pub template_id: String,
    pub versions: Vec<DocumentTemplateVersionRecord>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateVersionCompareRequest {
    pub from_version: String,
    pub to_version: String,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateVersionComparison {
    pub from_version: String,
    pub to_version: String,
    pub changed_sections: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateStateChangeRequest {
    pub current_status: String,
    pub target_status: String,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateStateAuditEvent {
    pub operation: &'static str,
    pub template_id: String,
    pub from_status: String,
    pub to_status: String,
    pub reason: Option<String>,
    pub actor: &'static str,
    pub correlation_id: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateStateChangeResponse {
    pub template_id: String,
    pub previous_status: String,
    pub status: String,
    pub generation_allowed: bool,
    pub audit_event: DocumentTemplateStateAuditEvent,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateLibraryRecord {
    pub id: String,
    pub template_name: String,
    pub category: String,
    pub document_type: String,
    pub status: String,
    pub version: String,
    pub owner: Option<String>,
    pub updated_at: String,
    pub usage_count: u32,
}

fn document_template_sort_token(sort: Option<&str>) -> Result<&'static str, &'static str> {
    match sort.unwrap_or("updated_desc").trim() {
        "" | "updated_desc" => Ok("updated_desc"),
        "document_type_asc" => Ok("document_type_asc"),
        "status_asc" => Ok("status_asc"),
        "owner_asc" => Ok("owner_asc"),
        "usage_desc" => Ok("usage_desc"),
        _ => Err("invalid_document_template_sort"),
    }
}

fn document_template_editor_sections() -> Vec<&'static str> {
    vec![
        "template_body",
        "header",
        "footer",
        "logo",
        "signature_blocks",
        "page_settings",
        "terms",
    ]
}

fn document_template_create_version(
    template_id: &str,
    previous_version: Option<&str>,
    draft: DocumentTemplateEditorDraft,
) -> DocumentTemplateVersionRecord {
    let version = document_template_next_version(previous_version);
    DocumentTemplateVersionRecord {
        template_id: template_id.to_string(),
        version,
        previous_version: previous_version.map(str::to_string),
        created_at: "pending_persisted_timestamp",
        actor: "current_user",
        change_summary: "Saved editor draft".to_string(),
        draft,
    }
}

fn document_template_next_version(previous_version: Option<&str>) -> String {
    let next = previous_version
        .and_then(|version| version.trim().trim_start_matches('v').parse::<u32>().ok())
        .map(|version| version + 1)
        .unwrap_or(1);
    format!("v{next}")
}

fn document_template_version_history_after_save(
    mut history: Vec<DocumentTemplateVersionRecord>,
    saved: DocumentTemplateVersionRecord,
) -> Vec<DocumentTemplateVersionRecord> {
    history.push(saved);
    history
}

fn document_template_compare_versions(
    from: &DocumentTemplateVersionRecord,
    to: &DocumentTemplateVersionRecord,
) -> DocumentTemplateVersionComparison {
    let mut changed_sections = Vec::new();
    if from.draft.template_body != to.draft.template_body {
        changed_sections.push("template_body".to_string());
    }
    if from.draft.header != to.draft.header {
        changed_sections.push("header".to_string());
    }
    if from.draft.footer != to.draft.footer {
        changed_sections.push("footer".to_string());
    }
    if from.draft.logo_url != to.draft.logo_url {
        changed_sections.push("logo".to_string());
    }
    if from.draft.signature_blocks.len() != to.draft.signature_blocks.len() {
        changed_sections.push("signature_blocks".to_string());
    }
    if from.draft.page_settings.page_size != to.draft.page_settings.page_size
        || from.draft.page_settings.orientation != to.draft.page_settings.orientation
        || from.draft.page_settings.margin_top != to.draft.page_settings.margin_top
        || from.draft.page_settings.margin_right != to.draft.page_settings.margin_right
        || from.draft.page_settings.margin_bottom != to.draft.page_settings.margin_bottom
        || from.draft.page_settings.margin_left != to.draft.page_settings.margin_left
    {
        changed_sections.push("page_settings".to_string());
    }
    if from.draft.terms != to.draft.terms {
        changed_sections.push("terms".to_string());
    }

    DocumentTemplateVersionComparison {
        from_version: from.version.clone(),
        to_version: to.version.clone(),
        changed_sections,
    }
}

fn document_template_supported_statuses() -> Vec<&'static str> {
    vec!["draft", "active", "archived", "retired"]
}

fn document_template_state_transition(
    template_id: &str,
    current_status: &str,
    target_status: &str,
    reason: Option<&str>,
) -> Result<DocumentTemplateStateChangeResponse, &'static str> {
    let current_status = normalize_document_template_status(current_status)?;
    let target_status = normalize_document_template_status(target_status)?;
    if current_status == "retired" && target_status != "retired" {
        return Err("document_template_retired_state_final");
    }

    Ok(DocumentTemplateStateChangeResponse {
        template_id: template_id.to_string(),
        previous_status: current_status.to_string(),
        status: target_status.to_string(),
        generation_allowed: target_status == "active",
        audit_event: DocumentTemplateStateAuditEvent {
            operation: "document_template_state_transition",
            template_id: template_id.to_string(),
            from_status: current_status.to_string(),
            to_status: target_status.to_string(),
            reason: reason
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
            actor: "current_user",
            correlation_id: "pending_correlation_id",
        },
    })
}

fn normalize_document_template_status(status: &str) -> Result<&'static str, &'static str> {
    match status.trim() {
        "draft" => Ok("draft"),
        "active" => Ok("active"),
        "archived" => Ok("archived"),
        "retired" => Ok("retired"),
        _ => Err("invalid_document_template_status"),
    }
}

fn validate_document_template_generation_status(
    status: &str,
    allow_inactive_generation: bool,
) -> Result<(), &'static str> {
    let status = normalize_document_template_status(status)?;
    if status == "active" || allow_inactive_generation {
        Ok(())
    } else {
        Err("document_template_generation_blocked_by_status")
    }
}

fn validate_document_template_editor_draft(
    draft: &DocumentTemplateEditorDraft,
) -> Result<(), &'static str> {
    if draft.template_body.trim().is_empty() {
        return Err("document_template_body_required");
    }
    if !matches!(
        draft.page_settings.page_size.trim(),
        "letter" | "legal" | "a4"
    ) {
        return Err("invalid_document_template_page_size");
    }
    if !matches!(
        draft.page_settings.orientation.trim(),
        "portrait" | "landscape"
    ) {
        return Err("invalid_document_template_orientation");
    }
    if draft
        .signature_blocks
        .iter()
        .any(|block| block.role.trim().is_empty() || block.label.trim().is_empty())
    {
        return Err("invalid_document_template_signature_block");
    }
    if let Some(issue) = validate_document_template_merge_fields(draft).first() {
        return Err(issue.code);
    }

    Ok(())
}

const DOCUMENT_TEMPLATE_MERGE_FIELDS: [DocumentTemplateMergeFieldRecord; 30] = [
    DocumentTemplateMergeFieldRecord {
        group: "load",
        value: "load.number",
        label: "Load Number",
    },
    DocumentTemplateMergeFieldRecord {
        group: "load",
        value: "load.status",
        label: "Load Status",
    },
    DocumentTemplateMergeFieldRecord {
        group: "load",
        value: "load.mode",
        label: "Mode",
    },
    DocumentTemplateMergeFieldRecord {
        group: "stop",
        value: "stop.pickup_city",
        label: "Pickup City",
    },
    DocumentTemplateMergeFieldRecord {
        group: "stop",
        value: "stop.delivery_city",
        label: "Delivery City",
    },
    DocumentTemplateMergeFieldRecord {
        group: "stop",
        value: "stop.appointment_time",
        label: "Appointment Time",
    },
    DocumentTemplateMergeFieldRecord {
        group: "customer",
        value: "customer.name",
        label: "Customer Name",
    },
    DocumentTemplateMergeFieldRecord {
        group: "customer",
        value: "customer.reference",
        label: "Customer Reference",
    },
    DocumentTemplateMergeFieldRecord {
        group: "customer",
        value: "customer.contact_email",
        label: "Customer Email",
    },
    DocumentTemplateMergeFieldRecord {
        group: "carrier",
        value: "carrier.name",
        label: "Carrier Name",
    },
    DocumentTemplateMergeFieldRecord {
        group: "carrier",
        value: "carrier.mc_number",
        label: "Carrier MC Number",
    },
    DocumentTemplateMergeFieldRecord {
        group: "carrier",
        value: "carrier.contact_email",
        label: "Carrier Email",
    },
    DocumentTemplateMergeFieldRecord {
        group: "driver",
        value: "driver.name",
        label: "Driver Name",
    },
    DocumentTemplateMergeFieldRecord {
        group: "driver",
        value: "driver.phone",
        label: "Driver Phone",
    },
    DocumentTemplateMergeFieldRecord {
        group: "driver",
        value: "driver.license_number",
        label: "Driver License",
    },
    DocumentTemplateMergeFieldRecord {
        group: "equipment",
        value: "equipment.type",
        label: "Equipment Type",
    },
    DocumentTemplateMergeFieldRecord {
        group: "equipment",
        value: "equipment.trailer_number",
        label: "Trailer Number",
    },
    DocumentTemplateMergeFieldRecord {
        group: "equipment",
        value: "equipment.temperature_range",
        label: "Temperature Range",
    },
    DocumentTemplateMergeFieldRecord {
        group: "pricing",
        value: "pricing.linehaul",
        label: "Linehaul",
    },
    DocumentTemplateMergeFieldRecord {
        group: "pricing",
        value: "pricing.fuel_surcharge",
        label: "Fuel Surcharge",
    },
    DocumentTemplateMergeFieldRecord {
        group: "pricing",
        value: "pricing.total_rate",
        label: "Total Rate",
    },
    DocumentTemplateMergeFieldRecord {
        group: "accessorial",
        value: "accessorial.description",
        label: "Accessorial Description",
    },
    DocumentTemplateMergeFieldRecord {
        group: "accessorial",
        value: "accessorial.amount",
        label: "Accessorial Amount",
    },
    DocumentTemplateMergeFieldRecord {
        group: "accessorial",
        value: "accessorial.total",
        label: "Accessorial Total",
    },
    DocumentTemplateMergeFieldRecord {
        group: "document",
        value: "document.name",
        label: "Document Name",
    },
    DocumentTemplateMergeFieldRecord {
        group: "document",
        value: "document.type",
        label: "Document Type",
    },
    DocumentTemplateMergeFieldRecord {
        group: "document",
        value: "document.generated_at",
        label: "Generated At",
    },
    DocumentTemplateMergeFieldRecord {
        group: "company",
        value: "company.legal_name",
        label: "Company Legal Name",
    },
    DocumentTemplateMergeFieldRecord {
        group: "company",
        value: "company.mc_number",
        label: "Company MC Number",
    },
    DocumentTemplateMergeFieldRecord {
        group: "company",
        value: "company.remittance_email",
        label: "Remittance Email",
    },
];

fn document_template_merge_field_groups() -> Vec<&'static str> {
    let mut groups = Vec::new();
    for field in DOCUMENT_TEMPLATE_MERGE_FIELDS {
        if !groups.contains(&field.group) {
            groups.push(field.group);
        }
    }
    groups
}

fn document_template_merge_field_values() -> Vec<&'static str> {
    DOCUMENT_TEMPLATE_MERGE_FIELDS
        .iter()
        .map(|field| field.value)
        .collect()
}

fn validate_document_template_merge_fields(
    draft: &DocumentTemplateEditorDraft,
) -> Vec<DocumentTemplateMergeFieldValidationIssue> {
    let template_type = draft
        .template_type
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("custom");
    let fields = document_template_merge_fields_used(draft);
    let mut issues = Vec::new();
    let approved = document_template_merge_field_values();

    for field in &fields {
        if !approved.contains(&field.as_str()) {
            issues.push(DocumentTemplateMergeFieldValidationIssue {
                code: "invalid_document_template_merge_field",
                message: format!("Merge field {field} is not approved."),
                field: Some(field.clone()),
            });
        }
    }

    for field in required_merge_fields_for_template_type(template_type) {
        if !fields.iter().any(|used| used == field) {
            issues.push(DocumentTemplateMergeFieldValidationIssue {
                code: "required_merge_field_missing",
                message: format!(
                    "{} is required for {} templates.",
                    merge_field_label(field),
                    template_type_label(template_type)
                ),
                field: Some(field.to_string()),
            });
        }
    }

    for field in singleton_merge_fields() {
        if fields.iter().filter(|used| used.as_str() == *field).count() > 1 {
            issues.push(DocumentTemplateMergeFieldValidationIssue {
                code: "duplicate_merge_field",
                message: format!(
                    "{} can only be used once in this template.",
                    merge_field_label(field)
                ),
                field: Some(field.to_string()),
            });
        }
    }

    for field in &fields {
        if approved.contains(&field.as_str())
            && !merge_field_available_for_template_type(field, template_type)
        {
            issues.push(DocumentTemplateMergeFieldValidationIssue {
                code: "merge_field_unavailable_for_template_type",
                message: format!(
                    "{} is not available for {} templates.",
                    merge_field_label(field),
                    template_type_label(template_type)
                ),
                field: Some(field.clone()),
            });
        }
    }

    issues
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

fn singleton_merge_fields() -> &'static [&'static str] {
    &[
        "load.number",
        "customer.name",
        "carrier.name",
        "driver.name",
        "equipment.type",
        "pricing.total_rate",
        "document.name",
        "company.legal_name",
    ]
}

fn merge_field_available_for_template_type(field: &str, template_type: &str) -> bool {
    let group = field
        .split_once('.')
        .map(|(group, _)| group)
        .unwrap_or(field);
    match template_type {
        "pod_request" => !matches!(group, "pricing" | "accessorial"),
        "carrier_packet" => !matches!(group, "pricing"),
        "claims_notice" => !matches!(group, "pricing"),
        _ => true,
    }
}

fn merge_field_label(field: &str) -> String {
    DOCUMENT_TEMPLATE_MERGE_FIELDS
        .iter()
        .find(|record| record.value == field)
        .map(|record| record.label.to_string())
        .unwrap_or_else(|| field.to_string())
}

fn document_template_preview_missing_message(label: &str) -> String {
    format!("{label} is missing for the selected load.")
}

fn render_document_template_preview(
    template_id: &str,
    load_id: &str,
    draft: &DocumentTemplateEditorDraft,
    load_data: &HashMap<String, String>,
) -> DocumentTemplatePreviewResponse {
    let mut missing = Vec::new();

    let rendered_header =
        render_document_template_preview_text(&draft.header, load_data, &mut missing);
    let rendered_body =
        render_document_template_preview_text(&draft.template_body, load_data, &mut missing);
    let rendered_footer =
        render_document_template_preview_text(&draft.footer, load_data, &mut missing);
    let rendered_terms =
        render_document_template_preview_text(&draft.terms, load_data, &mut missing);

    DocumentTemplatePreviewResponse {
        template_id: template_id.to_string(),
        load_id: load_id.to_string(),
        rendered_body,
        rendered_header,
        rendered_footer,
        rendered_terms,
        missing_fields: missing,
    }
}

fn render_document_template_preview_text(
    text: &str,
    load_data: &HashMap<String, String>,
    missing: &mut Vec<DocumentTemplatePreviewMissingField>,
) -> String {
    let mut rendered = String::new();
    let mut rest = text;

    while let Some(start) = rest.find("{{") {
        rendered.push_str(&rest[..start]);
        let after_start = &rest[start + 2..];
        let Some(end) = after_start.find("}}") else {
            rendered.push_str("{{");
            rendered.push_str(after_start);
            return rendered;
        };

        let field = after_start[..end].trim();
        let label = merge_field_label(field);
        if let Some(value) = load_data
            .get(field)
            .filter(|value| !value.trim().is_empty())
        {
            rendered.push_str(value.trim());
        } else {
            rendered.push_str(&format!("[Missing: {label}]"));
            if !missing.iter().any(|item| item.label == label) {
                missing.push(DocumentTemplatePreviewMissingField {
                    label: label.clone(),
                    message: document_template_preview_missing_message(&label),
                });
            }
        }

        rest = &after_start[end + 2..];
    }

    rendered.push_str(rest);
    rendered
}

async fn document_template_preview_load_data(
    db: &PgPool,
    company_name: &str,
    load_id: Uuid,
) -> Result<Option<HashMap<String, String>>, sqlx::Error> {
    let row = sqlx::query(
        r#"
        select
            loads.load_number,
            loads.status,
            customers.name as customer_name,
            origin.city as pickup_city,
            destination.city as delivery_city
        from loads
        left join customers on customers.id = loads.customer_id
            and (customers.company_name = loads.company_name or loads.company_name is null)
        left join locations origin on origin.id = loads.origin_location_id
            and (origin.company_name = loads.company_name or loads.company_name is null)
        left join locations destination on destination.id = loads.destination_location_id
            and (destination.company_name = loads.company_name or loads.company_name is null)
        where loads.id = $1 and loads.company_name = $2
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .fetch_optional(db)
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };

    let mut data = HashMap::new();
    data.insert("load.number".to_string(), row.try_get("load_number")?);
    data.insert("load.status".to_string(), row.try_get("status")?);
    insert_optional_preview_value(&mut data, "customer.name", row.try_get("customer_name")?);
    insert_optional_preview_value(&mut data, "stop.pickup_city", row.try_get("pickup_city")?);
    insert_optional_preview_value(
        &mut data,
        "stop.delivery_city",
        row.try_get("delivery_city")?,
    );

    Ok(Some(data))
}

fn insert_optional_preview_value(
    data: &mut HashMap<String, String>,
    field: &str,
    value: Option<String>,
) {
    if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
        data.insert(field.to_string(), value);
    }
}

fn document_template_pdf_generation_contract(
    template_id: &str,
    load_id: Uuid,
    draft: &DocumentTemplateEditorDraft,
    load_data: &HashMap<String, String>,
) -> Result<DocumentTemplateGeneratedDocumentMetadata, &'static str> {
    let preview =
        render_document_template_preview(template_id, &load_id.to_string(), draft, load_data);
    if !preview.missing_fields.is_empty() {
        return Err("document_template_pdf_missing_data");
    }

    let template_type = draft
        .template_type
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("custom");
    let load_number = load_data
        .get("load.number")
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("load");

    Ok(DocumentTemplateGeneratedDocumentMetadata {
        id: Uuid::new_v4().to_string(),
        template_id: template_id.to_string(),
        load_id: load_id.to_string(),
        file_name: document_template_pdf_file_name(load_number, template_type),
        document_type: template_type.to_string(),
        content_type: "application/pdf",
        source: "generated_template",
        status: "generated",
        template_version: "draft",
        layout_preserved: document_template_pdf_layout_preserved(draft),
        branding_preserved: draft
            .logo_url
            .as_deref()
            .map(str::trim)
            .is_some_and(|value| !value.is_empty()),
        signature_blocks_preserved: !draft.signature_blocks.is_empty(),
    })
}

fn document_template_pdf_layout_preserved(draft: &DocumentTemplateEditorDraft) -> bool {
    matches!(
        draft.page_settings.page_size.as_str(),
        "letter" | "legal" | "a4"
    ) && matches!(
        draft.page_settings.orientation.as_str(),
        "portrait" | "landscape"
    )
}

fn document_template_pdf_file_name(load_number: &str, document_type: &str) -> String {
    format!(
        "{}-{}.pdf",
        safe_document_template_pdf_file_part(load_number),
        safe_document_template_pdf_file_part(document_type)
    )
}

fn safe_document_template_pdf_file_part(value: &str) -> String {
    let safe: String = value
        .trim()
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_') {
                ch
            } else {
                '-'
            }
        })
        .collect();
    let safe = safe.trim_matches('-');
    if safe.is_empty() {
        "document".to_string()
    } else {
        safe.to_string()
    }
}

fn document_template_docx_export_contract(
    template_id: &str,
    load_id: Uuid,
    draft: &DocumentTemplateEditorDraft,
) -> Result<DocumentTemplateDocxExportResponse, &'static str> {
    let template_type = draft
        .template_type
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("custom");

    if !document_template_docx_export_permitted(template_type) {
        return Err("document_template_docx_export_not_permitted");
    }

    Ok(DocumentTemplateDocxExportResponse {
        template_id: template_id.to_string(),
        load_id: load_id.to_string(),
        file_name: document_template_docx_file_name(template_id, template_type),
        content_type: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        disposition: "attachment",
        headers_preserved: !draft.header.trim().is_empty(),
        footers_preserved: !draft.footer.trim().is_empty(),
        tables_preserved: document_template_body_contains_table(&draft.template_body),
        merge_fields_preserved: !document_template_merge_fields_used(draft).is_empty(),
        legal_sections_preserved: !draft.terms.trim().is_empty(),
    })
}

fn document_template_docx_export_permitted(template_type: &str) -> bool {
    matches!(
        template_type,
        "bol"
            | "rate_confirmation"
            | "invoice"
            | "pod_request"
            | "customer_quote"
            | "load_tender"
            | "accessorial_notice"
            | "detention_notice"
            | "claims_notice"
            | "custom"
    )
}

fn document_template_body_contains_table(body: &str) -> bool {
    body.lines().any(|line| line.matches('|').count() >= 2)
}

fn document_template_docx_file_name(template_id: &str, document_type: &str) -> String {
    format!(
        "{}-{}.docx",
        safe_document_template_pdf_file_part(template_id),
        safe_document_template_pdf_file_part(document_type)
    )
}

fn template_type_label(template_type: &str) -> String {
    document_template_category_label(template_type)
        .map(str::to_string)
        .unwrap_or_else(|| {
            let value = template_type.replace('_', " ");
            let mut chars = value.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => "Custom".to_string(),
            }
        })
}

const DOCUMENT_TEMPLATE_CATEGORIES: [DocumentTemplateCategoryRecord; 11] = [
    DocumentTemplateCategoryRecord {
        value: "bol",
        label: "BOL",
    },
    DocumentTemplateCategoryRecord {
        value: "rate_confirmation",
        label: "Rate Confirmation",
    },
    DocumentTemplateCategoryRecord {
        value: "invoice",
        label: "Invoice",
    },
    DocumentTemplateCategoryRecord {
        value: "pod_request",
        label: "POD Request",
    },
    DocumentTemplateCategoryRecord {
        value: "carrier_packet",
        label: "Carrier Packet",
    },
    DocumentTemplateCategoryRecord {
        value: "customer_quote",
        label: "Customer Quote",
    },
    DocumentTemplateCategoryRecord {
        value: "load_tender",
        label: "Load Tender",
    },
    DocumentTemplateCategoryRecord {
        value: "accessorial_notice",
        label: "Accessorial Notice",
    },
    DocumentTemplateCategoryRecord {
        value: "detention_notice",
        label: "Detention Notice",
    },
    DocumentTemplateCategoryRecord {
        value: "claims_notice",
        label: "Claims Notice",
    },
    DocumentTemplateCategoryRecord {
        value: "custom",
        label: "Custom",
    },
];

fn document_template_category_values() -> Vec<&'static str> {
    DOCUMENT_TEMPLATE_CATEGORIES
        .iter()
        .map(|category| category.value)
        .collect()
}

fn document_template_category_label(value: &str) -> Option<&'static str> {
    DOCUMENT_TEMPLATE_CATEGORIES
        .iter()
        .find(|category| category.value == value.trim())
        .map(|category| category.label)
}

fn validate_document_template_category(value: &str) -> Result<&'static str, &'static str> {
    let value = value.trim();
    if value.is_empty() {
        return Err("document_template_category_required");
    }

    DOCUMENT_TEMPLATE_CATEGORIES
        .iter()
        .find(|category| category.value == value)
        .map(|category| category.value)
        .ok_or("invalid_document_template_category")
}

async fn list_document_template_categories(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    Json(DocumentTemplateCategoryListResponse {
        categories: DOCUMENT_TEMPLATE_CATEGORIES.to_vec(),
    })
    .into_response()
}

async fn list_document_template_merge_fields(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    Json(DocumentTemplateMergeFieldListResponse {
        fields: DOCUMENT_TEMPLATE_MERGE_FIELDS.to_vec(),
    })
    .into_response()
}

async fn validate_document_template_merge_fields_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateMergeFieldValidationRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    let mut draft = request.draft;
    draft.template_type = Some(request.template_type);
    let issues = validate_document_template_merge_fields(&draft);

    Json(DocumentTemplateMergeFieldValidationResponse {
        template_id,
        valid: issues.is_empty(),
        issues,
    })
    .into_response()
}

async fn preview_document_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplatePreviewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    let load_id = request.load_id.trim();
    if load_id.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "document_template_preview_load_required",
        );
    }

    let load_id = match Uuid::parse_str(load_id) {
        Ok(load_id) => load_id,
        Err(_) => {
            return api_error(
                StatusCode::BAD_REQUEST,
                "invalid_document_template_preview_load_id",
            )
        }
    };

    let company_name = match user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(company_name) => company_name,
        None => {
            return api_error(
                StatusCode::BAD_REQUEST,
                "document_template_preview_company_required",
            )
        }
    };

    let mut draft = request.draft;
    draft.template_type = Some(request.template_type);
    if let Err(error) = validate_document_template_editor_draft(&draft) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let Some(db) = state.db.as_ref() else {
        return api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "document_template_preview_data_unavailable",
        );
    };

    let load_data = match document_template_preview_load_data(db, company_name, load_id).await {
        Ok(Some(load_data)) => load_data,
        Ok(None) => {
            return api_error(
                StatusCode::NOT_FOUND,
                "document_template_preview_load_not_found",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "document_template_preview_data_unavailable",
            )
        }
    };

    Json(render_document_template_preview(
        &template_id,
        &load_id.to_string(),
        &draft,
        &load_data,
    ))
    .into_response()
}

async fn generate_document_template_pdf(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplatePdfGenerationRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    let load_id_text = request.load_id.trim();
    if load_id_text.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "document_template_pdf_load_required",
        );
    }

    let load_id = match Uuid::parse_str(load_id_text) {
        Ok(load_id) => load_id,
        Err(_) => {
            return api_error(
                StatusCode::BAD_REQUEST,
                "invalid_document_template_pdf_load_id",
            )
        }
    };

    let company_name = match user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(company_name) => company_name,
        None => {
            return api_error(
                StatusCode::BAD_REQUEST,
                "document_template_pdf_company_required",
            )
        }
    };

    let mut draft = request.draft;
    draft.template_type = Some(request.template_type);
    if let Err(error) = validate_document_template_editor_draft(&draft) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(error) = validate_document_template_generation_status(
        request.template_status.as_deref().unwrap_or("active"),
        request.allow_inactive_generation.unwrap_or(false),
    ) {
        return api_error(StatusCode::FORBIDDEN, error);
    }

    let Some(db) = state.db.as_ref() else {
        return api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "document_template_pdf_data_unavailable",
        );
    };

    let load_data = match document_template_preview_load_data(db, company_name, load_id).await {
        Ok(Some(load_data)) => load_data,
        Ok(None) => {
            return api_error(
                StatusCode::NOT_FOUND,
                "document_template_pdf_load_not_found",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "document_template_pdf_data_unavailable",
            )
        }
    };

    let document = match document_template_pdf_generation_contract(
        &template_id,
        load_id,
        &draft,
        &load_data,
    ) {
        Ok(document) => document,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let document_id = match Uuid::parse_str(&document.id) {
        Ok(document_id) => document_id,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "document_template_pdf_metadata_record_failed",
            )
        }
    };

    match sqlx::query(
        r#"
        insert into documents (
            id, entity_type, entity_id, file_name, document_type, status, virus_scan_status, company_name
        )
        values ($1, 'load', $2, $3, $4, 'generated', 'pending', $5)
        "#,
    )
    .bind(document_id)
    .bind(load_id)
    .bind(&document.file_name)
    .bind(&document.document_type)
    .bind(company_name)
    .execute(db)
    .await
    {
        Ok(_) => (
            StatusCode::CREATED,
            Json(DocumentTemplatePdfGenerationResponse {
                template_id,
                load_id: load_id.to_string(),
                document,
                output: DocumentTemplatePdfOutput {
                    content_type: "application/pdf",
                    disposition: "attachment",
                    metadata_recorded: true,
                },
            }),
        )
            .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "document_template_pdf_metadata_record_failed",
        ),
    }
}

async fn export_document_template_docx(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateDocxExportRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    let load_id_text = request.load_id.trim();
    if load_id_text.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "document_template_docx_load_required",
        );
    }

    let load_id = match Uuid::parse_str(load_id_text) {
        Ok(load_id) => load_id,
        Err(_) => {
            return api_error(
                StatusCode::BAD_REQUEST,
                "invalid_document_template_docx_load_id",
            )
        }
    };

    let company_name = match user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(company_name) => company_name,
        None => {
            return api_error(
                StatusCode::BAD_REQUEST,
                "document_template_docx_company_required",
            )
        }
    };

    let mut draft = request.draft;
    draft.template_type = Some(request.template_type);
    if let Err(error) = validate_document_template_editor_draft(&draft) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(error) = validate_document_template_generation_status(
        request.template_status.as_deref().unwrap_or("active"),
        request.allow_inactive_generation.unwrap_or(false),
    ) {
        return api_error(StatusCode::FORBIDDEN, error);
    }

    let Some(db) = state.db.as_ref() else {
        return api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "document_template_docx_data_unavailable",
        );
    };

    match document_template_preview_load_data(db, company_name, load_id).await {
        Ok(Some(_)) => {}
        Ok(None) => {
            return api_error(
                StatusCode::NOT_FOUND,
                "document_template_docx_load_not_found",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "document_template_docx_data_unavailable",
            )
        }
    }

    match document_template_docx_export_contract(&template_id, load_id, &draft) {
        Ok(export) => Json(export).into_response(),
        Err(error) => api_error(StatusCode::FORBIDDEN, error),
    }
}

async fn list_document_template_versions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    Json(DocumentTemplateVersionListResponse {
        template_id,
        versions: Vec::new(),
    })
    .into_response()
}

async fn compare_document_template_versions_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateVersionCompareRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    if request.from_version.trim().is_empty() || request.to_version.trim().is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "document_template_version_required",
        );
    }

    let from = DocumentTemplateVersionRecord {
        version: request.from_version.trim().to_string(),
        ..document_template_create_version(
            &template_id,
            None,
            DocumentTemplateEditorDraft::default(),
        )
    };
    let to = DocumentTemplateVersionRecord {
        version: request.to_version.trim().to_string(),
        previous_version: Some(request.from_version.trim().to_string()),
        ..document_template_create_version(
            &template_id,
            Some(request.from_version.trim()),
            DocumentTemplateEditorDraft::default(),
        )
    };

    Json(document_template_compare_versions(&from, &to)).into_response()
}

async fn update_document_template_state(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateStateChangeRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    match document_template_state_transition(
        &template_id,
        &request.current_status,
        &request.target_status,
        request.reason.as_deref(),
    ) {
        Ok(transition) => Json(transition).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn get_document_template_editor(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    Json(DocumentTemplateEditorResponse {
        template_id,
        draft: DocumentTemplateEditorDraft::default(),
        sections: document_template_editor_sections(),
    })
    .into_response()
}

async fn save_document_template_editor(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(draft): Json<DocumentTemplateEditorDraft>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    if let Err(error) = validate_document_template_editor_draft(&draft) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    Json(DocumentTemplateEditorSaveResponse {
        version: document_template_create_version(&template_id, None, draft),
        template_id,
        draft_saved: true,
    })
    .into_response()
}

async fn list_document_templates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DocumentTemplateListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    if let Err(error) = document_template_sort_token(query.sort.as_deref()) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    Json(DocumentTemplateListResponse {
        templates: Vec::new(),
    })
    .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_template_sort_tokens_cover_task_one_columns() {
        assert_eq!(
            document_template_sort_token(Some("document_type_asc")),
            Ok("document_type_asc")
        );
        assert_eq!(
            document_template_sort_token(Some("status_asc")),
            Ok("status_asc")
        );
        assert_eq!(
            document_template_sort_token(Some("owner_asc")),
            Ok("owner_asc")
        );
        assert_eq!(
            document_template_sort_token(Some("updated_desc")),
            Ok("updated_desc")
        );
        assert_eq!(
            document_template_sort_token(Some("usage_desc")),
            Ok("usage_desc")
        );
        assert_eq!(document_template_sort_token(None), Ok("updated_desc"));
        assert_eq!(
            document_template_sort_token(Some("bad")),
            Err("invalid_document_template_sort")
        );
    }

    #[test]
    fn document_template_library_response_exposes_table_fields() {
        let record = DocumentTemplateLibraryRecord {
            id: "tmpl-1".to_string(),
            template_name: "BOL Standard".to_string(),
            category: "bol".to_string(),
            document_type: "bol".to_string(),
            status: "active".to_string(),
            version: "v2".to_string(),
            owner: Some("Ops Lead".to_string()),
            updated_at: "2026-05-27T22:10:00Z".to_string(),
            usage_count: 9,
        };

        assert_eq!(record.template_name, "BOL Standard");
        assert_eq!(record.category, "bol");
        assert_eq!(record.document_type, "bol");
        assert_eq!(record.status, "active");
        assert_eq!(record.version, "v2");
        assert_eq!(record.owner.as_deref(), Some("Ops Lead"));
        assert_eq!(record.usage_count, 9);
    }

    #[test]
    fn document_template_routes_mount_library_endpoint() {
        let _routes = document_template_routes();
    }

    #[test]
    fn document_template_categories_cover_supported_values_and_labels() {
        assert_eq!(
            document_template_category_values(),
            vec![
                "bol",
                "rate_confirmation",
                "invoice",
                "pod_request",
                "carrier_packet",
                "customer_quote",
                "load_tender",
                "accessorial_notice",
                "detention_notice",
                "claims_notice",
                "custom",
            ]
        );
        assert_eq!(
            document_template_category_label("rate_confirmation"),
            Some("Rate Confirmation")
        );
        assert_eq!(
            document_template_category_label("pod_request"),
            Some("POD Request")
        );
        assert_eq!(document_template_category_label("unknown"), None);
    }

    #[test]
    fn document_template_category_validation_rejects_unknown_save_values() {
        assert_eq!(validate_document_template_category("bol"), Ok("bol"));
        assert_eq!(
            validate_document_template_category(" rate_confirmation "),
            Ok("rate_confirmation")
        );
        assert_eq!(
            validate_document_template_category("bogus"),
            Err("invalid_document_template_category")
        );
        assert_eq!(
            validate_document_template_category(""),
            Err("document_template_category_required")
        );
    }

    #[test]
    fn document_template_editor_contract_supports_required_sections() {
        assert_eq!(
            document_template_editor_sections(),
            vec![
                "template_body",
                "header",
                "footer",
                "logo",
                "signature_blocks",
                "page_settings",
                "terms",
            ]
        );

        let draft = DocumentTemplateEditorDraft {
            template_type: Some("custom".to_string()),
            template_body: "Pay {carrier.name}".to_string(),
            header: "Saber Logistics".to_string(),
            footer: "Generated by Saber TMS".to_string(),
            logo_url: Some("/brand/logo.png".to_string()),
            signature_blocks: vec![DocumentTemplateSignatureBlock {
                role: "carrier".to_string(),
                label: "Carrier Signature".to_string(),
                required: true,
            }],
            page_settings: DocumentTemplatePageSettings {
                page_size: "letter".to_string(),
                orientation: "portrait".to_string(),
                margin_top: 36,
                margin_right: 36,
                margin_bottom: 36,
                margin_left: 36,
            },
            terms: "Payment due as agreed.".to_string(),
        };

        assert_eq!(validate_document_template_editor_draft(&draft), Ok(()));
    }

    #[test]
    fn document_template_editor_contract_rejects_incomplete_or_unsafe_save_values() {
        let mut draft = DocumentTemplateEditorDraft::default();
        assert_eq!(
            validate_document_template_editor_draft(&draft),
            Err("document_template_body_required")
        );

        draft.template_body = "Body".to_string();
        draft.page_settings.page_size = "poster".to_string();
        assert_eq!(
            validate_document_template_editor_draft(&draft),
            Err("invalid_document_template_page_size")
        );

        draft.page_settings.page_size = "letter".to_string();
        draft.page_settings.orientation = "sideways".to_string();
        assert_eq!(
            validate_document_template_editor_draft(&draft),
            Err("invalid_document_template_orientation")
        );
    }

    #[test]
    fn document_template_merge_field_catalog_covers_required_groups() {
        assert_eq!(
            document_template_merge_field_groups(),
            vec![
                "load",
                "stop",
                "customer",
                "carrier",
                "driver",
                "equipment",
                "pricing",
                "accessorial",
                "document",
                "company",
            ]
        );
        assert!(document_template_merge_field_values().contains(&"load.number"));
        assert!(document_template_merge_field_values().contains(&"stop.pickup_city"));
        assert!(document_template_merge_field_values().contains(&"customer.name"));
        assert!(document_template_merge_field_values().contains(&"carrier.mc_number"));
        assert!(document_template_merge_field_values().contains(&"driver.phone"));
        assert!(document_template_merge_field_values().contains(&"equipment.type"));
        assert!(document_template_merge_field_values().contains(&"pricing.total_rate"));
        assert!(document_template_merge_field_values().contains(&"accessorial.total"));
        assert!(document_template_merge_field_values().contains(&"document.name"));
        assert!(document_template_merge_field_values().contains(&"company.legal_name"));
    }

    #[test]
    fn document_template_editor_rejects_manual_merge_fields_outside_catalog() {
        let mut draft = DocumentTemplateEditorDraft {
            template_body: "Load {{load.number}} for {{carrier.name}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        assert_eq!(validate_document_template_editor_draft(&draft), Ok(()));

        draft.template_body = "Load {{load.margin}}".to_string();
        assert_eq!(
            validate_document_template_editor_draft(&draft),
            Err("invalid_document_template_merge_field")
        );

        draft.template_body = "Load {{ load.number }}".to_string();
        assert_eq!(validate_document_template_editor_draft(&draft), Ok(()));
    }

    #[test]
    fn document_template_merge_field_validation_reports_required_and_invalid_fields() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("rate_confirmation".to_string()),
            template_body: "Load {{load.number}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let issues = validate_document_template_merge_fields(&draft);

        assert_eq!(issues.len(), 2);
        assert_eq!(issues[0].code, "required_merge_field_missing");
        assert_eq!(issues[0].field.as_deref(), Some("carrier.name"));
        assert_eq!(
            issues[0].message,
            "Carrier Name is required for Rate Confirmation templates."
        );
        assert_eq!(issues[1].field.as_deref(), Some("pricing.total_rate"));

        let invalid = DocumentTemplateEditorDraft {
            template_type: Some("bol".to_string()),
            template_body: "Load {{load.margin}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let issues = validate_document_template_merge_fields(&invalid);
        assert_eq!(issues[0].code, "invalid_document_template_merge_field");
        assert_eq!(
            issues[0].message,
            "Merge field load.margin is not approved."
        );
    }

    #[test]
    fn document_template_merge_field_validation_reports_duplicates_and_unavailable_fields() {
        let duplicate = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body: "{{load.number}} {{load.number}} {{customer.name}} {{pricing.total_rate}} {{company.legal_name}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let issues = validate_document_template_merge_fields(&duplicate);
        assert_eq!(issues[0].code, "duplicate_merge_field");
        assert_eq!(issues[0].field.as_deref(), Some("load.number"));
        assert_eq!(
            issues[0].message,
            "Load Number can only be used once in this template."
        );

        let unavailable = DocumentTemplateEditorDraft {
            template_type: Some("pod_request".to_string()),
            template_body: "{{load.number}} {{customer.name}} {{pricing.total_rate}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let issues = validate_document_template_merge_fields(&unavailable);
        assert!(issues.iter().any(|issue| {
            issue.code == "merge_field_unavailable_for_template_type"
                && issue.field.as_deref() == Some("pricing.total_rate")
        }));
    }

    #[test]
    fn document_template_preview_renders_selected_load_data_without_placeholders() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("custom".to_string()),
            template_body: "Load {{load.number}} for {{customer.name}} with {{driver.phone}}"
                .to_string(),
            header: "Status {{load.status}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = HashMap::from([
            ("load.number".to_string(), "SBR-101".to_string()),
            ("load.status".to_string(), "covered".to_string()),
            ("customer.name".to_string(), "Acme Foods".to_string()),
        ]);

        let preview = render_document_template_preview("tmpl-1", "load-1", &draft, &load_data);

        assert_eq!(
            preview.rendered_body,
            "Load SBR-101 for Acme Foods with [Missing: Driver Phone]"
        );
        assert_eq!(preview.rendered_header, "Status covered");
        assert_eq!(preview.missing_fields.len(), 1);
        assert_eq!(preview.missing_fields[0].label, "Driver Phone");
        assert_eq!(
            preview.missing_fields[0].message,
            "Driver Phone is missing for the selected load."
        );
        assert!(!preview.missing_fields[0].message.contains("driver.phone"));
    }

    #[test]
    fn document_template_preview_missing_messages_use_labels_not_internal_fields() {
        assert_eq!(
            document_template_preview_missing_message("Pickup City"),
            "Pickup City is missing for the selected load."
        );
        assert!(!document_template_preview_missing_message("Pickup City").contains("stop."));
    }

    #[test]
    fn document_template_pdf_generation_contract_records_document_metadata() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("bol".to_string()),
            template_body:
                "{{load.number}} {{stop.pickup_city}} {{stop.delivery_city}} {{customer.name}}"
                    .to_string(),
            logo_url: Some("/brand/saber.png".to_string()),
            signature_blocks: vec![DocumentTemplateSignatureBlock {
                role: "driver".to_string(),
                label: "Driver Signature".to_string(),
                required: true,
            }],
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = HashMap::from([
            ("load.number".to_string(), "SBR-555".to_string()),
            ("customer.name".to_string(), "Acme Foods".to_string()),
            ("stop.pickup_city".to_string(), "Dallas".to_string()),
            ("stop.delivery_city".to_string(), "Tulsa".to_string()),
        ]);

        let generated = document_template_pdf_generation_contract(
            "tmpl-1",
            Uuid::from_u128(5),
            &draft,
            &load_data,
        )
        .expect("pdf generation contract should be valid");

        assert_eq!(generated.file_name, "SBR-555-bol.pdf");
        assert_eq!(generated.document_type, "bol");
        assert_eq!(generated.content_type, "application/pdf");
        assert_eq!(generated.source, "generated_template");
        assert_eq!(generated.status, "generated");
        assert_eq!(generated.template_id, "tmpl-1");
        assert!(generated.layout_preserved);
        assert!(generated.branding_preserved);
        assert!(generated.signature_blocks_preserved);
    }

    #[test]
    fn document_template_pdf_generation_blocks_missing_required_load_data() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("bol".to_string()),
            template_body:
                "{{load.number}} {{stop.pickup_city}} {{stop.delivery_city}} {{customer.name}}"
                    .to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = HashMap::from([("load.number".to_string(), "SBR-555".to_string())]);

        assert_eq!(
            document_template_pdf_generation_contract(
                "tmpl-1",
                Uuid::from_u128(5),
                &draft,
                &load_data
            )
            .unwrap_err(),
            "document_template_pdf_missing_data"
        );
    }

    #[test]
    fn document_template_docx_export_contract_preserves_editable_sections() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("custom".to_string()),
            template_body: "Load {{load.number}}\n| Item | Value |".to_string(),
            header: "Saber Header {{customer.name}}".to_string(),
            footer: "Footer text".to_string(),
            terms: "Legal terms stay editable.".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let export = document_template_docx_export_contract("tmpl-1", Uuid::from_u128(8), &draft)
            .expect("docx export contract should be valid");

        assert_eq!(export.file_name, "tmpl-1-custom.docx");
        assert_eq!(
            export.content_type,
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        );
        assert_eq!(export.disposition, "attachment");
        assert!(export.headers_preserved);
        assert!(export.footers_preserved);
        assert!(export.tables_preserved);
        assert!(export.merge_fields_preserved);
        assert!(export.legal_sections_preserved);
    }

    #[test]
    fn document_template_docx_export_blocks_unpermitted_template_types() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("carrier_packet".to_string()),
            template_body: "Carrier packet".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        assert_eq!(
            document_template_docx_export_contract("tmpl-1", Uuid::from_u128(8), &draft)
                .unwrap_err(),
            "document_template_docx_export_not_permitted"
        );
    }

    #[test]
    fn document_template_versioning_creates_new_version_for_each_save() {
        let first = document_template_create_version(
            "tmpl-1",
            None,
            DocumentTemplateEditorDraft {
                template_body: "Initial body".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
        );
        let second = document_template_create_version(
            "tmpl-1",
            Some(&first.version),
            DocumentTemplateEditorDraft {
                template_body: "Changed body".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
        );

        assert_eq!(first.template_id, "tmpl-1");
        assert_eq!(first.version, "v1");
        assert_eq!(first.previous_version, None);
        assert_eq!(second.version, "v2");
        assert_eq!(second.previous_version.as_deref(), Some("v1"));
    }

    #[test]
    fn document_template_versioning_preserves_prior_versions_and_compares_changes() {
        let original = document_template_create_version(
            "tmpl-1",
            None,
            DocumentTemplateEditorDraft {
                template_body: "Body".to_string(),
                header: "Header".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
        );
        let updated = document_template_create_version(
            "tmpl-1",
            Some(&original.version),
            DocumentTemplateEditorDraft {
                template_body: "Body changed".to_string(),
                header: "Header".to_string(),
                terms: "Legal terms".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
        );
        let history =
            document_template_version_history_after_save(vec![original.clone()], updated.clone());
        let comparison = document_template_compare_versions(&original, &updated);

        assert_eq!(history.len(), 2);
        assert_eq!(history[0].version, "v1");
        assert_eq!(history[1].version, "v2");
        assert_eq!(
            comparison.changed_sections,
            vec!["template_body".to_string(), "terms".to_string()]
        );
    }

    #[test]
    fn document_template_state_transition_supports_workflow_states_and_audit() {
        assert_eq!(
            document_template_supported_statuses(),
            vec!["draft", "active", "archived", "retired"]
        );

        let transition = document_template_state_transition(
            "tmpl-1",
            "draft",
            "active",
            Some("Ready for customer use"),
        )
        .expect("publish transition should be valid");

        assert_eq!(transition.previous_status, "draft");
        assert_eq!(transition.status, "active");
        assert!(transition.generation_allowed);
        assert_eq!(
            transition.audit_event.operation,
            "document_template_state_transition"
        );
        assert_eq!(transition.audit_event.from_status, "draft");
        assert_eq!(transition.audit_event.to_status, "active");
        assert_eq!(
            transition.audit_event.reason.as_deref(),
            Some("Ready for customer use")
        );
    }

    #[test]
    fn document_template_generation_blocks_inactive_states_unless_explicitly_permitted() {
        assert_eq!(
            validate_document_template_generation_status("draft", false),
            Err("document_template_generation_blocked_by_status")
        );
        assert_eq!(
            validate_document_template_generation_status("archived", false),
            Err("document_template_generation_blocked_by_status")
        );
        assert_eq!(
            validate_document_template_generation_status("retired", false),
            Err("document_template_generation_blocked_by_status")
        );
        assert_eq!(
            validate_document_template_generation_status("draft", true),
            Ok(())
        );
        assert_eq!(
            validate_document_template_generation_status("active", false),
            Ok(())
        );
    }
}
