use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use chrono::{DateTime, Datelike, FixedOffset};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user},
    api::permissions::{has_permission, SEARCH_DOCUMENTS},
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

pub fn document_template_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(list_document_templates).post(create_document_template),
        )
        .route("/categories", get(list_document_template_categories))
        .route("/merge-fields", get(list_document_template_merge_fields))
        .route("/permissions", get(list_document_template_permissions))
        .route("/import", post(import_document_template_package_route))
        .route(
            "/assignments",
            get(list_document_template_assignments).put(save_document_template_assignment),
        )
        .route(
            "/assignments/resolve",
            post(resolve_document_template_assignment),
        )
        .route(
            "/required-documents",
            get(list_required_document_mappings).put(save_required_document_mapping),
        )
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
        .route("/:template_id/rollback", post(rollback_document_template))
        .route("/:template_id/clone", post(clone_document_template))
        .route(
            "/:template_id/export",
            post(export_document_template_package_route),
        )
        .route(
            "/:template_id/required-documents",
            get(list_required_document_workflows_for_template),
        )
        .route(
            "/:template_id/archive-check",
            post(check_document_template_archive_dependencies),
        )
        .route(
            "/:template_id/usage",
            get(list_document_template_usage).post(record_document_template_usage),
        )
        .route(
            "/:template_id/branding",
            get(get_document_template_branding).put(save_document_template_branding),
        )
        .route("/:template_id/approval", post(approve_document_template))
        .route("/:template_id/state", post(update_document_template_state))
        .route(
            "/:template_id/editor",
            get(get_document_template_editor).put(save_document_template_editor),
        )
        .route("/:template_id", delete(delete_document_template))
}

#[derive(Debug, Default, Deserialize)]
pub struct DocumentTemplateListQuery {
    pub sort: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateListResponse {
    pub templates: Vec<DocumentTemplateLibraryRecord>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateCreateRequest {
    pub template_name: String,
    pub template_type: String,
    pub draft: DocumentTemplateEditorDraft,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateCreateResponse {
    pub template: DocumentTemplateLibraryRecord,
    pub version: DocumentTemplateVersionRecord,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateDeleteResponse {
    pub template_id: String,
    pub deleted: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DocumentTemplatePackageMetadata {
    pub package_version: String,
    pub template_id: String,
    pub template_name: String,
    pub template_type: String,
    pub status: String,
    pub exported_at: String,
    pub exported_by: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DocumentTemplatePackageVersion {
    pub template_id: String,
    pub version: String,
    pub previous_version: Option<String>,
    pub created_at: String,
    pub actor: String,
    pub change_summary: String,
    pub draft: DocumentTemplateEditorDraft,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DocumentTemplatePackage {
    pub metadata: DocumentTemplatePackageMetadata,
    pub versions: Vec<DocumentTemplatePackageVersion>,
    pub merge_fields: Vec<String>,
    pub legal_sections: Vec<DocumentTemplateLegalSection>,
    pub assignment_rules: Vec<DocumentTemplateAssignmentRecord>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplatePackageExportRequest {
    pub template: DocumentTemplateLibraryRecord,
    pub versions: Vec<DocumentTemplatePackageVersion>,
    pub assignment_rules: Vec<DocumentTemplateAssignmentRecord>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplatePackageExportResponse {
    pub package: DocumentTemplatePackage,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplatePackageImportRequest {
    pub package: DocumentTemplatePackage,
    pub target_template_name: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateImportValidation {
    pub valid: bool,
    pub errors: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplatePackageImportResponse {
    pub template: DocumentTemplateLibraryRecord,
    pub version: DocumentTemplateVersionRecord,
    pub imported_versions: usize,
    pub assignment_rules_imported: usize,
    pub activation_allowed: bool,
    pub validation: DocumentTemplateImportValidation,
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
    pub legal_sections: Vec<DocumentTemplateLegalSection>,
    pub page_settings: DocumentTemplatePageSettings,
    pub terms: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct DocumentTemplateLegalSection {
    pub section_type: String,
    pub label: String,
    pub body: String,
    pub version: String,
    pub approval_status: Option<String>,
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
    pub recipient_mode: Option<String>,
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
    pub recipient_mode: Option<String>,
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
    pub signature_blocks: Vec<DocumentTemplateGeneratedSignatureBlockMetadata>,
    pub legal_sections_preserved: bool,
    pub output_validation: DocumentTemplateOutputValidationResult,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateGeneratedSignatureBlockMetadata {
    pub role: String,
    pub label: String,
    pub required: bool,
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
    pub recipient_mode: Option<String>,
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
    pub signature_blocks_preserved: bool,
    pub output_validation: DocumentTemplateOutputValidationResult,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateOutputValidationResult {
    pub format: &'static str,
    pub passed: bool,
    pub issues: Vec<DocumentTemplateOutputValidationIssue>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateOutputValidationIssue {
    pub code: &'static str,
    pub message: String,
    pub field: Option<String>,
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
    pub diffs: Vec<DocumentTemplateVersionDiffEntry>,
    pub restricted_changes: Vec<DocumentTemplateRestrictedDiffEntry>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateVersionDiffEntry {
    pub section: String,
    pub field: String,
    pub before: Option<String>,
    pub after: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateRestrictedDiffEntry {
    pub section: String,
    pub field: String,
    pub sensitivity: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateRollbackRequest {
    pub source_version: String,
    pub current_version: String,
    pub reason: String,
    pub versions: Vec<DocumentTemplatePackageVersion>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateRollbackAuditEvent {
    pub operation: &'static str,
    pub template_id: String,
    pub source_version: String,
    pub target_version: String,
    pub reason: Option<String>,
    pub actor: &'static str,
    pub correlation_id: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateRollbackResponse {
    pub template_id: String,
    pub source_version: String,
    pub target_version: String,
    pub version: DocumentTemplateVersionRecord,
    pub audit_event: DocumentTemplateRollbackAuditEvent,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateStateChangeRequest {
    pub current_status: String,
    pub target_status: String,
    pub template_type: Option<String>,
    pub approval_status: Option<String>,
    pub branding: Option<DocumentTemplateBrandingRecord>,
    pub required_document_mappings: Option<Vec<DocumentTemplateRequiredDocumentMapping>>,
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

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateApprovalRequest {
    pub template_type: String,
    pub note: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateApprovalRecord {
    pub template_id: String,
    pub template_type: String,
    pub status: &'static str,
    pub approver: &'static str,
    pub approved_at: &'static str,
    pub note: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateApprovalResponse {
    pub template_id: String,
    pub approval: DocumentTemplateApprovalRecord,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct DocumentTemplateBrandingRecord {
    pub logo_url: String,
    pub legal_name: String,
    pub address: String,
    pub phone: String,
    pub email: String,
    pub mc_number: String,
    pub dot_number: String,
    pub remittance_name: String,
    pub remittance_email: String,
    pub remittance_address: String,
    pub identity_status: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateBrandingIssue {
    pub code: &'static str,
    pub field: &'static str,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateBrandingResponse {
    pub template_id: String,
    pub branding: DocumentTemplateBrandingRecord,
    pub required_fields: Vec<&'static str>,
    pub valid: bool,
    pub issues: Vec<DocumentTemplateBrandingIssue>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateAssignmentCriteria {
    pub customer_id: Option<String>,
    pub carrier_id: Option<String>,
    pub load_type: Option<String>,
    pub mode: Option<String>,
    pub equipment: Option<String>,
    pub branch: Option<String>,
    pub document_type: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DocumentTemplateAssignmentRecord {
    pub assignment_id: String,
    pub template_id: String,
    pub criteria: DocumentTemplateAssignmentCriteria,
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateAssignmentListResponse {
    pub assignments: Vec<DocumentTemplateAssignmentRecord>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateAssignmentSaveRequest {
    pub template_id: String,
    pub criteria: DocumentTemplateAssignmentCriteria,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateAssignmentAuditEvent {
    pub operation: &'static str,
    pub assignment_id: String,
    pub template_id: String,
    pub actor: &'static str,
    pub reason: Option<String>,
    pub correlation_id: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateAssignmentSaveResponse {
    pub assignment: DocumentTemplateAssignmentRecord,
    pub audit_event: DocumentTemplateAssignmentAuditEvent,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateAssignmentResolveRequest {
    pub criteria: DocumentTemplateAssignmentCriteria,
    pub assignments: Vec<DocumentTemplateAssignmentRecord>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateAssignmentResolvedResponse {
    pub assignment_id: String,
    pub template_id: String,
    pub matched_specificity: usize,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateCloneRequest {
    pub new_template_name: String,
    pub source_draft: DocumentTemplateEditorDraft,
    pub branding: Option<DocumentTemplateBrandingRecord>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateCloneAuditEvent {
    pub operation: &'static str,
    pub source_template_id: String,
    pub new_template_id: String,
    pub actor: &'static str,
    pub reason: Option<String>,
    pub correlation_id: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateCloneResponse {
    pub source_template_id: String,
    pub template: DocumentTemplateLibraryRecord,
    pub version: DocumentTemplateVersionRecord,
    pub branding: Option<DocumentTemplateBrandingRecord>,
    pub audit_event: DocumentTemplateCloneAuditEvent,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DocumentTemplateRequiredDocumentMapping {
    pub mapping_id: String,
    pub workflow_id: String,
    pub workflow_name: String,
    pub template_id: String,
    pub load_status: String,
    pub customer_rule: Option<String>,
    pub document_type: String,
    pub required: bool,
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateRequiredDocumentMappingListResponse {
    pub mappings: Vec<DocumentTemplateRequiredDocumentMapping>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateRequiredDocumentWorkflowListResponse {
    pub template_id: String,
    pub workflows: Vec<DocumentTemplateRequiredDocumentMapping>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateRequiredDocumentMappingSaveRequest {
    pub workflow_id: String,
    pub workflow_name: String,
    pub template_id: String,
    pub load_status: String,
    pub customer_rule: Option<String>,
    pub document_type: String,
    pub required: bool,
    pub active: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateRequiredDocumentMappingAuditEvent {
    pub operation: &'static str,
    pub mapping_id: String,
    pub workflow_id: String,
    pub template_id: String,
    pub actor: &'static str,
    pub reason: Option<String>,
    pub correlation_id: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateRequiredDocumentMappingSaveResponse {
    pub mapping: DocumentTemplateRequiredDocumentMapping,
    pub audit_event: DocumentTemplateRequiredDocumentMappingAuditEvent,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateArchiveDependencyCheckRequest {
    pub mappings: Vec<DocumentTemplateRequiredDocumentMapping>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateArchiveDependencyCheckResponse {
    pub template_id: String,
    pub blocked: bool,
    pub blocking_workflows: Vec<DocumentTemplateRequiredDocumentMapping>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateUsageRecord {
    pub usage_id: String,
    pub template_id: String,
    pub template_version: String,
    pub generated_document_id: String,
    pub load_id: String,
    pub document_type: String,
    pub actor: String,
    pub generated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateUsageRecordRequest {
    pub load_id: String,
    pub generated_document_id: String,
    pub template_version: String,
    pub document_type: String,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateUsageAuditEvent {
    pub operation: &'static str,
    pub template_id: String,
    pub template_version: String,
    pub generated_document_id: String,
    pub load_id: String,
    pub actor: &'static str,
    pub correlation_id: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateUsageRecordResponse {
    pub usage: DocumentTemplateUsageRecord,
    pub audit_event: DocumentTemplateUsageAuditEvent,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateUsageHistoryResponse {
    pub template_id: String,
    pub usage: Vec<DocumentTemplateUsageRecord>,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct DocumentTemplatePermissionRecord {
    pub action: &'static str,
    pub permission: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplatePermissionListResponse {
    pub permissions: Vec<DocumentTemplatePermissionRecord>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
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
        "legal_sections",
        "page_settings",
        "terms",
    ]
}

const DOCUMENT_TEMPLATE_PERMISSIONS: [DocumentTemplatePermissionRecord; 7] = [
    DocumentTemplatePermissionRecord {
        action: "view",
        permission: "document_templates.view",
    },
    DocumentTemplatePermissionRecord {
        action: "create",
        permission: "document_templates.create",
    },
    DocumentTemplatePermissionRecord {
        action: "edit",
        permission: "document_templates.edit",
    },
    DocumentTemplatePermissionRecord {
        action: "approve",
        permission: "document_templates.approve",
    },
    DocumentTemplatePermissionRecord {
        action: "publish",
        permission: "document_templates.publish",
    },
    DocumentTemplatePermissionRecord {
        action: "archive",
        permission: "document_templates.archive",
    },
    DocumentTemplatePermissionRecord {
        action: "generate",
        permission: "document_templates.generate",
    },
];

fn document_template_permission_catalog() -> Vec<DocumentTemplatePermissionRecord> {
    DOCUMENT_TEMPLATE_PERMISSIONS.to_vec()
}

fn document_template_permission_for_action(action: &str) -> Result<&'static str, &'static str> {
    DOCUMENT_TEMPLATE_PERMISSIONS
        .iter()
        .find(|permission| permission.action == action.trim())
        .map(|permission| permission.permission)
        .ok_or("invalid_document_template_permission_action")
}

fn validate_document_template_action_permission(
    permissions: &[String],
    action: &str,
) -> Result<&'static str, &'static str> {
    let required = document_template_permission_for_action(action)?;
    if permissions
        .iter()
        .any(|permission| permission.trim().eq_ignore_ascii_case(required))
        || permissions
            .iter()
            .any(|permission| permission.trim().eq_ignore_ascii_case(SEARCH_DOCUMENTS))
    {
        Ok(required)
    } else {
        Err("document_template_permission_forbidden")
    }
}

fn require_document_template_action_permission(
    user: &crate::api::auth::AuthUser,
    action: &str,
) -> Result<&'static str, Response> {
    let required = document_template_permission_for_action(action)
        .map_err(|error| api_error(StatusCode::BAD_REQUEST, error))?;
    if has_permission(user, required) || has_permission(user, SEARCH_DOCUMENTS) {
        Ok(required)
    } else {
        Err(api_error(
            StatusCode::FORBIDDEN,
            "document_template_permission_forbidden",
        ))
    }
}

fn document_template_audit_operation(
    action: &str,
) -> Result<(&'static str, &'static str), &'static str> {
    match action.trim() {
        "create" => Ok(("POST /api/document-templates", "document_template_created")),
        "edit" => Ok((
            "PUT /api/document-templates/:template_id/editor",
            "document_template_edited",
        )),
        "approve" => Ok((
            "POST /api/document-templates/:template_id/approval",
            "document_template_approved",
        )),
        "publish" => Ok((
            "POST /api/document-templates/:template_id/state",
            "document_template_published",
        )),
        "archive" => Ok((
            "POST /api/document-templates/:template_id/state",
            "document_template_archived",
        )),
        "generate" => Ok((
            "POST /api/document-templates/:template_id/generate/pdf",
            "document_template_generated",
        )),
        "export" => Ok((
            "POST /api/document-templates/:template_id/export",
            "document_template_exported",
        )),
        "import" => Ok((
            "POST /api/document-templates/import",
            "document_template_imported",
        )),
        "rollback" => Ok((
            "POST /api/document-templates/:template_id/rollback",
            "document_template_rolled_back",
        )),
        "download" => Ok((
            "POST /api/document-templates/:template_id/export/docx",
            "document_template_downloaded",
        )),
        "delete" => Ok((
            "DELETE /api/document-templates/:template_id",
            "document_template_deleted",
        )),
        _ => Err("invalid_document_template_audit_action"),
    }
}

fn document_template_audit_event(
    actor: &crate::api::auth::AuthUser,
    action: &str,
    template_id: &str,
    template_version: Option<&str>,
    correlation_id: Option<&str>,
    details: serde_json::Value,
) -> Result<SearchAuditEvent, &'static str> {
    let template_id = template_id.trim();
    if template_id.is_empty() {
        return Err("document_template_audit_template_required");
    }
    let (route, operation) = document_template_audit_operation(action)?;
    let template_version = template_version
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("draft");

    Ok(SearchAuditEvent::new(
        Some(actor.id),
        None,
        "document_templates",
        serde_json::json!({
            "actor": actor.email,
            "route": route,
            "operation": operation,
            "template_id": template_id,
            "template_version": template_version,
            "timestamp": "pending_persisted_timestamp",
            "details": details,
        }),
        1,
        0,
    )
    .for_company(actor.company_name.as_deref())
    .with_route(route)
    .with_operation(operation)
    .with_record(Some("document_template"), Some(template_id))
    .with_correlation_id(correlation_id))
}

async fn write_document_template_audit(
    db: Option<&PgPool>,
    actor: &crate::api::auth::AuthUser,
    action: &str,
    template_id: &str,
    template_version: Option<&str>,
    correlation_id: Option<&str>,
    details: serde_json::Value,
) -> Result<(), &'static str> {
    let Some(db) = db else {
        return Ok(());
    };
    let event = document_template_audit_event(
        actor,
        action,
        template_id,
        template_version,
        correlation_id,
        details,
    )?;
    write_search_audit(db, event)
        .await
        .map_err(|_| "document_template_audit_write_failed")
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

fn document_template_package_version(
    version: DocumentTemplateVersionRecord,
) -> DocumentTemplatePackageVersion {
    DocumentTemplatePackageVersion {
        template_id: version.template_id,
        version: version.version,
        previous_version: version.previous_version,
        created_at: version.created_at.to_string(),
        actor: version.actor.to_string(),
        change_summary: version.change_summary,
        draft: version.draft,
    }
}

fn document_template_version_from_package(
    version: DocumentTemplatePackageVersion,
) -> DocumentTemplateVersionRecord {
    DocumentTemplateVersionRecord {
        template_id: version.template_id,
        version: version.version,
        previous_version: version.previous_version,
        created_at: "pending_persisted_timestamp",
        actor: "current_user",
        change_summary: version.change_summary,
        draft: version.draft,
    }
}

fn document_template_rollback_version(
    template_id: &str,
    history: &[DocumentTemplateVersionRecord],
    source_version: &str,
    current_version: &str,
    reason: &str,
) -> Result<DocumentTemplateRollbackResponse, &'static str> {
    let template_id = template_id.trim();
    if template_id.is_empty() {
        return Err("document_template_rollback_template_required");
    }
    let source_version = source_version.trim();
    let current_version = current_version.trim();
    if source_version.is_empty() {
        return Err("document_template_rollback_source_required");
    }
    if current_version.is_empty() {
        return Err("document_template_rollback_current_required");
    }
    let reason = reason.trim();
    if reason.is_empty() {
        return Err("document_template_rollback_reason_required");
    }
    if source_version == current_version {
        return Err("document_template_rollback_source_must_be_prior");
    }
    let source = history
        .iter()
        .find(|version| {
            version.template_id == template_id && version.version.trim() == source_version
        })
        .ok_or("document_template_rollback_source_not_found")?;
    let current = history
        .iter()
        .find(|version| {
            version.template_id == template_id && version.version.trim() == current_version
        })
        .ok_or("document_template_rollback_current_not_found")?;

    if source.version_number() >= current.version_number() {
        return Err("document_template_rollback_source_must_be_prior");
    }
    validate_document_template_editor_draft(&source.draft)?;

    let mut version =
        document_template_create_version(template_id, Some(current_version), source.draft.clone());
    version.change_summary = format!("Rolled back to {source_version}: {reason}");
    let target_version = version.version.clone();

    Ok(DocumentTemplateRollbackResponse {
        template_id: template_id.to_string(),
        source_version: source_version.to_string(),
        target_version: target_version.clone(),
        version,
        audit_event: DocumentTemplateRollbackAuditEvent {
            operation: "document_template_rolled_back",
            template_id: template_id.to_string(),
            source_version: source_version.to_string(),
            target_version,
            reason: Some(reason.to_string()),
            actor: "current_user",
            correlation_id: "pending_correlation_id",
        },
    })
}

trait DocumentTemplateVersionNumber {
    fn version_number(&self) -> u32;
}

impl DocumentTemplateVersionNumber for DocumentTemplateVersionRecord {
    fn version_number(&self) -> u32 {
        self.version
            .trim()
            .trim_start_matches('v')
            .parse::<u32>()
            .unwrap_or(0)
    }
}

fn document_template_export_package(
    template: DocumentTemplateLibraryRecord,
    versions: Vec<DocumentTemplateVersionRecord>,
    assignment_rules: Vec<DocumentTemplateAssignmentRecord>,
    exported_by: &str,
) -> Result<DocumentTemplatePackage, &'static str> {
    let package_versions = versions
        .into_iter()
        .map(document_template_package_version)
        .collect::<Vec<_>>();
    document_template_export_package_from_versions(
        template,
        package_versions,
        assignment_rules,
        exported_by,
    )
}

fn document_template_export_package_from_versions(
    template: DocumentTemplateLibraryRecord,
    versions: Vec<DocumentTemplatePackageVersion>,
    assignment_rules: Vec<DocumentTemplateAssignmentRecord>,
    exported_by: &str,
) -> Result<DocumentTemplatePackage, &'static str> {
    if versions.is_empty() {
        return Err("document_template_export_version_required");
    }
    let template_type = validate_document_template_category(&template.document_type)?;
    for version in &versions {
        if version.template_id.trim() != template.id {
            return Err("document_template_export_version_template_mismatch");
        }
        validate_document_template_editor_draft(&version.draft)?;
    }

    let mut merge_fields = Vec::new();
    let mut legal_sections = Vec::new();
    for version in &versions {
        for field in document_template_merge_fields_used(&version.draft) {
            if !merge_fields.contains(&field) {
                merge_fields.push(field);
            }
        }
        for section in &version.draft.legal_sections {
            if !legal_sections
                .iter()
                .any(|existing: &DocumentTemplateLegalSection| {
                    existing.section_type == section.section_type
                        && existing.version == section.version
                })
            {
                legal_sections.push(section.clone());
            }
        }
    }

    Ok(DocumentTemplatePackage {
        metadata: DocumentTemplatePackageMetadata {
            package_version: "document_template_package.v1".to_string(),
            template_id: template.id,
            template_name: template.template_name,
            template_type: template_type.to_string(),
            status: template.status,
            exported_at: "pending_persisted_timestamp".to_string(),
            exported_by: exported_by.trim().to_string(),
        },
        versions,
        merge_fields,
        legal_sections,
        assignment_rules,
    })
}

fn document_template_validate_import_package(
    package: &DocumentTemplatePackage,
) -> DocumentTemplateImportValidation {
    let mut errors = Vec::new();
    if package.metadata.package_version.trim() != "document_template_package.v1" {
        errors.push("invalid_document_template_import_package_version");
    }
    if package.metadata.template_name.trim().is_empty() {
        errors.push("document_template_import_name_required");
    }
    if validate_document_template_category(&package.metadata.template_type).is_err() {
        errors.push("invalid_document_template_import_category");
    }
    if package.versions.is_empty() {
        errors.push("document_template_import_version_required");
    }
    for version in &package.versions {
        if version.template_id.trim() != package.metadata.template_id.trim() {
            errors.push("document_template_import_version_template_mismatch");
        }
        if let Err(error) = validate_document_template_editor_draft(&version.draft) {
            errors.push(error);
        }
    }
    for assignment in &package.assignment_rules {
        if assignment.template_id.trim() != package.metadata.template_id.trim() {
            errors.push("document_template_import_assignment_template_mismatch");
        }
        if assignment
            .criteria
            .document_type
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .is_empty()
        {
            errors.push("document_template_assignment_document_type_required");
        }
    }
    errors.sort_unstable();
    errors.dedup();
    DocumentTemplateImportValidation {
        valid: errors.is_empty(),
        errors,
    }
}

fn document_template_import_package(
    package: DocumentTemplatePackage,
    target_template_name: Option<&str>,
    imported_by: &str,
) -> Result<DocumentTemplatePackageImportResponse, &'static str> {
    let validation = document_template_validate_import_package(&package);
    if !validation.valid {
        return Err("document_template_import_validation_failed");
    }

    let template_name = target_template_name
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(package.metadata.template_name.trim());
    let template_id = format!(
        "tmpl-{}",
        safe_document_template_file_part(template_name).to_ascii_lowercase()
    );
    let mut imported_version = document_template_version_from_package(
        package
            .versions
            .first()
            .cloned()
            .ok_or("document_template_import_version_required")?,
    );
    imported_version.template_id = template_id.clone();
    imported_version.version = "v1".to_string();
    imported_version.previous_version = None;
    imported_version.actor = "current_user";
    imported_version.created_at = "pending_persisted_timestamp";
    imported_version.draft.template_type = Some(package.metadata.template_type.clone());

    Ok(DocumentTemplatePackageImportResponse {
        template: DocumentTemplateLibraryRecord {
            id: template_id,
            template_name: template_name.to_string(),
            category: package.metadata.template_type.clone(),
            document_type: package.metadata.template_type,
            status: "draft".to_string(),
            version: imported_version.version.clone(),
            owner: Some(imported_by.trim().to_string()),
            updated_at: "pending_persisted_timestamp".to_string(),
            usage_count: 0,
        },
        version: imported_version,
        imported_versions: package.versions.len(),
        assignment_rules_imported: package.assignment_rules.len(),
        activation_allowed: false,
        validation,
    })
}

fn document_template_next_legal_section_version(previous_version: Option<&str>) -> String {
    document_template_next_version(previous_version)
}

fn document_template_clone_template(
    source_template_id: &str,
    request: DocumentTemplateCloneRequest,
) -> Result<DocumentTemplateCloneResponse, &'static str> {
    let source_template_id = source_template_id.trim();
    if source_template_id.is_empty() {
        return Err("document_template_clone_source_required");
    }
    let new_template_name = request.new_template_name.trim();
    if new_template_name.is_empty() {
        return Err("document_template_clone_name_required");
    }
    validate_document_template_editor_draft(&request.source_draft)?;

    let new_template_id = format!("{source_template_id}-clone");
    let version = document_template_create_version(&new_template_id, None, request.source_draft);

    Ok(DocumentTemplateCloneResponse {
        source_template_id: source_template_id.to_string(),
        template: DocumentTemplateLibraryRecord {
            id: new_template_id.clone(),
            template_name: new_template_name.to_string(),
            category: version
                .draft
                .template_type
                .as_deref()
                .unwrap_or("custom")
                .to_string(),
            document_type: version
                .draft
                .template_type
                .as_deref()
                .unwrap_or("custom")
                .to_string(),
            status: "draft".to_string(),
            version: version.version.clone(),
            owner: Some("current_user".to_string()),
            updated_at: "pending_persisted_timestamp".to_string(),
            usage_count: 0,
        },
        version,
        branding: request.branding,
        audit_event: DocumentTemplateCloneAuditEvent {
            operation: "document_template_cloned_to_draft",
            source_template_id: source_template_id.to_string(),
            new_template_id,
            actor: "current_user",
            reason: request
                .reason
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
            correlation_id: "pending_correlation_id",
        },
    })
}

fn document_template_required_document_mapping(
    mapping_id: &str,
    request: DocumentTemplateRequiredDocumentMappingSaveRequest,
) -> Result<DocumentTemplateRequiredDocumentMapping, &'static str> {
    if request.workflow_id.trim().is_empty() {
        return Err("document_template_required_document_workflow_required");
    }
    if request.workflow_name.trim().is_empty() {
        return Err("document_template_required_document_workflow_required");
    }
    if request.template_id.trim().is_empty() {
        return Err("document_template_required_document_template_required");
    }
    if request.load_status.trim().is_empty() {
        return Err("document_template_required_document_load_status_required");
    }
    if request.document_type.trim().is_empty() {
        return Err("document_template_required_document_type_required");
    }

    Ok(DocumentTemplateRequiredDocumentMapping {
        mapping_id: mapping_id.trim().to_string(),
        workflow_id: request.workflow_id.trim().to_string(),
        workflow_name: request.workflow_name.trim().to_string(),
        template_id: request.template_id.trim().to_string(),
        load_status: request.load_status.trim().to_ascii_lowercase(),
        customer_rule: request
            .customer_rule
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_ascii_lowercase),
        document_type: request.document_type.trim().to_ascii_lowercase(),
        required: request.required,
        active: request.active,
    })
}

fn document_template_save_required_document_mapping(
    mapping_id: &str,
    request: DocumentTemplateRequiredDocumentMappingSaveRequest,
) -> Result<DocumentTemplateRequiredDocumentMappingSaveResponse, &'static str> {
    let reason = request
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let mapping = document_template_required_document_mapping(mapping_id, request)?;

    Ok(DocumentTemplateRequiredDocumentMappingSaveResponse {
        audit_event: DocumentTemplateRequiredDocumentMappingAuditEvent {
            operation: "document_template_required_document_mapping_updated",
            mapping_id: mapping.mapping_id.clone(),
            workflow_id: mapping.workflow_id.clone(),
            template_id: mapping.template_id.clone(),
            actor: "current_user",
            reason,
            correlation_id: "pending_correlation_id",
        },
        mapping,
    })
}

fn document_template_required_document_workflows_for_template(
    template_id: &str,
    mappings: &[DocumentTemplateRequiredDocumentMapping],
) -> Vec<DocumentTemplateRequiredDocumentMapping> {
    let template_id = template_id.trim();
    mappings
        .iter()
        .filter(|mapping| mapping.template_id == template_id)
        .cloned()
        .collect()
}

fn document_template_archive_dependency_check(
    template_id: &str,
    mappings: &[DocumentTemplateRequiredDocumentMapping],
) -> DocumentTemplateArchiveDependencyCheckResponse {
    let blocking_workflows = mappings
        .iter()
        .filter(|mapping| {
            mapping.template_id == template_id.trim() && mapping.active && mapping.required
        })
        .cloned()
        .collect::<Vec<_>>();

    DocumentTemplateArchiveDependencyCheckResponse {
        template_id: template_id.trim().to_string(),
        blocked: !blocking_workflows.is_empty(),
        blocking_workflows,
    }
}

fn validate_document_template_archive_dependencies(
    template_id: &str,
    mappings: &[DocumentTemplateRequiredDocumentMapping],
) -> Result<(), &'static str> {
    if document_template_archive_dependency_check(template_id, mappings).blocked {
        Err("document_template_archive_blocked_by_required_document_workflow")
    } else {
        Ok(())
    }
}

fn document_template_record_usage(
    template_id: &str,
    request: DocumentTemplateUsageRecordRequest,
) -> Result<DocumentTemplateUsageRecordResponse, &'static str> {
    let template_id = template_id.trim();
    if template_id.is_empty() {
        return Err("document_template_usage_template_required");
    }
    let load_id = request.load_id.trim();
    if load_id.is_empty() {
        return Err("document_template_usage_load_required");
    }
    let generated_document_id = request.generated_document_id.trim();
    if generated_document_id.is_empty() {
        return Err("document_template_usage_generated_document_required");
    }
    let template_version = request.template_version.trim();
    if template_version.is_empty() {
        return Err("document_template_usage_version_required");
    }
    let document_type = request.document_type.trim();
    if document_type.is_empty() {
        return Err("document_template_usage_document_type_required");
    }

    let usage = DocumentTemplateUsageRecord {
        usage_id: format!("{template_id}-{generated_document_id}"),
        template_id: template_id.to_string(),
        template_version: template_version.to_string(),
        generated_document_id: generated_document_id.to_string(),
        load_id: load_id.to_string(),
        document_type: document_type.to_ascii_lowercase(),
        actor: "current_user".to_string(),
        generated_at: "pending_persisted_timestamp".to_string(),
    };

    Ok(DocumentTemplateUsageRecordResponse {
        audit_event: DocumentTemplateUsageAuditEvent {
            operation: "document_template_usage_recorded",
            template_id: usage.template_id.clone(),
            template_version: usage.template_version.clone(),
            generated_document_id: usage.generated_document_id.clone(),
            load_id: usage.load_id.clone(),
            actor: "current_user",
            correlation_id: "pending_correlation_id",
        },
        usage,
    })
}

fn document_template_usage_history_for_template(
    template_id: &str,
    usage: &[DocumentTemplateUsageRecord],
) -> DocumentTemplateUsageHistoryResponse {
    let template_id = template_id.trim();
    DocumentTemplateUsageHistoryResponse {
        template_id: template_id.to_string(),
        usage: usage
            .iter()
            .filter(|record| record.template_id == template_id)
            .cloned()
            .collect(),
    }
}

fn document_template_compare_versions(
    from: &DocumentTemplateVersionRecord,
    to: &DocumentTemplateVersionRecord,
) -> DocumentTemplateVersionComparison {
    document_template_diff_viewer(from, to, None, None, &[], &[])
}

fn document_template_diff_viewer(
    from: &DocumentTemplateVersionRecord,
    to: &DocumentTemplateVersionRecord,
    from_branding: Option<&DocumentTemplateBrandingRecord>,
    to_branding: Option<&DocumentTemplateBrandingRecord>,
    from_assignments: &[DocumentTemplateAssignmentRecord],
    to_assignments: &[DocumentTemplateAssignmentRecord],
) -> DocumentTemplateVersionComparison {
    let mut changed_sections = Vec::new();
    let mut diffs = Vec::new();
    let mut restricted_changes = Vec::new();
    if from.draft.template_body != to.draft.template_body {
        document_template_push_changed_section(&mut changed_sections, "template_body");
        document_template_push_diff(
            &mut diffs,
            "template_body",
            "body",
            Some(&from.draft.template_body),
            Some(&to.draft.template_body),
        );
    }
    if from.draft.header != to.draft.header {
        document_template_push_changed_section(&mut changed_sections, "header");
        document_template_push_diff(
            &mut diffs,
            "header",
            "header",
            Some(&from.draft.header),
            Some(&to.draft.header),
        );
    }
    if from.draft.footer != to.draft.footer {
        document_template_push_changed_section(&mut changed_sections, "footer");
        document_template_push_diff(
            &mut diffs,
            "footer",
            "footer",
            Some(&from.draft.footer),
            Some(&to.draft.footer),
        );
    }
    if from.draft.logo_url != to.draft.logo_url {
        document_template_push_changed_section(&mut changed_sections, "logo");
        document_template_push_diff(
            &mut diffs,
            "branding",
            "logo_url",
            from.draft.logo_url.as_deref(),
            to.draft.logo_url.as_deref(),
        );
    }
    if from.draft.signature_blocks.len() != to.draft.signature_blocks.len() {
        document_template_push_changed_section(&mut changed_sections, "signature_blocks");
        document_template_push_diff(
            &mut diffs,
            "signature_blocks",
            "count",
            Some(&from.draft.signature_blocks.len().to_string()),
            Some(&to.draft.signature_blocks.len().to_string()),
        );
    }
    for section_type in document_template_changed_legal_section_types(&from.draft, &to.draft) {
        let from_section = from
            .draft
            .legal_sections
            .iter()
            .find(|section| section.section_type == section_type);
        let to_section = to
            .draft
            .legal_sections
            .iter()
            .find(|section| section.section_type == section_type);
        document_template_push_changed_section(
            &mut changed_sections,
            &format!("legal_sections:{section_type}"),
        );
        document_template_push_diff(
            &mut diffs,
            "legal_sections",
            &section_type,
            from_section.map(|section| section.body.as_str()),
            to_section.map(|section| section.body.as_str()),
        );
    }
    if from.draft.page_settings.page_size != to.draft.page_settings.page_size
        || from.draft.page_settings.orientation != to.draft.page_settings.orientation
        || from.draft.page_settings.margin_top != to.draft.page_settings.margin_top
        || from.draft.page_settings.margin_right != to.draft.page_settings.margin_right
        || from.draft.page_settings.margin_bottom != to.draft.page_settings.margin_bottom
        || from.draft.page_settings.margin_left != to.draft.page_settings.margin_left
    {
        document_template_push_changed_section(&mut changed_sections, "page_settings");
        document_template_compare_page_setting_field(
            &mut diffs,
            "page_size",
            from.draft.page_settings.page_size.as_str(),
            to.draft.page_settings.page_size.as_str(),
        );
        document_template_compare_page_setting_field(
            &mut diffs,
            "orientation",
            from.draft.page_settings.orientation.as_str(),
            to.draft.page_settings.orientation.as_str(),
        );
        document_template_compare_page_setting_field(
            &mut diffs,
            "margin_top",
            &from.draft.page_settings.margin_top.to_string(),
            &to.draft.page_settings.margin_top.to_string(),
        );
        document_template_compare_page_setting_field(
            &mut diffs,
            "margin_right",
            &from.draft.page_settings.margin_right.to_string(),
            &to.draft.page_settings.margin_right.to_string(),
        );
        document_template_compare_page_setting_field(
            &mut diffs,
            "margin_bottom",
            &from.draft.page_settings.margin_bottom.to_string(),
            &to.draft.page_settings.margin_bottom.to_string(),
        );
        document_template_compare_page_setting_field(
            &mut diffs,
            "margin_left",
            &from.draft.page_settings.margin_left.to_string(),
            &to.draft.page_settings.margin_left.to_string(),
        );
    }
    if from.draft.terms != to.draft.terms {
        document_template_push_changed_section(&mut changed_sections, "terms");
        document_template_push_diff(
            &mut diffs,
            "terms",
            "terms",
            Some(&from.draft.terms),
            Some(&to.draft.terms),
        );
    }

    document_template_compare_branding(
        &mut changed_sections,
        &mut diffs,
        from_branding,
        to_branding,
    );
    document_template_compare_assignment_rules(
        &mut changed_sections,
        &mut diffs,
        from_assignments,
        to_assignments,
    );

    document_template_compare_merge_fields(&mut diffs, &from.draft, &to.draft);

    for field in document_template_diff_restricted_fields(&from.draft, &to.draft) {
        restricted_changes.push(DocumentTemplateRestrictedDiffEntry {
            section: document_template_restricted_field_section(&field).to_string(),
            field,
            sensitivity: "restricted",
        });
    }

    DocumentTemplateVersionComparison {
        from_version: from.version.clone(),
        to_version: to.version.clone(),
        changed_sections,
        diffs,
        restricted_changes,
    }
}

fn document_template_push_changed_section(changed_sections: &mut Vec<String>, section: &str) {
    if !changed_sections.iter().any(|changed| changed == section) {
        changed_sections.push(section.to_string());
    }
}

fn document_template_push_diff(
    diffs: &mut Vec<DocumentTemplateVersionDiffEntry>,
    section: &str,
    field: &str,
    before: Option<&str>,
    after: Option<&str>,
) {
    diffs.push(DocumentTemplateVersionDiffEntry {
        section: section.to_string(),
        field: field.to_string(),
        before: before.map(str::to_string),
        after: after.map(str::to_string),
    });
}

fn document_template_compare_page_setting_field(
    diffs: &mut Vec<DocumentTemplateVersionDiffEntry>,
    field: &str,
    before: &str,
    after: &str,
) {
    if before != after {
        document_template_push_diff(diffs, "page_settings", field, Some(before), Some(after));
    }
}

fn document_template_compare_branding(
    changed_sections: &mut Vec<String>,
    diffs: &mut Vec<DocumentTemplateVersionDiffEntry>,
    from_branding: Option<&DocumentTemplateBrandingRecord>,
    to_branding: Option<&DocumentTemplateBrandingRecord>,
) {
    let Some(from_branding) = from_branding else {
        if to_branding.is_some() {
            document_template_push_changed_section(changed_sections, "branding");
            document_template_push_diff(diffs, "branding", "branding", None, Some("present"));
        }
        return;
    };
    let Some(to_branding) = to_branding else {
        document_template_push_changed_section(changed_sections, "branding");
        document_template_push_diff(diffs, "branding", "branding", Some("present"), None);
        return;
    };

    let branding_fields = [
        (
            "logo_url",
            from_branding.logo_url.as_str(),
            to_branding.logo_url.as_str(),
        ),
        (
            "legal_name",
            from_branding.legal_name.as_str(),
            to_branding.legal_name.as_str(),
        ),
        (
            "address",
            from_branding.address.as_str(),
            to_branding.address.as_str(),
        ),
        (
            "phone",
            from_branding.phone.as_str(),
            to_branding.phone.as_str(),
        ),
        (
            "email",
            from_branding.email.as_str(),
            to_branding.email.as_str(),
        ),
        (
            "mc_number",
            from_branding.mc_number.as_str(),
            to_branding.mc_number.as_str(),
        ),
        (
            "dot_number",
            from_branding.dot_number.as_str(),
            to_branding.dot_number.as_str(),
        ),
        (
            "remittance_name",
            from_branding.remittance_name.as_str(),
            to_branding.remittance_name.as_str(),
        ),
        (
            "remittance_email",
            from_branding.remittance_email.as_str(),
            to_branding.remittance_email.as_str(),
        ),
        (
            "remittance_address",
            from_branding.remittance_address.as_str(),
            to_branding.remittance_address.as_str(),
        ),
    ];

    for (field, before, after) in branding_fields {
        if before != after {
            document_template_push_changed_section(changed_sections, "branding");
            document_template_push_diff(diffs, "branding", field, Some(before), Some(after));
        }
    }
}

fn document_template_compare_assignment_rules(
    changed_sections: &mut Vec<String>,
    diffs: &mut Vec<DocumentTemplateVersionDiffEntry>,
    from_assignments: &[DocumentTemplateAssignmentRecord],
    to_assignments: &[DocumentTemplateAssignmentRecord],
) {
    for from_assignment in from_assignments {
        let Some(to_assignment) = to_assignments
            .iter()
            .find(|assignment| assignment.assignment_id == from_assignment.assignment_id)
        else {
            document_template_push_changed_section(changed_sections, "assignment_rules");
            document_template_push_diff(
                diffs,
                "assignment_rules",
                &from_assignment.assignment_id,
                Some("present"),
                None,
            );
            continue;
        };
        document_template_compare_assignment_field(
            changed_sections,
            diffs,
            &from_assignment.assignment_id,
            "branch",
            from_assignment.criteria.branch.as_deref(),
            to_assignment.criteria.branch.as_deref(),
        );
        document_template_compare_assignment_field(
            changed_sections,
            diffs,
            &from_assignment.assignment_id,
            "customer_id",
            from_assignment.criteria.customer_id.as_deref(),
            to_assignment.criteria.customer_id.as_deref(),
        );
        document_template_compare_assignment_field(
            changed_sections,
            diffs,
            &from_assignment.assignment_id,
            "carrier_id",
            from_assignment.criteria.carrier_id.as_deref(),
            to_assignment.criteria.carrier_id.as_deref(),
        );
        document_template_compare_assignment_field(
            changed_sections,
            diffs,
            &from_assignment.assignment_id,
            "load_type",
            from_assignment.criteria.load_type.as_deref(),
            to_assignment.criteria.load_type.as_deref(),
        );
        document_template_compare_assignment_field(
            changed_sections,
            diffs,
            &from_assignment.assignment_id,
            "mode",
            from_assignment.criteria.mode.as_deref(),
            to_assignment.criteria.mode.as_deref(),
        );
        document_template_compare_assignment_field(
            changed_sections,
            diffs,
            &from_assignment.assignment_id,
            "equipment",
            from_assignment.criteria.equipment.as_deref(),
            to_assignment.criteria.equipment.as_deref(),
        );
        document_template_compare_assignment_field(
            changed_sections,
            diffs,
            &from_assignment.assignment_id,
            "document_type",
            from_assignment.criteria.document_type.as_deref(),
            to_assignment.criteria.document_type.as_deref(),
        );
        let before_active = from_assignment.active.to_string();
        let after_active = to_assignment.active.to_string();
        document_template_compare_assignment_field(
            changed_sections,
            diffs,
            &from_assignment.assignment_id,
            "active",
            Some(&before_active),
            Some(&after_active),
        );
    }
    for to_assignment in to_assignments {
        if !from_assignments
            .iter()
            .any(|assignment| assignment.assignment_id == to_assignment.assignment_id)
        {
            document_template_push_changed_section(changed_sections, "assignment_rules");
            document_template_push_diff(
                diffs,
                "assignment_rules",
                &to_assignment.assignment_id,
                None,
                Some("present"),
            );
        }
    }
}

fn document_template_compare_assignment_field(
    changed_sections: &mut Vec<String>,
    diffs: &mut Vec<DocumentTemplateVersionDiffEntry>,
    assignment_id: &str,
    field: &str,
    before: Option<&str>,
    after: Option<&str>,
) {
    if before != after {
        document_template_push_changed_section(changed_sections, "assignment_rules");
        document_template_push_diff(
            diffs,
            "assignment_rules",
            &format!("{assignment_id}.{field}"),
            before,
            after,
        );
    }
}

fn document_template_compare_merge_fields(
    diffs: &mut Vec<DocumentTemplateVersionDiffEntry>,
    from: &DocumentTemplateEditorDraft,
    to: &DocumentTemplateEditorDraft,
) {
    let from_fields = document_template_merge_fields_used(from);
    let to_fields = document_template_merge_fields_used(to);
    for field in &to_fields {
        if !from_fields.contains(field) {
            document_template_push_diff(diffs, "merge_fields", field, None, Some("present"));
        }
    }
    for field in &from_fields {
        if !to_fields.contains(field) {
            document_template_push_diff(diffs, "merge_fields", field, Some("present"), None);
        }
    }
}

fn document_template_diff_restricted_fields(
    from: &DocumentTemplateEditorDraft,
    to: &DocumentTemplateEditorDraft,
) -> Vec<String> {
    let from_fields = document_template_merge_fields_used(from);
    let to_fields = document_template_merge_fields_used(to);
    let mut changed_fields = Vec::new();
    for field in from_fields.iter().chain(to_fields.iter()) {
        let changed = from_fields.contains(field) != to_fields.contains(field);
        if changed
            && !changed_fields.contains(field)
            && document_template_field_restricted_for_recipient(
                field,
                DocumentTemplateRecipientMode::Customer,
            )
        {
            changed_fields.push(field.clone());
        }
    }
    changed_fields
}

fn document_template_restricted_field_section(field: &str) -> &'static str {
    if field.starts_with("pricing.") || field.starts_with("internal.") {
        "template_body"
    } else {
        "merge_fields"
    }
}

fn document_template_changed_legal_section_types(
    from: &DocumentTemplateEditorDraft,
    to: &DocumentTemplateEditorDraft,
) -> Vec<String> {
    let mut changed = Vec::new();
    for section_type in document_template_legal_section_types() {
        let from_section = from
            .legal_sections
            .iter()
            .find(|section| section.section_type.trim() == section_type);
        let to_section = to
            .legal_sections
            .iter()
            .find(|section| section.section_type.trim() == section_type);
        if from_section.map(document_template_legal_section_compare_key)
            != to_section.map(document_template_legal_section_compare_key)
        {
            changed.push(section_type.to_string());
        }
    }
    changed
}

fn document_template_legal_section_compare_key(
    section: &DocumentTemplateLegalSection,
) -> (&str, &str, &str, Option<&str>) {
    (
        section.label.trim(),
        section.body.trim(),
        section.version.trim(),
        section.approval_status.as_deref().map(str::trim),
    )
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
    if !document_template_state_transition_allowed(current_status, target_status) {
        return Err("invalid_document_template_state_transition");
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

fn document_template_state_transition_allowed(current_status: &str, target_status: &str) -> bool {
    current_status == target_status
        || matches!(
            (current_status, target_status),
            ("draft", "active")
                | ("draft", "archived")
                | ("draft", "retired")
                | ("active", "archived")
                | ("active", "retired")
                | ("archived", "retired")
        )
}

fn document_template_publish_transition(
    template_id: &str,
    current_status: &str,
    target_status: &str,
    template_type: Option<&str>,
    approval_status: Option<&str>,
    branding: Option<&DocumentTemplateBrandingRecord>,
    required_document_mappings: Option<&[DocumentTemplateRequiredDocumentMapping]>,
    reason: Option<&str>,
) -> Result<DocumentTemplateStateChangeResponse, &'static str> {
    let target = normalize_document_template_status(target_status)?;
    if target == "active" {
        validate_document_template_publish_approval(
            template_type.unwrap_or("custom"),
            approval_status,
        )?;
        validate_document_template_publish_branding(branding)?;
    } else if matches!(target, "archived" | "retired") {
        if let Some(mappings) = required_document_mappings {
            validate_document_template_archive_dependencies(template_id, mappings)?;
        }
    }
    document_template_state_transition(template_id, current_status, target_status, reason)
}

fn document_template_approval_required(template_type: &str) -> bool {
    matches!(
        template_type.trim(),
        "bol"
            | "rate_confirmation"
            | "invoice"
            | "pod_request"
            | "carrier_packet"
            | "customer_quote"
            | "load_tender"
            | "accessorial_notice"
            | "detention_notice"
            | "claims_notice"
    )
}

fn document_template_approval_required_for_draft_change(
    template_type: &str,
    previous_draft: Option<&DocumentTemplateEditorDraft>,
    draft: &DocumentTemplateEditorDraft,
) -> bool {
    document_template_approval_required(template_type)
        || previous_draft.is_some_and(|previous| {
            document_template_legal_change_requires_approval(previous, draft)
        })
}

fn document_template_legal_change_requires_approval(
    previous: &DocumentTemplateEditorDraft,
    current: &DocumentTemplateEditorDraft,
) -> bool {
    !document_template_changed_legal_section_types(previous, current).is_empty()
        || previous.terms.trim() != current.terms.trim()
}

fn validate_document_template_publish_approval(
    template_type: &str,
    approval_status: Option<&str>,
) -> Result<(), &'static str> {
    if !document_template_approval_required(template_type) {
        return Ok(());
    }

    match approval_status.map(str::trim) {
        Some("approved") => Ok(()),
        _ => Err("document_template_approval_required"),
    }
}

fn document_template_approval_record(
    template_id: &str,
    template_type: &str,
    note: &str,
) -> Result<DocumentTemplateApprovalRecord, &'static str> {
    let template_type = validate_document_template_category(template_type)?;
    if !document_template_approval_required(template_type) {
        return Err("document_template_approval_not_required");
    }

    Ok(DocumentTemplateApprovalRecord {
        template_id: template_id.to_string(),
        template_type: template_type.to_string(),
        status: "approved",
        approver: "current_user",
        approved_at: "pending_persisted_timestamp",
        note: note
            .trim()
            .is_empty()
            .then(|| None)
            .unwrap_or_else(|| Some(note.trim().to_string())),
    })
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

fn document_template_apply_company_branding(
    template_id: &str,
    branding: DocumentTemplateBrandingRecord,
) -> DocumentTemplateBrandingResponse {
    let issues = validate_document_template_branding(&branding);
    DocumentTemplateBrandingResponse {
        template_id: template_id.to_string(),
        branding,
        required_fields: document_template_branding_required_fields(),
        valid: issues.is_empty(),
        issues,
    }
}

fn validate_document_template_branding(
    branding: &DocumentTemplateBrandingRecord,
) -> Vec<DocumentTemplateBrandingIssue> {
    let required_values = [
        ("logo_url", branding.logo_url.as_str()),
        ("legal_name", branding.legal_name.as_str()),
        ("address", branding.address.as_str()),
        ("phone", branding.phone.as_str()),
        ("email", branding.email.as_str()),
        ("mc_number", branding.mc_number.as_str()),
        ("dot_number", branding.dot_number.as_str()),
        ("remittance_name", branding.remittance_name.as_str()),
        ("remittance_email", branding.remittance_email.as_str()),
        ("remittance_address", branding.remittance_address.as_str()),
    ];
    let mut issues = required_values
        .iter()
        .filter(|(_, value)| value.trim().is_empty())
        .map(|(field, _)| DocumentTemplateBrandingIssue {
            code: "document_template_branding_required",
            field,
            message: format!("{field} is required before publish."),
        })
        .collect::<Vec<_>>();

    for (field, value) in [
        ("email", branding.email.as_str()),
        ("remittance_email", branding.remittance_email.as_str()),
    ] {
        if !value.trim().is_empty() && !value.trim().contains('@') {
            issues.push(DocumentTemplateBrandingIssue {
                code: "invalid_document_template_branding_email",
                field,
                message: format!("{field} must be a valid email address."),
            });
        }
    }

    match branding.identity_status.trim() {
        "current" => {}
        "stale" => issues.push(DocumentTemplateBrandingIssue {
            code: "document_template_branding_stale",
            field: "identity_status",
            message: "Company identity must be refreshed before publish.".to_string(),
        }),
        _ => issues.push(DocumentTemplateBrandingIssue {
            code: "document_template_branding_required",
            field: "identity_status",
            message: "Company identity status is required before publish.".to_string(),
        }),
    }

    issues
}

fn validate_document_template_publish_branding(
    branding: Option<&DocumentTemplateBrandingRecord>,
) -> Result<(), &'static str> {
    let Some(branding) = branding else {
        return Err("document_template_branding_required");
    };

    let issues = validate_document_template_branding(branding);
    if issues
        .iter()
        .any(|issue| issue.code == "document_template_branding_stale")
    {
        Err("document_template_branding_stale")
    } else if issues.is_empty() {
        Ok(())
    } else {
        Err("document_template_branding_required")
    }
}

#[cfg(test)]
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

fn document_template_default_assignment_record(
    assignment_id: &str,
    template_id: &str,
    criteria: DocumentTemplateAssignmentCriteria,
) -> DocumentTemplateAssignmentRecord {
    DocumentTemplateAssignmentRecord {
        assignment_id: assignment_id.trim().to_string(),
        template_id: template_id.trim().to_string(),
        criteria: document_template_normalize_assignment_criteria(criteria),
        active: true,
    }
}

fn document_template_normalize_assignment_criteria(
    criteria: DocumentTemplateAssignmentCriteria,
) -> DocumentTemplateAssignmentCriteria {
    DocumentTemplateAssignmentCriteria {
        customer_id: document_template_normalized_optional(criteria.customer_id),
        carrier_id: document_template_normalized_optional(criteria.carrier_id),
        load_type: document_template_normalized_optional(criteria.load_type),
        mode: document_template_normalized_optional(criteria.mode),
        equipment: document_template_normalized_optional(criteria.equipment),
        branch: document_template_normalized_optional(criteria.branch),
        document_type: document_template_normalized_optional(criteria.document_type),
    }
}

fn document_template_normalized_optional(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
}

fn document_template_assignment_field_matches(
    assignment_value: &Option<String>,
    requested_value: &Option<String>,
) -> bool {
    match assignment_value {
        Some(value) => requested_value
            .as_ref()
            .map(|requested| requested.trim().eq_ignore_ascii_case(value))
            .unwrap_or(false),
        None => true,
    }
}

fn document_template_assignment_specificity(
    assignment: &DocumentTemplateAssignmentCriteria,
    requested: &DocumentTemplateAssignmentCriteria,
) -> Option<usize> {
    let requested = document_template_normalize_assignment_criteria(requested.clone());
    let assignment = document_template_normalize_assignment_criteria(assignment.clone());
    let fields = [
        (&assignment.customer_id, &requested.customer_id),
        (&assignment.carrier_id, &requested.carrier_id),
        (&assignment.load_type, &requested.load_type),
        (&assignment.mode, &requested.mode),
        (&assignment.equipment, &requested.equipment),
        (&assignment.branch, &requested.branch),
        (&assignment.document_type, &requested.document_type),
    ];

    if fields.iter().all(|(assignment_value, requested_value)| {
        document_template_assignment_field_matches(assignment_value, requested_value)
    }) {
        Some(
            fields
                .iter()
                .filter(|(assignment_value, _)| assignment_value.is_some())
                .count(),
        )
    } else {
        None
    }
}

fn document_template_resolve_default_assignment(
    assignments: &[DocumentTemplateAssignmentRecord],
    criteria: &DocumentTemplateAssignmentCriteria,
) -> Option<DocumentTemplateAssignmentResolvedResponse> {
    assignments
        .iter()
        .filter(|assignment| assignment.active)
        .filter_map(|assignment| {
            document_template_assignment_specificity(&assignment.criteria, criteria).map(
                |matched_specificity| {
                    (
                        matched_specificity,
                        DocumentTemplateAssignmentResolvedResponse {
                            assignment_id: assignment.assignment_id.clone(),
                            template_id: assignment.template_id.clone(),
                            matched_specificity,
                        },
                    )
                },
            )
        })
        .max_by(|(left_specificity, left), (right_specificity, right)| {
            left_specificity
                .cmp(right_specificity)
                .then_with(|| right.assignment_id.cmp(&left.assignment_id))
        })
        .map(|(_, resolved)| resolved)
}

fn document_template_save_default_assignment(
    assignment_id: &str,
    request: DocumentTemplateAssignmentSaveRequest,
) -> Result<DocumentTemplateAssignmentSaveResponse, &'static str> {
    if request.template_id.trim().is_empty() {
        return Err("document_template_assignment_template_required");
    }
    let criteria = document_template_normalize_assignment_criteria(request.criteria);
    if criteria.document_type.is_none() {
        return Err("document_template_assignment_document_type_required");
    }

    let assignment =
        document_template_default_assignment_record(assignment_id, &request.template_id, criteria);
    Ok(DocumentTemplateAssignmentSaveResponse {
        audit_event: DocumentTemplateAssignmentAuditEvent {
            operation: "document_template_assignment_updated",
            assignment_id: assignment.assignment_id.clone(),
            template_id: assignment.template_id.clone(),
            actor: "current_user",
            reason: request
                .reason
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
            correlation_id: "pending_correlation_id",
        },
        assignment,
    })
}

#[cfg(test)]
fn complete_document_template_branding_record() -> DocumentTemplateBrandingRecord {
    DocumentTemplateBrandingRecord {
        logo_url: "/assets/company-logo.png".to_string(),
        legal_name: "Saber Logistics LLC".to_string(),
        address: "100 Main St, Chicago, IL 60601".to_string(),
        phone: "312-555-0101".to_string(),
        email: "ops@sabertms.com".to_string(),
        mc_number: "MC-123456".to_string(),
        dot_number: "DOT-654321".to_string(),
        remittance_name: "Saber Logistics Remittance".to_string(),
        remittance_email: "remit@sabertms.com".to_string(),
        remittance_address: "PO Box 100, Chicago, IL 60601".to_string(),
        identity_status: "current".to_string(),
    }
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
    for section in &draft.legal_sections {
        if !document_template_legal_section_types()
            .iter()
            .any(|section_type| *section_type == section.section_type.trim())
        {
            return Err("invalid_document_template_legal_section_type");
        }
        if section.label.trim().is_empty() {
            return Err("document_template_legal_section_label_required");
        }
        if section.body.trim().is_empty() {
            return Err("document_template_legal_section_body_required");
        }
        if section.version.trim().is_empty() {
            return Err("document_template_legal_section_version_required");
        }
        if section
            .approval_status
            .as_deref()
            .map(str::trim)
            .is_some_and(|status| !matches!(status, "draft" | "pending" | "approved" | "rejected"))
        {
            return Err("invalid_document_template_legal_section_approval_status");
        }
    }
    if draft.signature_blocks.iter().any(|block| {
        !document_template_signature_roles()
            .iter()
            .any(|role| *role == block.role.trim())
    }) {
        return Err("invalid_document_template_signature_block_role");
    }
    if let Some(template_type) = draft
        .template_type
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        for required_role in document_template_required_signature_roles(template_type) {
            if !draft.signature_blocks.iter().any(|block| {
                block.required && block.role.trim().eq_ignore_ascii_case(required_role)
            }) {
                return Err("document_template_signature_block_required");
            }
        }
    }
    if let Some(issue) = validate_document_template_merge_fields(draft).first() {
        return Err(issue.code);
    }
    validate_document_template_conditionals(draft)?;
    validate_document_template_repeating_sections(draft)?;
    validate_document_template_table_layouts(draft)?;
    validate_document_template_page_controls(draft)?;

    Ok(())
}

fn validate_document_template_conditionals(
    draft: &DocumentTemplateEditorDraft,
) -> Result<(), &'static str> {
    for text in [
        draft.template_body.as_str(),
        draft.header.as_str(),
        draft.footer.as_str(),
        draft.terms.as_str(),
    ] {
        document_template_validate_conditional_text(text)?;
    }
    for section in &draft.legal_sections {
        document_template_validate_conditional_text(&section.body)?;
    }
    Ok(())
}

fn document_template_validate_conditional_text(text: &str) -> Result<(), &'static str> {
    let mut rest = text;
    while let Some(start) = rest.find("[[if ") {
        let after_start = &rest[start + 5..];
        let Some(condition_end) = after_start.find("]]") else {
            return Err("invalid_document_template_condition_syntax");
        };
        let condition = after_start[..condition_end].trim();
        if !document_template_allowed_condition(condition) {
            return Err("invalid_document_template_condition");
        }
        let after_condition = &after_start[condition_end + 2..];
        let Some(end) = after_condition.find("[[endif]]") else {
            return Err("invalid_document_template_condition_syntax");
        };
        rest = &after_condition[end + 9..];
    }
    if rest.contains("[[endif]]") {
        return Err("invalid_document_template_condition_syntax");
    }
    Ok(())
}

fn document_template_allowed_condition(condition: &str) -> bool {
    matches!(
        condition.trim(),
        "detention"
            | "hazmat"
            | "temperature_control"
            | "accessorials"
            | "customer_rules"
            | "carrier_rules"
    )
}

fn validate_document_template_repeating_sections(
    draft: &DocumentTemplateEditorDraft,
) -> Result<(), &'static str> {
    for text in [
        draft.template_body.as_str(),
        draft.header.as_str(),
        draft.footer.as_str(),
        draft.terms.as_str(),
    ] {
        document_template_validate_repeating_text(text)?;
    }
    for section in &draft.legal_sections {
        document_template_validate_repeating_text(&section.body)?;
    }
    Ok(())
}

fn document_template_validate_repeating_text(text: &str) -> Result<(), &'static str> {
    let mut rest = text;
    while let Some(start) = rest.find("[[repeat ") {
        let after_start = &rest[start + 9..];
        let Some(group_end) = after_start.find("]]") else {
            return Err("invalid_document_template_repeating_section_syntax");
        };
        let group = after_start[..group_end].trim();
        if !document_template_allowed_repeat_group(group) {
            return Err("invalid_document_template_repeating_section");
        }
        let after_group = &after_start[group_end + 2..];
        let Some(end) = after_group.find("[[endrepeat]]") else {
            return Err("invalid_document_template_repeating_section_syntax");
        };
        let body = &after_group[..end];
        for field in document_template_text_merge_fields(body) {
            if !document_template_repeating_field_allowed(group, &field) {
                return Err("invalid_document_template_repeating_field");
            }
        }
        rest = &after_group[end + 13..];
    }
    if rest.contains("[[endrepeat]]") {
        return Err("invalid_document_template_repeating_section_syntax");
    }
    Ok(())
}

fn document_template_allowed_repeat_group(group: &str) -> bool {
    matches!(
        group.trim(),
        "stops" | "freight_lines" | "accessorials" | "references" | "charges" | "linked_documents"
    )
}

fn document_template_repeating_field_allowed(group: &str, field: &str) -> bool {
    let allowed_prefixes: &[&str] = match group.trim() {
        "stops" => &["stop."],
        "freight_lines" => &["freight."],
        "accessorials" => &["accessorial."],
        "references" => &["reference."],
        "charges" => &["charge.", "pricing."],
        "linked_documents" => &["document."],
        _ => &[],
    };
    allowed_prefixes
        .iter()
        .any(|prefix| field.trim().starts_with(prefix))
}

fn validate_document_template_table_layouts(
    draft: &DocumentTemplateEditorDraft,
) -> Result<(), &'static str> {
    for text in [
        draft.template_body.as_str(),
        draft.header.as_str(),
        draft.footer.as_str(),
        draft.terms.as_str(),
    ] {
        document_template_validate_table_layout_text(text)?;
    }
    for section in &draft.legal_sections {
        document_template_validate_table_layout_text(&section.body)?;
    }
    Ok(())
}

fn document_template_validate_table_layout_text(text: &str) -> Result<(), &'static str> {
    let mut rest = text;
    while let Some(start) = rest.find("[[table ") {
        let after_start = &rest[start + 8..];
        let Some(spec_end) = after_start.find("]]") else {
            return Err("invalid_document_template_table_syntax");
        };
        let spec = after_start[..spec_end].trim();
        let table = document_template_parse_table_layout_spec(spec)?;
        let after_spec = &after_start[spec_end + 2..];
        let Some(end) = after_spec.find("[[endtable]]") else {
            return Err("invalid_document_template_table_syntax");
        };
        let body = &after_spec[..end];
        let column_count = document_template_table_column_count(body)
            .ok_or("invalid_document_template_table_columns")?;
        if table.widths.len() != column_count || table.alignments.len() != column_count {
            return Err("invalid_document_template_table_columns");
        }
        if table.widths.iter().sum::<u16>() > 100 {
            return Err("document_template_table_width_overflow");
        }
        if table.widths.iter().any(|width| *width < 5) || column_count > 8 {
            return Err("document_template_table_overflow");
        }
        rest = &after_spec[end + 12..];
    }
    if rest.contains("[[endtable]]") {
        return Err("invalid_document_template_table_syntax");
    }
    Ok(())
}

#[derive(Debug, Eq, PartialEq)]
struct DocumentTemplateTableLayoutSpec {
    name: String,
    widths: Vec<u16>,
    alignments: Vec<String>,
}

fn document_template_parse_table_layout_spec(
    spec: &str,
) -> Result<DocumentTemplateTableLayoutSpec, &'static str> {
    let mut parts = spec.split_whitespace();
    let name = parts
        .next()
        .ok_or("invalid_document_template_table_syntax")?;
    if !matches!(
        name,
        "charges" | "stops" | "references" | "freight_items" | "documents"
    ) {
        return Err("invalid_document_template_table");
    }
    let mut widths = None;
    let mut alignments = None;
    for part in parts {
        if let Some(value) = part.strip_prefix("widths=") {
            widths = Some(
                value
                    .split(',')
                    .map(|item| {
                        item.trim()
                            .parse::<u16>()
                            .map_err(|_| "invalid_document_template_table_width")
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            );
        } else if let Some(value) = part.strip_prefix("align=") {
            let parsed = value
                .split(',')
                .map(str::trim)
                .map(|item| {
                    if matches!(item, "left" | "center" | "right") {
                        Ok(item.to_string())
                    } else {
                        Err("invalid_document_template_table_alignment")
                    }
                })
                .collect::<Result<Vec<_>, _>>()?;
            alignments = Some(parsed);
        } else {
            return Err("invalid_document_template_table_syntax");
        }
    }
    Ok(DocumentTemplateTableLayoutSpec {
        name: name.to_string(),
        widths: widths.ok_or("invalid_document_template_table_width")?,
        alignments: alignments.ok_or("invalid_document_template_table_alignment")?,
    })
}

fn document_template_table_column_count(body: &str) -> Option<usize> {
    body.lines()
        .map(str::trim)
        .find(|line| line.matches('|').count() >= 2)
        .map(document_template_markdown_table_cell_count)
}

fn document_template_markdown_table_cell_count(line: &str) -> usize {
    line.trim()
        .trim_matches('|')
        .split('|')
        .filter(|cell| !cell.trim().is_empty())
        .count()
}

fn validate_document_template_page_controls(
    draft: &DocumentTemplateEditorDraft,
) -> Result<(), &'static str> {
    for text in [
        draft.template_body.as_str(),
        draft.header.as_str(),
        draft.footer.as_str(),
        draft.terms.as_str(),
    ] {
        document_template_validate_page_control_text(text)?;
    }
    for section in &draft.legal_sections {
        document_template_validate_page_control_text(&section.body)?;
    }
    Ok(())
}

fn document_template_validate_page_control_text(text: &str) -> Result<(), &'static str> {
    let mut rest = text;
    while let Some(start) = rest.find("[[keep_with_next]]") {
        let after_start = &rest[start + 18..];
        let Some(end) = after_start.find("[[endkeep]]") else {
            return Err("invalid_document_template_page_keep_syntax");
        };
        let kept = after_start[..end].trim();
        if kept.is_empty() {
            return Err("invalid_document_template_page_keep_syntax");
        }
        if kept.lines().count() > 12 || kept.len() > 2_000 {
            return Err("document_template_page_keep_too_large");
        }
        rest = &after_start[end + 11..];
    }
    if rest.contains("[[endkeep]]") {
        return Err("invalid_document_template_page_keep_syntax");
    }
    for marker in ["[[page_break]]", "[[section_break]]"] {
        if text.matches(marker).count() > 50 {
            return Err("document_template_page_break_limit_exceeded");
        }
    }
    Ok(())
}

fn document_template_legal_section_types() -> Vec<&'static str> {
    vec![
        "terms_conditions",
        "insurance_language",
        "payment_terms",
        "claims_language",
    ]
}

fn document_template_signature_roles() -> Vec<&'static str> {
    vec!["internal", "customer", "carrier", "driver"]
}

fn document_template_required_signature_roles(template_type: &str) -> &'static [&'static str] {
    match template_type {
        "rate_confirmation" | "carrier_packet" => &["carrier"],
        "bol" | "pod_request" => &["driver"],
        "customer_quote" | "load_tender" => &["customer"],
        _ => &[],
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DocumentTemplateRecipientMode {
    Internal,
    Customer,
    Carrier,
}

impl DocumentTemplateRecipientMode {
    fn parse(value: Option<&str>) -> Result<Self, &'static str> {
        match value.map(str::trim).filter(|value| !value.is_empty()) {
            None | Some("internal") => Ok(Self::Internal),
            Some("customer") => Ok(Self::Customer),
            Some("carrier") => Ok(Self::Carrier),
            Some(_) => Err("invalid_document_template_recipient_mode"),
        }
    }

    fn external(self) -> bool {
        !matches!(self, Self::Internal)
    }
}

const DOCUMENT_TEMPLATE_MERGE_FIELDS: [DocumentTemplateMergeFieldRecord; 54] = [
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
        group: "stop",
        value: "stop.sequence",
        label: "Stop Sequence",
    },
    DocumentTemplateMergeFieldRecord {
        group: "stop",
        value: "stop.type",
        label: "Stop Type",
    },
    DocumentTemplateMergeFieldRecord {
        group: "stop",
        value: "stop.city",
        label: "Stop City",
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
        group: "customer",
        value: "customer.private_contact_email",
        label: "Private Contact",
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
        group: "carrier",
        value: "carrier.private_contact_email",
        label: "Private Contact",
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
        group: "pricing",
        value: "pricing.margin",
        label: "Margin",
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
        group: "freight",
        value: "freight.description",
        label: "Freight Description",
    },
    DocumentTemplateMergeFieldRecord {
        group: "freight",
        value: "freight.weight",
        label: "Freight Weight",
    },
    DocumentTemplateMergeFieldRecord {
        group: "freight",
        value: "freight.pieces",
        label: "Freight Pieces",
    },
    DocumentTemplateMergeFieldRecord {
        group: "reference",
        value: "reference.type",
        label: "Reference Type",
    },
    DocumentTemplateMergeFieldRecord {
        group: "reference",
        value: "reference.value",
        label: "Reference Value",
    },
    DocumentTemplateMergeFieldRecord {
        group: "charge",
        value: "charge.description",
        label: "Charge Description",
    },
    DocumentTemplateMergeFieldRecord {
        group: "charge",
        value: "charge.amount",
        label: "Charge Amount",
    },
    DocumentTemplateMergeFieldRecord {
        group: "calc",
        value: "calc.subtotal",
        label: "Subtotal",
    },
    DocumentTemplateMergeFieldRecord {
        group: "calc",
        value: "calc.fuel_total",
        label: "Fuel Total",
    },
    DocumentTemplateMergeFieldRecord {
        group: "calc",
        value: "calc.accessorial_total",
        label: "Accessorial Total",
    },
    DocumentTemplateMergeFieldRecord {
        group: "calc",
        value: "calc.grand_total",
        label: "Grand Total",
    },
    DocumentTemplateMergeFieldRecord {
        group: "calc",
        value: "calc.weight_total",
        label: "Weight Total",
    },
    DocumentTemplateMergeFieldRecord {
        group: "calc",
        value: "calc.pallet_total",
        label: "Pallet Total",
    },
    DocumentTemplateMergeFieldRecord {
        group: "calc",
        value: "calc.margin_total",
        label: "Margin Total",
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
        value: "company.address",
        label: "Company Address",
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
    DocumentTemplateMergeFieldRecord {
        group: "internal",
        value: "internal.notes",
        label: "Internal Notes",
    },
    DocumentTemplateMergeFieldRecord {
        group: "credentials",
        value: "credentials.api_key",
        label: "Credential",
    },
    DocumentTemplateMergeFieldRecord {
        group: "accounting",
        value: "accounting.internal_cost",
        label: "Internal Cost",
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

fn validate_document_template_redaction_for_recipient(
    draft: &DocumentTemplateEditorDraft,
    recipient_mode: DocumentTemplateRecipientMode,
) -> Vec<DocumentTemplateMergeFieldValidationIssue> {
    if !recipient_mode.external() {
        return Vec::new();
    }

    let mut issues = Vec::new();
    for field in document_template_merge_fields_used(draft) {
        if document_template_field_restricted_for_recipient(&field, recipient_mode) {
            issues.push(DocumentTemplateMergeFieldValidationIssue {
                code: "restricted_merge_field_for_recipient",
                message: format!(
                    "{} cannot render for external document recipients.",
                    merge_field_label(&field)
                ),
                field: Some(field),
            });
        }
    }
    issues
}

fn validate_document_template_output_redaction(
    draft: &DocumentTemplateEditorDraft,
    recipient_mode: DocumentTemplateRecipientMode,
) -> Result<(), &'static str> {
    if validate_document_template_redaction_for_recipient(draft, recipient_mode).is_empty() {
        Ok(())
    } else {
        Err("document_template_restricted_field_for_recipient")
    }
}

fn document_template_field_restricted_for_recipient(
    field: &str,
    recipient_mode: DocumentTemplateRecipientMode,
) -> bool {
    if !recipient_mode.external() {
        return false;
    }

    field.starts_with("internal.")
        || field.starts_with("credentials.")
        || field.starts_with("accounting.")
        || field == "calc.margin_total"
        || matches!(
            field,
            "pricing.margin" | "customer.private_contact_email" | "carrier.private_contact_email"
        )
}

fn document_template_merge_fields_used(draft: &DocumentTemplateEditorDraft) -> Vec<String> {
    let mut fields = [
        draft.template_body.as_str(),
        draft.header.as_str(),
        draft.footer.as_str(),
        draft.terms.as_str(),
    ]
    .iter()
    .flat_map(|text| document_template_text_merge_fields(text))
    .collect::<Vec<_>>();
    fields.extend(
        draft
            .legal_sections
            .iter()
            .flat_map(|section| document_template_text_merge_fields(&section.body)),
    );
    fields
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

#[derive(Clone, Debug, Eq, PartialEq)]
struct DocumentTemplateLocalizationContext {
    timezone: String,
    currency: String,
}

fn document_template_localization_context(
    load_data: &HashMap<String, String>,
) -> DocumentTemplateLocalizationContext {
    DocumentTemplateLocalizationContext {
        timezone: [
            "load.timezone",
            "customer.timezone",
            "company.timezone",
            "document.timezone",
        ]
        .iter()
        .find_map(|field| {
            load_data
                .get(*field)
                .map(String::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        })
        .unwrap_or_else(|| "UTC".to_string()),
        currency: ["load.currency", "customer.currency", "company.currency"]
            .iter()
            .find_map(|field| {
                load_data
                    .get(*field)
                    .map(String::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_ascii_uppercase)
            })
            .unwrap_or_else(|| "USD".to_string()),
    }
}

fn document_template_format_localized_value(
    field: &str,
    value: &str,
    context: &DocumentTemplateLocalizationContext,
) -> String {
    if document_template_field_is_date_time(field) {
        if let Some(formatted) = document_template_format_date_time(value, &context.timezone) {
            return formatted;
        }
    }
    if document_template_field_is_currency(field) {
        if let Some(formatted) = document_template_format_currency(value, &context.currency) {
            return formatted;
        }
    }
    if document_template_field_is_address(field) {
        return document_template_format_address(value);
    }
    value.trim().to_string()
}

fn document_template_field_is_date_time(field: &str) -> bool {
    let field = field.to_ascii_lowercase();
    field.ends_with("_at")
        || field.ends_with(".date")
        || field.contains("appointment_time")
        || field.contains("generated_at")
}

fn document_template_field_is_currency(field: &str) -> bool {
    let field = field.to_ascii_lowercase();
    if matches!(field.as_str(), "calc.weight_total" | "calc.pallet_total") {
        return false;
    }
    field.starts_with("pricing.")
        || field.starts_with("accessorial.")
        || matches!(
            field.as_str(),
            "calc.subtotal"
                | "calc.fuel_total"
                | "calc.accessorial_total"
                | "calc.grand_total"
                | "calc.margin_total"
        )
        || field.contains("amount")
        || field.contains("rate")
        || field.contains("cost")
        || field.contains("total")
}

fn document_template_field_is_address(field: &str) -> bool {
    field.to_ascii_lowercase().ends_with("address")
}

fn document_template_format_date_time(value: &str, timezone: &str) -> Option<String> {
    let parsed = DateTime::parse_from_rfc3339(value.trim()).ok()?;
    let (offset, abbreviation) = document_template_timezone_offset(timezone, parsed.month());
    Some(format!(
        "{} {}",
        parsed.with_timezone(&offset).format("%Y-%m-%d %H:%M"),
        abbreviation
    ))
}

fn document_template_timezone_offset(timezone: &str, month: u32) -> (FixedOffset, &'static str) {
    let daylight = (3..=10).contains(&month);
    match timezone.trim() {
        "America/New_York" | "US/Eastern" => {
            if daylight {
                (FixedOffset::west_opt(4 * 3600).unwrap(), "EDT")
            } else {
                (FixedOffset::west_opt(5 * 3600).unwrap(), "EST")
            }
        }
        "America/Chicago" | "US/Central" => {
            if daylight {
                (FixedOffset::west_opt(5 * 3600).unwrap(), "CDT")
            } else {
                (FixedOffset::west_opt(6 * 3600).unwrap(), "CST")
            }
        }
        "America/Denver" | "US/Mountain" => {
            if daylight {
                (FixedOffset::west_opt(6 * 3600).unwrap(), "MDT")
            } else {
                (FixedOffset::west_opt(7 * 3600).unwrap(), "MST")
            }
        }
        "America/Los_Angeles" | "US/Pacific" => {
            if daylight {
                (FixedOffset::west_opt(7 * 3600).unwrap(), "PDT")
            } else {
                (FixedOffset::west_opt(8 * 3600).unwrap(), "PST")
            }
        }
        _ => (FixedOffset::east_opt(0).unwrap(), "UTC"),
    }
}

fn document_template_format_currency(value: &str, currency: &str) -> Option<String> {
    let normalized = value
        .trim()
        .trim_start_matches('$')
        .replace(',', "")
        .parse::<f64>()
        .ok()?;
    let symbol = match currency.trim().to_ascii_uppercase().as_str() {
        "USD" => "$",
        "CAD" => "CA$",
        _ => "",
    };
    let rounded = format!("{:.2}", normalized.abs());
    let (whole, fraction) = rounded.split_once('.').unwrap_or((rounded.as_str(), "00"));
    let mut grouped_reversed = String::new();
    for (index, ch) in whole.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped_reversed.push(',');
        }
        grouped_reversed.push(ch);
    }
    let grouped = grouped_reversed.chars().rev().collect::<String>();
    let sign = if normalized < 0.0 { "-" } else { "" };
    Some(format!("{sign}{symbol}{grouped}.{fraction}"))
}

fn document_template_format_address(value: &str) -> String {
    value
        .split(|ch| matches!(ch, '\n' | '\r' | '\t'))
        .flat_map(|part| part.split(','))
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

fn render_document_template_preview(
    template_id: &str,
    load_id: &str,
    draft: &DocumentTemplateEditorDraft,
    load_data: &HashMap<String, String>,
) -> DocumentTemplatePreviewResponse {
    render_document_template_preview_for_recipient(
        template_id,
        load_id,
        draft,
        load_data,
        DocumentTemplateRecipientMode::Internal,
    )
}

fn render_document_template_preview_for_recipient(
    template_id: &str,
    load_id: &str,
    draft: &DocumentTemplateEditorDraft,
    load_data: &HashMap<String, String>,
    recipient_mode: DocumentTemplateRecipientMode,
) -> DocumentTemplatePreviewResponse {
    let mut missing = Vec::new();
    let load_data = document_template_load_data_with_calculations(load_data);
    let localization = document_template_localization_context(&load_data);

    let rendered_header = render_document_template_preview_text(
        &draft.header,
        &load_data,
        &mut missing,
        recipient_mode,
        &localization,
    );
    let rendered_body = render_document_template_preview_text(
        &draft.template_body,
        &load_data,
        &mut missing,
        recipient_mode,
        &localization,
    );
    let rendered_footer = render_document_template_preview_text(
        &draft.footer,
        &load_data,
        &mut missing,
        recipient_mode,
        &localization,
    );
    let rendered_terms = render_document_template_preview_text(
        &document_template_controlled_legal_text(draft),
        &load_data,
        &mut missing,
        recipient_mode,
        &localization,
    );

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

fn document_template_controlled_legal_text(draft: &DocumentTemplateEditorDraft) -> String {
    let mut sections = Vec::new();
    if !draft.terms.trim().is_empty() {
        sections.push(draft.terms.trim().to_string());
    }
    sections.extend(
        draft
            .legal_sections
            .iter()
            .map(|section| format!("{}\n{}", section.label.trim(), section.body.trim())),
    );
    sections.join("\n\n")
}

fn document_template_load_data_with_calculations(
    load_data: &HashMap<String, String>,
) -> HashMap<String, String> {
    let mut data = load_data.clone();
    let subtotal = document_template_number(load_data.get("pricing.linehaul"));
    let fuel = document_template_number(load_data.get("pricing.fuel_surcharge"));
    let accessorial_total =
        document_template_repeat_amount_total("accessorials", "accessorial.amount", load_data);
    let grand_total = subtotal + fuel + accessorial_total;
    let carrier_cost = document_template_number(load_data.get("pricing.carrier_cost"));
    let margin_total = grand_total - carrier_cost;
    let weight_total =
        document_template_repeat_amount_total("freight_lines", "freight.weight", load_data);
    let pallet_total =
        document_template_repeat_amount_total("freight_lines", "freight.pieces", load_data);

    data.insert(
        "calc.subtotal".to_string(),
        document_template_decimal(subtotal),
    );
    data.insert(
        "calc.fuel_total".to_string(),
        document_template_decimal(fuel),
    );
    data.insert(
        "calc.accessorial_total".to_string(),
        document_template_decimal(accessorial_total),
    );
    data.insert(
        "calc.grand_total".to_string(),
        document_template_decimal(grand_total),
    );
    data.insert(
        "calc.margin_total".to_string(),
        document_template_decimal(margin_total),
    );
    data.insert(
        "calc.weight_total".to_string(),
        document_template_whole_number(weight_total),
    );
    data.insert(
        "calc.pallet_total".to_string(),
        document_template_whole_number(pallet_total),
    );
    data
}

fn document_template_repeat_amount_total(
    group: &str,
    field: &str,
    load_data: &HashMap<String, String>,
) -> f64 {
    (0..document_template_repeat_count(group, load_data))
        .map(|index| document_template_number(load_data.get(&format!("{group}.{index}.{field}"))))
        .sum()
}

fn document_template_number(value: Option<&String>) -> f64 {
    value
        .map(String::as_str)
        .unwrap_or_default()
        .trim()
        .trim_start_matches('$')
        .replace(',', "")
        .parse::<f64>()
        .unwrap_or(0.0)
}

fn document_template_decimal(value: f64) -> String {
    format!("{value:.2}")
}

fn document_template_whole_number(value: f64) -> String {
    if value.fract().abs() < f64::EPSILON {
        format!("{}", value as i64)
    } else {
        format!("{value:.2}")
    }
}

fn render_document_template_preview_text(
    text: &str,
    load_data: &HashMap<String, String>,
    missing: &mut Vec<DocumentTemplatePreviewMissingField>,
    recipient_mode: DocumentTemplateRecipientMode,
    localization: &DocumentTemplateLocalizationContext,
) -> String {
    let mut rendered = String::new();
    let conditional_text = document_template_render_conditional_sections(text, load_data);
    let repeated_text = document_template_render_repeating_sections(&conditional_text, load_data);
    let table_text = document_template_render_table_layout_controls(&repeated_text);
    let page_text = document_template_render_page_controls(&table_text);
    let mut rest = page_text.as_str();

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
        if document_template_field_restricted_for_recipient(field, recipient_mode) {
            rendered.push_str(&format!("[Redacted: {label}]"));
            rest = &after_start[end + 2..];
            continue;
        }
        if let Some(value) = load_data
            .get(field)
            .filter(|value| !value.trim().is_empty())
        {
            rendered.push_str(&document_template_format_localized_value(
                field,
                value,
                localization,
            ));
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

fn document_template_render_conditional_sections(
    text: &str,
    load_data: &HashMap<String, String>,
) -> String {
    let mut rendered = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[if ") {
        rendered.push_str(&rest[..start]);
        let after_start = &rest[start + 5..];
        let Some(condition_end) = after_start.find("]]") else {
            rendered.push_str(&rest[start..]);
            return rendered;
        };
        let condition = after_start[..condition_end].trim();
        let after_condition = &after_start[condition_end + 2..];
        let Some(end) = after_condition.find("[[endif]]") else {
            rendered.push_str(&rest[start..]);
            return rendered;
        };
        let body = &after_condition[..end];
        if document_template_condition_truthy(condition, load_data) {
            rendered.push_str(body);
        }
        rest = &after_condition[end + 9..];
    }
    rendered.push_str(rest);
    rendered
}

fn document_template_condition_truthy(
    condition: &str,
    load_data: &HashMap<String, String>,
) -> bool {
    let normalized = condition.trim();
    [
        format!("condition.{normalized}"),
        format!("load.{normalized}"),
        normalized.to_string(),
    ]
    .iter()
    .find_map(|key| load_data.get(key))
    .map(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "true" | "yes" | "1" | "present" | "required" | "applies"
        )
    })
    .unwrap_or(false)
}

fn document_template_render_repeating_sections(
    text: &str,
    load_data: &HashMap<String, String>,
) -> String {
    let mut rendered = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[repeat ") {
        rendered.push_str(&rest[..start]);
        let after_start = &rest[start + 9..];
        let Some(group_end) = after_start.find("]]") else {
            rendered.push_str(&rest[start..]);
            return rendered;
        };
        let group = after_start[..group_end].trim();
        let after_group = &after_start[group_end + 2..];
        let Some(end) = after_group.find("[[endrepeat]]") else {
            rendered.push_str(&rest[start..]);
            return rendered;
        };
        let body = &after_group[..end];
        for index in 0..document_template_repeat_count(group, load_data) {
            rendered.push_str(&document_template_render_repeat_item(
                group, index, body, load_data,
            ));
        }
        rest = &after_group[end + 13..];
    }
    rendered.push_str(rest);
    rendered
}

fn document_template_repeat_count(group: &str, load_data: &HashMap<String, String>) -> usize {
    load_data
        .get(&format!("repeat.{}.count", group.trim()))
        .and_then(|value| value.trim().parse::<usize>().ok())
        .unwrap_or_else(|| document_template_infer_repeat_count(group, load_data))
}

fn document_template_infer_repeat_count(group: &str, load_data: &HashMap<String, String>) -> usize {
    let prefix = format!("{}.", group.trim());
    load_data
        .keys()
        .filter_map(|key| {
            key.strip_prefix(&prefix)
                .and_then(|rest| rest.split_once('.'))
                .and_then(|(index, _)| index.parse::<usize>().ok())
        })
        .max()
        .map(|index| index + 1)
        .unwrap_or(0)
}

fn document_template_render_repeat_item(
    group: &str,
    index: usize,
    text: &str,
    load_data: &HashMap<String, String>,
) -> String {
    let mut item_data = load_data.clone();
    let group_prefix = format!("{}.{index}.", group.trim());
    for (key, value) in load_data {
        if let Some(field) = key.strip_prefix(&group_prefix) {
            item_data.insert(field.to_string(), value.clone());
        }
    }
    let localization = document_template_localization_context(&item_data);
    let mut missing = Vec::new();
    render_document_template_preview_text(
        text,
        &item_data,
        &mut missing,
        DocumentTemplateRecipientMode::Internal,
        &localization,
    )
}

fn document_template_render_table_layout_controls(text: &str) -> String {
    let mut rendered = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[table ") {
        rendered.push_str(&rest[..start]);
        let after_start = &rest[start + 8..];
        let Some(spec_end) = after_start.find("]]") else {
            rendered.push_str(&rest[start..]);
            return rendered;
        };
        let after_spec = &after_start[spec_end + 2..];
        let Some(end) = after_spec.find("[[endtable]]") else {
            rendered.push_str(&rest[start..]);
            return rendered;
        };
        rendered.push_str(after_spec[..end].trim_matches('\n'));
        rest = &after_spec[end + 12..];
    }
    rendered.push_str(rest);
    rendered
}

fn document_template_render_page_controls(text: &str) -> String {
    let mut rendered = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[keep_with_next]]") {
        rendered.push_str(&rest[..start]);
        let after_start = &rest[start + 18..];
        let Some(end) = after_start.find("[[endkeep]]") else {
            rendered.push_str(&rest[start..]);
            return rendered
                .replace("[[page_break]]", "\n")
                .replace("[[section_break]]", "\n");
        };
        rendered.push_str(after_start[..end].trim_matches('\n'));
        rest = &after_start[end + 11..];
    }
    rendered.push_str(rest);
    rendered
        .replace("[[page_break]]", "\n")
        .replace("[[section_break]]", "\n")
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

async fn document_template_existing_output_file_names(
    db: &PgPool,
    company_name: &str,
    load_id: Uuid,
) -> Result<Vec<String>, sqlx::Error> {
    let rows = sqlx::query(
        r#"
        select file_name
        from documents
        where company_name = $1 and entity_type = 'load' and entity_id = $2
        "#,
    )
    .bind(company_name)
    .bind(load_id)
    .fetch_all(db)
    .await?;

    rows.into_iter()
        .map(|row| row.try_get::<String, _>("file_name"))
        .collect()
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
    existing_file_names: &[String],
) -> Result<DocumentTemplateGeneratedDocumentMetadata, &'static str> {
    let preview =
        render_document_template_preview(template_id, &load_id.to_string(), draft, load_data);
    let output_validation = document_template_validate_rendered_output("pdf", draft, &preview);
    document_template_require_output_validation(&output_validation, "document_template_pdf")?;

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
    let customer_name = load_data
        .get("customer.name")
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("customer");
    let generated_date = load_data
        .get("document.generated_at")
        .or_else(|| load_data.get("load.date"))
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("pending-date");

    Ok(DocumentTemplateGeneratedDocumentMetadata {
        id: Uuid::new_v4().to_string(),
        template_id: template_id.to_string(),
        load_id: load_id.to_string(),
        file_name: document_template_output_file_name(
            load_number,
            template_type,
            customer_name,
            generated_date,
            "pdf",
            existing_file_names,
        ),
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
        signature_blocks: document_template_generated_signature_blocks(draft),
        legal_sections_preserved: !draft.terms.trim().is_empty()
            || !draft.legal_sections.is_empty(),
        output_validation,
    })
}

fn document_template_validate_rendered_output(
    format: &'static str,
    draft: &DocumentTemplateEditorDraft,
    preview: &DocumentTemplatePreviewResponse,
) -> DocumentTemplateOutputValidationResult {
    let mut issues = Vec::new();

    for missing in &preview.missing_fields {
        issues.push(DocumentTemplateOutputValidationIssue {
            code: "document_template_output_unresolved_merge_field",
            message: missing.message.clone(),
            field: Some(missing.label.clone()),
        });
    }

    for (section, value) in [
        ("body", preview.rendered_body.as_str()),
        ("header", preview.rendered_header.as_str()),
        ("footer", preview.rendered_footer.as_str()),
        ("terms", preview.rendered_terms.as_str()),
    ] {
        if value.contains("{{") || value.contains("}}") || value.contains("[Missing:") {
            issues.push(DocumentTemplateOutputValidationIssue {
                code: "document_template_output_unresolved_marker",
                message: format!("Rendered {section} still contains unresolved template output."),
                field: Some(section.to_string()),
            });
        }
        if value.contains("[Redacted:") {
            issues.push(DocumentTemplateOutputValidationIssue {
                code: "document_template_output_restricted_field",
                message: format!("Rendered {section} still contains restricted-field output."),
                field: Some(section.to_string()),
            });
        }
    }

    if draft.template_body.trim().is_empty() || preview.rendered_body.trim().is_empty() {
        issues.push(DocumentTemplateOutputValidationIssue {
            code: "document_template_output_required_section_missing",
            message: "Rendered body is required before output can be saved.".to_string(),
            field: Some("body".to_string()),
        });
    }

    DocumentTemplateOutputValidationResult {
        format,
        passed: issues.is_empty(),
        issues,
    }
}

fn document_template_require_output_validation(
    validation: &DocumentTemplateOutputValidationResult,
    error_prefix: &'static str,
) -> Result<(), &'static str> {
    if validation.passed {
        return Ok(());
    }

    if validation.issues.iter().any(|issue| {
        matches!(
            issue.code,
            "document_template_output_unresolved_merge_field"
                | "document_template_output_unresolved_marker"
        )
    }) {
        return match error_prefix {
            "document_template_docx" => Err("document_template_docx_missing_data"),
            _ => Err("document_template_pdf_missing_data"),
        };
    }

    if validation
        .issues
        .iter()
        .any(|issue| issue.code == "document_template_output_restricted_field")
    {
        return match error_prefix {
            "document_template_docx" => Err("document_template_docx_restricted_output"),
            _ => Err("document_template_pdf_restricted_output"),
        };
    }

    match error_prefix {
        "document_template_docx" => Err("document_template_docx_output_validation_failed"),
        _ => Err("document_template_pdf_output_validation_failed"),
    }
}

fn document_template_generated_signature_blocks(
    draft: &DocumentTemplateEditorDraft,
) -> Vec<DocumentTemplateGeneratedSignatureBlockMetadata> {
    draft
        .signature_blocks
        .iter()
        .map(|block| DocumentTemplateGeneratedSignatureBlockMetadata {
            role: block.role.trim().to_string(),
            label: block.label.trim().to_string(),
            required: block.required,
        })
        .collect()
}

fn document_template_pdf_layout_preserved(draft: &DocumentTemplateEditorDraft) -> bool {
    matches!(
        draft.page_settings.page_size.as_str(),
        "letter" | "legal" | "a4"
    ) && matches!(
        draft.page_settings.orientation.as_str(),
        "portrait" | "landscape"
    ) && validate_document_template_page_controls(draft).is_ok()
}

fn document_template_output_file_name(
    load_number: &str,
    document_type: &str,
    customer_name: &str,
    date: &str,
    extension: &str,
    existing_file_names: &[String],
) -> String {
    let extension = safe_document_template_extension(extension);
    let base = format!(
        "{}-{}-{}-{}",
        safe_document_template_file_part(load_number),
        safe_document_template_file_part(document_type).to_ascii_lowercase(),
        safe_document_template_file_part(customer_name),
        safe_document_template_date_part(date)
    );
    let mut file_name = format!("{base}.{extension}");
    let mut suffix = 2;
    while existing_file_names
        .iter()
        .any(|existing| existing.eq_ignore_ascii_case(&file_name))
    {
        file_name = format!("{base}-{suffix}.{extension}");
        suffix += 1;
    }
    file_name
}

fn safe_document_template_file_part(value: &str) -> String {
    let mut safe = String::new();
    let mut last_was_separator = false;
    for ch in value.trim().chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            safe.push(ch);
            last_was_separator = false;
        } else if ch == '-' {
            if !last_was_separator {
                safe.push('-');
                last_was_separator = true;
            }
        } else if !last_was_separator {
            safe.push('-');
            last_was_separator = true;
        }
    }
    let safe = safe.trim_matches('-');
    if safe.is_empty() {
        "document".to_string()
    } else {
        safe.to_string()
    }
}

fn safe_document_template_date_part(value: &str) -> String {
    let date = value.trim();
    if date.len() >= 10 {
        let candidate = &date[..10];
        if candidate.chars().enumerate().all(|(index, ch)| {
            matches!(index, 4 | 7) && ch == '-' || !matches!(index, 4 | 7) && ch.is_ascii_digit()
        }) {
            return candidate.to_string();
        }
    }
    safe_document_template_file_part(date)
}

fn safe_document_template_extension(value: &str) -> String {
    let safe = value
        .trim()
        .trim_start_matches('.')
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>();
    if safe.is_empty() {
        "bin".to_string()
    } else {
        safe.to_ascii_lowercase()
    }
}

fn document_template_docx_export_contract(
    template_id: &str,
    load_id: Uuid,
    draft: &DocumentTemplateEditorDraft,
    load_data: &HashMap<String, String>,
    existing_file_names: &[String],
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

    let preview =
        render_document_template_preview(template_id, &load_id.to_string(), draft, load_data);
    let output_validation = document_template_validate_rendered_output("docx", draft, &preview);
    document_template_require_output_validation(&output_validation, "document_template_docx")?;

    let load_number = load_data
        .get("load.number")
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(template_id);
    let customer_name = load_data
        .get("customer.name")
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("customer");
    let generated_date = load_data
        .get("document.generated_at")
        .or_else(|| load_data.get("load.date"))
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("pending-date");

    Ok(DocumentTemplateDocxExportResponse {
        template_id: template_id.to_string(),
        load_id: load_id.to_string(),
        file_name: document_template_output_file_name(
            load_number,
            template_type,
            customer_name,
            generated_date,
            "docx",
            existing_file_names,
        ),
        content_type: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        disposition: "attachment",
        headers_preserved: !draft.header.trim().is_empty(),
        footers_preserved: !draft.footer.trim().is_empty(),
        tables_preserved: document_template_body_contains_table(&draft.template_body),
        merge_fields_preserved: !document_template_merge_fields_used(draft).is_empty(),
        legal_sections_preserved: !draft.terms.trim().is_empty()
            || !draft.legal_sections.is_empty(),
        signature_blocks_preserved: !draft.signature_blocks.is_empty(),
        output_validation,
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
    body.contains("[[table ") || body.lines().any(|line| line.matches('|').count() >= 2)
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

    if let Err(response) = require_document_template_action_permission(&user, "view") {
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

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    Json(DocumentTemplateMergeFieldListResponse {
        fields: DOCUMENT_TEMPLATE_MERGE_FIELDS.to_vec(),
    })
    .into_response()
}

async fn list_document_template_permissions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    Json(DocumentTemplatePermissionListResponse {
        permissions: document_template_permission_catalog(),
    })
    .into_response()
}

async fn list_document_template_assignments(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    Json(DocumentTemplateAssignmentListResponse {
        assignments: Vec::new(),
    })
    .into_response()
}

async fn save_document_template_assignment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentTemplateAssignmentSaveRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "edit") {
        return response;
    }

    match document_template_save_default_assignment("pending_assignment_id", request) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn create_document_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(mut request): Json<DocumentTemplateCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "create") {
        return response;
    }

    let template_name = request.template_name.trim();
    if template_name.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "document_template_name_required");
    }
    let template_type = match validate_document_template_category(&request.template_type) {
        Ok(template_type) => template_type,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    request.draft.template_type = Some(template_type.to_string());
    if let Err(error) = validate_document_template_editor_draft(&request.draft) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let template_id = format!(
        "tmpl-{}",
        safe_document_template_file_part(template_name).to_ascii_lowercase()
    );
    let version = document_template_create_version(&template_id, None, request.draft);
    let template = DocumentTemplateLibraryRecord {
        id: template_id.clone(),
        template_name: template_name.to_string(),
        category: template_type.to_string(),
        document_type: template_type.to_string(),
        status: "draft".to_string(),
        version: version.version.clone(),
        owner: Some(user.email.clone()),
        updated_at: "pending_persisted_timestamp".to_string(),
        usage_count: 0,
    };

    let correlation_id = correlation_id_from_headers(&headers);
    if let Err(error) = write_document_template_audit(
        state.db.as_ref(),
        &user,
        "create",
        &template_id,
        Some(&version.version),
        correlation_id.as_deref(),
        serde_json::json!({
            "template_name": template.template_name.as_str(),
            "template_type": template.document_type.as_str(),
        }),
    )
    .await
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
    }

    (
        StatusCode::CREATED,
        Json(DocumentTemplateCreateResponse { template, version }),
    )
        .into_response()
}

async fn export_document_template_package_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplatePackageExportRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }
    if request.template.id.trim() != template_id.trim() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "document_template_export_template_mismatch",
        );
    }

    let package = match document_template_export_package_from_versions(
        request.template,
        request.versions,
        request.assignment_rules,
        &user.email,
    ) {
        Ok(package) => package,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let correlation_id = correlation_id_from_headers(&headers);
    if let Err(error) = write_document_template_audit(
        state.db.as_ref(),
        &user,
        "export",
        &template_id,
        Some("package"),
        correlation_id.as_deref(),
        serde_json::json!({
            "package_version": package.metadata.package_version.as_str(),
            "template_type": package.metadata.template_type.as_str(),
            "version_count": package.versions.len(),
            "assignment_rule_count": package.assignment_rules.len(),
        }),
    )
    .await
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
    }

    Json(DocumentTemplatePackageExportResponse { package }).into_response()
}

async fn import_document_template_package_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentTemplatePackageImportRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "create") {
        return response;
    }

    let response = match document_template_import_package(
        request.package,
        request.target_template_name.as_deref(),
        &user.email,
    ) {
        Ok(response) => response,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let correlation_id = correlation_id_from_headers(&headers);
    if let Err(error) = write_document_template_audit(
        state.db.as_ref(),
        &user,
        "import",
        &response.template.id,
        Some(&response.version.version),
        correlation_id.as_deref(),
        serde_json::json!({
            "template_name": response.template.template_name.as_str(),
            "template_type": response.template.document_type.as_str(),
            "imported_versions": response.imported_versions,
            "assignment_rules_imported": response.assignment_rules_imported,
        }),
    )
    .await
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
    }

    (StatusCode::CREATED, Json(response)).into_response()
}

async fn resolve_document_template_assignment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentTemplateAssignmentResolveRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    match document_template_resolve_default_assignment(&request.assignments, &request.criteria) {
        Some(resolved) => Json(resolved).into_response(),
        None => api_error(
            StatusCode::NOT_FOUND,
            "document_template_assignment_not_found",
        ),
    }
}

async fn list_required_document_mappings(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    Json(DocumentTemplateRequiredDocumentMappingListResponse {
        mappings: Vec::new(),
    })
    .into_response()
}

async fn save_required_document_mapping(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentTemplateRequiredDocumentMappingSaveRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "edit") {
        return response;
    }

    match document_template_save_required_document_mapping("pending_mapping_id", request) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn list_required_document_workflows_for_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    Json(DocumentTemplateRequiredDocumentWorkflowListResponse {
        template_id,
        workflows: Vec::new(),
    })
    .into_response()
}

async fn check_document_template_archive_dependencies(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateArchiveDependencyCheckRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "archive") {
        return response;
    }

    Json(document_template_archive_dependency_check(
        &template_id,
        &request.mappings,
    ))
    .into_response()
}

async fn list_document_template_usage(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    Json(document_template_usage_history_for_template(
        &template_id,
        &[],
    ))
    .into_response()
}

async fn record_document_template_usage(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateUsageRecordRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "generate") {
        return response;
    }

    match document_template_record_usage(&template_id, request) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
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

    if let Err(response) = require_document_template_action_permission(&user, "edit") {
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

    if let Err(response) = require_document_template_action_permission(&user, "view") {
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
    let recipient_mode =
        match DocumentTemplateRecipientMode::parse(request.recipient_mode.as_deref()) {
            Ok(recipient_mode) => recipient_mode,
            Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
        };
    if let Err(error) = validate_document_template_output_redaction(&draft, recipient_mode) {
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

    Json(render_document_template_preview_for_recipient(
        &template_id,
        &load_id.to_string(),
        &draft,
        &load_data,
        recipient_mode,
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

    if let Err(response) = require_document_template_action_permission(&user, "generate") {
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
    let recipient_mode =
        match DocumentTemplateRecipientMode::parse(request.recipient_mode.as_deref()) {
            Ok(recipient_mode) => recipient_mode,
            Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
        };
    if let Err(error) = validate_document_template_output_redaction(&draft, recipient_mode) {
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

    let existing_file_names =
        match document_template_existing_output_file_names(db, company_name, load_id).await {
            Ok(file_names) => file_names,
            Err(_) => {
                return api_error(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "document_template_output_names_unavailable",
                )
            }
        };

    let document = match document_template_pdf_generation_contract(
        &template_id,
        load_id,
        &draft,
        &load_data,
        &existing_file_names,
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
        Ok(_) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if let Err(error) = write_document_template_audit(
                state.db.as_ref(),
                &user,
                "generate",
                &template_id,
                Some(document.template_version),
                correlation_id.as_deref(),
                serde_json::json!({
                    "load_id": load_id.to_string(),
                    "generated_document_id": document.id.as_str(),
                    "file_name": document.file_name.as_str(),
                    "document_type": document.document_type.as_str(),
                    "output_validation_passed": document.output_validation.passed,
                }),
            )
            .await
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
            }
            (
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
                .into_response()
        }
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

    if let Err(response) = require_document_template_action_permission(&user, "generate") {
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
    let recipient_mode =
        match DocumentTemplateRecipientMode::parse(request.recipient_mode.as_deref()) {
            Ok(recipient_mode) => recipient_mode,
            Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
        };
    if let Err(error) = validate_document_template_output_redaction(&draft, recipient_mode) {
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

    let load_data = match document_template_preview_load_data(db, company_name, load_id).await {
        Ok(Some(load_data)) => load_data,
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
    };

    let existing_file_names =
        match document_template_existing_output_file_names(db, company_name, load_id).await {
            Ok(file_names) => file_names,
            Err(_) => {
                return api_error(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "document_template_output_names_unavailable",
                )
            }
        };

    match document_template_docx_export_contract(
        &template_id,
        load_id,
        &draft,
        &load_data,
        &existing_file_names,
    ) {
        Ok(export) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if let Err(error) = write_document_template_audit(
                state.db.as_ref(),
                &user,
                "download",
                &template_id,
                Some("draft"),
                correlation_id.as_deref(),
                serde_json::json!({
                    "load_id": load_id.to_string(),
                    "file_name": export.file_name.as_str(),
                    "content_type": export.content_type,
                    "output_validation_passed": export.output_validation.passed,
                }),
            )
            .await
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
            }
            Json(export).into_response()
        }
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

    if let Err(response) = require_document_template_action_permission(&user, "view") {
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

    if let Err(response) = require_document_template_action_permission(&user, "view") {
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

async fn rollback_document_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateRollbackRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "edit") {
        return response;
    }

    let history = request
        .versions
        .into_iter()
        .map(document_template_version_from_package)
        .collect::<Vec<_>>();
    match document_template_rollback_version(
        &template_id,
        &history,
        &request.source_version,
        &request.current_version,
        &request.reason,
    ) {
        Ok(response) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if let Err(error) = write_document_template_audit(
                state.db.as_ref(),
                &user,
                "rollback",
                &template_id,
                Some(&response.version.version),
                correlation_id.as_deref(),
                serde_json::json!({
                    "source_version": response.source_version.as_str(),
                    "target_version": response.target_version.as_str(),
                    "reason": response.audit_event.reason.as_deref(),
                }),
            )
            .await
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
            }
            Json(response).into_response()
        }
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn clone_document_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateCloneRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "create") {
        return response;
    }

    match document_template_clone_template(&template_id, request) {
        Ok(response) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if let Err(error) = write_document_template_audit(
                state.db.as_ref(),
                &user,
                "create",
                &response.template.id,
                Some(&response.version.version),
                correlation_id.as_deref(),
                serde_json::json!({
                    "source_template_id": response.source_template_id.as_str(),
                    "template_name": response.template.template_name.as_str(),
                    "clone": true,
                }),
            )
            .await
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
            }
            Json(response).into_response()
        }
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn get_document_template_branding(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    Json(document_template_apply_company_branding(
        &template_id,
        DocumentTemplateBrandingRecord::default(),
    ))
    .into_response()
}

async fn save_document_template_branding(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(branding): Json<DocumentTemplateBrandingRecord>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "edit") {
        return response;
    }

    Json(document_template_apply_company_branding(
        &template_id,
        branding,
    ))
    .into_response()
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

    let action = match request.target_status.trim() {
        "active" => "publish",
        "archived" | "retired" => "archive",
        _ => "edit",
    };
    if let Err(response) = require_document_template_action_permission(&user, action) {
        return response;
    }

    match document_template_publish_transition(
        &template_id,
        &request.current_status,
        &request.target_status,
        request.template_type.as_deref(),
        request.approval_status.as_deref(),
        request.branding.as_ref(),
        request.required_document_mappings.as_deref(),
        request.reason.as_deref(),
    ) {
        Ok(transition) => {
            let audit_action = match transition.status.as_str() {
                "active" => "publish",
                "archived" | "retired" => "archive",
                _ => "edit",
            };
            let correlation_id = correlation_id_from_headers(&headers);
            if let Err(error) = write_document_template_audit(
                state.db.as_ref(),
                &user,
                audit_action,
                &template_id,
                Some("draft"),
                correlation_id.as_deref(),
                serde_json::json!({
                    "from_status": transition.previous_status.as_str(),
                    "to_status": transition.status.as_str(),
                    "reason": transition.audit_event.reason.as_deref(),
                }),
            )
            .await
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
            }
            Json(transition).into_response()
        }
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn approve_document_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateApprovalRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "approve") {
        return response;
    }

    match document_template_approval_record(
        &template_id,
        &request.template_type,
        request.note.as_deref().unwrap_or_default(),
    ) {
        Ok(approval) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if let Err(error) = write_document_template_audit(
                state.db.as_ref(),
                &user,
                "approve",
                &template_id,
                Some("draft"),
                correlation_id.as_deref(),
                serde_json::json!({
                    "template_type": approval.template_type.as_str(),
                    "approval_status": approval.status,
                    "note": approval.note.as_deref(),
                }),
            )
            .await
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
            }
            Json(DocumentTemplateApprovalResponse {
                template_id,
                approval,
            })
            .into_response()
        }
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

    if let Err(response) = require_document_template_action_permission(&user, "view") {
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

    if let Err(response) = require_document_template_action_permission(&user, "edit") {
        return response;
    }

    if let Err(error) = validate_document_template_editor_draft(&draft) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let version = document_template_create_version(&template_id, None, draft);
    let correlation_id = correlation_id_from_headers(&headers);
    if let Err(error) = write_document_template_audit(
        state.db.as_ref(),
        &user,
        "edit",
        &template_id,
        Some(&version.version),
        correlation_id.as_deref(),
        serde_json::json!({
            "changed_sections": document_template_editor_sections(),
        }),
    )
    .await
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
    }

    Json(DocumentTemplateEditorSaveResponse {
        version,
        template_id,
        draft_saved: true,
    })
    .into_response()
}

async fn delete_document_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "archive") {
        return response;
    }

    if template_id.trim().is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "document_template_delete_id_required",
        );
    }

    let correlation_id = correlation_id_from_headers(&headers);
    if let Err(error) = write_document_template_audit(
        state.db.as_ref(),
        &user,
        "delete",
        &template_id,
        Some("draft"),
        correlation_id.as_deref(),
        serde_json::json!({
            "delete_mode": "soft_delete",
        }),
    )
    .await
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
    }

    Json(DocumentTemplateDeleteResponse {
        template_id,
        deleted: true,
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

    if let Err(response) = require_document_template_action_permission(&user, "view") {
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
                "legal_sections",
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
            legal_sections: vec![],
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
    fn document_template_legal_text_controls_manage_controlled_sections() {
        assert_eq!(
            document_template_legal_section_types(),
            vec![
                "terms_conditions",
                "insurance_language",
                "payment_terms",
                "claims_language",
            ]
        );

        let draft = DocumentTemplateEditorDraft {
            template_type: Some("custom".to_string()),
            template_body: "Load {{load.number}}".to_string(),
            legal_sections: vec![
                DocumentTemplateLegalSection {
                    section_type: "terms_conditions".to_string(),
                    label: "Terms and Conditions".to_string(),
                    body: "Standard terms apply.".to_string(),
                    version: "v1".to_string(),
                    approval_status: Some("approved".to_string()),
                },
                DocumentTemplateLegalSection {
                    section_type: "insurance_language".to_string(),
                    label: "Insurance".to_string(),
                    body: "Carrier must maintain required insurance.".to_string(),
                    version: "v3".to_string(),
                    approval_status: Some("approved".to_string()),
                },
                DocumentTemplateLegalSection {
                    section_type: "payment_terms".to_string(),
                    label: "Payment Terms".to_string(),
                    body: "Payment due in 30 days.".to_string(),
                    version: "v2".to_string(),
                    approval_status: Some("approved".to_string()),
                },
                DocumentTemplateLegalSection {
                    section_type: "claims_language".to_string(),
                    label: "Claims".to_string(),
                    body: "Claims must be filed in writing.".to_string(),
                    version: "v1".to_string(),
                    approval_status: Some("approved".to_string()),
                },
            ],
            ..DocumentTemplateEditorDraft::default()
        };

        assert_eq!(validate_document_template_editor_draft(&draft), Ok(()));

        let invalid_type = DocumentTemplateEditorDraft {
            legal_sections: vec![DocumentTemplateLegalSection {
                section_type: "freeform_legal".to_string(),
                label: "Freeform".to_string(),
                body: "Uncontrolled legal text.".to_string(),
                version: "v1".to_string(),
                approval_status: Some("approved".to_string()),
            }],
            ..draft.clone()
        };
        assert_eq!(
            validate_document_template_editor_draft(&invalid_type),
            Err("invalid_document_template_legal_section_type")
        );

        let missing_body = DocumentTemplateEditorDraft {
            legal_sections: vec![DocumentTemplateLegalSection {
                section_type: "payment_terms".to_string(),
                label: "Payment Terms".to_string(),
                body: " ".to_string(),
                version: "v1".to_string(),
                approval_status: Some("approved".to_string()),
            }],
            ..draft
        };
        assert_eq!(
            validate_document_template_editor_draft(&missing_body),
            Err("document_template_legal_section_body_required")
        );
    }

    #[test]
    fn document_template_legal_text_versions_separately_and_requires_approval_for_changes() {
        let original = DocumentTemplateEditorDraft {
            template_type: Some("custom".to_string()),
            template_body: "Load {{load.number}}".to_string(),
            legal_sections: vec![DocumentTemplateLegalSection {
                section_type: "payment_terms".to_string(),
                label: "Payment Terms".to_string(),
                body: "Payment due in 30 days.".to_string(),
                version: "v1".to_string(),
                approval_status: Some("approved".to_string()),
            }],
            ..DocumentTemplateEditorDraft::default()
        };
        let updated = DocumentTemplateEditorDraft {
            legal_sections: vec![DocumentTemplateLegalSection {
                section_type: "payment_terms".to_string(),
                label: "Payment Terms".to_string(),
                body: "Payment due in 15 days.".to_string(),
                version: "v2".to_string(),
                approval_status: Some("pending".to_string()),
            }],
            ..original.clone()
        };

        let original_version = document_template_create_version("tmpl-1", None, original.clone());
        let updated_version = document_template_create_version(
            "tmpl-1",
            Some(&original_version.version),
            updated.clone(),
        );
        let comparison = document_template_compare_versions(&original_version, &updated_version);

        assert_eq!(
            document_template_next_legal_section_version(Some("v1")),
            "v2"
        );
        assert_eq!(
            comparison.changed_sections,
            vec!["legal_sections:payment_terms".to_string()]
        );
        assert!(document_template_legal_change_requires_approval(
            &original, &updated
        ));
        assert!(document_template_approval_required_for_draft_change(
            "custom",
            Some(&original),
            &updated
        ));

        let body_only = DocumentTemplateEditorDraft {
            template_body: "Load {{load.number}} updated".to_string(),
            ..original.clone()
        };
        assert!(!document_template_legal_change_requires_approval(
            &original, &body_only
        ));
    }

    #[test]
    fn document_template_signature_blocks_support_expected_roles_and_required_template_types() {
        assert_eq!(
            document_template_signature_roles(),
            vec!["internal", "customer", "carrier", "driver"]
        );

        let rate_confirmation_without_signature = DocumentTemplateEditorDraft {
            template_type: Some("rate_confirmation".to_string()),
            template_body: "{{load.number}} {{carrier.name}} {{pricing.total_rate}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        assert_eq!(
            validate_document_template_editor_draft(&rate_confirmation_without_signature),
            Err("document_template_signature_block_required")
        );

        let rate_confirmation_with_carrier_signature = DocumentTemplateEditorDraft {
            signature_blocks: vec![DocumentTemplateSignatureBlock {
                role: "carrier".to_string(),
                label: "Carrier Signature".to_string(),
                required: true,
            }],
            ..rate_confirmation_without_signature.clone()
        };
        assert_eq!(
            validate_document_template_editor_draft(&rate_confirmation_with_carrier_signature),
            Ok(())
        );

        let custom_without_signature = DocumentTemplateEditorDraft {
            template_type: Some("custom".to_string()),
            template_body: "Internal memo".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        assert_eq!(
            validate_document_template_editor_draft(&custom_without_signature),
            Ok(())
        );

        let invalid_signature_role = DocumentTemplateEditorDraft {
            signature_blocks: vec![DocumentTemplateSignatureBlock {
                role: "broker".to_string(),
                label: "Broker Signature".to_string(),
                required: true,
            }],
            ..custom_without_signature
        };
        assert_eq!(
            validate_document_template_editor_draft(&invalid_signature_role),
            Err("invalid_document_template_signature_block_role")
        );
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
                "freight",
                "reference",
                "charge",
                "calc",
                "document",
                "company",
                "internal",
                "credentials",
                "accounting",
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
        assert!(document_template_merge_field_values().contains(&"freight.description"));
        assert!(document_template_merge_field_values().contains(&"reference.value"));
        assert!(document_template_merge_field_values().contains(&"charge.amount"));
        assert!(document_template_merge_field_values().contains(&"calc.grand_total"));
        assert!(document_template_merge_field_values().contains(&"calc.margin_total"));
        assert!(document_template_merge_field_values().contains(&"document.name"));
        assert!(document_template_merge_field_values().contains(&"company.legal_name"));
        assert!(document_template_merge_field_values().contains(&"company.address"));
        assert!(document_template_merge_field_values().contains(&"internal.notes"));
        assert!(document_template_merge_field_values().contains(&"credentials.api_key"));
        assert!(document_template_merge_field_values().contains(&"accounting.internal_cost"));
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
    fn document_template_customer_preview_blocks_restricted_internal_and_accounting_fields() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body:
                "{{load.number}} {{customer.name}} {{pricing.total_rate}} {{pricing.margin}} {{internal.notes}}"
                    .to_string(),
            terms: "{{company.legal_name}} {{customer.private_contact_email}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let issues = validate_document_template_redaction_for_recipient(
            &draft,
            DocumentTemplateRecipientMode::Customer,
        );

        assert_eq!(
            issues
                .iter()
                .map(|issue| (issue.code, issue.field.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                (
                    "restricted_merge_field_for_recipient",
                    Some("pricing.margin")
                ),
                (
                    "restricted_merge_field_for_recipient",
                    Some("internal.notes")
                ),
                (
                    "restricted_merge_field_for_recipient",
                    Some("customer.private_contact_email")
                ),
            ]
        );

        let mut load_data = HashMap::new();
        load_data.insert("load.number".to_string(), "SBR-100".to_string());
        load_data.insert("customer.name".to_string(), "Acme".to_string());
        load_data.insert("pricing.total_rate".to_string(), "$1,250".to_string());
        load_data.insert("pricing.margin".to_string(), "$300".to_string());
        load_data.insert("internal.notes".to_string(), "Do not show".to_string());
        load_data.insert(
            "customer.private_contact_email".to_string(),
            "owner@example.com".to_string(),
        );
        load_data.insert(
            "company.legal_name".to_string(),
            "Saber Logistics".to_string(),
        );

        let preview = render_document_template_preview_for_recipient(
            "tmpl-1",
            "load-1",
            &draft,
            &load_data,
            DocumentTemplateRecipientMode::Customer,
        );

        assert!(!preview.rendered_body.contains("$300"));
        assert!(!preview.rendered_body.contains("Do not show"));
        assert!(!preview.rendered_terms.contains("owner@example.com"));
        assert!(preview.rendered_body.contains("[Redacted: Margin]"));
        assert!(preview.rendered_body.contains("[Redacted: Internal Notes]"));
        assert!(preview
            .rendered_terms
            .contains("[Redacted: Private Contact]"));
    }

    #[test]
    fn document_template_carrier_generation_blocks_customer_private_and_credential_fields() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("rate_confirmation".to_string()),
            template_body:
                "{{load.number}} {{carrier.name}} {{pricing.total_rate}} {{customer.private_contact_email}} {{credentials.api_key}}"
                    .to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        assert_eq!(
            validate_document_template_output_redaction(
                &draft,
                DocumentTemplateRecipientMode::Carrier,
            ),
            Err("document_template_restricted_field_for_recipient")
        );

        let issues = validate_document_template_redaction_for_recipient(
            &draft,
            DocumentTemplateRecipientMode::Carrier,
        );
        assert_eq!(issues.len(), 2);
        assert!(issues.iter().any(|issue| {
            issue.code == "restricted_merge_field_for_recipient"
                && issue.field.as_deref() == Some("customer.private_contact_email")
        }));
        assert!(issues.iter().any(|issue| {
            issue.code == "restricted_merge_field_for_recipient"
                && issue.field.as_deref() == Some("credentials.api_key")
        }));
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
            (
                "document.generated_at".to_string(),
                "2026-05-31T12:00:00Z".to_string(),
            ),
            ("stop.pickup_city".to_string(), "Dallas".to_string()),
            ("stop.delivery_city".to_string(), "Tulsa".to_string()),
        ]);

        let generated = document_template_pdf_generation_contract(
            "tmpl-1",
            Uuid::from_u128(5),
            &draft,
            &load_data,
            &[],
        )
        .expect("pdf generation contract should be valid");

        assert_eq!(generated.file_name, "SBR-555-bol-Acme-Foods-2026-05-31.pdf");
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
    fn document_template_generation_preserves_signature_metadata() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("bol".to_string()),
            template_body:
                "{{load.number}} {{stop.pickup_city}} {{stop.delivery_city}} {{customer.name}}"
                    .to_string(),
            signature_blocks: vec![
                DocumentTemplateSignatureBlock {
                    role: "driver".to_string(),
                    label: "Driver Signature".to_string(),
                    required: true,
                },
                DocumentTemplateSignatureBlock {
                    role: "customer".to_string(),
                    label: "Customer Acknowledgement".to_string(),
                    required: false,
                },
            ],
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = HashMap::from([
            ("load.number".to_string(), "SBR-777".to_string()),
            ("customer.name".to_string(), "Cedar Retail".to_string()),
            (
                "document.generated_at".to_string(),
                "2026-05-31T12:00:00Z".to_string(),
            ),
            ("stop.pickup_city".to_string(), "Austin".to_string()),
            ("stop.delivery_city".to_string(), "Waco".to_string()),
        ]);

        let generated = document_template_pdf_generation_contract(
            "tmpl-1",
            Uuid::from_u128(5),
            &draft,
            &load_data,
            &[],
        )
        .expect("pdf generation contract should be valid");

        assert!(generated.signature_blocks_preserved);
        assert_eq!(generated.signature_blocks.len(), 2);
        assert_eq!(generated.signature_blocks[0].role, "driver");
        assert_eq!(generated.signature_blocks[0].label, "Driver Signature");
        assert!(generated.signature_blocks[0].required);
        assert_eq!(generated.signature_blocks[1].role, "customer");
        assert_eq!(
            generated.signature_blocks[1].label,
            "Customer Acknowledgement"
        );
        assert!(!generated.signature_blocks[1].required);
    }

    #[test]
    fn document_template_output_file_names_include_load_type_customer_and_date() {
        let file_name = document_template_output_file_name(
            " SBR/555 ",
            "Rate Confirmation",
            " ACME Foods, Inc. ",
            "2026-05-31T14:15:00Z",
            "pdf",
            &[],
        );

        assert_eq!(
            file_name,
            "SBR-555-rate-confirmation-ACME-Foods-Inc-2026-05-31.pdf"
        );
    }

    #[test]
    fn document_template_output_file_names_remove_unsafe_characters_and_avoid_collisions() {
        let existing = vec![
            "SBR-555-invoice-ACME-Foods-2026-05-31.pdf".to_string(),
            "SBR-555-invoice-ACME-Foods-2026-05-31-2.pdf".to_string(),
        ];

        let file_name = document_template_output_file_name(
            "SBR:555",
            "invoice",
            "ACME/Foods?",
            "2026-05-31",
            ".pdf",
            &existing,
        );

        assert_eq!(file_name, "SBR-555-invoice-ACME-Foods-2026-05-31-3.pdf");
        assert!(!file_name.contains(':'));
        assert!(!file_name.contains('/'));
        assert!(!file_name.contains('?'));
    }

    #[test]
    fn document_template_localization_formats_dates_times_currency_and_addresses() {
        let context = DocumentTemplateLocalizationContext {
            timezone: "America/Chicago".to_string(),
            currency: "USD".to_string(),
        };

        assert_eq!(
            document_template_format_localized_value(
                "document.generated_at",
                "2026-05-31T14:15:00Z",
                &context
            ),
            "2026-05-31 09:15 CDT"
        );
        assert_eq!(
            document_template_format_localized_value("pricing.total_rate", "1250.5", &context),
            "$1,250.50"
        );
        assert_eq!(
            document_template_format_localized_value(
                "company.address",
                "100 Main St\n Chicago, IL 60601",
                &context
            ),
            "100 Main St, Chicago, IL 60601"
        );
    }

    #[test]
    fn document_template_preview_uses_load_customer_or_company_timezone_rules() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("custom".to_string()),
            template_body:
                "Generated {{document.generated_at}} total {{pricing.total_rate}} remit {{company.address}}"
                    .to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = HashMap::from([
            (
                "document.generated_at".to_string(),
                "2026-05-31T14:15:00Z".to_string(),
            ),
            ("pricing.total_rate".to_string(), "1250.5".to_string()),
            (
                "company.address".to_string(),
                "100 Main St\nChicago, IL 60601".to_string(),
            ),
            ("load.timezone".to_string(), "America/New_York".to_string()),
            (
                "customer.timezone".to_string(),
                "America/Chicago".to_string(),
            ),
            ("company.timezone".to_string(), "UTC".to_string()),
            ("customer.currency".to_string(), "USD".to_string()),
        ]);

        let preview = render_document_template_preview("tmpl-1", "load-1", &draft, &load_data);

        assert_eq!(
            preview.rendered_body,
            "Generated 2026-05-31 10:15 EDT total $1,250.50 remit 100 Main St, Chicago, IL 60601"
        );
    }

    #[test]
    fn document_template_conditional_sections_validate_and_preview_against_load_data() {
        let draft = DocumentTemplateEditorDraft {
            template_body:
                "Base [[if detention]]Detention applies[[endif]] [[if hazmat]]Hazmat applies[[endif]]"
                    .to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = HashMap::from([
            ("condition.detention".to_string(), "true".to_string()),
            ("condition.hazmat".to_string(), "false".to_string()),
        ]);

        let preview = render_document_template_preview("tmpl-1", "load-1", &draft, &load_data);

        assert_eq!(validate_document_template_editor_draft(&draft), Ok(()));
        assert!(preview.rendered_body.contains("Detention applies"));
        assert!(!preview.rendered_body.contains("Hazmat applies"));
        assert!(!preview.rendered_body.contains("[[if"));

        let invalid = DocumentTemplateEditorDraft {
            template_body: "[[if bad_condition]]Bad[[endif]]".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        assert_eq!(
            validate_document_template_editor_draft(&invalid),
            Err("invalid_document_template_condition")
        );
    }

    #[test]
    fn document_template_repeating_sections_expand_rows_and_block_unresolved_fields() {
        let draft = DocumentTemplateEditorDraft {
            template_body:
                "Stops\n[[repeat stops]]{{stop.sequence}} {{stop.city}}\n[[endrepeat]]Accessorials\n[[repeat accessorials]]{{accessorial.description}} {{accessorial.amount}}\n[[endrepeat]]"
                    .to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = HashMap::from([
            ("repeat.stops.count".to_string(), "2".to_string()),
            ("stops.0.stop.sequence".to_string(), "1".to_string()),
            ("stops.0.stop.city".to_string(), "Chicago".to_string()),
            ("stops.1.stop.sequence".to_string(), "2".to_string()),
            ("stops.1.stop.city".to_string(), "Detroit".to_string()),
            ("repeat.accessorials.count".to_string(), "1".to_string()),
            (
                "accessorials.0.accessorial.description".to_string(),
                "Detention".to_string(),
            ),
            (
                "accessorials.0.accessorial.amount".to_string(),
                "150".to_string(),
            ),
        ]);

        let preview = render_document_template_preview("tmpl-1", "load-1", &draft, &load_data);

        assert_eq!(validate_document_template_editor_draft(&draft), Ok(()));
        assert!(preview.rendered_body.contains("1 Chicago"));
        assert!(preview.rendered_body.contains("2 Detroit"));
        assert!(preview.rendered_body.contains("Detention $150.00"));
        assert!(!preview.rendered_body.contains("[[repeat"));
        assert!(preview.missing_fields.is_empty());

        let invalid = DocumentTemplateEditorDraft {
            template_body: "[[repeat stops]]{{customer.name}}[[endrepeat]]".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        assert_eq!(
            validate_document_template_editor_draft(&invalid),
            Err("invalid_document_template_repeating_field")
        );
    }

    #[test]
    fn document_template_calculation_fields_compute_totals_and_hide_margin_externally() {
        let draft = DocumentTemplateEditorDraft {
            template_body:
                "Subtotal {{calc.subtotal}} fuel {{calc.fuel_total}} accessorials {{calc.accessorial_total}} total {{calc.grand_total}} weight {{calc.weight_total}} pallets {{calc.pallet_total}} margin {{calc.margin_total}}"
                    .to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = HashMap::from([
            ("pricing.linehaul".to_string(), "1000".to_string()),
            ("pricing.fuel_surcharge".to_string(), "125.50".to_string()),
            ("pricing.carrier_cost".to_string(), "850".to_string()),
            ("repeat.accessorials.count".to_string(), "2".to_string()),
            (
                "accessorials.0.accessorial.amount".to_string(),
                "75".to_string(),
            ),
            (
                "accessorials.1.accessorial.amount".to_string(),
                "25.25".to_string(),
            ),
            ("repeat.freight_lines.count".to_string(), "2".to_string()),
            (
                "freight_lines.0.freight.weight".to_string(),
                "1200".to_string(),
            ),
            (
                "freight_lines.0.freight.pieces".to_string(),
                "4".to_string(),
            ),
            (
                "freight_lines.1.freight.weight".to_string(),
                "800".to_string(),
            ),
            (
                "freight_lines.1.freight.pieces".to_string(),
                "3".to_string(),
            ),
        ]);

        let internal = render_document_template_preview("tmpl-1", "load-1", &draft, &load_data);
        let customer = render_document_template_preview_for_recipient(
            "tmpl-1",
            "load-1",
            &draft,
            &load_data,
            DocumentTemplateRecipientMode::Customer,
        );

        assert_eq!(validate_document_template_editor_draft(&draft), Ok(()));
        assert!(internal.rendered_body.contains("Subtotal $1,000.00"));
        assert!(internal.rendered_body.contains("fuel $125.50"));
        assert!(internal.rendered_body.contains("accessorials $100.25"));
        assert!(internal.rendered_body.contains("total $1,225.75"));
        assert!(internal.rendered_body.contains("weight 2000"));
        assert!(internal.rendered_body.contains("pallets 7"));
        assert!(internal.rendered_body.contains("margin $375.75"));
        assert!(!customer.rendered_body.contains("$375.75"));
        assert!(customer.rendered_body.contains("[Redacted: Margin Total]"));
    }

    #[test]
    fn document_template_table_layout_controls_preserve_columns_and_block_overflow() {
        let draft = DocumentTemplateEditorDraft {
            template_body:
                "[[table charges widths=45,20,20,15 align=left,left,right,right]]\n| Charge | Description | Amount | Total |\n| --- | --- | ---: | ---: |\n| Linehaul | Base rate | {{pricing.linehaul}} | {{calc.subtotal}} |\n[[endtable]]"
                    .to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = HashMap::from([
            ("pricing.linehaul".to_string(), "1000".to_string()),
            (
                "document.generated_at".to_string(),
                "2026-05-31T12:00:00Z".to_string(),
            ),
        ]);

        let preview = render_document_template_preview("tmpl-1", "load-1", &draft, &load_data);
        let export = document_template_docx_export_contract(
            "tmpl-1",
            Uuid::from_u128(11),
            &DocumentTemplateEditorDraft {
                template_type: Some("invoice".to_string()),
                ..draft.clone()
            },
            &load_data,
            &[],
        )
        .expect("table controls should preserve docx export");

        assert_eq!(validate_document_template_editor_draft(&draft), Ok(()));
        assert!(!preview.rendered_body.contains("[[table"));
        assert!(preview
            .rendered_body
            .contains("| Charge | Description | Amount | Total |"));
        assert!(preview
            .rendered_body
            .contains("| Linehaul | Base rate | $1,000.00 | $1,000.00 |"));
        assert!(export.tables_preserved);

        let overflowing = DocumentTemplateEditorDraft {
            template_body:
                "[[table charges widths=70,20,20 align=left,left,right]]\n| A | B | C |\n| --- | --- | --- |\n| one | two | three |\n[[endtable]]"
                    .to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        assert_eq!(
            validate_document_template_editor_draft(&overflowing),
            Err("document_template_table_width_overflow")
        );
    }

    #[test]
    fn document_template_page_break_controls_preserve_long_pdf_layout() {
        let draft = DocumentTemplateEditorDraft {
            template_body:
                "Summary\n[[keep_with_next]]Pickup instructions\nDo not split this paragraph.[[endkeep]]\n[[page_break]]\n[[section_break]]\nCharges"
                    .to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let preview = render_document_template_preview("tmpl-1", "load-1", &draft, &HashMap::new());

        assert_eq!(validate_document_template_editor_draft(&draft), Ok(()));
        assert!(document_template_pdf_layout_preserved(&draft));
        assert!(!preview.rendered_body.contains("[[page_break]]"));
        assert!(!preview.rendered_body.contains("[[keep_with_next]]"));
        assert!(preview.rendered_body.contains("Pickup instructions"));

        let invalid = DocumentTemplateEditorDraft {
            template_body: "[[keep_with_next]]".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        assert_eq!(
            validate_document_template_editor_draft(&invalid),
            Err("invalid_document_template_page_keep_syntax")
        );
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
                &load_data,
                &[]
            )
            .unwrap_err(),
            "document_template_pdf_missing_data"
        );
    }

    #[test]
    fn document_template_required_output_validation_blocks_unresolved_output_and_records_result() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body: "Invoice {{load.number}} for {{customer.name}}".to_string(),
            terms: "Payment due on receipt.".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = HashMap::from([
            ("load.number".to_string(), "SBR-900".to_string()),
            ("customer.name".to_string(), "Acme Foods".to_string()),
            (
                "document.generated_at".to_string(),
                "2026-05-31T12:00:00Z".to_string(),
            ),
        ]);

        let generated = document_template_pdf_generation_contract(
            "tmpl-1",
            Uuid::from_u128(9),
            &draft,
            &load_data,
            &[],
        )
        .expect("validated pdf output should be accepted");

        assert!(generated.output_validation.passed);
        assert_eq!(generated.output_validation.format, "pdf");
        assert!(generated.output_validation.issues.is_empty());

        let missing_docx_data = HashMap::from([("load.number".to_string(), "SBR-900".to_string())]);
        assert_eq!(
            document_template_docx_export_contract(
                "tmpl-1",
                Uuid::from_u128(9),
                &draft,
                &missing_docx_data,
                &[]
            )
            .unwrap_err(),
            "document_template_docx_missing_data"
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
        let load_data = HashMap::from([
            ("load.number".to_string(), "SBR-888".to_string()),
            ("customer.name".to_string(), "Acme Foods".to_string()),
            (
                "document.generated_at".to_string(),
                "2026-05-31T12:00:00Z".to_string(),
            ),
        ]);

        let export = document_template_docx_export_contract(
            "tmpl-1",
            Uuid::from_u128(8),
            &draft,
            &load_data,
            &[],
        )
        .expect("docx export contract should be valid");

        assert_eq!(
            export.file_name,
            "SBR-888-custom-Acme-Foods-2026-05-31.docx"
        );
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
            document_template_docx_export_contract(
                "tmpl-1",
                Uuid::from_u128(8),
                &draft,
                &HashMap::new(),
                &[]
            )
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
    fn document_template_diff_viewer_compares_sections_before_approval() {
        let original = DocumentTemplateVersionRecord {
            draft: DocumentTemplateEditorDraft {
                template_body: "Load {{load.number}} total {{pricing.total_rate}}".to_string(),
                legal_sections: vec![DocumentTemplateLegalSection {
                    section_type: "payment_terms".to_string(),
                    label: "Payment Terms".to_string(),
                    body: "Payment due in 30 days.".to_string(),
                    version: "v1".to_string(),
                    approval_status: Some("approved".to_string()),
                }],
                page_settings: DocumentTemplatePageSettings {
                    page_size: "letter".to_string(),
                    orientation: "portrait".to_string(),
                    margin_top: 36,
                    margin_right: 36,
                    margin_bottom: 36,
                    margin_left: 36,
                },
                ..DocumentTemplateEditorDraft::default()
            },
            ..document_template_create_version(
                "tmpl-1",
                None,
                DocumentTemplateEditorDraft::default(),
            )
        };
        let updated = DocumentTemplateVersionRecord {
            draft: DocumentTemplateEditorDraft {
                template_body:
                    "Load {{load.number}} total {{pricing.total_rate}} margin {{pricing.margin}}"
                        .to_string(),
                legal_sections: vec![DocumentTemplateLegalSection {
                    section_type: "payment_terms".to_string(),
                    label: "Payment Terms".to_string(),
                    body: "Payment due in 15 days.".to_string(),
                    version: "v2".to_string(),
                    approval_status: Some("pending".to_string()),
                }],
                page_settings: DocumentTemplatePageSettings {
                    page_size: "legal".to_string(),
                    orientation: "portrait".to_string(),
                    margin_top: 48,
                    margin_right: 36,
                    margin_bottom: 48,
                    margin_left: 36,
                },
                ..DocumentTemplateEditorDraft::default()
            },
            ..document_template_create_version(
                "tmpl-1",
                Some("v1"),
                DocumentTemplateEditorDraft::default(),
            )
        };
        let from_assignment = document_template_default_assignment_record(
            "assign-1",
            "tmpl-1",
            DocumentTemplateAssignmentCriteria {
                document_type: Some("invoice".to_string()),
                branch: Some("chicago".to_string()),
                ..DocumentTemplateAssignmentCriteria::default()
            },
        );
        let to_assignment = document_template_default_assignment_record(
            "assign-1",
            "tmpl-1",
            DocumentTemplateAssignmentCriteria {
                document_type: Some("invoice".to_string()),
                branch: Some("detroit".to_string()),
                ..DocumentTemplateAssignmentCriteria::default()
            },
        );

        let diff = document_template_diff_viewer(
            &original,
            &updated,
            Some(&complete_document_template_branding_record()),
            Some(&DocumentTemplateBrandingRecord {
                legal_name: "Saber Logistics Updated LLC".to_string(),
                ..complete_document_template_branding_record()
            }),
            &[from_assignment],
            &[to_assignment],
        );

        assert!(diff.changed_sections.contains(&"template_body".to_string()));
        assert!(diff
            .changed_sections
            .contains(&"legal_sections:payment_terms".to_string()));
        assert!(diff.changed_sections.contains(&"page_settings".to_string()));
        assert!(diff.changed_sections.contains(&"branding".to_string()));
        assert!(diff
            .changed_sections
            .contains(&"assignment_rules".to_string()));
        assert!(diff.diffs.iter().any(|entry| {
            entry.section == "branding"
                && entry.field == "legal_name"
                && entry.before.as_deref() == Some("Saber Logistics LLC")
                && entry.after.as_deref() == Some("Saber Logistics Updated LLC")
        }));
        assert!(diff.diffs.iter().any(|entry| {
            entry.section == "assignment_rules"
                && entry.field == "assign-1.branch"
                && entry.before.as_deref() == Some("chicago")
                && entry.after.as_deref() == Some("detroit")
        }));
        assert!(diff
            .restricted_changes
            .iter()
            .any(|entry| { entry.section == "template_body" && entry.field == "pricing.margin" }));
    }

    #[test]
    fn document_template_rollback_restores_prior_version_and_records_audit() {
        let original = document_template_create_version(
            "tmpl-1",
            None,
            DocumentTemplateEditorDraft {
                template_body: "Published body {{load.number}}".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
        );
        let current = document_template_create_version(
            "tmpl-1",
            Some(&original.version),
            DocumentTemplateEditorDraft {
                template_body: "Broken body {{load.number}}".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
        );

        let rollback = document_template_rollback_version(
            "tmpl-1",
            &[original.clone(), current.clone()],
            &original.version,
            &current.version,
            "Restore last approved customer copy",
        )
        .expect("rollback should restore prior version");

        assert_eq!(rollback.source_version, "v1");
        assert_eq!(rollback.target_version, "v3");
        assert_eq!(rollback.version.version, "v3");
        assert_eq!(rollback.version.previous_version.as_deref(), Some("v2"));
        assert_eq!(
            rollback.version.draft.template_body,
            original.draft.template_body
        );
        assert_eq!(
            rollback.audit_event.operation,
            "document_template_rolled_back"
        );
        assert_eq!(rollback.audit_event.template_id, "tmpl-1");
        assert_eq!(rollback.audit_event.source_version, "v1");
        assert_eq!(rollback.audit_event.target_version, "v3");
        assert_eq!(
            rollback.audit_event.reason.as_deref(),
            Some("Restore last approved customer copy")
        );
    }

    #[test]
    fn document_template_rollback_rejects_missing_reason_current_or_unknown_versions() {
        let original = document_template_create_version(
            "tmpl-1",
            None,
            DocumentTemplateEditorDraft {
                template_body: "Published body {{load.number}}".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
        );
        let current = document_template_create_version(
            "tmpl-1",
            Some(&original.version),
            DocumentTemplateEditorDraft {
                template_body: "Broken body {{load.number}}".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
        );
        let history = vec![original.clone(), current.clone()];

        assert_eq!(
            document_template_rollback_version("tmpl-1", &history, "v1", "v2", " ").unwrap_err(),
            "document_template_rollback_reason_required"
        );
        assert_eq!(
            document_template_rollback_version("tmpl-1", &history, "v2", "v2", "No-op")
                .unwrap_err(),
            "document_template_rollback_source_must_be_prior"
        );
        assert_eq!(
            document_template_rollback_version("tmpl-1", &history, "v9", "v2", "Unknown")
                .unwrap_err(),
            "document_template_rollback_source_not_found"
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
    fn document_template_state_transition_rejects_invalid_workflow_moves() {
        assert_eq!(
            document_template_state_transition("tmpl-1", "active", "draft", None).unwrap_err(),
            "invalid_document_template_state_transition"
        );
        assert_eq!(
            document_template_state_transition("tmpl-1", "archived", "active", None).unwrap_err(),
            "invalid_document_template_state_transition"
        );
        assert_eq!(
            document_template_state_transition("tmpl-1", "retired", "active", None).unwrap_err(),
            "document_template_retired_state_final"
        );
        assert_eq!(
            document_template_state_transition("tmpl-1", "draft", "retired", None)
                .expect("draft templates can be retired")
                .status,
            "retired"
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

    #[test]
    fn document_template_approval_required_for_external_billing_legal_and_compliance_templates() {
        assert!(document_template_approval_required("customer_quote"));
        assert!(document_template_approval_required("rate_confirmation"));
        assert!(document_template_approval_required("invoice"));
        assert!(document_template_approval_required("claims_notice"));
        assert!(document_template_approval_required("carrier_packet"));
        assert!(!document_template_approval_required("custom"));
    }

    #[test]
    fn document_template_approval_records_approver_time_and_note() {
        let approval =
            document_template_approval_record("tmpl-1", "invoice", "Approved for billing use")
                .expect("approval should be accepted");

        assert_eq!(approval.template_id, "tmpl-1");
        assert_eq!(approval.template_type, "invoice");
        assert_eq!(approval.status, "approved");
        assert_eq!(approval.approver, "current_user");
        assert_eq!(approval.approved_at, "pending_persisted_timestamp");
        assert_eq!(approval.note.as_deref(), Some("Approved for billing use"));
    }

    #[test]
    fn document_template_publish_blocks_when_required_approval_is_missing() {
        assert_eq!(
            validate_document_template_publish_approval("invoice", None),
            Err("document_template_approval_required")
        );
        assert_eq!(
            validate_document_template_publish_approval("invoice", Some("pending")),
            Err("document_template_approval_required")
        );
        assert_eq!(
            validate_document_template_publish_approval("invoice", Some("approved")),
            Ok(())
        );
        assert_eq!(
            validate_document_template_publish_approval("custom", None),
            Ok(())
        );
    }

    #[test]
    fn document_template_branding_requires_complete_current_company_identity() {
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

        let branding = complete_document_template_branding_record();
        let response = document_template_apply_company_branding("tmpl-1", branding.clone());

        assert!(response.valid);
        assert!(response.issues.is_empty());
        assert_eq!(response.template_id, "tmpl-1");
        assert_eq!(response.branding.legal_name, "Saber Logistics LLC");
        assert_eq!(response.branding.mc_number, "MC-123456");
        assert_eq!(response.branding.dot_number, "DOT-654321");
        assert_eq!(
            validate_document_template_branding(&branding),
            Vec::<DocumentTemplateBrandingIssue>::new()
        );
    }

    #[test]
    fn document_template_publish_blocks_missing_incomplete_or_stale_branding() {
        let mut incomplete = complete_document_template_branding_record();
        incomplete.logo_url.clear();
        incomplete.remittance_email.clear();

        assert_eq!(
            validate_document_template_publish_branding(None),
            Err("document_template_branding_required")
        );
        assert_eq!(
            validate_document_template_publish_branding(Some(&incomplete)),
            Err("document_template_branding_required")
        );

        let mut stale = complete_document_template_branding_record();
        stale.identity_status = "stale".to_string();
        assert_eq!(
            validate_document_template_publish_branding(Some(&stale)),
            Err("document_template_branding_stale")
        );

        let current = complete_document_template_branding_record();
        assert_eq!(
            validate_document_template_publish_branding(Some(&current)),
            Ok(())
        );
    }

    #[test]
    fn document_template_default_assignment_resolves_most_specific_match() {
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

        let assignments = vec![
            document_template_default_assignment_record(
                "assign-global-invoice",
                "tmpl-global",
                DocumentTemplateAssignmentCriteria {
                    document_type: Some("invoice".to_string()),
                    ..DocumentTemplateAssignmentCriteria::default()
                },
            ),
            document_template_default_assignment_record(
                "assign-customer-invoice",
                "tmpl-customer",
                DocumentTemplateAssignmentCriteria {
                    customer_id: Some("cust-1".to_string()),
                    mode: Some("truckload".to_string()),
                    document_type: Some("invoice".to_string()),
                    ..DocumentTemplateAssignmentCriteria::default()
                },
            ),
            document_template_default_assignment_record(
                "assign-customer-reefer-invoice",
                "tmpl-reefer",
                DocumentTemplateAssignmentCriteria {
                    customer_id: Some("cust-1".to_string()),
                    mode: Some("truckload".to_string()),
                    equipment: Some("reefer".to_string()),
                    branch: Some("chicago".to_string()),
                    document_type: Some("invoice".to_string()),
                    ..DocumentTemplateAssignmentCriteria::default()
                },
            ),
        ];
        let criteria = DocumentTemplateAssignmentCriteria {
            customer_id: Some("cust-1".to_string()),
            mode: Some("truckload".to_string()),
            equipment: Some("reefer".to_string()),
            branch: Some("chicago".to_string()),
            document_type: Some("invoice".to_string()),
            ..DocumentTemplateAssignmentCriteria::default()
        };

        let resolved = document_template_resolve_default_assignment(&assignments, &criteria)
            .expect("specific default should resolve");

        assert_eq!(resolved.template_id, "tmpl-reefer");
        assert_eq!(resolved.assignment_id, "assign-customer-reefer-invoice");
        assert_eq!(resolved.matched_specificity, 5);
    }

    #[test]
    fn document_template_default_assignment_validates_and_audits_changes() {
        let request = DocumentTemplateAssignmentSaveRequest {
            template_id: "tmpl-1".to_string(),
            criteria: DocumentTemplateAssignmentCriteria {
                customer_id: Some(" cust-1 ".to_string()),
                carrier_id: Some(" carrier-1 ".to_string()),
                load_type: Some(" contract ".to_string()),
                mode: Some(" truckload ".to_string()),
                equipment: Some(" reefer ".to_string()),
                branch: Some(" chicago ".to_string()),
                document_type: Some(" invoice ".to_string()),
            },
            reason: Some(" Use customer-specific invoice ".to_string()),
        };

        let response = document_template_save_default_assignment("assign-1", request)
            .expect("assignment should save");

        assert_eq!(response.assignment.template_id, "tmpl-1");
        assert_eq!(
            response.assignment.criteria.document_type.as_deref(),
            Some("invoice")
        );
        assert_eq!(
            response.audit_event.operation,
            "document_template_assignment_updated"
        );
        assert_eq!(response.audit_event.assignment_id, "assign-1");
        assert_eq!(
            response.audit_event.reason.as_deref(),
            Some("Use customer-specific invoice")
        );

        let invalid = DocumentTemplateAssignmentSaveRequest {
            template_id: "tmpl-1".to_string(),
            criteria: DocumentTemplateAssignmentCriteria::default(),
            reason: None,
        };
        assert_eq!(
            document_template_save_default_assignment("assign-2", invalid).unwrap_err(),
            "document_template_assignment_document_type_required"
        );
    }

    #[test]
    fn document_template_clone_creates_new_draft_and_preserves_source_content() {
        let source_draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body:
                "Invoice {{load.number}} for {{customer.name}} total {{pricing.total_rate}}"
                    .to_string(),
            header: "Saber Logistics".to_string(),
            footer: "Thank you".to_string(),
            logo_url: Some("/assets/company-logo.png".to_string()),
            signature_blocks: vec![DocumentTemplateSignatureBlock {
                role: "customer".to_string(),
                label: "Customer Signature".to_string(),
                required: true,
            }],
            legal_sections: vec![],
            page_settings: DocumentTemplatePageSettings {
                page_size: "letter".to_string(),
                orientation: "portrait".to_string(),
                margin_top: 48,
                margin_right: 36,
                margin_bottom: 48,
                margin_left: 36,
            },
            terms: "Payment due in 30 days to {{company.legal_name}}".to_string(),
        };
        let branding = complete_document_template_branding_record();
        let request = DocumentTemplateCloneRequest {
            new_template_name: "Invoice copy".to_string(),
            source_draft: source_draft.clone(),
            branding: Some(branding.clone()),
            reason: Some("Start customer variation".to_string()),
        };

        let response =
            document_template_clone_template("tmpl-invoice", request).expect("clone should work");

        assert_eq!(response.source_template_id, "tmpl-invoice");
        assert_eq!(response.template.id, "tmpl-invoice-clone");
        assert_eq!(response.template.template_name, "Invoice copy");
        assert_eq!(response.template.status, "draft");
        assert_eq!(response.version.version, "v1");
        assert_eq!(response.version.previous_version, None);
        assert_eq!(
            response.version.draft.template_body,
            source_draft.template_body
        );
        assert_eq!(response.version.draft.logo_url, source_draft.logo_url);
        assert_eq!(
            response.version.draft.signature_blocks[0].label,
            "Customer Signature"
        );
        assert_eq!(response.version.draft.page_settings.margin_top, 48);
        assert_eq!(response.version.draft.terms, source_draft.terms);
        assert_eq!(
            response
                .branding
                .as_ref()
                .map(|branding| branding.legal_name.as_str()),
            Some("Saber Logistics LLC")
        );
        assert_eq!(
            response.audit_event.operation,
            "document_template_cloned_to_draft"
        );
    }

    #[test]
    fn document_template_clone_rejects_missing_source_or_name() {
        let request = DocumentTemplateCloneRequest {
            new_template_name: "Invoice copy".to_string(),
            source_draft: DocumentTemplateEditorDraft {
                template_body: "Body".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
            branding: None,
            reason: None,
        };

        assert_eq!(
            document_template_clone_template("", request).unwrap_err(),
            "document_template_clone_source_required"
        );

        let request = DocumentTemplateCloneRequest {
            new_template_name: " ".to_string(),
            source_draft: DocumentTemplateEditorDraft {
                template_body: "Body".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
            branding: None,
            reason: None,
        };
        assert_eq!(
            document_template_clone_template("tmpl-1", request).unwrap_err(),
            "document_template_clone_name_required"
        );
    }

    #[test]
    fn document_template_export_package_includes_metadata_versions_fields_legal_and_assignments() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body:
                "Invoice {{load.number}} for {{customer.name}} total {{pricing.total_rate}} {{company.legal_name}}"
                    .to_string(),
            legal_sections: vec![DocumentTemplateLegalSection {
                section_type: "payment_terms".to_string(),
                label: "Payment Terms".to_string(),
                body: "Payment due in 30 days.".to_string(),
                version: "v2".to_string(),
                approval_status: Some("approved".to_string()),
            }],
            ..DocumentTemplateEditorDraft::default()
        };
        let version = document_template_create_version("tmpl-invoice", None, draft);
        let template = DocumentTemplateLibraryRecord {
            id: "tmpl-invoice".to_string(),
            template_name: "Invoice".to_string(),
            category: "invoice".to_string(),
            document_type: "invoice".to_string(),
            status: "active".to_string(),
            version: "v1".to_string(),
            owner: Some("ops@sabertms.com".to_string()),
            updated_at: "2026-05-31T12:00:00Z".to_string(),
            usage_count: 4,
        };
        let assignment = document_template_default_assignment_record(
            "assign-invoice",
            "tmpl-invoice",
            DocumentTemplateAssignmentCriteria {
                customer_id: Some("cust-acme".to_string()),
                document_type: Some("invoice".to_string()),
                ..DocumentTemplateAssignmentCriteria::default()
            },
        );

        let package = document_template_export_package(
            template,
            vec![version],
            vec![assignment],
            "ops@sabertms.com",
        )
        .expect("export package should validate");

        assert_eq!(package.metadata.template_id, "tmpl-invoice");
        assert_eq!(package.metadata.template_name, "Invoice");
        assert_eq!(package.metadata.template_type, "invoice");
        assert_eq!(
            package.metadata.package_version,
            "document_template_package.v1"
        );
        assert_eq!(package.versions.len(), 1);
        assert!(package.merge_fields.contains(&"load.number".to_string()));
        assert!(package.merge_fields.contains(&"customer.name".to_string()));
        assert_eq!(package.legal_sections.len(), 1);
        assert_eq!(package.legal_sections[0].section_type, "payment_terms");
        assert_eq!(package.assignment_rules.len(), 1);
        assert_eq!(package.assignment_rules[0].assignment_id, "assign-invoice");
    }

    #[test]
    fn document_template_import_package_validates_before_creating_draft() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body:
                "Invoice {{load.number}} for {{customer.name}} total {{pricing.total_rate}} {{company.legal_name}}"
                    .to_string(),
            legal_sections: vec![DocumentTemplateLegalSection {
                section_type: "payment_terms".to_string(),
                label: "Payment Terms".to_string(),
                body: "Payment due in 30 days.".to_string(),
                version: "v2".to_string(),
                approval_status: Some("approved".to_string()),
            }],
            ..DocumentTemplateEditorDraft::default()
        };
        let version = document_template_create_version("tmpl-invoice", None, draft);
        let template = DocumentTemplateLibraryRecord {
            id: "tmpl-invoice".to_string(),
            template_name: "Invoice".to_string(),
            category: "invoice".to_string(),
            document_type: "invoice".to_string(),
            status: "active".to_string(),
            version: "v1".to_string(),
            owner: Some("ops@sabertms.com".to_string()),
            updated_at: "2026-05-31T12:00:00Z".to_string(),
            usage_count: 4,
        };
        let package = document_template_export_package(
            template,
            vec![version],
            Vec::new(),
            "ops@sabertms.com",
        )
        .expect("export package should validate");

        let imported = document_template_import_package(
            package.clone(),
            Some("Imported Invoice"),
            "imports@sabertms.com",
        )
        .expect("import should validate package before draft creation");

        assert_eq!(imported.template.template_name, "Imported Invoice");
        assert_eq!(imported.template.status, "draft");
        assert_eq!(imported.version.version, "v1");
        assert_eq!(imported.imported_versions, 1);
        assert!(!imported.activation_allowed);
        assert!(imported.validation.valid);

        let mut invalid_package = package;
        invalid_package.versions[0].draft.template_body = "Invoice {{load.margin}}".to_string();
        assert_eq!(
            document_template_import_package(invalid_package, None, "imports@sabertms.com")
                .unwrap_err(),
            "document_template_import_validation_failed"
        );
    }

    #[test]
    fn document_template_required_document_mapping_tracks_workflows_using_template() {
        let request = DocumentTemplateRequiredDocumentMappingSaveRequest {
            workflow_id: "wf-billing".to_string(),
            workflow_name: "Billing packet".to_string(),
            template_id: "tmpl-invoice".to_string(),
            load_status: " delivered ".to_string(),
            customer_rule: Some(" customer:acme ".to_string()),
            document_type: " invoice ".to_string(),
            required: true,
            active: true,
            reason: Some("Billing requires invoice after delivery".to_string()),
        };

        let response = document_template_save_required_document_mapping("map-1", request)
            .expect("mapping should validate");

        assert_eq!(response.mapping.mapping_id, "map-1");
        assert_eq!(response.mapping.workflow_id, "wf-billing");
        assert_eq!(response.mapping.template_id, "tmpl-invoice");
        assert_eq!(response.mapping.load_status, "delivered");
        assert_eq!(
            response.mapping.customer_rule.as_deref(),
            Some("customer:acme")
        );
        assert_eq!(response.mapping.document_type, "invoice");
        assert!(response.mapping.required);
        assert_eq!(
            response.audit_event.operation,
            "document_template_required_document_mapping_updated"
        );

        let workflows = document_template_required_document_workflows_for_template(
            "tmpl-invoice",
            &[response.mapping.clone()],
        );
        assert_eq!(workflows.len(), 1);
        assert_eq!(workflows[0].workflow_name, "Billing packet");
    }

    #[test]
    fn document_template_archive_blocks_active_required_document_dependencies() {
        let mappings = vec![
            DocumentTemplateRequiredDocumentMapping {
                mapping_id: "map-1".to_string(),
                workflow_id: "wf-billing".to_string(),
                workflow_name: "Billing packet".to_string(),
                template_id: "tmpl-invoice".to_string(),
                load_status: "delivered".to_string(),
                customer_rule: Some("customer:acme".to_string()),
                document_type: "invoice".to_string(),
                required: true,
                active: true,
            },
            DocumentTemplateRequiredDocumentMapping {
                mapping_id: "map-2".to_string(),
                workflow_id: "wf-archived".to_string(),
                workflow_name: "Inactive workflow".to_string(),
                template_id: "tmpl-invoice".to_string(),
                load_status: "closed".to_string(),
                customer_rule: None,
                document_type: "pod".to_string(),
                required: true,
                active: false,
            },
        ];

        let check = document_template_archive_dependency_check("tmpl-invoice", &mappings);
        assert!(check.blocked);
        assert_eq!(check.blocking_workflows.len(), 1);
        assert_eq!(check.blocking_workflows[0].workflow_id, "wf-billing");
        assert_eq!(
            validate_document_template_archive_dependencies("tmpl-invoice", &mappings),
            Err("document_template_archive_blocked_by_required_document_workflow")
        );
        assert_eq!(
            validate_document_template_archive_dependencies("tmpl-other", &mappings),
            Ok(())
        );
    }

    #[test]
    fn document_template_usage_tracking_records_generated_document_metadata() {
        let request = DocumentTemplateUsageRecordRequest {
            load_id: "00000000-0000-0000-0000-000000000101".to_string(),
            generated_document_id: "00000000-0000-0000-0000-000000000202".to_string(),
            template_version: " v3 ".to_string(),
            document_type: " invoice ".to_string(),
        };

        let response =
            document_template_record_usage("tmpl-invoice", request).expect("usage should record");

        assert_eq!(response.usage.template_id, "tmpl-invoice");
        assert_eq!(response.usage.template_version, "v3");
        assert_eq!(
            response.usage.load_id,
            "00000000-0000-0000-0000-000000000101"
        );
        assert_eq!(
            response.usage.generated_document_id,
            "00000000-0000-0000-0000-000000000202"
        );
        assert_eq!(response.usage.actor, "current_user");
        assert_eq!(response.usage.generated_at, "pending_persisted_timestamp");
        assert_eq!(
            response.audit_event.operation,
            "document_template_usage_recorded"
        );
    }

    #[test]
    fn document_template_usage_history_filters_by_template_for_inspector() {
        let usage = vec![
            DocumentTemplateUsageRecord {
                usage_id: "usage-1".to_string(),
                template_id: "tmpl-invoice".to_string(),
                template_version: "v1".to_string(),
                generated_document_id: "doc-1".to_string(),
                load_id: "load-1".to_string(),
                document_type: "invoice".to_string(),
                actor: "ops@sabertms.com".to_string(),
                generated_at: "2026-05-28T12:00:00Z".to_string(),
            },
            DocumentTemplateUsageRecord {
                usage_id: "usage-2".to_string(),
                template_id: "tmpl-other".to_string(),
                template_version: "v1".to_string(),
                generated_document_id: "doc-2".to_string(),
                load_id: "load-2".to_string(),
                document_type: "bol".to_string(),
                actor: "ops@sabertms.com".to_string(),
                generated_at: "2026-05-28T12:01:00Z".to_string(),
            },
        ];

        let history = document_template_usage_history_for_template("tmpl-invoice", &usage);

        assert_eq!(history.template_id, "tmpl-invoice");
        assert_eq!(history.usage.len(), 1);
        assert_eq!(history.usage[0].usage_id, "usage-1");
    }

    #[test]
    fn document_template_permissions_separate_expected_actions() {
        assert_eq!(
            document_template_permission_catalog()
                .iter()
                .map(|permission| permission.action)
                .collect::<Vec<_>>(),
            vec!["view", "create", "edit", "approve", "publish", "archive", "generate"]
        );
        assert_eq!(
            document_template_permission_for_action("approve"),
            Ok("document_templates.approve")
        );
        assert_eq!(
            document_template_permission_for_action("generate"),
            Ok("document_templates.generate")
        );
        assert_eq!(
            document_template_permission_for_action("delete"),
            Err("invalid_document_template_permission_action")
        );
    }

    #[test]
    fn document_template_permission_gate_accepts_specific_or_legacy_document_permission() {
        let specific = vec!["document_templates.publish".to_string()];
        let legacy = vec!["search.documents".to_string()];
        let missing = vec!["search.loads".to_string()];

        assert_eq!(
            validate_document_template_action_permission(&specific, "publish"),
            Ok("document_templates.publish")
        );
        assert_eq!(
            validate_document_template_action_permission(&legacy, "publish"),
            Ok("document_templates.publish")
        );
        assert_eq!(
            validate_document_template_action_permission(&missing, "publish"),
            Err("document_template_permission_forbidden")
        );
    }

    #[test]
    fn document_template_audit_event_covers_required_mutation_operations() {
        let actor = crate::api::auth::AuthUser {
            id: Uuid::nil(),
            email: "ops@sabertms.com".to_string(),
            display_name: "Ops User".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![],
        };

        let operations = [
            (
                "create",
                "POST /api/document-templates",
                "document_template_created",
            ),
            (
                "edit",
                "PUT /api/document-templates/:template_id/editor",
                "document_template_edited",
            ),
            (
                "approve",
                "POST /api/document-templates/:template_id/approval",
                "document_template_approved",
            ),
            (
                "publish",
                "POST /api/document-templates/:template_id/state",
                "document_template_published",
            ),
            (
                "archive",
                "POST /api/document-templates/:template_id/state",
                "document_template_archived",
            ),
            (
                "generate",
                "POST /api/document-templates/:template_id/generate/pdf",
                "document_template_generated",
            ),
            (
                "download",
                "POST /api/document-templates/:template_id/export/docx",
                "document_template_downloaded",
            ),
            (
                "delete",
                "DELETE /api/document-templates/:template_id",
                "document_template_deleted",
            ),
        ];

        for (action, route, operation) in operations {
            let event = document_template_audit_event(
                &actor,
                action,
                "tmpl-1",
                Some("v7"),
                Some("req-123"),
                serde_json::json!({"note": "safe"}),
            )
            .expect("audit event should build");

            assert_eq!(event.route, route);
            assert_eq!(event.operation, operation);
            assert_eq!(event.result_type.as_deref(), Some("document_template"));
            assert_eq!(event.record_id.as_deref(), Some("tmpl-1"));
            assert_eq!(event.correlation_id.as_deref(), Some("req-123"));
            assert_eq!(event.filters["actor"], "ops@sabertms.com");
            assert_eq!(event.filters["template_id"], "tmpl-1");
            assert_eq!(event.filters["template_version"], "v7");
            assert_eq!(event.filters["timestamp"], "pending_persisted_timestamp");
            assert_eq!(event.filters["details"]["note"], "safe");
        }
    }

    #[test]
    fn document_template_audit_event_redacts_sensitive_details() {
        let actor = crate::api::auth::AuthUser {
            id: Uuid::nil(),
            email: "ops@sabertms.com".to_string(),
            display_name: "Ops User".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![],
        };

        let event = document_template_audit_event(
            &actor,
            "edit",
            "tmpl-1",
            Some("v2"),
            Some("req-123"),
            serde_json::json!({
                "password": "do-not-store",
                "api_token": "do-not-store",
                "nested": {"credential": "do-not-store"},
                "template_body": "Body {{customer.name}}"
            }),
        )
        .expect("audit event should build");

        assert_eq!(event.filters["details"]["password"], "[redacted]");
        assert_eq!(event.filters["details"]["api_token"], "[redacted]");
        assert_eq!(
            event.filters["details"]["nested"]["credential"],
            "[redacted]"
        );
        assert_eq!(
            event.filters["details"]["template_body"],
            "Body {{customer.name}}"
        );
    }
}
