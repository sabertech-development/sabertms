use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, Datelike, Duration, FixedOffset, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use std::{
    collections::HashMap,
    hash::{Hash, Hasher},
};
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
        .route(
            "/merge-fields",
            get(list_document_template_merge_fields)
                .put(save_document_template_merge_field_catalog),
        )
        .route("/permissions", get(list_document_template_permissions))
        .route(
            "/settings",
            get(get_document_template_admin_settings).put(save_document_template_admin_settings),
        )
        .route("/import", post(import_document_template_package_route))
        .route("/bulk", post(bulk_document_template_action))
        .route(
            "/clauses",
            get(list_document_template_clauses_route).post(save_document_template_clause_route),
        )
        .route(
            "/clauses/:clause_id/approval",
            post(approve_document_template_clause_route),
        )
        .route(
            "/duplicate-candidates",
            post(review_document_template_duplicates),
        )
        .route("/data-quality", get(get_document_template_data_quality))
        .route(
            "/data-quality/bulk-review",
            post(review_document_template_data_quality_bulk),
        )
        .route("/failure-matrix", get(get_document_template_failure_matrix))
        .route("/type-gates", get(list_document_template_type_gates))
        .route(
            "/type-gates/:template_type/validate",
            post(validate_document_template_type_gate_route),
        )
        .route(
            "/visual-contract",
            get(get_document_template_visual_contract),
        )
        .route(
            "/accessibility",
            get(get_document_template_accessibility_contract),
        )
        .route(
            "/post-deploy-smoke",
            get(get_document_template_post_deploy_smoke_contract),
        )
        .route(
            "/production-gate",
            post(review_document_template_production_gate),
        )
        .route(
            "/validation-dashboard",
            get(get_document_template_validation_dashboard),
        )
        .route(
            "/assignments",
            get(list_document_template_assignments).put(save_document_template_assignment),
        )
        .route(
            "/assignments/resolve",
            post(resolve_document_template_assignment),
        )
        .route(
            "/attachment-bundles",
            post(generate_document_template_attachment_bundle_route),
        )
        .route(
            "/required-documents",
            get(list_required_document_mappings).put(save_required_document_mapping),
        )
        .route(
            "/:template_id/merge-fields/validate",
            post(validate_document_template_merge_fields_route),
        )
        .route(
            "/:template_id/legal-brand/validate",
            post(validate_document_template_legal_brand_route),
        )
        .route(
            "/:template_id/localization/preview",
            post(preview_document_template_localization_route),
        )
        .route(
            "/:template_id/clauses/insert",
            post(insert_document_template_clause_route),
        )
        .route(
            "/:template_id/conditions/validate",
            post(validate_document_template_condition_governance_route),
        )
        .route(
            "/:template_id/signatures/validate",
            post(validate_document_template_signature_governance_route),
        )
        .route(
            "/:template_id/preview/compare",
            post(compare_document_template_preview_route),
        )
        .route(
            "/:template_id/dependency-map",
            get(get_document_template_dependency_map_route),
        )
        .route(
            "/:template_id/deprecation",
            post(deprecate_document_template_route),
        )
        .route(
            "/:template_id/migration",
            post(migrate_document_template_route),
        )
        .route(
            "/:template_id/render-performance/validate",
            post(validate_document_template_render_performance_route),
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
        .route(
            "/:template_id/impact-review",
            post(review_document_template_impact),
        )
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
            "/:template_id/dependencies",
            get(list_document_template_dependencies),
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
            "/:template_id/analytics",
            get(get_document_template_usage_analytics),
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
        .route(
            "/:template_id",
            get(get_document_template_detail).delete(delete_document_template),
        )
}

#[derive(Debug, Default, Deserialize)]
pub struct DocumentTemplateListQuery {
    pub sort: Option<String>,
    pub q: Option<String>,
    #[serde(rename = "type")]
    pub template_type: Option<String>,
    pub status: Option<String>,
    pub owner: Option<String>,
    pub customer: Option<String>,
    pub carrier: Option<String>,
    pub branch: Option<String>,
    pub usage: Option<String>,
    pub approval_state: Option<String>,
    pub updated: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct DocumentTemplateDetailQuery {
    pub version: Option<String>,
    pub branch: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateListResponse {
    pub templates: Vec<DocumentTemplateLibraryRecord>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentTemplateApiContract {
    pub method: &'static str,
    pub path: &'static str,
    pub action: &'static str,
    pub permission: &'static str,
    pub audit_operation: Option<&'static str>,
    pub stable_errors: &'static [&'static str],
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

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateDisasterRecoveryAuditEvent {
    pub operation: &'static str,
    pub backup_id: String,
    pub template_id: String,
    pub actor: String,
    pub reason: Option<String>,
    pub version_count: usize,
    pub legal_section_count: usize,
    pub assignment_count: usize,
    pub branding_included: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateDisasterRecoveryBackup {
    pub backup_id: String,
    pub package: DocumentTemplatePackage,
    pub branding: Option<DocumentTemplateBrandingRecord>,
    pub audit_event: DocumentTemplateDisasterRecoveryAuditEvent,
}

#[derive(Clone, Debug)]
pub struct DocumentTemplateRestorePolicy {
    pub allow_restore: bool,
    pub target_template_name: Option<String>,
    pub reason: String,
    pub actor: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateDisasterRecoveryRestoreResponse {
    pub backup_id: String,
    pub template: DocumentTemplateLibraryRecord,
    pub version: DocumentTemplateVersionRecord,
    pub legal_sections_restored: usize,
    pub assignment_rules_restored: usize,
    pub branding_restored: bool,
    pub validation: DocumentTemplateImportValidation,
    pub audit_event: DocumentTemplateDisasterRecoveryAuditEvent,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateSeedTemplate {
    pub template_id: String,
    pub template_name: String,
    pub template_type: String,
    pub draft: DocumentTemplateEditorDraft,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateSeedExistingTemplate {
    pub template_id: String,
    pub company_name: String,
    pub template_type: String,
    pub source: String,
    pub edited_by_company: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateSeedAction {
    pub template_id: String,
    pub template_type: String,
    pub action: &'static str,
    pub reason: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateSeedStrategyResponse {
    pub company_name: String,
    pub seed_templates: Vec<DocumentTemplateSeedTemplate>,
    pub validation: DocumentTemplateImportValidation,
    pub generation_enabled: bool,
    pub preserve_company_edits: bool,
    pub actions: Vec<DocumentTemplateSeedAction>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplateAttachmentBundleRequest {
    pub load_id: String,
    pub package_name: String,
    pub requested_by: String,
    pub items: Vec<DocumentTemplateAttachmentBundleItemRequest>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplateAttachmentBundleItemRequest {
    pub package_order: u32,
    pub item_type: String,
    pub template_id: Option<String>,
    pub template_version: Option<String>,
    pub document_id: String,
    pub file_name: String,
    pub document_type: String,
    pub content_type: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateAttachmentBundleItem {
    pub package_order: u32,
    pub item_type: String,
    pub template_id: Option<String>,
    pub template_version: Option<String>,
    pub document_id: String,
    pub file_name: String,
    pub document_type: String,
    pub content_type: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateAttachmentBundleAuditEvent {
    pub operation: &'static str,
    pub package_id: String,
    pub load_id: String,
    pub document_ids: Vec<String>,
    pub template_ids: Vec<String>,
    pub requested_by: String,
    pub correlation_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateAttachmentBundleResponse {
    pub package_id: String,
    pub package_name: String,
    pub load_id: String,
    pub requested_by: String,
    pub item_count: usize,
    pub content_type: &'static str,
    pub disposition: &'static str,
    pub items: Vec<DocumentTemplateAttachmentBundleItem>,
    pub audit_event: DocumentTemplateAttachmentBundleAuditEvent,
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

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateMergeFieldCatalogRecord {
    pub group: String,
    pub value: String,
    pub label: String,
    pub data_type: String,
    pub source: String,
    pub sensitivity: String,
    pub external_visibility: bool,
    pub example_value: String,
    pub version: u32,
    pub active: bool,
    pub retired_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateMergeFieldListResponse {
    pub fields: Vec<DocumentTemplateMergeFieldCatalogRecord>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplateMergeFieldCatalogMutationRequest {
    pub action: String,
    pub field: DocumentTemplateMergeFieldCatalogRecord,
    #[serde(default)]
    pub current_catalog: Vec<DocumentTemplateMergeFieldCatalogRecord>,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateMergeFieldCatalogAuditEvent {
    pub operation: &'static str,
    pub field_value: String,
    pub actor: String,
    pub version: u32,
    pub reason: Option<String>,
    pub route: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateMergeFieldCatalogMutationResponse {
    pub field: DocumentTemplateMergeFieldCatalogRecord,
    pub catalog: Vec<DocumentTemplateMergeFieldCatalogRecord>,
    pub audit_event: DocumentTemplateMergeFieldCatalogAuditEvent,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct DocumentTemplateEditorDraft {
    pub template_type: Option<String>,
    pub template_body: String,
    pub expires_at: Option<String>,
    pub header: String,
    pub footer: String,
    pub logo_url: Option<String>,
    pub signature_blocks: Vec<DocumentTemplateSignatureBlock>,
    pub legal_sections: Vec<DocumentTemplateLegalSection>,
    #[serde(default)]
    pub customer_terms: Vec<DocumentTemplateCustomerTerm>,
    #[serde(default)]
    pub carrier_terms: Vec<DocumentTemplateCarrierTerm>,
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
    pub expires_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateCustomerTerm {
    pub customer_id: String,
    pub customer_name: String,
    pub term_type: String,
    pub label: String,
    pub body: String,
    pub version: String,
    pub approval_status: Option<String>,
    pub active: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateCarrierTerm {
    pub carrier_id: String,
    pub carrier_name: String,
    pub term_type: String,
    pub label: String,
    pub body: String,
    pub version: String,
    pub approval_status: Option<String>,
    pub active: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct DocumentTemplateSignatureBlock {
    pub role: String,
    pub label: String,
    pub required: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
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
    pub generation_context: Option<String>,
    pub sample_data: Option<bool>,
    pub recipient_mode: Option<String>,
    pub recipient_controls: Option<DocumentTemplateRecipientControls>,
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
    pub sample_preview: bool,
    pub sample_notice: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplatePdfGenerationRequest {
    pub load_id: String,
    pub template_type: String,
    pub template_status: Option<String>,
    pub allow_inactive_generation: Option<bool>,
    pub allow_expired_generation: Option<bool>,
    pub generation_context: Option<String>,
    pub internal_only: Option<bool>,
    pub sample_data: Option<bool>,
    pub recipient_mode: Option<String>,
    pub recipient_controls: Option<DocumentTemplateRecipientControls>,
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
    pub watermarks: Vec<DocumentTemplateAppliedWatermark>,
    pub storage_policy: DocumentTemplateOutputStoragePolicy,
    pub immutable_snapshot: DocumentTemplateImmutableGeneratedSnapshot,
    pub regeneration_policy: DocumentTemplateRegenerationPolicy,
    pub external_send_policy: DocumentTemplateExternalSendPolicy,
    pub email_body_policy: DocumentTemplateEmailBodyPolicy,
    pub output_validation: DocumentTemplateOutputValidationResult,
    pub performance_limits: DocumentTemplatePerformanceAssessment,
    pub quality_check: DocumentTemplateQualityCheckResult,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateOutputStorageLink {
    pub record_type: String,
    pub record_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateOutputStoragePolicy {
    pub storage_scope: &'static str,
    pub storage_state: &'static str,
    pub content_type: &'static str,
    pub retention_policy: &'static str,
    pub purge_policy: &'static str,
    pub legal_hold_state: &'static str,
    pub purge_blocked: bool,
    pub linked_records: Vec<DocumentTemplateOutputStorageLink>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateImmutableGeneratedSnapshot {
    pub immutable: bool,
    pub template_id: String,
    pub template_version: String,
    pub data_snapshot_hash: String,
    pub generated_file_hash: String,
    pub actor: String,
    pub generated_at: String,
    pub edit_policy: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateRegenerationPolicy {
    pub allowed_actions: Vec<String>,
    pub reason_required_actions: Vec<String>,
    pub audit_required: bool,
    pub preserve_original_document: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentTemplateRegenerationDecisionRequest {
    pub generated_document_id: String,
    pub current_status: String,
    pub action: String,
    pub reason: Option<String>,
    pub actor: String,
    pub immutable_snapshot: DocumentTemplateImmutableGeneratedSnapshot,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateRegenerationDecision {
    pub generated_document_id: String,
    pub action: String,
    pub allowed: bool,
    pub reason_required: bool,
    pub reason: Option<String>,
    pub actor: String,
    pub next_status: &'static str,
    pub audit_required: bool,
    pub audit_operation: &'static str,
    pub preserve_original_document: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateExternalSendPolicy {
    pub allowed_recipients: Vec<String>,
    pub delivery_states: Vec<String>,
    pub message_id_required: bool,
    pub audit_required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DocumentTemplateExternalSendRequest {
    generated_document_id: String,
    recipient_mode: DocumentTemplateRecipientMode,
    recipient: String,
    actor: String,
    message_id: Option<String>,
    sample_data: bool,
    recipient_controls: DocumentTemplateRecipientControls,
    watermarks: Vec<DocumentTemplateAppliedWatermark>,
    immutable_snapshot: DocumentTemplateImmutableGeneratedSnapshot,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateExternalSendRecord {
    pub generated_document_id: String,
    pub recipient_type: String,
    pub recipient: String,
    pub delivery_state: &'static str,
    pub sent_at: String,
    pub actor: String,
    pub message_id: String,
    pub audit_required: bool,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateEmailBodyPolicy {
    pub separate_template_required: bool,
    pub approval_required: bool,
    pub document_body_reuse_blocked: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateEmailBodyTemplate {
    pub template_id: String,
    pub recipient_type: String,
    pub document_type: String,
    pub subject: String,
    pub body: String,
    pub approval_status: String,
    pub approved_by: Option<String>,
    pub approved_at: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateEmailBodyTemplateSelection {
    pub template_id: String,
    pub recipient_type: String,
    pub document_type: String,
    pub subject: String,
    pub approved: bool,
    pub approval_status: String,
    pub approved_by: Option<String>,
    pub approved_at: Option<String>,
    pub document_body_reuse_blocked: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateSecurityReview {
    pub reviewer: String,
    pub reviewed_at: String,
    pub findings: Vec<String>,
    pub approval_state: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateSecurityReviewRequirement {
    pub required: bool,
    pub categories: Vec<String>,
    pub reviewer: Option<String>,
    pub reviewed_at: Option<String>,
    pub findings: Vec<String>,
    pub approval_state: Option<String>,
    pub blocks_publish: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateAppliedWatermark {
    pub code: String,
    pub label: String,
    pub blocks_external_send: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateGeneratedSignatureBlockMetadata {
    pub role: String,
    pub label: String,
    pub required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateESignatureSignerRole {
    pub role: String,
    pub label: String,
    pub routing_order: usize,
    pub required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateESignatureField {
    pub field_id: String,
    pub role: String,
    pub label: String,
    pub routing_order: usize,
    pub required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateESignatureReadiness {
    pub template_id: String,
    pub integration_ready: bool,
    pub provider_send_allowed: bool,
    pub signer_roles: Vec<DocumentTemplateESignatureSignerRole>,
    pub signature_fields: Vec<DocumentTemplateESignatureField>,
    pub routing_order: Vec<String>,
    pub required_documents: Vec<String>,
    pub issues: Vec<&'static str>,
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

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateRenderFailureFallback {
    pub output_format: String,
    pub template_id: String,
    pub load_id: String,
    pub operator_state: &'static str,
    pub operator_message: String,
    pub failure_reason: String,
    pub correlation_id: Option<String>,
    pub retry_available: bool,
    pub retry_count: u32,
    pub metadata_recorded: bool,
    pub generated_document_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DocumentTemplatePerformanceLimits {
    pub max_complexity_score: usize,
    pub max_repeat_depth: usize,
    pub max_output_file_size_bytes: usize,
    pub max_generation_time_ms: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplatePerformanceLimitIssue {
    pub code: &'static str,
    pub message: String,
    pub field: Option<&'static str>,
    pub blocks_generation: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplatePerformanceAssessment {
    pub complexity_score: usize,
    pub repeat_depth: usize,
    pub estimated_output_file_size_bytes: usize,
    pub estimated_generation_time_ms: usize,
    pub limits: DocumentTemplatePerformanceLimits,
    pub generation_blocked: bool,
    pub issues: Vec<DocumentTemplatePerformanceLimitIssue>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DocumentTemplateGenerationQueueRequest {
    pub template_id: String,
    pub template_version: String,
    pub load_ids: Vec<String>,
    pub output_format: String,
    pub requested_by: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateGenerationQueueStatusCounts {
    pub queued: usize,
    pub running: usize,
    pub retrying: usize,
    pub failed: usize,
    pub complete: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateGenerationQueueJob {
    pub job_id: String,
    pub template_id: String,
    pub template_version: String,
    pub load_id: String,
    pub output_format: String,
    pub status: String,
    pub failure_reason: Option<String>,
    pub retry_count: u32,
    pub generated_document_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateGenerationQueueResponse {
    pub queue_id: String,
    pub queue_state: String,
    pub requested_by: String,
    pub status_counts: DocumentTemplateGenerationQueueStatusCounts,
    pub jobs: Vec<DocumentTemplateGenerationQueueJob>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateDocxExportRequest {
    pub load_id: String,
    pub template_type: String,
    pub template_status: Option<String>,
    pub allow_inactive_generation: Option<bool>,
    pub allow_expired_generation: Option<bool>,
    pub generation_context: Option<String>,
    pub internal_only: Option<bool>,
    pub sample_data: Option<bool>,
    pub recipient_mode: Option<String>,
    pub recipient_controls: Option<DocumentTemplateRecipientControls>,
    pub draft: DocumentTemplateEditorDraft,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateRecipientControls {
    pub customer: bool,
    pub carrier: bool,
    pub driver: bool,
    pub internal_users: bool,
    pub accounting: bool,
    pub compliance: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateRecipientControlSummary {
    pub allowed_recipients: Vec<String>,
    pub external_recipients_allowed: bool,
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
    pub watermarks: Vec<DocumentTemplateAppliedWatermark>,
    pub storage_policy: DocumentTemplateOutputStoragePolicy,
    pub immutable_snapshot: DocumentTemplateImmutableGeneratedSnapshot,
    pub regeneration_policy: DocumentTemplateRegenerationPolicy,
    pub external_send_policy: DocumentTemplateExternalSendPolicy,
    pub email_body_policy: DocumentTemplateEmailBodyPolicy,
    pub output_validation: DocumentTemplateOutputValidationResult,
    pub performance_limits: DocumentTemplatePerformanceAssessment,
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
pub struct DocumentTemplateQualityCheckRequest {
    pub template_type: String,
    pub page_settings: DocumentTemplatePageSettings,
    pub rendered_body: String,
    pub rendered_header: String,
    pub rendered_footer: String,
    pub rendered_terms: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateQualityCheckResult {
    pub passed: bool,
    pub readable_font_size: bool,
    pub margins_valid: bool,
    pub contrast_valid: bool,
    pub page_header_valid: bool,
    pub print_layout_valid: bool,
    pub pdf_print_clean: bool,
    pub document_type_qa_valid: bool,
    pub issues: Vec<DocumentTemplateQualityIssue>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateQualityIssue {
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
    pub last_reviewed_at: Option<String>,
    pub next_review_due_at: Option<String>,
    pub review_cycle_days: Option<u16>,
    pub branding: Option<DocumentTemplateBrandingRecord>,
    pub recipient_controls: Option<DocumentTemplateRecipientControls>,
    pub draft: Option<DocumentTemplateEditorDraft>,
    pub security_review: Option<DocumentTemplateSecurityReview>,
    pub required_document_mappings: Option<Vec<DocumentTemplateRequiredDocumentMapping>>,
    pub reason: Option<String>,
    pub replacement_template_id: Option<String>,
    pub approved_deprecation_exception: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateStateAuditEvent {
    pub operation: &'static str,
    pub template_id: String,
    pub from_status: String,
    pub to_status: String,
    pub reason: Option<String>,
    pub deprecation_decision: Option<String>,
    pub actor: &'static str,
    pub correlation_id: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateStateChangeResponse {
    pub template_id: String,
    pub previous_status: String,
    pub status: String,
    pub generation_allowed: bool,
    pub scheduled_review: Option<DocumentTemplateScheduledReviewState>,
    pub recipient_controls: Option<DocumentTemplateRecipientControlSummary>,
    pub deprecation: Option<DocumentTemplateDeprecationPlan>,
    pub audit_event: DocumentTemplateStateAuditEvent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateScheduledReviewState {
    pub review_required: bool,
    pub last_reviewed_at: Option<String>,
    pub next_review_due_at: Option<String>,
    pub review_cycle_days: Option<u16>,
    pub overdue: bool,
    pub blocks_publish: bool,
    pub message: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplateBulkTemplateInput {
    pub template_id: String,
    pub template_name: String,
    pub status: String,
    pub template_type: String,
    pub owner: Option<String>,
    pub approval_status: Option<String>,
    pub usage_count: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplateBulkActionRequest {
    pub action: String,
    pub templates: Vec<DocumentTemplateBulkTemplateInput>,
    pub owner: Option<String>,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateBulkActionResult {
    pub template_id: String,
    pub template_name: String,
    pub status: &'static str,
    pub operation: &'static str,
    pub error: Option<&'static str>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateBulkActionSummary {
    pub total: usize,
    pub succeeded: usize,
    pub failed: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateBulkActionResponse {
    pub action: String,
    pub summary: DocumentTemplateBulkActionSummary,
    pub results: Vec<DocumentTemplateBulkActionResult>,
}

#[derive(Clone, Debug)]
pub struct DocumentTemplateValidationDashboardTemplateInput {
    pub template_id: String,
    pub template_name: String,
    pub status: String,
    pub template_type: String,
    pub approval_status: Option<String>,
    pub approval_requested_at: Option<String>,
    pub assigned_approver: Option<String>,
    pub approval_task_owner: Option<String>,
    pub approval_sla_minutes: Option<u64>,
    pub approval_sla: Option<DocumentTemplateApprovalSlaState>,
    pub scheduled_review: Option<DocumentTemplateScheduledReviewState>,
    pub expired: bool,
    pub assignment_valid: bool,
    pub dependency_blocked: bool,
    pub output_validation: DocumentTemplateOutputValidationResult,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateValidationDashboardIssue {
    pub kind: &'static str,
    pub message: String,
    pub route: String,
    pub blocks_publish: bool,
    pub blocks_generation: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateValidationDashboardCard {
    pub template_id: String,
    pub template_name: String,
    pub status: String,
    pub health_status: DocumentTemplateHealthStatus,
    pub approval_sla: Option<DocumentTemplateApprovalSlaState>,
    pub publish_blocked: bool,
    pub generation_blocked: bool,
    pub issues: Vec<DocumentTemplateValidationDashboardIssue>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DocumentTemplateValidationDashboardSummary {
    pub total_templates: usize,
    pub blocked_templates: usize,
    pub publish_blocked: usize,
    pub generation_blocked: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateValidationDashboardResponse {
    pub summary: DocumentTemplateValidationDashboardSummary,
    pub templates: Vec<DocumentTemplateValidationDashboardCard>,
}

#[derive(Clone, Copy, Debug)]
pub struct DocumentTemplateHealthInput<'a> {
    pub status: &'a str,
    pub approval_required: bool,
    pub approval_status: Option<&'a str>,
    pub assignment_valid: bool,
    pub dependency_blocked: bool,
    pub output_valid: bool,
    pub expired: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateHealthStatus {
    pub code: &'static str,
    pub label: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateApprovalSlaState {
    pub approval_age_minutes: Option<u64>,
    pub assigned_approver: Option<String>,
    pub sla_minutes: Option<u64>,
    pub sla_breached: bool,
    pub alert_required: bool,
    pub task_owner: Option<String>,
    pub message: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateDeprecationPlan {
    pub template_id: String,
    pub warning_required: bool,
    pub active_workflow_count: usize,
    pub active_workflow_ids: Vec<String>,
    pub replacement_template_id: Option<String>,
    pub approved_exception: Option<String>,
    pub decision: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct DocumentTemplateApprovalRequest {
    pub template_type: String,
    pub action: Option<String>,
    pub note: Option<String>,
    pub change_request_id: Option<String>,
    pub author_response: Option<String>,
    pub resolution_note: Option<String>,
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateApprovalDiscussionEntry {
    pub entry_id: String,
    pub action: &'static str,
    pub actor_role: &'static str,
    pub author: &'static str,
    pub message: String,
    pub resolution_state: &'static str,
    pub created_at: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateApprovalChangeRequest {
    pub request_id: String,
    pub template_id: String,
    pub template_type: String,
    pub state: &'static str,
    pub requested_by: &'static str,
    pub requested_at: &'static str,
    pub author_response: Option<String>,
    pub resolved_by: Option<&'static str>,
    pub resolved_at: Option<&'static str>,
    pub discussion: Vec<DocumentTemplateApprovalDiscussionEntry>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateApprovalResponse {
    pub template_id: String,
    pub approval: DocumentTemplateApprovalRecord,
    pub change_request: Option<DocumentTemplateApprovalChangeRequest>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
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

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateAdminSettings {
    pub branding_defaults: Option<DocumentTemplateBrandingRecord>,
    pub page_settings: DocumentTemplatePageSettings,
    pub allowed_file_types: Vec<String>,
    pub retention_policy: String,
    pub watermark_defaults: Vec<String>,
    pub approval_required_template_types: Vec<String>,
    pub generation_limits: DocumentTemplatePerformanceLimits,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateAdminSettingsSaveRequest {
    pub settings: DocumentTemplateAdminSettings,
    pub actor: String,
    pub correlation_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateAdminSettingsAuditEvent {
    pub operation: &'static str,
    pub actor: String,
    pub changed_fields: Vec<String>,
    pub correlation_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateAdminSettingsResponse {
    pub settings: DocumentTemplateAdminSettings,
    pub audit_event: DocumentTemplateAdminSettingsAuditEvent,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateAssignmentCriteria {
    pub customer_id: Option<String>,
    pub carrier_id: Option<String>,
    pub load_type: Option<String>,
    pub mode: Option<String>,
    pub equipment: Option<String>,
    pub branch: Option<String>,
    pub service_type: Option<String>,
    pub commodity: Option<String>,
    pub lane: Option<String>,
    pub compliance_profile: Option<String>,
    pub effective_date: Option<String>,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentTemplateAssignmentTarget {
    pub template_id: String,
    pub template_name: String,
    pub status: String,
    pub approval_status: Option<String>,
    pub expires_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateBrokenAssignmentIssue {
    pub assignment_id: String,
    pub template_id: String,
    pub template_name: Option<String>,
    pub reason_code: &'static str,
    pub message: String,
    pub route: String,
    pub blocks_generation: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateBrokenAssignmentSummary {
    pub total_assignments: usize,
    pub broken_assignments: usize,
    pub generation_blocking_assignments: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateBrokenAssignmentReport {
    pub summary: DocumentTemplateBrokenAssignmentSummary,
    pub assignments: Vec<DocumentTemplateBrokenAssignmentIssue>,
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
    pub dependencies: Option<Vec<DocumentTemplateDependencyRecord>>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateArchiveDependencyCheckResponse {
    pub template_id: String,
    pub blocked: bool,
    pub blocking_workflows: Vec<DocumentTemplateRequiredDocumentMapping>,
    pub blocking_dependencies: Vec<DocumentTemplateDependencyRecord>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateDependencyRecord {
    pub dependency_id: String,
    pub template_id: String,
    pub component_type: String,
    pub component_id: String,
    pub label: String,
    pub source: String,
    pub active: bool,
    pub blocking: bool,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateDependencyInspectorResponse {
    pub template_id: String,
    pub dependencies: Vec<DocumentTemplateDependencyRecord>,
    pub blocking_component_ids: Vec<String>,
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

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateImpactReviewRequest {
    pub action: String,
    pub reason: Option<String>,
    pub confirmed: Option<bool>,
    #[serde(default)]
    pub generated_documents: Vec<String>,
    #[serde(default)]
    pub active_generation_flows: Vec<String>,
    #[serde(default)]
    pub customers: Vec<String>,
    #[serde(default)]
    pub carriers: Vec<String>,
    #[serde(default)]
    pub document_packets: Vec<String>,
    #[serde(default)]
    pub scheduled_jobs: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateImpactReviewResponse {
    pub template_id: String,
    pub action: String,
    pub required_permission: &'static str,
    pub confirmation_required: bool,
    pub reason_required: bool,
    pub confirmed: bool,
    pub allowed: bool,
    pub blockers: Vec<&'static str>,
    pub generated_documents: Vec<String>,
    pub active_generation_flows: Vec<String>,
    pub customers: Vec<String>,
    pub carriers: Vec<String>,
    pub document_packets: Vec<String>,
    pub scheduled_jobs: Vec<String>,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DocumentTemplateUsageAnalyticsQuery {
    pub period: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateUsageAnalyticsResponse {
    pub template_id: String,
    pub period: String,
    pub generated_document_count: usize,
    pub usage_events: usize,
    pub failed_generations: usize,
    pub render_errors: usize,
    pub output_validation_failures: usize,
    pub stale_template_count: usize,
    pub override_frequency: usize,
    pub average_approval_cycle_minutes: Option<u64>,
    pub most_used_templates: Vec<String>,
    pub redacted_for_permissions: bool,
    pub empty: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplateDuplicateDecisionRequest {
    pub action: String,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplateDuplicateReviewRequest {
    #[serde(default)]
    pub templates: Vec<DocumentTemplateLibraryRecord>,
    #[serde(default)]
    pub assignments: Vec<DocumentTemplateAssignmentRecord>,
    #[serde(default)]
    pub merge_fields: Vec<DocumentTemplateMergeFieldCatalogRecord>,
    pub decision: Option<DocumentTemplateDuplicateDecisionRequest>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateDuplicateIssue {
    pub issue_type: &'static str,
    pub record_ids: Vec<String>,
    pub message: String,
    pub blocking: bool,
    pub route: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateDuplicateReviewResponse {
    pub total_templates: usize,
    pub issues: Vec<DocumentTemplateDuplicateIssue>,
    pub allowed_decisions: Vec<&'static str>,
    pub decision_recorded: Option<&'static str>,
    pub audit_operation: &'static str,
    pub release_blocked: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplateLegalBrandComplianceRequest {
    pub template_type: String,
    pub draft: DocumentTemplateEditorDraft,
    pub branding: Option<DocumentTemplateBrandingRecord>,
    pub customer_legal_language: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateLegalBrandIssue {
    pub code: &'static str,
    pub message: String,
    pub blocks_publish: bool,
    pub fix_guidance: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateLegalBrandComplianceResponse {
    pub template_id: String,
    pub valid: bool,
    pub publish_blocked: bool,
    pub issues: Vec<DocumentTemplateLegalBrandIssue>,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplateLocalizationPreviewRequest {
    pub locale: Option<String>,
    pub timezone: Option<String>,
    pub currency: Option<String>,
    pub unit_system: Option<String>,
    pub appointment_start_utc: Option<String>,
    pub appointment_end_utc: Option<String>,
    pub amount_cents: Option<i64>,
    pub distance_miles: Option<f64>,
    pub address: Option<String>,
    pub phone: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DocumentTemplateLocalizationPreviewResponse {
    pub template_id: String,
    pub locale: String,
    pub timezone: String,
    pub currency: String,
    pub unit_system: String,
    pub formatted_date: Option<String>,
    pub formatted_time_window: Option<String>,
    pub formatted_currency: Option<String>,
    pub formatted_distance: Option<String>,
    pub formatted_address: Option<String>,
    pub formatted_phone: Option<String>,
    pub blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateReleasePolicyItem {
    pub key: &'static str,
    pub route: &'static str,
    pub required_permission: &'static str,
    pub required_states: Vec<&'static str>,
    pub blocked_conditions: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateRouteFailureMatrixResponse {
    pub routes: Vec<DocumentTemplateReleasePolicyItem>,
    pub covered_states: Vec<&'static str>,
    pub retry_behavior: &'static str,
    pub permission_denial: &'static str,
    pub no_blank_screen: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateVisualContractResponse {
    pub surfaces: Vec<DocumentTemplateReleasePolicyItem>,
    pub required_viewports: Vec<&'static str>,
    pub forbidden_ui_states: Vec<&'static str>,
    pub no_raw_api_labels: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateAccessibilityContractResponse {
    pub workflows: Vec<DocumentTemplateReleasePolicyItem>,
    pub required_checks: Vec<&'static str>,
    pub screen_reader_validation: &'static str,
    pub no_inaccessible_actions: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplatePostDeploySmokeResponse {
    pub routes: Vec<&'static str>,
    pub required_evidence: Vec<&'static str>,
    pub blocker_checks: Vec<&'static str>,
    pub stale_evidence_error: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DocumentTemplateProductionGateRequest {
    #[serde(default)]
    pub evidence: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateProductionGateResponse {
    pub required_evidence: Vec<&'static str>,
    pub provided_evidence: Vec<String>,
    pub missing_evidence: Vec<&'static str>,
    pub release_blocked: bool,
    pub blocker_reason: Option<&'static str>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateClauseLibraryRecord {
    pub clause_id: String,
    pub clause_type: String,
    pub label: String,
    pub body: String,
    pub owner: String,
    pub approval_state: String,
    pub version: String,
    pub scope: String,
    #[serde(default)]
    pub restricted: bool,
    #[serde(default)]
    pub compatible_template_types: Vec<String>,
    pub expires_at: Option<String>,
    #[serde(default)]
    pub audit_history: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DocumentTemplateClauseLibraryRequest {
    #[serde(default)]
    pub clauses: Vec<DocumentTemplateClauseLibraryRecord>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplateClauseMutationRequest {
    pub clause: DocumentTemplateClauseLibraryRecord,
    pub reason: Option<String>,
    pub now: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplateClauseApprovalRequest {
    pub clause: DocumentTemplateClauseLibraryRecord,
    pub action: String,
    pub reason: Option<String>,
    pub now: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplateClauseInsertionRequest {
    pub clause: DocumentTemplateClauseLibraryRecord,
    pub template_type: String,
    pub draft: DocumentTemplateEditorDraft,
    pub reason: Option<String>,
    pub now: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateBatch11Issue {
    pub code: &'static str,
    pub message: String,
    pub route: &'static str,
    pub blocks_publish: bool,
    pub blocks_generation: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateClauseLibraryResponse {
    pub clauses: Vec<DocumentTemplateClauseLibraryRecord>,
    pub blocked_clause_ids: Vec<String>,
    pub issues: Vec<DocumentTemplateBatch11Issue>,
    pub allowed_actions: Vec<&'static str>,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateClauseMutationResponse {
    pub clause: DocumentTemplateClauseLibraryRecord,
    pub operation: &'static str,
    pub versioned: bool,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentTemplateClauseInsertionResponse {
    pub template_id: String,
    pub inserted: bool,
    pub draft: DocumentTemplateEditorDraft,
    pub issues: Vec<DocumentTemplateBatch11Issue>,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DocumentTemplateConditionGovernanceRequest {
    pub template_type: String,
    pub draft: DocumentTemplateEditorDraft,
    #[serde(default)]
    pub sample_data_keys: Vec<String>,
    #[serde(default)]
    pub selected_record_ids: Vec<String>,
    pub fallback_behavior: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateConditionGovernanceResponse {
    pub template_id: String,
    pub valid: bool,
    pub publish_blocked: bool,
    pub tested_conditions: Vec<String>,
    pub tested_records: Vec<String>,
    pub render_output: String,
    pub issues: Vec<DocumentTemplateBatch11Issue>,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DocumentTemplateSignatureGovernanceRequest {
    pub template_type: String,
    pub draft: DocumentTemplateEditorDraft,
    #[serde(default)]
    pub required_document_mappings: Vec<DocumentTemplateRequiredDocumentMapping>,
    pub signature_date_rule: Option<String>,
    #[serde(default)]
    pub signer_labels: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateSignatureGovernanceResponse {
    pub template_id: String,
    pub readiness: DocumentTemplateESignatureReadiness,
    pub required_roles: Vec<&'static str>,
    pub optional_roles: Vec<&'static str>,
    pub missing_required_roles: Vec<&'static str>,
    pub signature_date_rule: String,
    pub publish_blocked: bool,
    pub issues: Vec<DocumentTemplateBatch11Issue>,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplatePreviewCompareVersionInput {
    pub template_id: String,
    pub version: String,
    pub previous_version: Option<String>,
    pub change_summary: String,
    pub draft: DocumentTemplateEditorDraft,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplatePreviewCompareRequest {
    pub from_version: DocumentTemplatePreviewCompareVersionInput,
    pub to_version: DocumentTemplatePreviewCompareVersionInput,
    pub from_branding: Option<DocumentTemplateBrandingRecord>,
    pub to_branding: Option<DocumentTemplateBrandingRecord>,
    #[serde(default)]
    pub from_assignments: Vec<DocumentTemplateAssignmentRecord>,
    #[serde(default)]
    pub to_assignments: Vec<DocumentTemplateAssignmentRecord>,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplatePreviewCompareResponse {
    pub template_id: String,
    pub comparison: DocumentTemplateVersionComparison,
    pub changed_clauses: Vec<String>,
    pub changed_variables: Vec<String>,
    pub redaction_changed: bool,
    pub page_count_changed: bool,
    pub signatures_changed: bool,
    pub terms_changed: bool,
    pub layout_changed: bool,
    pub generated_document_risk: Vec<&'static str>,
    pub approval_blocked: bool,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DocumentTemplateDependencyMapRequest {
    #[serde(default)]
    pub dependencies: Vec<DocumentTemplateDependencyRecord>,
    #[serde(default)]
    pub generated_documents: Vec<String>,
    #[serde(default)]
    pub scheduled_jobs: Vec<String>,
    #[serde(default)]
    pub permission_redacted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateDependencyMapResponse {
    pub template_id: String,
    pub packets: Vec<String>,
    pub customers: Vec<String>,
    pub carriers: Vec<String>,
    pub lanes: Vec<String>,
    pub document_types: Vec<String>,
    pub workflows: Vec<String>,
    pub generated_documents: Vec<String>,
    pub scheduled_jobs: Vec<String>,
    pub selection_rules: Vec<String>,
    pub rollback_review_required: bool,
    pub disable_review_required: bool,
    pub deprecation_review_required: bool,
    pub migration_review_required: bool,
    pub permission_redacted: bool,
    pub route_documented: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DocumentTemplateDeprecationWorkflowRequest {
    #[serde(default)]
    pub mappings: Vec<DocumentTemplateRequiredDocumentMapping>,
    pub replacement_template_id: Option<String>,
    pub effective_date: String,
    pub reason: String,
    pub owner: String,
    #[serde(default)]
    pub affected_workflows: Vec<String>,
    #[serde(default)]
    pub generated_documents: Vec<String>,
    pub migration_state: Option<String>,
    pub approved_exception: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateDeprecationWorkflowResponse {
    pub template_id: String,
    pub deprecation: Option<DocumentTemplateDeprecationPlan>,
    pub effective_date: String,
    pub owner: String,
    pub affected_workflows: Vec<String>,
    pub generated_documents_preserved: bool,
    pub active_workflows_preserved: bool,
    pub packet_generation_preserved: bool,
    pub audit_lineage_preserved: bool,
    pub migration_state: String,
    pub issues: Vec<DocumentTemplateBatch11Issue>,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DocumentTemplateMigrationRequest {
    pub from_template_id: String,
    pub to_template_id: String,
    #[serde(default)]
    pub workflows: Vec<String>,
    #[serde(default)]
    pub selection_rules: Vec<String>,
    #[serde(default)]
    pub customer_scopes: Vec<String>,
    #[serde(default)]
    pub carrier_scopes: Vec<String>,
    #[serde(default)]
    pub packet_rules: Vec<String>,
    pub preview_confirmed: Option<bool>,
    pub rollback_plan: Option<String>,
    pub approved_by: Option<String>,
    #[serde(default)]
    pub audit_history: Vec<String>,
    #[serde(default)]
    pub simulate_partial_failure: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateMigrationResponse {
    pub from_template_id: String,
    pub to_template_id: String,
    pub migration_allowed: bool,
    pub moved_workflows: Vec<String>,
    pub moved_selection_rules: Vec<String>,
    pub moved_customer_scopes: Vec<String>,
    pub moved_carrier_scopes: Vec<String>,
    pub moved_packet_rules: Vec<String>,
    pub rollback_plan: Option<String>,
    pub partial_failure: bool,
    pub generated_document_lineage_preserved: bool,
    pub blockers: Vec<&'static str>,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DocumentTemplateRenderPerformanceGuardRequest {
    pub draft: DocumentTemplateEditorDraft,
    #[serde(default)]
    pub rendered_parts: Vec<String>,
    pub limits: Option<DocumentTemplatePerformanceLimits>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateRenderPerformanceGuardResponse {
    pub template_id: String,
    pub assessment: DocumentTemplatePerformanceAssessment,
    pub render_timeout_enforced: bool,
    pub payload_limit_enforced: bool,
    pub page_limit_enforced: bool,
    pub asset_limit_enforced: bool,
    pub safe_failure_state: &'static str,
    pub no_blank_screen: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DocumentTemplateDataQualityBulkReviewRequest {
    #[serde(default)]
    pub issue_codes: Vec<String>,
    pub action: String,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateDataQualityIssue {
    pub code: &'static str,
    pub label: &'static str,
    pub remediation_action: &'static str,
    pub route: &'static str,
    pub blocks_publish: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateDataQualityDashboardResponse {
    pub issues: Vec<DocumentTemplateDataQualityIssue>,
    pub safe_remediation_actions: Vec<&'static str>,
    pub bulk_review_route: &'static str,
    pub false_positive_suppression_allowed: bool,
    pub tenant_isolation: &'static str,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateDataQualityBulkReviewResponse {
    pub action: String,
    pub reviewed_issue_codes: Vec<String>,
    pub allowed: bool,
    pub blocker: Option<&'static str>,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateTypeGateRecord {
    pub template_type: &'static str,
    pub route: &'static str,
    pub required_evidence: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateTypeGateListResponse {
    pub gates: Vec<DocumentTemplateTypeGateRecord>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DocumentTemplateTypeGateValidationRequest {
    #[serde(default)]
    pub evidence: Vec<String>,
    #[serde(default)]
    pub route_documentation: Vec<String>,
    pub permission_checked: Option<bool>,
    pub stale_evidence: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateTypeGateValidationResponse {
    pub template_type: String,
    pub required_evidence: Vec<&'static str>,
    pub missing_evidence: Vec<&'static str>,
    pub route_documentation_missing: bool,
    pub stale_evidence: bool,
    pub permission_checked: bool,
    pub release_blocked: bool,
    pub blocker_reason: Option<&'static str>,
    pub audit_operation: &'static str,
}

#[derive(Clone, Debug)]
pub struct DocumentTemplateObservabilityEventInput {
    pub template_id: String,
    pub template_version: String,
    pub operation: String,
    pub result: String,
    pub failure_reason: Option<String>,
    pub render_time_ms: Option<u64>,
    pub approval_delay_minutes: Option<u64>,
    pub usage_count: u32,
    pub output_validation_failed: bool,
    pub actor: String,
    pub route: String,
    pub correlation_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateObservabilityEvent {
    pub source: &'static str,
    pub scope: &'static str,
    pub template_id: String,
    pub template_version: String,
    pub operation: String,
    pub result: String,
    pub failure_reason: Option<String>,
    pub render_time_ms: Option<u64>,
    pub approval_delay_minutes: Option<u64>,
    pub usage_count: u32,
    pub output_validation_failed: bool,
    pub actor: String,
    pub route: String,
    pub correlation_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateMetricSample {
    pub name: &'static str,
    pub value: u64,
    pub unit: &'static str,
    pub template_id: String,
    pub operation: String,
    pub result: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateObservabilityAlertPolicy {
    pub signal: &'static str,
    pub metric: &'static str,
    pub threshold: &'static str,
    pub severity: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentTemplateObservabilityAlert {
    pub signal: &'static str,
    pub template_id: String,
    pub metric: &'static str,
    pub threshold: &'static str,
    pub observed_count: usize,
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
    pub backup_owner: Option<String>,
    pub reviewer: Option<String>,
    pub approver: Option<String>,
    pub updated_at: String,
    pub usage_count: u32,
    pub customer: Option<String>,
    pub carrier: Option<String>,
    pub branch: Option<String>,
    pub approval_state: Option<String>,
    pub assignment_health: Option<DocumentTemplateAssignmentHealth>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateDetailState {
    pub code: &'static str,
    pub label: &'static str,
    pub message: String,
    pub reload_safe: bool,
    pub blocks_generation: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateDetailScope {
    pub company_name: String,
    pub branch: Option<String>,
    pub customer: Option<String>,
    pub carrier: Option<String>,
    pub template_type: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateDetailRouteMap {
    pub detail_route: String,
    pub editor_route: String,
    pub preview_route: String,
    pub version_route: String,
    pub approval_route: String,
    pub state_route: String,
    pub usage_route: String,
    pub dependency_route: String,
    pub required_documents_route: String,
    pub generated_documents_route: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateGeneratedDocumentReference {
    pub document_id: String,
    pub template_id: String,
    pub template_version: String,
    pub route: String,
    pub lineage_visible: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateDetailAuditEntry {
    pub operation: &'static str,
    pub route: String,
    pub actor: &'static str,
    pub timestamp: &'static str,
    pub redacted: bool,
}

#[derive(Debug, Serialize)]
pub struct DocumentTemplateDetailResponse {
    pub template_id: String,
    pub template: Option<DocumentTemplateLibraryRecord>,
    pub state: DocumentTemplateDetailState,
    pub scope: DocumentTemplateDetailScope,
    pub editor: DocumentTemplateEditorResponse,
    pub preview: Option<DocumentTemplatePreviewResponse>,
    pub versions: Vec<DocumentTemplateVersionRecord>,
    pub variable_registry: Vec<DocumentTemplateMergeFieldCatalogRecord>,
    pub data_source_contracts: Vec<&'static str>,
    pub dependencies: DocumentTemplateDependencyInspectorResponse,
    pub required_documents: DocumentTemplateRequiredDocumentWorkflowListResponse,
    pub usage: DocumentTemplateUsageHistoryResponse,
    pub linked_generated_documents: Vec<DocumentTemplateGeneratedDocumentReference>,
    pub audit: Vec<DocumentTemplateDetailAuditEntry>,
    pub routes: DocumentTemplateDetailRouteMap,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateAssignmentHealth {
    pub broken: bool,
    pub reason: Option<String>,
    pub route: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateOwnershipProfile {
    pub owner: Option<String>,
    pub backup_owner: Option<String>,
    pub reviewer: Option<String>,
    pub approver: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DocumentTemplateOwnerDeactivationRequest {
    pub deactivated_owner: String,
    pub replacement_owner: Option<String>,
    pub templates: Vec<DocumentTemplateLibraryRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateOwnerHandoffPlan {
    pub deactivated_owner: String,
    pub replacement_owner: String,
    pub template_ids: Vec<String>,
    pub audit_operation: &'static str,
}

fn clean_document_template_owner(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn document_template_ownership_profile(
    template: &DocumentTemplateLibraryRecord,
) -> Option<DocumentTemplateOwnershipProfile> {
    let profile = DocumentTemplateOwnershipProfile {
        owner: clean_document_template_owner(template.owner.as_deref()),
        backup_owner: clean_document_template_owner(template.backup_owner.as_deref()),
        reviewer: clean_document_template_owner(template.reviewer.as_deref()),
        approver: clean_document_template_owner(template.approver.as_deref()),
    };

    (profile.owner.is_some()
        || profile.backup_owner.is_some()
        || profile.reviewer.is_some()
        || profile.approver.is_some())
    .then_some(profile)
}

fn validate_document_template_owner_deactivation_handoff(
    request: &DocumentTemplateOwnerDeactivationRequest,
) -> Result<DocumentTemplateOwnerHandoffPlan, &'static str> {
    let deactivated_owner = clean_document_template_owner(Some(&request.deactivated_owner))
        .ok_or("document_template_deactivated_owner_required")?;
    let active_template_ids = request
        .templates
        .iter()
        .filter(|template| {
            template.status.trim().eq_ignore_ascii_case("active")
                && template
                    .owner
                    .as_deref()
                    .map(str::trim)
                    .is_some_and(|owner| owner.eq_ignore_ascii_case(&deactivated_owner))
        })
        .map(|template| template.id.trim().to_string())
        .filter(|template_id| !template_id.is_empty())
        .collect::<Vec<_>>();

    if active_template_ids.is_empty() {
        return Ok(DocumentTemplateOwnerHandoffPlan {
            deactivated_owner,
            replacement_owner: String::new(),
            template_ids: Vec::new(),
            audit_operation: "document_template_owner_handoff_not_required",
        });
    }

    let replacement_owner = clean_document_template_owner(request.replacement_owner.as_deref())
        .ok_or("document_template_owner_handoff_required")?;
    if replacement_owner.eq_ignore_ascii_case(&deactivated_owner) {
        return Err("document_template_owner_handoff_replacement_required");
    }

    Ok(DocumentTemplateOwnerHandoffPlan {
        deactivated_owner,
        replacement_owner,
        template_ids: active_template_ids,
        audit_operation: "document_template_owner_handoff",
    })
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DocumentTemplateScopedLibraryRecord {
    pub company_name: String,
    pub branch: Option<String>,
    pub template: DocumentTemplateLibraryRecord,
}

fn normalize_document_template_scope_value(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_ascii_lowercase())
    }
}

fn document_template_scope_matches(
    company_name: &str,
    branch: Option<&str>,
    record_company_name: &str,
    record_branch: Option<&str>,
) -> Result<bool, &'static str> {
    let Some(request_company) = normalize_document_template_scope_value(company_name) else {
        return Err("document_template_company_scope_required");
    };
    let Some(record_company) = normalize_document_template_scope_value(record_company_name) else {
        return Ok(false);
    };

    if request_company != record_company {
        return Ok(false);
    }

    let request_branch = branch.and_then(normalize_document_template_scope_value);
    let record_branch = record_branch.and_then(normalize_document_template_scope_value);

    Ok(record_branch.is_none() || record_branch == request_branch)
}

fn validate_document_template_scope_access(
    company_name: &str,
    branch: Option<&str>,
    record: &DocumentTemplateScopedLibraryRecord,
) -> Result<(), &'static str> {
    let Some(request_company) = normalize_document_template_scope_value(company_name) else {
        return Err("document_template_company_scope_required");
    };
    let Some(record_company) = normalize_document_template_scope_value(&record.company_name) else {
        return Err("document_template_cross_company_forbidden");
    };

    if request_company != record_company {
        return Err("document_template_cross_company_forbidden");
    }

    let request_branch = branch.and_then(normalize_document_template_scope_value);
    let record_branch = record
        .branch
        .as_deref()
        .and_then(normalize_document_template_scope_value);
    if record_branch.is_some() && record_branch != request_branch {
        return Err("document_template_branch_scope_forbidden");
    }

    Ok(())
}

fn document_template_filter_library_for_scope(
    records: &[DocumentTemplateScopedLibraryRecord],
    company_name: &str,
    branch: Option<&str>,
) -> Vec<DocumentTemplateLibraryRecord> {
    records
        .iter()
        .filter(|record| {
            document_template_scope_matches(
                company_name,
                branch,
                &record.company_name,
                record.branch.as_deref(),
            )
            .unwrap_or(false)
        })
        .map(|record| record.template.clone())
        .collect()
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DocumentTemplateLibraryFilters {
    pub query: Option<String>,
    pub template_type: Option<String>,
    pub status: Option<String>,
    pub owner: Option<String>,
    pub customer: Option<String>,
    pub carrier: Option<String>,
    pub branch: Option<String>,
    pub usage: Option<String>,
    pub approval_state: Option<String>,
    pub updated: Option<String>,
}

fn document_template_filter_value(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
}

fn document_template_filter_text_is_safe(value: &str) -> bool {
    value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, ' ' | '@' | '.' | '_' | '-'))
}

fn validate_document_template_library_filters(
    filters: &DocumentTemplateLibraryFilters,
) -> Result<(), &'static str> {
    for value in [
        &filters.query,
        &filters.owner,
        &filters.customer,
        &filters.carrier,
        &filters.branch,
    ] {
        if let Some(value) = document_template_filter_value(value) {
            if !document_template_filter_text_is_safe(&value) {
                return Err("invalid_document_template_filter");
            }
        }
    }

    if let Some(value) = document_template_filter_value(&filters.template_type) {
        if !DOCUMENT_TEMPLATE_CATEGORIES
            .iter()
            .any(|category| category.value == value)
        {
            return Err("invalid_document_template_filter");
        }
    }

    if let Some(value) = document_template_filter_value(&filters.status) {
        if !matches!(
            value.as_str(),
            "draft" | "active" | "published" | "archived" | "retired"
        ) {
            return Err("invalid_document_template_filter");
        }
    }

    if let Some(value) = document_template_filter_value(&filters.usage) {
        if !matches!(value.as_str(), "used" | "unused") {
            return Err("invalid_document_template_filter");
        }
    }

    if let Some(value) = document_template_filter_value(&filters.approval_state) {
        if !matches!(
            value.as_str(),
            "approved" | "pending" | "required" | "rejected" | "not_required"
        ) {
            return Err("invalid_document_template_filter");
        }
    }

    if let Some(value) = document_template_filter_value(&filters.updated) {
        if !matches!(
            value.as_str(),
            "today" | "last_7_days" | "last_30_days" | "older_30_days"
        ) {
            return Err("invalid_document_template_filter");
        }
    }

    Ok(())
}

fn document_template_text_matches(candidate: Option<&str>, needle: &str) -> bool {
    candidate
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .is_some_and(|value| value.contains(needle))
}

fn document_template_search_matches(
    template: &DocumentTemplateLibraryRecord,
    branch: Option<&str>,
    query: &str,
) -> bool {
    let terms = query
        .split_whitespace()
        .map(str::trim)
        .filter(|term| !term.is_empty())
        .collect::<Vec<_>>();

    terms.iter().all(|term| {
        [
            Some(template.template_name.as_str()),
            Some(template.category.as_str()),
            Some(template.document_type.as_str()),
            Some(template.status.as_str()),
            template.owner.as_deref(),
            template.customer.as_deref(),
            template.carrier.as_deref(),
            template.branch.as_deref().or(branch),
            template.approval_state.as_deref(),
        ]
        .iter()
        .any(|candidate| document_template_text_matches(*candidate, term))
    })
}

fn document_template_updated_filter_matches(updated_at: &str, filter: &str, now: &str) -> bool {
    let Ok(updated_at) = DateTime::parse_from_rfc3339(updated_at) else {
        return false;
    };
    let Ok(now) = DateTime::parse_from_rfc3339(now) else {
        return false;
    };
    let updated_date = updated_at.date_naive();
    let now_date = now.date_naive();

    match filter {
        "today" => updated_date == now_date,
        "last_7_days" => updated_date >= now_date - Duration::days(7),
        "last_30_days" => updated_date >= now_date - Duration::days(30),
        "older_30_days" => updated_date < now_date - Duration::days(30),
        _ => false,
    }
}

fn document_template_filter_library(
    records: &[DocumentTemplateScopedLibraryRecord],
    company_name: &str,
    branch: Option<&str>,
    filters: &DocumentTemplateLibraryFilters,
    now: &str,
) -> Result<Vec<DocumentTemplateLibraryRecord>, &'static str> {
    validate_document_template_library_filters(filters)?;

    let query = document_template_filter_value(&filters.query);
    let template_type = document_template_filter_value(&filters.template_type);
    let status = document_template_filter_value(&filters.status);
    let owner = document_template_filter_value(&filters.owner);
    let customer = document_template_filter_value(&filters.customer);
    let carrier = document_template_filter_value(&filters.carrier);
    let branch_filter = document_template_filter_value(&filters.branch);
    let usage = document_template_filter_value(&filters.usage);
    let approval_state = document_template_filter_value(&filters.approval_state);
    let updated = document_template_filter_value(&filters.updated);

    Ok(records
        .iter()
        .filter(|record| {
            document_template_scope_matches(
                company_name,
                branch,
                &record.company_name,
                record.branch.as_deref(),
            )
            .unwrap_or(false)
        })
        .filter(|record| {
            let template = &record.template;
            query.as_deref().is_none_or(|query| {
                document_template_search_matches(template, record.branch.as_deref(), query)
            }) && template_type.as_deref().is_none_or(|value| {
                template.document_type.eq_ignore_ascii_case(value)
                    || template.category.eq_ignore_ascii_case(value)
            }) && status
                .as_deref()
                .is_none_or(|value| template.status.eq_ignore_ascii_case(value))
                && owner.as_deref().is_none_or(|value| {
                    document_template_text_matches(template.owner.as_deref(), value)
                })
                && customer.as_deref().is_none_or(|value| {
                    document_template_text_matches(template.customer.as_deref(), value)
                })
                && carrier.as_deref().is_none_or(|value| {
                    document_template_text_matches(template.carrier.as_deref(), value)
                })
                && branch_filter.as_deref().is_none_or(|value| {
                    document_template_text_matches(template.branch.as_deref(), value)
                        || document_template_text_matches(record.branch.as_deref(), value)
                })
                && usage.as_deref().is_none_or(|value| match value {
                    "used" => template.usage_count > 0,
                    "unused" => template.usage_count == 0,
                    _ => false,
                })
                && approval_state.as_deref().is_none_or(|value| {
                    document_template_text_matches(template.approval_state.as_deref(), value)
                })
                && updated.as_deref().is_none_or(|value| {
                    document_template_updated_filter_matches(&template.updated_at, value, now)
                })
        })
        .map(|record| record.template.clone())
        .collect())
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

const DOCUMENT_TEMPLATE_PERMISSIONS: [DocumentTemplatePermissionRecord; 15] = [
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
        action: "disable",
        permission: "document_templates.disable",
    },
    DocumentTemplatePermissionRecord {
        action: "archive",
        permission: "document_templates.archive",
    },
    DocumentTemplatePermissionRecord {
        action: "use",
        permission: "document_templates.use",
    },
    DocumentTemplatePermissionRecord {
        action: "test_render",
        permission: "document_templates.test_render",
    },
    DocumentTemplatePermissionRecord {
        action: "import",
        permission: "document_templates.import",
    },
    DocumentTemplatePermissionRecord {
        action: "export",
        permission: "document_templates.export",
    },
    DocumentTemplatePermissionRecord {
        action: "rollback",
        permission: "document_templates.rollback",
    },
    DocumentTemplatePermissionRecord {
        action: "analytics",
        permission: "document_templates.analytics",
    },
    DocumentTemplatePermissionRecord {
        action: "generate",
        permission: "document_templates.generate",
    },
    DocumentTemplatePermissionRecord {
        action: "admin",
        permission: "document_templates.admin",
    },
];

fn document_template_permission_catalog() -> Vec<DocumentTemplatePermissionRecord> {
    DOCUMENT_TEMPLATE_PERMISSIONS.to_vec()
}

fn document_template_api_contract_matrix() -> Vec<DocumentTemplateApiContract> {
    vec![
        DocumentTemplateApiContract {
            method: "PUT",
            path: "/api/document-templates/settings",
            action: "admin",
            permission: "document_templates.admin",
            audit_operation: Some("document_template_admin_settings_updated"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_admin_permission_required",
                "document_template_admin_settings_actor_required",
                "document_template_branding_required",
                "invalid_document_template_branding_email",
                "document_template_branding_stale",
                "invalid_document_template_page_size",
                "invalid_document_template_orientation",
                "invalid_document_template_allowed_file_type",
                "invalid_document_template_retention_policy",
                "invalid_document_template_watermark",
                "invalid_document_template_admin_approval_type",
                "document_template_generation_limit_required",
                "document_template_audit_write_failed",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates",
            action: "create",
            permission: "document_templates.create",
            audit_operation: Some("document_template_created"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_name_required",
                "document_template_category_required",
                "invalid_document_template_category",
                "document_template_body_required",
                "document_template_audit_write_failed",
            ],
        },
        DocumentTemplateApiContract {
            method: "GET",
            path: "/api/document-templates/:template_id",
            action: "view",
            permission: "document_templates.view",
            audit_operation: None,
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_company_scope_required",
                "document_template_detail_id_required",
                "not_found",
                "invalid_version",
            ],
        },
        DocumentTemplateApiContract {
            method: "PUT",
            path: "/api/document-templates/:template_id/editor",
            action: "edit",
            permission: "document_templates.edit",
            audit_operation: Some("document_template_edited"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_body_required",
                "invalid_document_template_page_size",
                "invalid_document_template_orientation",
                "document_template_audit_write_failed",
            ],
        },
        DocumentTemplateApiContract {
            method: "PUT",
            path: "/api/document-templates/merge-fields",
            action: "edit",
            permission: "document_templates.edit",
            audit_operation: Some("document_template_merge_field_updated"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "invalid_document_template_merge_field_catalog_action",
                "document_template_merge_field_catalog_required",
                "invalid_document_template_merge_field_catalog_value",
                "invalid_document_template_merge_field_data_type",
                "invalid_document_template_merge_field_sensitivity",
                "document_template_merge_field_external_visibility_forbidden",
                "document_template_merge_field_already_exists",
                "document_template_merge_field_not_found",
                "document_template_audit_write_failed",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/preview",
            action: "view",
            permission: "document_templates.view",
            audit_operation: None,
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_preview_load_required",
                "invalid_document_template_preview_load_id",
                "document_template_body_required",
                "required_merge_field_missing",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/generate/pdf",
            action: "generate",
            permission: "document_templates.generate",
            audit_operation: Some("document_template_generated"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_generation_blocked_by_status",
                "document_template_pdf_load_required",
                "invalid_document_template_pdf_load_id",
                "document_template_pdf_output_validation_failed",
                "document_template_audit_write_failed",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/state",
            action: "publish",
            permission: "document_templates.publish",
            audit_operation: Some("document_template_published"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "invalid_document_template_state_transition",
                "document_template_approval_required",
                "document_template_branding_required",
                "document_template_audit_write_failed",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/state",
            action: "archive",
            permission: "document_templates.archive",
            audit_operation: Some("document_template_archived"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "invalid_document_template_state_transition",
                "document_template_archive_blocked_by_required_document_workflow",
                "document_template_audit_write_failed",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/state",
            action: "disable",
            permission: "document_templates.disable",
            audit_operation: Some("document_template_disabled"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "invalid_document_template_state_transition",
                "document_template_deprecation_reason_required",
                "document_template_audit_write_failed",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/clone",
            action: "create",
            permission: "document_templates.create",
            audit_operation: Some("document_template_cloned_to_draft"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_clone_source_required",
                "document_template_clone_name_required",
                "document_template_body_required",
                "document_template_audit_write_failed",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/rollback",
            action: "rollback",
            permission: "document_templates.rollback",
            audit_operation: Some("document_template_rolled_back"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_rollback_source_required",
                "document_template_rollback_current_required",
                "document_template_rollback_reason_required",
                "document_template_rollback_source_not_found",
                "document_template_audit_write_failed",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/impact-review",
            action: "rollback",
            permission: "document_templates.rollback",
            audit_operation: Some("document_template_rollback_impact_reviewed"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_impact_template_required",
                "document_template_impact_action_required",
                "invalid_document_template_impact_action",
                "document_template_impact_reason_required",
                "document_template_impact_confirmation_required",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/import",
            action: "import",
            permission: "document_templates.import",
            audit_operation: Some("document_template_imported"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "invalid_document_template_import_package_version",
                "document_template_import_validation_failed",
                "document_template_audit_write_failed",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/export",
            action: "export",
            permission: "document_templates.export",
            audit_operation: Some("document_template_exported"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_export_template_mismatch",
                "document_template_export_version_required",
                "document_template_export_version_template_mismatch",
                "document_template_audit_write_failed",
            ],
        },
        DocumentTemplateApiContract {
            method: "GET",
            path: "/api/document-templates/:template_id/analytics",
            action: "analytics",
            permission: "document_templates.analytics",
            audit_operation: None,
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_analytics_template_required",
            ],
        },
        DocumentTemplateApiContract {
            method: "GET",
            path: "/api/document-templates/clauses",
            action: "view",
            permission: "document_templates.view",
            audit_operation: Some("document_template_clause_library_reviewed"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/clauses",
            action: "edit",
            permission: "document_templates.edit",
            audit_operation: Some("document_template_clause_created"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_clause_id_required",
                "document_template_clause_version_required",
                "document_template_clause_body_required",
                "document_template_clause_owner_required",
                "document_template_clause_expired",
                "document_template_clause_version_reason_required",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/clauses/:clause_id/approval",
            action: "approve",
            permission: "document_templates.approve",
            audit_operation: Some("document_template_clause_approval_recorded"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_clause_route_mismatch",
                "invalid_document_template_clause_approval_action",
                "document_template_clause_approval_reason_required",
                "document_template_clause_expired",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/clauses/insert",
            action: "edit",
            permission: "document_templates.edit",
            audit_operation: Some("document_template_clause_inserted"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_clause_insert_template_required",
                "document_template_clause_unapproved",
                "document_template_clause_expired",
                "document_template_clause_incompatible",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/conditions/validate",
            action: "view",
            permission: "document_templates.view",
            audit_operation: Some("document_template_condition_governance_validated"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "invalid_document_template_condition",
                "invalid_document_template_condition_syntax",
                "document_template_condition_sample_data_required",
                "document_template_condition_selected_record_required",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/signatures/validate",
            action: "view",
            permission: "document_templates.view",
            audit_operation: Some("document_template_signature_governance_validated"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_e_signature_template_required",
                "document_template_signature_required_role_missing",
                "invalid_document_template_signature_date_rule",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/preview/compare",
            action: "view",
            permission: "document_templates.view",
            audit_operation: Some("document_template_preview_compare_reviewed"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
            ],
        },
        DocumentTemplateApiContract {
            method: "GET",
            path: "/api/document-templates/:template_id/dependency-map",
            action: "view",
            permission: "document_templates.view",
            audit_operation: None,
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/deprecation",
            action: "archive",
            permission: "document_templates.archive",
            audit_operation: Some("document_template_deprecation_recorded"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_deprecation_template_required",
                "document_template_deprecation_reason_required",
                "document_template_deprecation_owner_required",
                "document_template_deprecation_replacement_or_exception_required",
                "document_template_deprecation_replacement_invalid",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/migration",
            action: "rollback",
            permission: "document_templates.rollback",
            audit_operation: Some("document_template_migration_reviewed"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_migration_route_mismatch",
                "document_template_migration_preview_required",
                "document_template_migration_rollback_plan_required",
                "document_template_migration_approval_required",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/render-performance/validate",
            action: "test_render",
            permission: "document_templates.test_render",
            audit_operation: None,
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_performance_limit_exceeded",
                "document_template_complexity_limit_exceeded",
                "document_template_repeating_depth_limit_exceeded",
            ],
        },
        DocumentTemplateApiContract {
            method: "GET",
            path: "/api/document-templates/data-quality",
            action: "analytics",
            permission: "document_templates.analytics",
            audit_operation: Some("document_template_data_quality_reviewed"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/data-quality/bulk-review",
            action: "edit",
            permission: "document_templates.edit",
            audit_operation: Some("document_template_data_quality_bulk_reviewed"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "invalid_document_template_data_quality_bulk_action",
                "document_template_data_quality_suppression_reason_required",
            ],
        },
        DocumentTemplateApiContract {
            method: "GET",
            path: "/api/document-templates/type-gates",
            action: "view",
            permission: "document_templates.view",
            audit_operation: None,
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/type-gates/:template_type/validate",
            action: "publish",
            permission: "document_templates.publish",
            audit_operation: Some("document_template_type_gate_validated"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "invalid_document_template_type_gate",
                "document_template_type_gate_evidence_missing",
                "document_template_type_gate_route_documentation_missing",
                "document_template_type_gate_stale_evidence",
                "document_template_type_gate_permission_missing",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/duplicate-candidates",
            action: "edit",
            permission: "document_templates.edit",
            audit_operation: Some("document_template_duplicate_reviewed"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_duplicate_decision_reason_required",
                "invalid_document_template_duplicate_decision",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/legal-brand/validate",
            action: "view",
            permission: "document_templates.view",
            audit_operation: Some("document_template_legal_brand_validated"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_legal_brand_template_required",
                "document_template_approved_logo_required",
                "document_template_legal_terms_required",
                "document_template_required_footer_block_missing",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/:template_id/localization/preview",
            action: "view",
            permission: "document_templates.view",
            audit_operation: None,
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_localization_template_required",
                "invalid_document_template_timezone",
                "invalid_document_template_currency",
                "invalid_document_template_unit_system",
            ],
        },
        DocumentTemplateApiContract {
            method: "GET",
            path: "/api/document-templates/failure-matrix",
            action: "view",
            permission: "document_templates.view",
            audit_operation: None,
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
            ],
        },
        DocumentTemplateApiContract {
            method: "GET",
            path: "/api/document-templates/visual-contract",
            action: "view",
            permission: "document_templates.view",
            audit_operation: None,
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
            ],
        },
        DocumentTemplateApiContract {
            method: "GET",
            path: "/api/document-templates/accessibility",
            action: "view",
            permission: "document_templates.view",
            audit_operation: None,
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
            ],
        },
        DocumentTemplateApiContract {
            method: "GET",
            path: "/api/document-templates/post-deploy-smoke",
            action: "view",
            permission: "document_templates.view",
            audit_operation: None,
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
            ],
        },
        DocumentTemplateApiContract {
            method: "POST",
            path: "/api/document-templates/production-gate",
            action: "publish",
            permission: "document_templates.publish",
            audit_operation: None,
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_production_gate_evidence_missing",
            ],
        },
        DocumentTemplateApiContract {
            method: "PUT",
            path: "/api/document-templates/assignments",
            action: "edit",
            permission: "document_templates.edit",
            audit_operation: Some("document_template_assignment_updated"),
            stable_errors: &[
                "authentication_required",
                "document_template_permission_forbidden",
                "document_template_assignment_template_required",
                "document_template_assignment_document_type_required",
            ],
        },
    ]
}

fn document_template_observability_event(
    input: DocumentTemplateObservabilityEventInput,
) -> Result<DocumentTemplateObservabilityEvent, &'static str> {
    let template_id = input.template_id.trim();
    if template_id.is_empty() {
        return Err("document_template_observability_template_required");
    }
    let template_version = input.template_version.trim();
    if template_version.is_empty() {
        return Err("document_template_observability_version_required");
    }
    let operation = input.operation.trim();
    if operation.is_empty() {
        return Err("document_template_observability_operation_required");
    }
    let result = match input.result.trim() {
        "success" => "success",
        "failure" => "failure",
        _ => return Err("invalid_document_template_observability_result"),
    };
    let actor = input.actor.trim();
    if actor.is_empty() {
        return Err("document_template_observability_actor_required");
    }
    let route = input.route.trim();
    if route.is_empty() {
        return Err("document_template_observability_route_required");
    }

    Ok(DocumentTemplateObservabilityEvent {
        source: "saber_tms",
        scope: "document_templates",
        template_id: template_id.to_string(),
        template_version: template_version.to_string(),
        operation: operation.to_string(),
        result: result.to_string(),
        failure_reason: input
            .failure_reason
            .map(|reason| reason.trim().chars().take(200).collect::<String>())
            .filter(|reason| !reason.is_empty()),
        render_time_ms: input.render_time_ms,
        approval_delay_minutes: input.approval_delay_minutes,
        usage_count: input.usage_count,
        output_validation_failed: input.output_validation_failed,
        actor: actor.to_string(),
        route: route.to_string(),
        correlation_id: input
            .correlation_id
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty()),
    })
}

fn document_template_metric_samples(
    event: &DocumentTemplateObservabilityEvent,
) -> Vec<DocumentTemplateMetricSample> {
    let mut samples = Vec::new();
    if event.result == "failure" && event.operation.contains("generate") {
        samples.push(document_template_metric_sample(
            "document_templates_generation_failures_total",
            1,
            "count",
            event,
        ));
    }
    if let Some(render_time_ms) = event.render_time_ms {
        samples.push(document_template_metric_sample(
            "document_templates_render_time_ms",
            render_time_ms,
            "milliseconds",
            event,
        ));
    }
    if let Some(delay) = event.approval_delay_minutes {
        samples.push(document_template_metric_sample(
            "document_templates_approval_delay_minutes",
            delay,
            "minutes",
            event,
        ));
    }
    samples.push(document_template_metric_sample(
        "document_templates_usage_count",
        u64::from(event.usage_count),
        "count",
        event,
    ));
    if event.output_validation_failed {
        samples.push(document_template_metric_sample(
            "document_templates_output_validation_failures_total",
            1,
            "count",
            event,
        ));
    }
    samples
}

fn document_template_metric_sample(
    name: &'static str,
    value: u64,
    unit: &'static str,
    event: &DocumentTemplateObservabilityEvent,
) -> DocumentTemplateMetricSample {
    DocumentTemplateMetricSample {
        name,
        value,
        unit,
        template_id: event.template_id.clone(),
        operation: event.operation.clone(),
        result: event.result.clone(),
    }
}

fn document_template_observability_alert_policy() -> Vec<DocumentTemplateObservabilityAlertPolicy> {
    vec![
        DocumentTemplateObservabilityAlertPolicy {
            signal: "repeated_generation_failures",
            metric: "document_templates_generation_failures_total",
            threshold: "3 failures for the same template in 15 minutes",
            severity: "warning",
        },
        DocumentTemplateObservabilityAlertPolicy {
            signal: "slow_render_time",
            metric: "document_templates_render_time_ms",
            threshold: "p95 over 3000ms for 15 minutes",
            severity: "warning",
        },
        DocumentTemplateObservabilityAlertPolicy {
            signal: "output_validation_failures",
            metric: "document_templates_output_validation_failures_total",
            threshold: "5 failures in 15 minutes",
            severity: "warning",
        },
    ]
}

fn document_template_repeated_generation_failure_alert(
    template_id: &str,
    events: &[DocumentTemplateObservabilityEvent],
) -> Option<DocumentTemplateObservabilityAlert> {
    let template_id = template_id.trim();
    let observed_count = events
        .iter()
        .filter(|event| {
            event.template_id == template_id
                && event.operation.contains("generate")
                && event.result == "failure"
        })
        .count();
    if observed_count < 3 {
        return None;
    }
    let policy = document_template_observability_alert_policy()
        .into_iter()
        .find(|policy| policy.signal == "repeated_generation_failures")?;
    Some(DocumentTemplateObservabilityAlert {
        signal: policy.signal,
        template_id: template_id.to_string(),
        metric: policy.metric,
        threshold: policy.threshold,
        observed_count,
    })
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

fn validate_document_template_admin_settings_permission(
    permissions: &[String],
) -> Result<&'static str, &'static str> {
    if permissions.iter().any(|permission| {
        let permission = permission.trim();
        permission.eq_ignore_ascii_case("document_templates.admin")
            || permission.eq_ignore_ascii_case("search.admin")
    }) {
        Ok("document_templates.admin")
    } else {
        Err("document_template_admin_permission_required")
    }
}

fn document_template_default_admin_settings() -> DocumentTemplateAdminSettings {
    DocumentTemplateAdminSettings {
        branding_defaults: None,
        page_settings: DocumentTemplatePageSettings::default(),
        allowed_file_types: vec![
            "application/pdf".to_string(),
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document".to_string(),
        ],
        retention_policy: "standard_document_retention".to_string(),
        watermark_defaults: vec!["draft".to_string()],
        approval_required_template_types: vec![
            "invoice".to_string(),
            "carrier_packet".to_string(),
            "customer_quote".to_string(),
            "load_tender".to_string(),
            "claims_notice".to_string(),
        ],
        generation_limits: document_template_default_performance_limits(),
    }
}

fn document_template_save_admin_settings(
    request: DocumentTemplateAdminSettingsSaveRequest,
    current: Option<&DocumentTemplateAdminSettings>,
    permissions: &[String],
) -> Result<DocumentTemplateAdminSettingsResponse, &'static str> {
    validate_document_template_admin_settings_permission(permissions)?;
    let actor = request.actor.trim();
    if actor.is_empty() {
        return Err("document_template_admin_settings_actor_required");
    }
    validate_document_template_admin_settings(&request.settings)?;
    let current = current
        .cloned()
        .unwrap_or_else(document_template_default_admin_settings);
    let changed_fields =
        document_template_admin_settings_changed_fields(&current, &request.settings);

    Ok(DocumentTemplateAdminSettingsResponse {
        settings: request.settings,
        audit_event: DocumentTemplateAdminSettingsAuditEvent {
            operation: "document_template_admin_settings_updated",
            actor: actor.to_string(),
            changed_fields,
            correlation_id: request
                .correlation_id
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty()),
        },
    })
}

fn validate_document_template_admin_settings(
    settings: &DocumentTemplateAdminSettings,
) -> Result<(), &'static str> {
    if let Some(branding) = settings.branding_defaults.as_ref() {
        if let Some(issue) = validate_document_template_branding(branding).first() {
            return Err(issue.code);
        }
    }
    if !matches!(
        settings.page_settings.page_size.trim(),
        "letter" | "legal" | "a4"
    ) {
        return Err("invalid_document_template_page_size");
    }
    if !matches!(
        settings.page_settings.orientation.trim(),
        "portrait" | "landscape"
    ) {
        return Err("invalid_document_template_orientation");
    }
    if settings.allowed_file_types.is_empty() {
        return Err("invalid_document_template_allowed_file_type");
    }
    for content_type in &settings.allowed_file_types {
        if !document_template_allowed_admin_file_type(content_type) {
            return Err("invalid_document_template_allowed_file_type");
        }
    }
    if !matches!(
        settings.retention_policy.trim(),
        "standard_document_retention" | "short_term_preview_retention" | "legal_hold_retention"
    ) {
        return Err("invalid_document_template_retention_policy");
    }
    for watermark in &settings.watermark_defaults {
        normalize_document_template_watermark_code(watermark)?;
    }
    if settings.approval_required_template_types.is_empty() {
        return Err("invalid_document_template_admin_approval_type");
    }
    for template_type in &settings.approval_required_template_types {
        let template_type = template_type.trim();
        if document_template_category_label(template_type).is_none() && template_type != "custom" {
            return Err("invalid_document_template_admin_approval_type");
        }
    }
    if settings.generation_limits.max_complexity_score == 0
        || settings.generation_limits.max_output_file_size_bytes == 0
        || settings.generation_limits.max_generation_time_ms == 0
    {
        return Err("document_template_generation_limit_required");
    }
    Ok(())
}

fn document_template_allowed_admin_file_type(content_type: &str) -> bool {
    matches!(
        content_type.trim(),
        "application/pdf"
            | "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            | "application/msword"
            | "image/png"
            | "image/jpeg"
            | "text/plain"
            | "text/csv"
    )
}

fn document_template_admin_settings_changed_fields(
    current: &DocumentTemplateAdminSettings,
    next: &DocumentTemplateAdminSettings,
) -> Vec<String> {
    let mut fields = Vec::new();
    if current.branding_defaults != next.branding_defaults {
        fields.push("branding_defaults".to_string());
    }
    if current.page_settings != next.page_settings {
        fields.push("page_settings".to_string());
    }
    if current.allowed_file_types != next.allowed_file_types {
        fields.push("allowed_file_types".to_string());
    }
    if current.retention_policy != next.retention_policy {
        fields.push("retention_policy".to_string());
    }
    if current.watermark_defaults != next.watermark_defaults {
        fields.push("watermark_defaults".to_string());
    }
    if current.approval_required_template_types != next.approval_required_template_types {
        fields.push("approval_required_template_types".to_string());
    }
    if current.generation_limits != next.generation_limits {
        fields.push("generation_limits".to_string());
    }
    fields
}

fn document_template_bulk_required_action(action: &str) -> Result<&'static str, &'static str> {
    match action.trim() {
        "archive" | "retire" => Ok("archive"),
        "assign_owner" | "request_approval" => Ok("edit"),
        "export" => Ok("export"),
        "validate" => Ok("view"),
        _ => Err("invalid_document_template_bulk_action"),
    }
}

fn document_template_bulk_operation(action: &str) -> &'static str {
    match action {
        "archive" => "document_template_bulk_archived",
        "assign_owner" => "document_template_bulk_owner_assigned",
        "request_approval" => "document_template_bulk_approval_requested",
        "export" => "document_template_bulk_exported",
        "retire" => "document_template_bulk_retired",
        "validate" => "document_template_bulk_validated",
        _ => "document_template_bulk_unknown",
    }
}

fn document_template_bulk_template_result(
    action: &str,
    template: &DocumentTemplateBulkTemplateInput,
    owner: Option<&str>,
    reason: Option<&str>,
) -> DocumentTemplateBulkActionResult {
    let operation = document_template_bulk_operation(action);
    let template_id = template.template_id.trim();
    let template_name = template.template_name.trim();
    let error = if template_id.is_empty() {
        Some("document_template_bulk_template_id_required")
    } else if template_name.is_empty() {
        Some("document_template_bulk_template_name_required")
    } else {
        match action {
            "archive" => document_template_state_transition(
                template_id,
                &template.status,
                "archived",
                reason,
                None,
            )
            .err(),
            "retire" => document_template_state_transition(
                template_id,
                &template.status,
                "retired",
                reason,
                None,
            )
            .err(),
            "assign_owner" => owner
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .filter(|value| {
                    !template
                        .owner
                        .as_deref()
                        .is_some_and(|current| current.trim().eq_ignore_ascii_case(value))
                })
                .map(|_| ())
                .ok_or("document_template_bulk_owner_required")
                .err(),
            "request_approval" => {
                if template
                    .approval_status
                    .as_deref()
                    .is_some_and(|status| status.trim().eq_ignore_ascii_case("approved"))
                {
                    Some("document_template_already_approved")
                } else {
                    None
                }
            }
            "export" => validate_document_template_category(&template.template_type).err(),
            "validate" => {
                if template.status.trim().is_empty() {
                    Some("invalid_document_template_status")
                } else if template.usage_count > 0
                    && template.status.trim().eq_ignore_ascii_case("draft")
                {
                    Some("document_template_draft_has_usage")
                } else {
                    None
                }
            }
            _ => Some("invalid_document_template_bulk_action"),
        }
    };

    DocumentTemplateBulkActionResult {
        template_id: template_id.to_string(),
        template_name: template_name.to_string(),
        status: if error.is_some() {
            "failed"
        } else {
            "succeeded"
        },
        operation,
        error,
    }
}

fn document_template_bulk_action_response(
    request: &DocumentTemplateBulkActionRequest,
    permissions: &[String],
) -> Result<DocumentTemplateBulkActionResponse, &'static str> {
    let action = request.action.trim();
    if request.templates.is_empty() {
        return Err("document_template_bulk_selection_required");
    }
    let required_action = document_template_bulk_required_action(action)?;
    validate_document_template_action_permission(permissions, required_action)?;

    let results = request
        .templates
        .iter()
        .map(|template| {
            document_template_bulk_template_result(
                action,
                template,
                request.owner.as_deref(),
                request.reason.as_deref(),
            )
        })
        .collect::<Vec<_>>();
    let succeeded = results
        .iter()
        .filter(|result| result.status == "succeeded")
        .count();
    let failed = results.len().saturating_sub(succeeded);

    Ok(DocumentTemplateBulkActionResponse {
        action: action.to_string(),
        summary: DocumentTemplateBulkActionSummary {
            total: results.len(),
            succeeded,
            failed,
        },
        results,
    })
}

fn document_template_issue_route(template_id: &str, panel: &str) -> String {
    format!(
        "/document-templates?selected_id={}&panel={}",
        template_id.trim(),
        panel.trim()
    )
}

fn document_template_field_issue_route(template_id: &str, field: &str) -> String {
    format!(
        "/document-templates?selected_id={}&field={}",
        template_id.trim(),
        field.trim()
    )
}

fn document_template_validation_dashboard_issue(
    kind: &'static str,
    message: impl Into<String>,
    route: String,
    blocks_publish: bool,
    blocks_generation: bool,
) -> DocumentTemplateValidationDashboardIssue {
    DocumentTemplateValidationDashboardIssue {
        kind,
        message: message.into(),
        route,
        blocks_publish,
        blocks_generation,
    }
}

fn document_template_validation_dashboard(
    templates: &[DocumentTemplateValidationDashboardTemplateInput],
) -> DocumentTemplateValidationDashboardResponse {
    let mut cards = Vec::new();

    for template in templates {
        let template_id = template.template_id.trim();
        let mut issues = Vec::new();
        let approval_sla = match template.approval_sla.clone() {
            Some(sla) => Some(sla),
            None => document_template_approval_sla_state(
                template.approval_status.as_deref().unwrap_or("pending"),
                template.approval_requested_at.as_deref(),
                template.assigned_approver.as_deref(),
                template.approval_task_owner.as_deref(),
                template.approval_sla_minutes,
                Utc::now(),
            )
            .ok(),
        };
        let health_status = document_template_health_status(DocumentTemplateHealthInput {
            status: &template.status,
            approval_required: document_template_approval_required(&template.template_type),
            approval_status: template.approval_status.as_deref(),
            assignment_valid: template.assignment_valid,
            dependency_blocked: template.dependency_blocked,
            output_valid: template.output_validation.passed,
            expired: template.expired,
        });

        if !template.status.trim().eq_ignore_ascii_case("active")
            && validate_document_template_publish_approval(
                &template.template_type,
                template.approval_status.as_deref(),
            )
            .is_err()
        {
            issues.push(document_template_validation_dashboard_issue(
                "approval",
                "Approval is required before publish.",
                format!("/api/document-templates/{template_id}/approval"),
                true,
                false,
            ));
        }

        if approval_sla.as_ref().is_some_and(|sla| sla.sla_breached) {
            issues.push(document_template_validation_dashboard_issue(
                "approval_sla",
                approval_sla
                    .as_ref()
                    .and_then(|sla| sla.message.clone())
                    .unwrap_or_else(|| "Approval SLA is breached.".to_string()),
                format!("/api/document-templates/{template_id}/approval"),
                true,
                false,
            ));
        }

        if let Err(error) = validate_document_template_publish_scheduled_review(
            &template.template_type,
            template.scheduled_review.as_ref(),
        ) {
            let message = match error {
                "document_template_review_overdue" => {
                    "Scheduled review is overdue before publish.".to_string()
                }
                _ => "Scheduled review is required before publish.".to_string(),
            };
            issues.push(document_template_validation_dashboard_issue(
                "scheduled_review",
                message,
                document_template_field_issue_route(template_id, "scheduled_review"),
                true,
                false,
            ));
        }

        if !template.assignment_valid {
            issues.push(document_template_validation_dashboard_issue(
                "assignment",
                "Template assignment must be valid before release.",
                document_template_issue_route(template_id, "assignments"),
                true,
                true,
            ));
        }

        if template.dependency_blocked {
            issues.push(document_template_validation_dashboard_issue(
                "dependency",
                "Template has an active blocking dependency.",
                format!("/api/document-templates/{template_id}/archive-check"),
                true,
                false,
            ));
        }

        if let Err(error) = validate_document_template_generation_status(&template.status, false) {
            issues.push(document_template_validation_dashboard_issue(
                "status",
                format!("Generation is blocked by template status: {error}."),
                document_template_field_issue_route(template_id, "status"),
                false,
                true,
            ));
        }

        for issue in &template.output_validation.issues {
            issues.push(document_template_validation_dashboard_issue(
                "output",
                issue.message.clone(),
                document_template_field_issue_route(
                    template_id,
                    issue.field.as_deref().unwrap_or("output"),
                ),
                false,
                true,
            ));
        }

        if issues.is_empty() {
            continue;
        }

        let publish_blocked = issues.iter().any(|issue| issue.blocks_publish);
        let generation_blocked = issues.iter().any(|issue| issue.blocks_generation);
        cards.push(DocumentTemplateValidationDashboardCard {
            template_id: template_id.to_string(),
            template_name: template.template_name.trim().to_string(),
            status: template.status.trim().to_string(),
            health_status,
            approval_sla,
            publish_blocked,
            generation_blocked,
            issues,
        });
    }

    DocumentTemplateValidationDashboardResponse {
        summary: DocumentTemplateValidationDashboardSummary {
            total_templates: templates.len(),
            blocked_templates: cards.len(),
            publish_blocked: cards.iter().filter(|card| card.publish_blocked).count(),
            generation_blocked: cards.iter().filter(|card| card.generation_blocked).count(),
        },
        templates: cards,
    }
}

fn document_template_health_status(
    input: DocumentTemplateHealthInput<'_>,
) -> DocumentTemplateHealthStatus {
    if input.expired {
        return DocumentTemplateHealthStatus {
            code: "expired",
            label: "Expired",
        };
    }
    if !input.assignment_valid {
        return DocumentTemplateHealthStatus {
            code: "broken_assignment",
            label: "Broken Assignment",
        };
    }
    if matches!(input.status.trim(), "archived" | "retired") {
        return DocumentTemplateHealthStatus {
            code: "deprecated",
            label: "Deprecated",
        };
    }
    if input.dependency_blocked || !input.output_valid {
        return DocumentTemplateHealthStatus {
            code: "blocked",
            label: "Blocked",
        };
    }
    if input.approval_required && !matches!(input.approval_status.map(str::trim), Some("approved"))
    {
        return DocumentTemplateHealthStatus {
            code: "needs_approval",
            label: "Needs Approval",
        };
    }
    if input.status.trim() == "draft" {
        return DocumentTemplateHealthStatus {
            code: "draft",
            label: "Draft",
        };
    }
    DocumentTemplateHealthStatus {
        code: "ready",
        label: "Ready",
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
        "merge_field_create" => Ok((
            "PUT /api/document-templates/merge-fields",
            "document_template_merge_field_created",
        )),
        "merge_field_update" => Ok((
            "PUT /api/document-templates/merge-fields",
            "document_template_merge_field_updated",
        )),
        "merge_field_retire" => Ok((
            "PUT /api/document-templates/merge-fields",
            "document_template_merge_field_retired",
        )),
        "merge_field_restore" => Ok((
            "PUT /api/document-templates/merge-fields",
            "document_template_merge_field_restored",
        )),
        "approve" => Ok((
            "POST /api/document-templates/:template_id/approval",
            "document_template_approved",
        )),
        "publish" => Ok((
            "POST /api/document-templates/:template_id/state",
            "document_template_published",
        )),
        "disable" => Ok((
            "POST /api/document-templates/:template_id/state",
            "document_template_disabled",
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
        "admin_settings" => Ok((
            "PUT /api/document-templates/settings",
            "document_template_admin_settings_updated",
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

fn document_template_impact_action_permission(
    action: &str,
) -> Result<(&'static str, &'static str), &'static str> {
    match action.trim() {
        "rollback" => Ok(("rollback", "document_template_rollback_impact_reviewed")),
        "disable" => Ok(("disable", "document_template_disable_impact_reviewed")),
        "archive" => Ok(("archive", "document_template_archive_impact_reviewed")),
        "activate" | "publish" => Ok(("publish", "document_template_publish_impact_reviewed")),
        "" => Err("document_template_impact_action_required"),
        _ => Err("invalid_document_template_impact_action"),
    }
}

fn document_template_trimmed_values(values: Vec<String>) -> Vec<String> {
    values
        .into_iter()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect()
}

fn document_template_impact_review(
    template_id: &str,
    request: DocumentTemplateImpactReviewRequest,
) -> Result<DocumentTemplateImpactReviewResponse, &'static str> {
    let template_id = template_id.trim();
    if template_id.is_empty() {
        return Err("document_template_impact_template_required");
    }

    let action = request.action.trim().to_ascii_lowercase();
    let (required_action, audit_operation) = document_template_impact_action_permission(&action)?;
    let required_permission = document_template_permission_for_action(required_action)?;
    let generated_documents = document_template_trimmed_values(request.generated_documents);
    let active_generation_flows = document_template_trimmed_values(request.active_generation_flows);
    let customers = document_template_trimmed_values(request.customers);
    let carriers = document_template_trimmed_values(request.carriers);
    let document_packets = document_template_trimmed_values(request.document_packets);
    let scheduled_jobs = document_template_trimmed_values(request.scheduled_jobs);
    let impacted = !generated_documents.is_empty()
        || !active_generation_flows.is_empty()
        || !customers.is_empty()
        || !carriers.is_empty()
        || !document_packets.is_empty()
        || !scheduled_jobs.is_empty();
    let confirmation_required =
        impacted || matches!(action.as_str(), "rollback" | "disable" | "archive");
    let reason_required = confirmation_required;
    let confirmed = request.confirmed.unwrap_or(false);
    let reason_present = request
        .reason
        .as_deref()
        .map(str::trim)
        .is_some_and(|reason| !reason.is_empty());
    let mut blockers = Vec::new();
    if reason_required && !reason_present {
        blockers.push("document_template_impact_reason_required");
    }
    if confirmation_required && !confirmed {
        blockers.push("document_template_impact_confirmation_required");
    }

    Ok(DocumentTemplateImpactReviewResponse {
        template_id: template_id.to_string(),
        action,
        required_permission,
        confirmation_required,
        reason_required,
        confirmed,
        allowed: blockers.is_empty(),
        blockers,
        generated_documents,
        active_generation_flows,
        customers,
        carriers,
        document_packets,
        scheduled_jobs,
        audit_operation,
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
            backup_owner: None,
            reviewer: None,
            approver: None,
            updated_at: "pending_persisted_timestamp".to_string(),
            usage_count: 0,
            customer: None,
            carrier: None,
            branch: None,
            approval_state: Some("pending".to_string()),
            assignment_health: None,
        },
        version: imported_version,
        imported_versions: package.versions.len(),
        assignment_rules_imported: package.assignment_rules.len(),
        activation_allowed: false,
        validation,
    })
}

fn document_template_disaster_recovery_backup(
    backup_id: &str,
    template: DocumentTemplateLibraryRecord,
    versions: Vec<DocumentTemplateVersionRecord>,
    assignment_rules: Vec<DocumentTemplateAssignmentRecord>,
    branding: Option<DocumentTemplateBrandingRecord>,
    actor: &str,
) -> Result<DocumentTemplateDisasterRecoveryBackup, &'static str> {
    let backup_id = backup_id.trim();
    if backup_id.is_empty() {
        return Err("document_template_backup_id_required");
    }
    let actor = actor.trim();
    if actor.is_empty() {
        return Err("document_template_backup_actor_required");
    }
    if let Some(branding) = branding.as_ref() {
        if !validate_document_template_branding(branding).is_empty() {
            return Err("document_template_backup_branding_invalid");
        }
    }
    let package = document_template_export_package(template, versions, assignment_rules, actor)?;
    let audit_event = DocumentTemplateDisasterRecoveryAuditEvent {
        operation: "document_template_backup_created",
        backup_id: backup_id.to_string(),
        template_id: package.metadata.template_id.clone(),
        actor: actor.to_string(),
        reason: None,
        version_count: package.versions.len(),
        legal_section_count: package.legal_sections.len(),
        assignment_count: package.assignment_rules.len(),
        branding_included: branding.is_some(),
    };

    Ok(DocumentTemplateDisasterRecoveryBackup {
        backup_id: backup_id.to_string(),
        package,
        branding,
        audit_event,
    })
}

fn document_template_disaster_recovery_restore(
    backup: DocumentTemplateDisasterRecoveryBackup,
    policy: DocumentTemplateRestorePolicy,
) -> Result<DocumentTemplateDisasterRecoveryRestoreResponse, &'static str> {
    if !policy.allow_restore {
        return Err("document_template_restore_not_permitted");
    }
    let reason = policy.reason.trim();
    if reason.is_empty() {
        return Err("document_template_restore_reason_required");
    }
    let actor = policy.actor.trim();
    if actor.is_empty() {
        return Err("document_template_restore_actor_required");
    }
    if let Some(branding) = backup.branding.as_ref() {
        if !validate_document_template_branding(branding).is_empty() {
            return Err("document_template_restore_branding_invalid");
        }
    }
    let restored = document_template_import_package(
        backup.package.clone(),
        policy.target_template_name.as_deref(),
        actor,
    )?;

    Ok(DocumentTemplateDisasterRecoveryRestoreResponse {
        backup_id: backup.backup_id.clone(),
        template: restored.template,
        version: restored.version,
        legal_sections_restored: backup.package.legal_sections.len(),
        assignment_rules_restored: backup.package.assignment_rules.len(),
        branding_restored: backup.branding.is_some(),
        validation: restored.validation,
        audit_event: DocumentTemplateDisasterRecoveryAuditEvent {
            operation: "document_template_backup_restored",
            backup_id: backup.backup_id,
            template_id: backup.package.metadata.template_id,
            actor: actor.to_string(),
            reason: Some(reason.to_string()),
            version_count: backup.package.versions.len(),
            legal_section_count: backup.package.legal_sections.len(),
            assignment_count: backup.package.assignment_rules.len(),
            branding_included: backup.branding.is_some(),
        },
    })
}

fn document_template_required_seed_templates() -> Vec<DocumentTemplateSeedTemplate> {
    vec![
        DocumentTemplateSeedTemplate {
            template_id: "base-bol".to_string(),
            template_name: "Base BOL".to_string(),
            template_type: "bol".to_string(),
            draft: DocumentTemplateEditorDraft {
                template_type: Some("bol".to_string()),
                template_body:
                    "BOL {{load.number}}\nPickup {{stop.pickup_city}}\nDelivery {{stop.delivery_city}}\nCustomer {{customer.name}}"
                        .to_string(),
                header: "Bill of Lading".to_string(),
                footer: "Driver copy".to_string(),
                signature_blocks: vec![DocumentTemplateSignatureBlock {
                    role: "driver".to_string(),
                    label: "Driver Signature".to_string(),
                    required: true,
                }],
                terms: "Standard shipment terms apply.".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
        },
        DocumentTemplateSeedTemplate {
            template_id: "base-rate-confirmation".to_string(),
            template_name: "Base Rate Confirmation".to_string(),
            template_type: "rate_confirmation".to_string(),
            draft: DocumentTemplateEditorDraft {
                template_type: Some("rate_confirmation".to_string()),
                template_body:
                    "Rate confirmation {{load.number}}\nCarrier {{carrier.name}}\nRate {{pricing.total_rate}}"
                        .to_string(),
                header: "Carrier Rate Confirmation".to_string(),
                footer: "Carrier copy".to_string(),
                signature_blocks: vec![DocumentTemplateSignatureBlock {
                    role: "carrier".to_string(),
                    label: "Carrier Signature".to_string(),
                    required: true,
                }],
                terms: "Carrier accepts the tendered rate and service terms.".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
        },
        DocumentTemplateSeedTemplate {
            template_id: "base-invoice".to_string(),
            template_name: "Base Invoice".to_string(),
            template_type: "invoice".to_string(),
            draft: DocumentTemplateEditorDraft {
                template_type: Some("invoice".to_string()),
                template_body:
                    "Invoice {{load.number}}\nBill to {{customer.name}}\nTotal {{pricing.total_rate}}\nRemit to {{company.legal_name}}"
                        .to_string(),
                header: "Customer Invoice".to_string(),
                footer: "Accounting copy".to_string(),
                terms: "Payment due according to customer contract terms.".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
        },
    ]
}

fn document_template_validate_seed_templates(
    seed_templates: &[DocumentTemplateSeedTemplate],
) -> DocumentTemplateImportValidation {
    let mut errors = Vec::new();
    for required_type in ["bol", "rate_confirmation", "invoice"] {
        if !seed_templates
            .iter()
            .any(|template| template.template_type.trim() == required_type)
        {
            errors.push("document_template_seed_required_template_missing");
        }
    }

    let mut seen_types = Vec::new();
    for template in seed_templates {
        if template.template_id.trim().is_empty() {
            errors.push("document_template_seed_template_id_required");
        }
        if template.template_name.trim().is_empty() {
            errors.push("document_template_seed_template_name_required");
        }
        if validate_document_template_category(&template.template_type).is_err() {
            errors.push("invalid_document_template_seed_category");
        }
        if template
            .draft
            .template_type
            .as_deref()
            .map(str::trim)
            .filter(|value| *value == template.template_type.trim())
            .is_none()
        {
            errors.push("document_template_seed_type_mismatch");
        }
        if seen_types
            .iter()
            .any(|seen| seen == template.template_type.trim())
        {
            errors.push("document_template_seed_duplicate_type");
        } else {
            seen_types.push(template.template_type.trim().to_string());
        }
        if let Err(error) = validate_document_template_editor_draft(&template.draft) {
            errors.push(error);
        }
    }
    errors.sort_unstable();
    errors.dedup();
    DocumentTemplateImportValidation {
        valid: errors.is_empty(),
        errors,
    }
}

fn document_template_seed_strategy(
    company_name: &str,
    existing_templates: Vec<DocumentTemplateSeedExistingTemplate>,
) -> Result<DocumentTemplateSeedStrategyResponse, &'static str> {
    let company_name = company_name.trim();
    if company_name.is_empty() {
        return Err("document_template_seed_company_required");
    }
    let seed_templates = document_template_required_seed_templates();
    let validation = document_template_validate_seed_templates(&seed_templates);
    let actions = seed_templates
        .iter()
        .map(|seed| {
            let existing = existing_templates.iter().find(|template| {
                template
                    .company_name
                    .trim()
                    .eq_ignore_ascii_case(company_name)
                    && template.template_type.trim() == seed.template_type
            });
            match existing {
                Some(template) if template.edited_by_company || template.source != "base_seed" => {
                    DocumentTemplateSeedAction {
                        template_id: template.template_id.clone(),
                        template_type: seed.template_type.clone(),
                        action: "skip_company_edited",
                        reason: "company-specific template edits are preserved",
                    }
                }
                Some(template) => DocumentTemplateSeedAction {
                    template_id: template.template_id.clone(),
                    template_type: seed.template_type.clone(),
                    action: "refresh_base_seed",
                    reason: "existing unedited base seed can receive seed updates",
                },
                None => DocumentTemplateSeedAction {
                    template_id: seed.template_id.clone(),
                    template_type: seed.template_type.clone(),
                    action: "insert_base_seed",
                    reason: "required base template is missing for company",
                },
            }
        })
        .collect::<Vec<_>>();

    Ok(DocumentTemplateSeedStrategyResponse {
        company_name: company_name.to_string(),
        seed_templates,
        generation_enabled: validation.valid,
        preserve_company_edits: actions
            .iter()
            .any(|action| action.action == "skip_company_edited"),
        validation,
        actions,
    })
}

fn document_template_seed_library_records(
    company_name: &str,
) -> Vec<DocumentTemplateScopedLibraryRecord> {
    let validation =
        document_template_validate_seed_templates(&document_template_required_seed_templates());
    document_template_required_seed_templates()
        .into_iter()
        .map(|seed| DocumentTemplateScopedLibraryRecord {
            company_name: company_name.trim().to_string(),
            branch: None,
            template: DocumentTemplateLibraryRecord {
                id: seed.template_id,
                template_name: seed.template_name,
                category: seed.template_type.clone(),
                document_type: seed.template_type,
                status: if validation.valid {
                    "active"
                } else {
                    "needs_review"
                }
                .to_string(),
                version: "v1".to_string(),
                owner: Some("base_seed".to_string()),
                backup_owner: None,
                reviewer: Some("operations".to_string()),
                approver: Some("system".to_string()),
                updated_at: "pending_persisted_timestamp".to_string(),
                usage_count: 0,
                customer: None,
                carrier: None,
                branch: None,
                approval_state: Some(
                    if validation.valid {
                        "approved"
                    } else {
                        "needs_review"
                    }
                    .to_string(),
                ),
                assignment_health: None,
            },
        })
        .collect()
}

fn document_template_seed_draft(template_id: &str) -> Option<DocumentTemplateEditorDraft> {
    let template_id = template_id.trim();
    document_template_required_seed_templates()
        .into_iter()
        .find(|seed| seed.template_id == template_id)
        .map(|seed| seed.draft)
}

fn document_template_data_source_contracts() -> Vec<&'static str> {
    vec![
        "loads",
        "ltl_orders",
        "customers",
        "carriers",
        "shippers",
        "locations",
        "documents",
        "claims",
        "billing",
        "assets",
        "edi_tenders",
    ]
}

fn document_template_detail_routes(template_id: &str) -> DocumentTemplateDetailRouteMap {
    let template_id = template_id.trim();
    DocumentTemplateDetailRouteMap {
        detail_route: format!("/api/document-templates/{template_id}"),
        editor_route: format!("/api/document-templates/{template_id}/editor"),
        preview_route: format!("/api/document-templates/{template_id}/preview"),
        version_route: format!("/api/document-templates/{template_id}/versions"),
        approval_route: format!("/api/document-templates/{template_id}/approval"),
        state_route: format!("/api/document-templates/{template_id}/state"),
        usage_route: format!("/api/document-templates/{template_id}/usage"),
        dependency_route: format!("/api/document-templates/{template_id}/dependencies"),
        required_documents_route: format!(
            "/api/document-templates/{template_id}/required-documents"
        ),
        generated_documents_route: format!(
            "/api/documents?source=generated_template&template_id={template_id}"
        ),
    }
}

fn document_template_detail_state(
    template: Option<&DocumentTemplateLibraryRecord>,
    invalid_version: bool,
) -> DocumentTemplateDetailState {
    if invalid_version {
        return DocumentTemplateDetailState {
            code: "invalid_version",
            label: "Invalid version",
            message: "The requested template version is not available for this template."
                .to_string(),
            reload_safe: true,
            blocks_generation: true,
        };
    }

    let Some(template) = template else {
        return DocumentTemplateDetailState {
            code: "not_found",
            label: "Template not found",
            message: "This template was not found or is outside your company scope.".to_string(),
            reload_safe: true,
            blocks_generation: true,
        };
    };

    match template.status.trim() {
        "active" | "published" => DocumentTemplateDetailState {
            code: "ready",
            label: "Ready",
            message: "Template is available for preview and permitted generation.".to_string(),
            reload_safe: true,
            blocks_generation: false,
        },
        "draft" => DocumentTemplateDetailState {
            code: "draft",
            label: "Draft",
            message: "Draft templates can be edited and test-rendered but require approval before production generation.".to_string(),
            reload_safe: true,
            blocks_generation: true,
        },
        "needs_review" => DocumentTemplateDetailState {
            code: "needs_review",
            label: "Needs review",
            message: "Template requires review before production generation.".to_string(),
            reload_safe: true,
            blocks_generation: true,
        },
        "approved" => DocumentTemplateDetailState {
            code: "approved",
            label: "Approved",
            message: "Template is approved and waiting for activation.".to_string(),
            reload_safe: true,
            blocks_generation: true,
        },
        "rejected" => DocumentTemplateDetailState {
            code: "rejected",
            label: "Rejected",
            message: "Template was rejected and must be revised before approval.".to_string(),
            reload_safe: true,
            blocks_generation: true,
        },
        "disabled" | "retired" => DocumentTemplateDetailState {
            code: "disabled",
            label: "Disabled",
            message: "Template is disabled and cannot generate production documents.".to_string(),
            reload_safe: true,
            blocks_generation: true,
        },
        "archived" => DocumentTemplateDetailState {
            code: "archived",
            label: "Archived",
            message: "Template is archived and remains visible for audit and generated-document lineage.".to_string(),
            reload_safe: true,
            blocks_generation: true,
        },
        _ => DocumentTemplateDetailState {
            code: "unknown",
            label: "Review required",
            message: "Template status is not recognized and generation is blocked until reviewed."
                .to_string(),
            reload_safe: true,
            blocks_generation: true,
        },
    }
}

fn document_template_detail_response(
    company_name: &str,
    branch: Option<&str>,
    template_id: &str,
    version: Option<&str>,
    scoped_templates: &[DocumentTemplateScopedLibraryRecord],
) -> Result<DocumentTemplateDetailResponse, &'static str> {
    let template_id = template_id.trim();
    if template_id.is_empty() {
        return Err("document_template_detail_id_required");
    }

    let requested_version = version.map(str::trim).filter(|value| !value.is_empty());
    if requested_version.is_some_and(|value| {
        !value.starts_with('v')
            || value
                .trim_start_matches('v')
                .parse::<u32>()
                .map(|version| version == 0)
                .unwrap_or(true)
    }) {
        return Ok(document_template_detail_error_response(
            company_name,
            branch,
            template_id,
            "invalid_version",
        ));
    }

    let template = scoped_templates
        .iter()
        .find(|record| {
            record.template.id == template_id
                && document_template_scope_matches(
                    company_name,
                    branch,
                    &record.company_name,
                    record.branch.as_deref(),
                )
                .unwrap_or(false)
        })
        .map(|record| record.template.clone());

    let invalid_version = template
        .as_ref()
        .zip(requested_version)
        .is_some_and(|(template, version)| template.version.trim() != version);
    if invalid_version {
        return Ok(document_template_detail_error_response(
            company_name,
            branch,
            template_id,
            "invalid_version",
        ));
    }

    let Some(template) = template else {
        return Ok(document_template_detail_error_response(
            company_name,
            branch,
            template_id,
            "not_found",
        ));
    };

    let draft = document_template_seed_draft(template_id).unwrap_or_default();
    let preview = Some(render_document_template_preview_sample(
        template_id,
        &draft,
        &document_template_sample_preview_data(&template.document_type).unwrap_or_default(),
        DocumentTemplateRecipientMode::Internal,
    ));
    let version = DocumentTemplateVersionRecord {
        template_id: template.id.clone(),
        version: template.version.clone(),
        previous_version: None,
        created_at: "pending_persisted_timestamp",
        actor: "base_seed",
        change_summary: "Base seed version".to_string(),
        draft: draft.clone(),
    };
    let dependencies = document_template_dependency_inspector(template_id, &draft, None, &[], &[]);
    let routes = document_template_detail_routes(template_id);

    Ok(DocumentTemplateDetailResponse {
        template_id: template_id.to_string(),
        state: document_template_detail_state(Some(&template), false),
        scope: DocumentTemplateDetailScope {
            company_name: company_name.trim().to_string(),
            branch: branch.map(str::to_string),
            customer: template.customer.clone(),
            carrier: template.carrier.clone(),
            template_type: Some(template.document_type.clone()),
        },
        editor: DocumentTemplateEditorResponse {
            template_id: template_id.to_string(),
            draft,
            sections: document_template_editor_sections(),
        },
        preview,
        versions: vec![version],
        variable_registry: document_template_merge_field_catalog(),
        data_source_contracts: document_template_data_source_contracts(),
        dependencies,
        required_documents: DocumentTemplateRequiredDocumentWorkflowListResponse {
            template_id: template_id.to_string(),
            workflows: Vec::new(),
        },
        usage: DocumentTemplateUsageHistoryResponse {
            template_id: template_id.to_string(),
            usage: Vec::new(),
        },
        linked_generated_documents: Vec::new(),
        audit: vec![DocumentTemplateDetailAuditEntry {
            operation: "document_template_detail_viewed",
            route: routes.detail_route.clone(),
            actor: "current_user",
            timestamp: "pending_persisted_timestamp",
            redacted: true,
        }],
        routes,
        template: Some(template),
    })
}

fn document_template_detail_error_response(
    company_name: &str,
    branch: Option<&str>,
    template_id: &str,
    code: &'static str,
) -> DocumentTemplateDetailResponse {
    let state = document_template_detail_state(None, code == "invalid_version");
    let routes = document_template_detail_routes(template_id);
    DocumentTemplateDetailResponse {
        template_id: template_id.trim().to_string(),
        template: None,
        state,
        scope: DocumentTemplateDetailScope {
            company_name: company_name.trim().to_string(),
            branch: branch.map(str::to_string),
            customer: None,
            carrier: None,
            template_type: None,
        },
        editor: DocumentTemplateEditorResponse {
            template_id: template_id.trim().to_string(),
            draft: DocumentTemplateEditorDraft::default(),
            sections: document_template_editor_sections(),
        },
        preview: None,
        versions: Vec::new(),
        variable_registry: document_template_merge_field_catalog(),
        data_source_contracts: document_template_data_source_contracts(),
        dependencies: DocumentTemplateDependencyInspectorResponse {
            template_id: template_id.trim().to_string(),
            dependencies: Vec::new(),
            blocking_component_ids: Vec::new(),
        },
        required_documents: DocumentTemplateRequiredDocumentWorkflowListResponse {
            template_id: template_id.trim().to_string(),
            workflows: Vec::new(),
        },
        usage: DocumentTemplateUsageHistoryResponse {
            template_id: template_id.trim().to_string(),
            usage: Vec::new(),
        },
        linked_generated_documents: Vec::new(),
        audit: Vec::new(),
        routes,
    }
}

fn document_template_attachment_bundle_generate(
    request: DocumentTemplateAttachmentBundleRequest,
    correlation_id: Option<&str>,
) -> Result<DocumentTemplateAttachmentBundleResponse, &'static str> {
    let load_id = request.load_id.trim();
    if load_id.is_empty() {
        return Err("document_template_attachment_bundle_load_required");
    }
    let package_name = request.package_name.trim();
    if package_name.is_empty() {
        return Err("document_template_attachment_bundle_name_required");
    }
    let requested_by = request.requested_by.trim();
    if requested_by.is_empty() {
        return Err("document_template_attachment_bundle_actor_required");
    }
    if request.items.is_empty() {
        return Err("document_template_attachment_bundle_item_required");
    }

    let mut items = request
        .items
        .into_iter()
        .map(document_template_attachment_bundle_item)
        .collect::<Result<Vec<_>, _>>()?;
    items.sort_by_key(|item| item.package_order);

    let document_ids = items
        .iter()
        .map(|item| item.document_id.clone())
        .collect::<Vec<_>>();
    let template_ids = items
        .iter()
        .filter_map(|item| item.template_id.clone())
        .collect::<Vec<_>>();
    let package_id = format!("dtbundle-{}", Uuid::new_v4());

    Ok(DocumentTemplateAttachmentBundleResponse {
        package_id: package_id.clone(),
        package_name: package_name.to_string(),
        load_id: load_id.to_string(),
        requested_by: requested_by.to_string(),
        item_count: items.len(),
        content_type: "application/zip",
        disposition: "attachment",
        items,
        audit_event: DocumentTemplateAttachmentBundleAuditEvent {
            operation: "document_template_attachment_bundle_generated",
            package_id,
            load_id: load_id.to_string(),
            document_ids,
            template_ids,
            requested_by: requested_by.to_string(),
            correlation_id: correlation_id
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
        },
    })
}

fn document_template_attachment_bundle_item(
    item: DocumentTemplateAttachmentBundleItemRequest,
) -> Result<DocumentTemplateAttachmentBundleItem, &'static str> {
    let item_type = normalize_document_template_attachment_bundle_item_type(&item.item_type)?;
    let document_id = item.document_id.trim();
    if document_id.is_empty() {
        return Err("document_template_attachment_bundle_document_required");
    }
    let file_name = item.file_name.trim();
    if file_name.is_empty() {
        return Err("document_template_attachment_bundle_file_name_required");
    }
    let document_type = item.document_type.trim();
    if document_type.is_empty() {
        return Err("document_template_attachment_bundle_document_type_required");
    }
    let content_type = item.content_type.trim();
    if content_type.is_empty() {
        return Err("document_template_attachment_bundle_content_type_required");
    }

    let template_id = item
        .template_id
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let template_version = item
        .template_version
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    if item_type == "generated_template" && (template_id.is_none() || template_version.is_none()) {
        return Err("document_template_attachment_bundle_template_required");
    }

    Ok(DocumentTemplateAttachmentBundleItem {
        package_order: item.package_order,
        item_type: item_type.to_string(),
        template_id,
        template_version,
        document_id: document_id.to_string(),
        file_name: file_name.to_string(),
        document_type: document_type.to_string(),
        content_type: content_type.to_string(),
    })
}

fn normalize_document_template_attachment_bundle_item_type(
    item_type: &str,
) -> Result<&'static str, &'static str> {
    match item_type.trim() {
        "generated_template" => Ok("generated_template"),
        "existing_document" => Ok("existing_document"),
        _ => Err("invalid_document_template_attachment_bundle_item_type"),
    }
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
            backup_owner: None,
            reviewer: None,
            approver: None,
            updated_at: "pending_persisted_timestamp".to_string(),
            usage_count: 0,
            customer: None,
            carrier: None,
            branch: None,
            approval_state: Some("pending".to_string()),
            assignment_health: None,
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
    document_template_archive_dependency_check_with_shared_components(template_id, mappings, &[])
}

fn document_template_archive_dependency_check_with_shared_components(
    template_id: &str,
    mappings: &[DocumentTemplateRequiredDocumentMapping],
    dependencies: &[DocumentTemplateDependencyRecord],
) -> DocumentTemplateArchiveDependencyCheckResponse {
    let template_id = template_id.trim();
    let blocking_workflows = mappings
        .iter()
        .filter(|mapping| mapping.template_id == template_id && mapping.active && mapping.required)
        .cloned()
        .collect::<Vec<_>>();
    let blocking_dependencies = dependencies
        .iter()
        .filter(|dependency| {
            dependency.template_id == template_id && dependency.active && dependency.blocking
        })
        .cloned()
        .collect::<Vec<_>>();

    DocumentTemplateArchiveDependencyCheckResponse {
        template_id: template_id.to_string(),
        blocked: !blocking_workflows.is_empty() || !blocking_dependencies.is_empty(),
        blocking_workflows,
        blocking_dependencies,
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

fn document_template_dependency_inspector(
    template_id: &str,
    draft: &DocumentTemplateEditorDraft,
    branding: Option<&DocumentTemplateBrandingRecord>,
    assignments: &[DocumentTemplateAssignmentRecord],
    mappings: &[DocumentTemplateRequiredDocumentMapping],
) -> DocumentTemplateDependencyInspectorResponse {
    let template_id = template_id.trim();
    let mut dependencies = Vec::new();

    for section in &draft.legal_sections {
        document_template_push_dependency(
            &mut dependencies,
            template_id,
            "legal_clause",
            &format!("{}:{}", section.section_type.trim(), section.version.trim()),
            &section.label,
            "legal_sections",
            section
                .approval_status
                .as_deref()
                .is_some_and(|status| status.trim() == "approved"),
        );
    }

    if let Some(branding) = branding {
        if !branding.legal_name.trim().is_empty() || !branding.logo_url.trim().is_empty() {
            document_template_push_dependency(
                &mut dependencies,
                template_id,
                "branding_block",
                &format!("company_branding:{}", branding.legal_name.trim()),
                "Company branding",
                "branding",
                branding.identity_status.trim() == "current",
            );
        }
    }

    for field in document_template_merge_fields_used(draft) {
        let group = field
            .split_once('.')
            .map(|(group, _)| group)
            .unwrap_or(field.as_str());
        document_template_push_dependency(
            &mut dependencies,
            template_id,
            "merge_field_set",
            &format!("merge_fields:{group}"),
            &format!("{} fields", labelize_component(group)),
            "merge_fields",
            true,
        );
    }

    for assignment in assignments
        .iter()
        .filter(|assignment| assignment.template_id == template_id)
    {
        document_template_push_dependency(
            &mut dependencies,
            template_id,
            "assignment_rule",
            &assignment.assignment_id,
            "Default assignment",
            "assignments",
            assignment.active,
        );
        if let Some(customer_id) = assignment.criteria.customer_id.as_deref() {
            document_template_push_dependency(
                &mut dependencies,
                template_id,
                "customer_rule",
                customer_id,
                "Customer assignment rule",
                "assignments",
                assignment.active,
            );
        }
    }

    for mapping in mappings
        .iter()
        .filter(|mapping| mapping.template_id == template_id)
    {
        if let Some(customer_rule) = mapping.customer_rule.as_deref() {
            document_template_push_dependency(
                &mut dependencies,
                template_id,
                "customer_rule",
                customer_rule,
                &mapping.workflow_name,
                "required_document_workflows",
                mapping.active,
            );
        }
    }

    let blocking_component_ids = dependencies
        .iter()
        .filter(|dependency| dependency.active && dependency.blocking)
        .map(|dependency| dependency.component_id.clone())
        .collect();

    DocumentTemplateDependencyInspectorResponse {
        template_id: template_id.to_string(),
        dependencies,
        blocking_component_ids,
    }
}

fn document_template_push_dependency(
    dependencies: &mut Vec<DocumentTemplateDependencyRecord>,
    template_id: &str,
    component_type: &str,
    component_id: &str,
    label: &str,
    source: &str,
    active: bool,
) {
    let component_id = component_id.trim();
    if component_id.is_empty()
        || dependencies.iter().any(|dependency| {
            dependency.template_id == template_id
                && dependency.component_type == component_type
                && dependency.component_id == component_id
        })
    {
        return;
    }

    dependencies.push(DocumentTemplateDependencyRecord {
        dependency_id: format!("{template_id}:{component_type}:{component_id}"),
        template_id: template_id.to_string(),
        component_type: component_type.to_string(),
        component_id: component_id.to_string(),
        label: label.trim().to_string(),
        source: source.to_string(),
        active,
        blocking: active,
    });
}

fn validate_document_template_shared_component_edit(
    component_id: &str,
    dependencies: &[DocumentTemplateDependencyRecord],
) -> Result<(), &'static str> {
    let component_id = component_id.trim();
    if dependencies.iter().any(|dependency| {
        dependency.component_id == component_id && dependency.active && dependency.blocking
    }) {
        Err("document_template_shared_component_has_active_dependencies")
    } else {
        Ok(())
    }
}

fn labelize_component(value: &str) -> String {
    let mut label = String::new();
    let mut capitalize_next = true;
    for ch in value.chars() {
        if matches!(ch, '_' | '-' | '.') {
            label.push(' ');
            capitalize_next = true;
        } else if capitalize_next {
            label.push(ch.to_ascii_uppercase());
            capitalize_next = false;
        } else {
            label.push(ch);
        }
    }
    label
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

fn document_template_usage_analytics(
    template_id: &str,
    period: Option<&str>,
    usage: &[DocumentTemplateUsageRecord],
    observability: &[DocumentTemplateObservabilityEvent],
    templates: &[DocumentTemplateLibraryRecord],
) -> Result<DocumentTemplateUsageAnalyticsResponse, &'static str> {
    let template_id = template_id.trim();
    if template_id.is_empty() {
        return Err("document_template_analytics_template_required");
    }

    let usage_events = usage
        .iter()
        .filter(|record| record.template_id == template_id)
        .count();
    let generated_document_count = usage
        .iter()
        .filter(|record| record.template_id == template_id)
        .map(|record| record.generated_document_id.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect::<std::collections::HashSet<_>>()
        .len();
    let related_events = observability
        .iter()
        .filter(|event| event.template_id == template_id)
        .collect::<Vec<_>>();
    let failed_generations = related_events
        .iter()
        .filter(|event| event.operation.contains("generate") && event.result == "failure")
        .count();
    let render_errors = related_events
        .iter()
        .filter(|event| {
            event
                .failure_reason
                .as_deref()
                .is_some_and(|reason| reason.contains("render"))
        })
        .count();
    let output_validation_failures = related_events
        .iter()
        .filter(|event| event.output_validation_failed)
        .count();
    let approval_delays = related_events
        .iter()
        .filter_map(|event| event.approval_delay_minutes)
        .collect::<Vec<_>>();
    let average_approval_cycle_minutes = if approval_delays.is_empty() {
        None
    } else {
        Some(approval_delays.iter().sum::<u64>() / approval_delays.len() as u64)
    };
    let override_frequency = related_events
        .iter()
        .filter(|event| event.operation.contains("override"))
        .count();
    let stale_template_count = templates
        .iter()
        .filter(|template| matches!(template.status.trim(), "draft" | "disabled" | "archived"))
        .count();
    let mut most_used_templates = templates
        .iter()
        .filter(|template| template.usage_count > 0)
        .map(|template| {
            (
                template.usage_count,
                template.template_name.trim().to_string(),
                template.id.trim().to_string(),
            )
        })
        .collect::<Vec<_>>();
    most_used_templates.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| left.1.cmp(&right.1))
            .then_with(|| left.2.cmp(&right.2))
    });

    let empty = usage_events == 0
        && generated_document_count == 0
        && related_events.is_empty()
        && templates.is_empty();

    Ok(DocumentTemplateUsageAnalyticsResponse {
        template_id: template_id.to_string(),
        period: period
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("all_time")
            .to_string(),
        generated_document_count,
        usage_events,
        failed_generations,
        render_errors,
        output_validation_failures,
        stale_template_count,
        override_frequency,
        average_approval_cycle_minutes,
        most_used_templates: most_used_templates
            .into_iter()
            .take(5)
            .map(|(_, name, id)| format!("{name} ({id})"))
            .collect(),
        redacted_for_permissions: true,
        empty,
    })
}

fn document_template_duplicate_decision(
    decision: Option<DocumentTemplateDuplicateDecisionRequest>,
) -> Result<Option<&'static str>, &'static str> {
    let Some(decision) = decision else {
        return Ok(None);
    };
    let action = match decision.action.trim() {
        "merge" => "merge",
        "rename" => "rename",
        "disable" => "disable",
        "keep_separate" => "keep_separate",
        "" => return Err("document_template_duplicate_decision_required"),
        _ => return Err("invalid_document_template_duplicate_decision"),
    };
    if decision
        .reason
        .as_deref()
        .map(str::trim)
        .is_none_or(|reason| reason.is_empty())
    {
        return Err("document_template_duplicate_decision_reason_required");
    }
    Ok(Some(action))
}

fn document_template_scope_key(template: &DocumentTemplateLibraryRecord) -> String {
    [
        template.document_type.as_str(),
        template.customer.as_deref().unwrap_or("*"),
        template.carrier.as_deref().unwrap_or("*"),
        template.branch.as_deref().unwrap_or("*"),
    ]
    .into_iter()
    .map(|value| value.trim().to_ascii_lowercase())
    .collect::<Vec<_>>()
    .join("|")
}

fn document_template_assignment_scope_key(criteria: &DocumentTemplateAssignmentCriteria) -> String {
    let normalized = document_template_normalize_assignment_criteria(criteria.clone());
    [
        normalized.customer_id.as_deref().unwrap_or("*"),
        normalized.carrier_id.as_deref().unwrap_or("*"),
        normalized.load_type.as_deref().unwrap_or("*"),
        normalized.mode.as_deref().unwrap_or("*"),
        normalized.equipment.as_deref().unwrap_or("*"),
        normalized.branch.as_deref().unwrap_or("*"),
        normalized.service_type.as_deref().unwrap_or("*"),
        normalized.commodity.as_deref().unwrap_or("*"),
        normalized.lane.as_deref().unwrap_or("*"),
        normalized.compliance_profile.as_deref().unwrap_or("*"),
        normalized.effective_date.as_deref().unwrap_or("*"),
        normalized.document_type.as_deref().unwrap_or("*"),
    ]
    .join("|")
}

fn document_template_duplicate_review(
    request: DocumentTemplateDuplicateReviewRequest,
) -> Result<DocumentTemplateDuplicateReviewResponse, &'static str> {
    let decision_recorded = document_template_duplicate_decision(request.decision)?;
    let mut issues = Vec::new();

    let mut names: HashMap<String, Vec<String>> = HashMap::new();
    let mut scopes: HashMap<String, Vec<String>> = HashMap::new();
    for template in &request.templates {
        names
            .entry(template.template_name.trim().to_ascii_lowercase())
            .or_default()
            .push(template.id.clone());
        if template.status.trim().eq_ignore_ascii_case("active") {
            scopes
                .entry(document_template_scope_key(template))
                .or_default()
                .push(template.id.clone());
        }
    }
    for ids in names.values().filter(|ids| ids.len() > 1) {
        issues.push(DocumentTemplateDuplicateIssue {
            issue_type: "duplicate_name",
            record_ids: ids.clone(),
            message: "Template names must be unique in the company scope.".to_string(),
            blocking: true,
            route: "POST /api/document-templates/duplicate-candidates",
        });
    }
    for ids in scopes.values().filter(|ids| ids.len() > 1) {
        issues.push(DocumentTemplateDuplicateIssue {
            issue_type: "same_document_type_scope_conflict",
            record_ids: ids.clone(),
            message: "Only one active template may own the same document type and scope."
                .to_string(),
            blocking: true,
            route: "POST /api/document-templates/duplicate-candidates",
        });
    }

    let mut variables: HashMap<String, Vec<String>> = HashMap::new();
    for field in &request.merge_fields {
        variables
            .entry(field.value.trim().to_ascii_lowercase())
            .or_default()
            .push(format!("{}:v{}", field.value.trim(), field.version));
    }
    for ids in variables.values().filter(|ids| ids.len() > 1) {
        issues.push(DocumentTemplateDuplicateIssue {
            issue_type: "duplicate_variable",
            record_ids: ids.clone(),
            message: "Merge-field variables must not be duplicated across active catalog entries."
                .to_string(),
            blocking: true,
            route: "POST /api/document-templates/duplicate-candidates",
        });
    }

    let mut assignment_scopes: HashMap<String, Vec<String>> = HashMap::new();
    for assignment in request
        .assignments
        .iter()
        .filter(|assignment| assignment.active)
    {
        assignment_scopes
            .entry(document_template_assignment_scope_key(&assignment.criteria))
            .or_default()
            .push(format!(
                "{}:{}",
                assignment.assignment_id, assignment.template_id
            ));
    }
    for ids in assignment_scopes.values().filter(|ids| ids.len() > 1) {
        issues.push(DocumentTemplateDuplicateIssue {
            issue_type: "conflicting_selection_rule",
            record_ids: ids.clone(),
            message: "Active assignment rules cannot select multiple templates for the same scope."
                .to_string(),
            blocking: true,
            route: "POST /api/document-templates/duplicate-candidates",
        });
    }

    Ok(DocumentTemplateDuplicateReviewResponse {
        total_templates: request.templates.len(),
        release_blocked: issues.iter().any(|issue| issue.blocking) && decision_recorded.is_none(),
        issues,
        allowed_decisions: vec!["merge", "rename", "disable", "keep_separate"],
        decision_recorded,
        audit_operation: "document_template_duplicate_reviewed",
    })
}

fn document_template_legal_issue(
    code: &'static str,
    message: impl Into<String>,
    fix_guidance: &'static str,
) -> DocumentTemplateLegalBrandIssue {
    DocumentTemplateLegalBrandIssue {
        code,
        message: message.into(),
        blocks_publish: true,
        fix_guidance,
    }
}

fn document_template_legal_brand_compliance(
    template_id: &str,
    request: DocumentTemplateLegalBrandComplianceRequest,
) -> Result<DocumentTemplateLegalBrandComplianceResponse, &'static str> {
    let template_id = template_id.trim();
    if template_id.is_empty() {
        return Err("document_template_legal_brand_template_required");
    }
    let template_type = request.template_type.trim().to_ascii_lowercase();
    let draft = request.draft;
    let mut issues = Vec::new();

    let logo = draft
        .logo_url
        .as_deref()
        .or_else(|| {
            request
                .branding
                .as_ref()
                .map(|branding| branding.logo_url.as_str())
        })
        .map(str::trim)
        .unwrap_or_default();
    if logo.is_empty() || logo.contains("placeholder") {
        issues.push(document_template_legal_issue(
            "document_template_approved_logo_required",
            "Approved logo is required before publish.",
            "Attach an approved company logo or inherit current company branding.",
        ));
    }
    if request.branding.as_ref().is_none_or(|branding| {
        !branding
            .identity_status
            .trim()
            .eq_ignore_ascii_case("current")
    }) {
        issues.push(document_template_legal_issue(
            "document_template_brand_identity_current_required",
            "Brand identity must be current.",
            "Refresh company branding before publishing the template.",
        ));
    }
    if draft.terms.trim().is_empty() {
        issues.push(document_template_legal_issue(
            "document_template_legal_terms_required",
            "Legal terms are required.",
            "Add approved legal terms for the document type.",
        ));
    }
    if draft.footer.trim().is_empty()
        || request.branding.as_ref().is_some_and(|branding| {
            !draft
                .footer
                .to_ascii_lowercase()
                .contains(&branding.legal_name.to_ascii_lowercase())
        })
    {
        issues.push(document_template_legal_issue(
            "document_template_required_footer_block_missing",
            "Required footer block is missing or does not include the legal company name.",
            "Add the approved footer block with legal name and remittance identity.",
        ));
    }
    if draft.legal_sections.iter().all(|section| {
        section.body.trim().is_empty()
            || !section
                .approval_status
                .as_deref()
                .is_some_and(|status| status.trim().eq_ignore_ascii_case("approved"))
    }) {
        issues.push(document_template_legal_issue(
            "document_template_approved_disclaimer_required",
            "An approved disclaimer or legal section is required.",
            "Attach an approved legal section before publish.",
        ));
    }
    if draft
        .signature_blocks
        .iter()
        .filter(|signature| signature.required)
        .count()
        == 0
    {
        issues.push(document_template_legal_issue(
            "document_template_signature_clause_required",
            "At least one required signature clause is required.",
            "Add the required signer role and label.",
        ));
    }
    if template_type.contains("customer")
        && request
            .customer_legal_language
            .as_deref()
            .map(str::trim)
            .is_none_or(|language| language.is_empty())
    {
        issues.push(document_template_legal_issue(
            "document_template_customer_legal_language_required",
            "Customer-specific legal language is required for customer-facing templates.",
            "Select the approved customer legal language for this scope.",
        ));
    }
    let unsafe_markup = [
        draft.template_body.as_str(),
        draft.header.as_str(),
        draft.footer.as_str(),
        draft.terms.as_str(),
    ]
    .iter()
    .any(|value| {
        let value = value.to_ascii_lowercase();
        value.contains("<script") || value.contains("style=")
    });
    if unsafe_markup {
        issues.push(document_template_legal_issue(
            "document_template_brand_safe_formatting_required",
            "Brand-safe formatting cannot include scripts or inline style attributes.",
            "Remove unsafe markup and use approved editor controls.",
        ));
    }

    Ok(DocumentTemplateLegalBrandComplianceResponse {
        template_id: template_id.to_string(),
        valid: issues.is_empty(),
        publish_blocked: !issues.is_empty(),
        issues,
        audit_operation: "document_template_legal_brand_validated",
    })
}

fn document_template_supported_timezone(value: &str) -> bool {
    matches!(
        value.trim(),
        "UTC" | "America/Chicago" | "America/New_York" | "America/Denver" | "America/Los_Angeles"
    )
}

fn document_template_format_currency_cents(cents: i64, currency: &str) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let absolute = cents.abs();
    let symbol = match currency {
        "CAD" => "CA$",
        _ => "$",
    };
    format!(
        "{sign}{symbol}{}.{:02} {currency}",
        absolute / 100,
        absolute % 100
    )
}

fn document_template_format_phone(value: &str) -> Option<String> {
    let digits = value
        .chars()
        .filter(|ch| ch.is_ascii_digit())
        .collect::<String>();
    if digits.len() == 10 {
        Some(format!(
            "({}) {}-{}",
            &digits[0..3],
            &digits[3..6],
            &digits[6..10]
        ))
    } else {
        None
    }
}

fn document_template_localization_preview(
    template_id: &str,
    request: DocumentTemplateLocalizationPreviewRequest,
) -> Result<DocumentTemplateLocalizationPreviewResponse, &'static str> {
    let template_id = template_id.trim();
    if template_id.is_empty() {
        return Err("document_template_localization_template_required");
    }
    let mut blockers = Vec::new();
    let locale = match request.locale.as_deref().map(str::trim).unwrap_or("en-US") {
        "en-US" | "en-CA" | "es-US" => request
            .locale
            .as_deref()
            .map(str::trim)
            .unwrap_or("en-US")
            .to_string(),
        _ => {
            blockers.push("document_template_locale_fallback_applied");
            "en-US".to_string()
        }
    };
    let timezone = request
        .timezone
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("UTC");
    if !document_template_supported_timezone(timezone) {
        blockers.push("invalid_document_template_timezone");
    }
    if (request.appointment_start_utc.is_some() || request.appointment_end_utc.is_some())
        && timezone == "UTC"
    {
        blockers.push("document_template_appointment_timezone_required");
    }
    let currency = match request.currency.as_deref().map(str::trim).unwrap_or("USD") {
        "USD" | "CAD" => request
            .currency
            .as_deref()
            .map(str::trim)
            .unwrap_or("USD")
            .to_string(),
        _ => {
            blockers.push("invalid_document_template_currency");
            "USD".to_string()
        }
    };
    let unit_system = match request
        .unit_system
        .as_deref()
        .map(str::trim)
        .unwrap_or("imperial")
    {
        "imperial" | "metric" => request
            .unit_system
            .as_deref()
            .map(str::trim)
            .unwrap_or("imperial")
            .to_string(),
        _ => {
            blockers.push("invalid_document_template_unit_system");
            "imperial".to_string()
        }
    };
    let formatted_time_window = match (
        request.appointment_start_utc.as_deref().map(str::trim),
        request.appointment_end_utc.as_deref().map(str::trim),
    ) {
        (Some(start), Some(end)) if !start.is_empty() && !end.is_empty() => {
            Some(format!("{start} to {end} {timezone}"))
        }
        _ => None,
    };
    let formatted_date = request
        .appointment_start_utc
        .as_deref()
        .and_then(|value| value.split('T').next())
        .map(str::to_string);
    let formatted_distance = request.distance_miles.map(|miles| {
        if unit_system == "metric" {
            format!("{:.1} km", miles * 1.609_344)
        } else {
            format!("{:.1} mi", miles)
        }
    });

    Ok(DocumentTemplateLocalizationPreviewResponse {
        template_id: template_id.to_string(),
        locale,
        timezone: timezone.to_string(),
        currency: currency.clone(),
        unit_system,
        formatted_date,
        formatted_time_window,
        formatted_currency: request
            .amount_cents
            .map(|cents| document_template_format_currency_cents(cents, &currency)),
        formatted_distance,
        formatted_address: request
            .address
            .map(|address| address.trim().replace("  ", " "))
            .filter(|address| !address.is_empty()),
        formatted_phone: request
            .phone
            .as_deref()
            .and_then(document_template_format_phone),
        blockers,
    })
}

fn document_template_release_policy_item(
    key: &'static str,
    route: &'static str,
    required_permission: &'static str,
    required_states: Vec<&'static str>,
    blocked_conditions: Vec<&'static str>,
) -> DocumentTemplateReleasePolicyItem {
    DocumentTemplateReleasePolicyItem {
        key,
        route,
        required_permission,
        required_states,
        blocked_conditions,
    }
}

fn document_template_route_failure_matrix() -> DocumentTemplateRouteFailureMatrixResponse {
    DocumentTemplateRouteFailureMatrixResponse {
        routes: vec![
            document_template_release_policy_item(
                "list",
                "GET /api/document-templates",
                "document_templates.view",
                vec!["empty", "loading", "degraded", "unauthorized", "forbidden"],
                vec!["server_failure", "unavailable", "stale_source"],
            ),
            document_template_release_policy_item(
                "detail",
                "GET /api/document-templates/:template_id",
                "document_templates.view",
                vec!["not_found", "invalid_version", "disabled", "archived"],
                vec!["permission_denial", "blank_screen"],
            ),
            document_template_release_policy_item(
                "create",
                "POST /api/document-templates",
                "document_templates.create",
                vec!["validation_failure", "conflict", "forbidden"],
                vec!["missing_csrf", "missing_idempotency"],
            ),
            document_template_release_policy_item(
                "edit",
                "PUT /api/document-templates/:template_id/editor",
                "document_templates.edit",
                vec!["loading", "validation_failure", "conflict", "stale-source"],
                vec!["unsafe_action_enabled", "blank_editor"],
            ),
            document_template_release_policy_item(
                "validate",
                "POST /api/document-templates/:template_id/merge-fields/validate",
                "document_templates.view",
                vec!["validation_failure", "missing_fields", "unsupported_fields"],
                vec!["silent_validation_failure", "raw_error"],
            ),
            document_template_release_policy_item(
                "preview",
                "POST /api/document-templates/:template_id/preview",
                "document_templates.view",
                vec!["render_failure", "missing_data", "sample_data"],
                vec!["blank_preview", "raw_error"],
            ),
            document_template_release_policy_item(
                "test_render",
                "POST /api/document-templates/:template_id/generate/pdf",
                "document_templates.test_render",
                vec!["render_failure", "page_overflow", "unavailable"],
                vec!["unsafe_retry", "blank_screen"],
            ),
            document_template_release_policy_item(
                "approve",
                "POST /api/document-templates/:template_id/approval",
                "document_templates.approve",
                vec!["forbidden", "conflict", "missing_reason"],
                vec!["approval_without_evidence", "missing_audit"],
            ),
            document_template_release_policy_item(
                "publish",
                "POST /api/document-templates/:template_id/state",
                "document_templates.publish",
                vec!["validation_failure", "conflict", "forbidden"],
                vec!["unsafe_action_enabled", "missing_retry"],
            ),
            document_template_release_policy_item(
                "disable",
                "POST /api/document-templates/:template_id/state",
                "document_templates.disable",
                vec!["forbidden", "conflict", "active_dependencies"],
                vec!["unsafe_action_enabled", "missing_impact_review"],
            ),
            document_template_release_policy_item(
                "archive",
                "POST /api/document-templates/:template_id/state",
                "document_templates.archive",
                vec!["forbidden", "conflict", "active_dependencies"],
                vec!["unsafe_action_enabled", "missing_impact_review"],
            ),
            document_template_release_policy_item(
                "rollback",
                "POST /api/document-templates/:template_id/rollback",
                "document_templates.rollback",
                vec!["forbidden", "conflict", "stale-source"],
                vec!["missing_impact_review", "missing_audit"],
            ),
            document_template_release_policy_item(
                "import",
                "POST /api/document-templates/import",
                "document_templates.import",
                vec!["validation_failure", "conflict", "unsupported_package"],
                vec!["secret_leak", "missing_audit"],
            ),
            document_template_release_policy_item(
                "export",
                "POST /api/document-templates/:template_id/export",
                "document_templates.export",
                vec!["forbidden", "unavailable", "redaction_required"],
                vec!["unredacted_sensitive_data", "missing_audit"],
            ),
            document_template_release_policy_item(
                "usage_analytics",
                "GET /api/document-templates/:template_id/analytics",
                "document_templates.analytics",
                vec!["empty", "loading", "degraded", "forbidden"],
                vec!["unredacted_analytics", "blank_screen"],
            ),
            document_template_release_policy_item(
                "selection",
                "POST /api/document-templates/assignments/resolve",
                "document_templates.view",
                vec!["missing_template", "fallback_selection", "override_blocked"],
                vec!["silent_selection_failure"],
            ),
        ],
        covered_states: vec![
            "empty",
            "loading",
            "degraded",
            "unauthorized",
            "forbidden",
            "validation failure",
            "conflict",
            "render failure",
            "server failure",
            "unavailable",
            "stale-source",
        ],
        retry_behavior: "retry available for safe reads and disabled for unsafe mutations",
        permission_denial: "document_template_permission_forbidden",
        no_blank_screen: true,
    }
}

fn document_template_visual_contract() -> DocumentTemplateVisualContractResponse {
    DocumentTemplateVisualContractResponse {
        surfaces: vec![
            document_template_release_policy_item(
                "template_list",
                "/document-templates",
                "document_templates.view",
                vec!["desktop", "tablet", "selected", "empty", "error"],
                vec!["clipped_columns", "giant_empty_boxes", "raw_api_labels"],
            ),
            document_template_release_policy_item(
                "editor",
                "GET /api/document-templates/:template_id/editor",
                "document_templates.edit",
                vec!["keyboard_focus", "hover", "disabled", "loading"],
                vec!["overlapping_labels", "weak_outlines", "raw_variable_noise"],
            ),
            document_template_release_policy_item(
                "preview_validation_versions_usage_actions",
                "POST /api/document-templates/:template_id/preview",
                "document_templates.view",
                vec![
                    "preview",
                    "validation",
                    "version_history",
                    "approval_workflow",
                    "usage_panel",
                ],
                vec!["inconsistent_buttons", "html_looking_links", "blank_screen"],
            ),
        ],
        required_viewports: vec![
            "desktop",
            "tablet",
            "keyboard focus",
            "hover",
            "disabled",
            "loading",
            "selected",
            "error",
        ],
        forbidden_ui_states: vec![
            "raw API labels",
            "raw variable noise",
            "weak outlines",
            "giant empty boxes",
            "clipped columns",
            "overlapping labels",
            "inconsistent buttons",
            "HTML-looking links",
        ],
        no_raw_api_labels: true,
    }
}

fn document_template_accessibility_contract() -> DocumentTemplateAccessibilityContractResponse {
    DocumentTemplateAccessibilityContractResponse {
        workflows: vec![
            document_template_release_policy_item(
                "keyboard_editor",
                "GET /api/document-templates/:template_id/editor",
                "document_templates.edit",
                vec!["keyboard-only workflow", "focus order", "focus indicators"],
                vec!["focus_trap_missing", "unlabeled_control"],
            ),
            document_template_release_policy_item(
                "preview_validation_approval",
                "POST /api/document-templates/:template_id/preview",
                "document_templates.view",
                vec![
                    "preview",
                    "validation messages",
                    "approval modals",
                    "version history",
                ],
                vec!["contrast_failure", "screen_reader_message_missing"],
            ),
            document_template_release_policy_item(
                "import_export_rollback_actions",
                "POST /api/document-templates/:template_id/impact-review",
                "document_templates.rollback",
                vec![
                    "import/export",
                    "rollback review",
                    "action buttons",
                    "disabled states",
                ],
                vec![
                    "confirmation_dialog_unlabeled",
                    "inaccessible_disabled_action",
                ],
            ),
        ],
        required_checks: vec![
            "accessible names",
            "focus order",
            "focus indicators",
            "contrast compliance",
            "reduced-motion behavior",
            "semantic labels",
            "screen-reader-friendly validation messages",
        ],
        screen_reader_validation: "validation messages announce field, problem, and fix guidance",
        no_inaccessible_actions: true,
    }
}

fn document_template_post_deploy_smoke_contract() -> DocumentTemplatePostDeploySmokeResponse {
    DocumentTemplatePostDeploySmokeResponse {
        routes: vec![
            "/document-templates",
            "GET /api/auth/session",
            "GET /api/document-templates",
            "GET /api/document-templates/:template_id",
            "POST /api/document-templates",
            "POST /api/document-templates/:template_id/preview",
            "POST /api/document-templates/:template_id/merge-fields/validate",
            "POST /api/document-templates/:template_id/approval",
            "POST /api/document-templates/:template_id/state",
            "POST /api/document-templates/:template_id/export",
            "GET /api/document-templates/:template_id/analytics",
        ],
        required_evidence: vec![
            "environment",
            "image tag",
            "tested user",
            "route coverage",
            "loading Doc Templates",
            "filtering views",
            "opening detail",
            "creating draft",
            "preview render",
            "validation",
            "approval",
            "disable",
            "export",
            "degraded state",
            "no blank screen",
            "unresolved blocker notes",
        ],
        blocker_checks: vec![
            "smoke script pass",
            "smoke script failure",
            "missing evidence",
            "stale evidence",
            "route coverage mismatch",
            "release blocker reporting",
        ],
        stale_evidence_error: "document_template_post_deploy_smoke_stale",
    }
}

fn document_template_production_gate_required_evidence() -> Vec<&'static str> {
    vec![
        "route documentation",
        "permission tests",
        "render tests",
        "validation evidence",
        "approval evidence",
        "generated-document lineage",
        "legal/brand checks",
        "rollback evidence",
        "smoke coverage",
        "visual checks",
        "accessibility",
        "no demo data",
        "no raw API labels",
        "owner approval",
    ]
}

fn document_template_production_gate(
    request: DocumentTemplateProductionGateRequest,
) -> DocumentTemplateProductionGateResponse {
    let provided_evidence = request
        .evidence
        .into_iter()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    let required_evidence = document_template_production_gate_required_evidence();
    let missing_evidence = required_evidence
        .iter()
        .copied()
        .filter(|required| {
            !provided_evidence
                .iter()
                .any(|provided| provided == &required.to_ascii_lowercase())
        })
        .collect::<Vec<_>>();
    DocumentTemplateProductionGateResponse {
        required_evidence,
        provided_evidence,
        release_blocked: !missing_evidence.is_empty(),
        blocker_reason: (!missing_evidence.is_empty())
            .then_some("document_template_production_gate_evidence_missing"),
        missing_evidence,
    }
}

fn document_template_batch11_issue(
    code: &'static str,
    message: impl Into<String>,
    route: &'static str,
    blocks_publish: bool,
    blocks_generation: bool,
) -> DocumentTemplateBatch11Issue {
    DocumentTemplateBatch11Issue {
        code,
        message: message.into(),
        route,
        blocks_publish,
        blocks_generation,
    }
}

fn document_template_clause_reference_date(now: Option<&str>) -> Result<NaiveDate, &'static str> {
    now.map(parse_document_template_expiration_date)
        .transpose()
        .map(|date| date.unwrap_or_else(|| Utc::now().date_naive()))
}

fn document_template_clause_expired(
    clause: &DocumentTemplateClauseLibraryRecord,
    now: Option<&str>,
) -> Result<bool, &'static str> {
    let Some(expires_at) = clause.expires_at.as_deref() else {
        return Ok(false);
    };
    Ok(parse_document_template_expiration_date(expires_at)?
        < document_template_clause_reference_date(now)?)
}

fn document_template_clause_compatible(
    clause: &DocumentTemplateClauseLibraryRecord,
    template_type: &str,
) -> bool {
    let template_type = template_type.trim();
    clause.compatible_template_types.is_empty()
        || clause.compatible_template_types.iter().any(|value| {
            value.trim().eq_ignore_ascii_case(template_type)
                || value.trim().eq_ignore_ascii_case("custom")
        })
}

fn document_template_clause_library_review(
    clauses: Vec<DocumentTemplateClauseLibraryRecord>,
    now: Option<&str>,
) -> Result<DocumentTemplateClauseLibraryResponse, &'static str> {
    let mut issues = Vec::new();
    let mut blocked_clause_ids = Vec::new();
    let mut ids: HashMap<String, usize> = HashMap::new();
    for clause in &clauses {
        *ids.entry(clause.clause_id.trim().to_ascii_lowercase())
            .or_insert(0) += 1;
        let mut blocked = false;
        if clause.clause_id.trim().is_empty()
            || clause.label.trim().is_empty()
            || clause.body.trim().is_empty()
        {
            blocked = true;
            issues.push(document_template_batch11_issue(
                "document_template_clause_required_fields_missing",
                "Clause id, label, and body are required.",
                "POST /api/document-templates/clauses",
                true,
                false,
            ));
        }
        if clause.owner.trim().is_empty() {
            blocked = true;
            issues.push(document_template_batch11_issue(
                "document_template_clause_owner_required",
                "Reusable clauses must have an accountable owner.",
                "POST /api/document-templates/clauses",
                true,
                false,
            ));
        }
        if !matches!(
            clause.approval_state.trim(),
            "draft" | "pending" | "approved" | "rejected" | "deprecated"
        ) {
            blocked = true;
            issues.push(document_template_batch11_issue(
                "invalid_document_template_clause_approval_state",
                "Clause approval state must be draft, pending, approved, rejected, or deprecated.",
                "POST /api/document-templates/clauses",
                true,
                false,
            ));
        }
        if document_template_clause_expired(clause, now)? {
            blocked = true;
            issues.push(document_template_batch11_issue(
                "document_template_clause_expired",
                "Expired clauses cannot be inserted into production templates.",
                "POST /api/document-templates/clauses",
                true,
                true,
            ));
        }
        if blocked {
            blocked_clause_ids.push(clause.clause_id.trim().to_string());
        }
    }
    for (clause_id, count) in ids {
        if count > 1 {
            issues.push(document_template_batch11_issue(
                "document_template_clause_duplicate_id",
                format!("Clause id {clause_id} appears more than once."),
                "POST /api/document-templates/clauses",
                true,
                false,
            ));
            blocked_clause_ids.push(clause_id);
        }
    }
    blocked_clause_ids.sort();
    blocked_clause_ids.dedup();

    Ok(DocumentTemplateClauseLibraryResponse {
        clauses,
        blocked_clause_ids,
        issues,
        allowed_actions: vec!["create", "approve", "version", "insert"],
        audit_operation: "document_template_clause_library_reviewed",
    })
}

fn document_template_save_clause(
    request: DocumentTemplateClauseMutationRequest,
) -> Result<DocumentTemplateClauseMutationResponse, &'static str> {
    if request.clause.clause_id.trim().is_empty() {
        return Err("document_template_clause_id_required");
    }
    if request.clause.version.trim().is_empty() {
        return Err("document_template_clause_version_required");
    }
    if request.clause.body.trim().is_empty() {
        return Err("document_template_clause_body_required");
    }
    if request.clause.owner.trim().is_empty() {
        return Err("document_template_clause_owner_required");
    }
    if document_template_clause_expired(&request.clause, request.now.as_deref())? {
        return Err("document_template_clause_expired");
    }
    let operation = if request.clause.audit_history.is_empty() {
        "document_template_clause_created"
    } else {
        "document_template_clause_versioned"
    };
    if operation == "document_template_clause_versioned"
        && request
            .reason
            .as_deref()
            .map(str::trim)
            .is_none_or(str::is_empty)
    {
        return Err("document_template_clause_version_reason_required");
    }

    Ok(DocumentTemplateClauseMutationResponse {
        clause: request.clause,
        operation,
        versioned: operation == "document_template_clause_versioned",
        audit_operation: operation,
    })
}

fn document_template_approve_clause(
    request: DocumentTemplateClauseApprovalRequest,
) -> Result<DocumentTemplateClauseMutationResponse, &'static str> {
    let action = request.action.trim();
    if !matches!(action, "approve" | "reject") {
        return Err("invalid_document_template_clause_approval_action");
    }
    if request
        .reason
        .as_deref()
        .map(str::trim)
        .is_none_or(str::is_empty)
    {
        return Err("document_template_clause_approval_reason_required");
    }
    if document_template_clause_expired(&request.clause, request.now.as_deref())? {
        return Err("document_template_clause_expired");
    }
    let mut clause = request.clause;
    clause.approval_state = if action == "approve" {
        "approved".to_string()
    } else {
        "rejected".to_string()
    };

    Ok(DocumentTemplateClauseMutationResponse {
        clause,
        operation: if action == "approve" {
            "document_template_clause_approved"
        } else {
            "document_template_clause_rejected"
        },
        versioned: false,
        audit_operation: "document_template_clause_approval_recorded",
    })
}

fn document_template_insert_clause(
    template_id: &str,
    request: DocumentTemplateClauseInsertionRequest,
) -> Result<DocumentTemplateClauseInsertionResponse, &'static str> {
    let template_id = template_id.trim();
    if template_id.is_empty() {
        return Err("document_template_clause_insert_template_required");
    }
    let mut issues = Vec::new();
    if request.clause.approval_state.trim() != "approved" {
        issues.push(document_template_batch11_issue(
            "document_template_clause_unapproved",
            "Only approved clauses can be inserted into production templates.",
            "POST /api/document-templates/:template_id/clauses/insert",
            true,
            false,
        ));
    }
    if document_template_clause_expired(&request.clause, request.now.as_deref())? {
        issues.push(document_template_batch11_issue(
            "document_template_clause_expired",
            "Expired clauses are blocked from insertion.",
            "POST /api/document-templates/:template_id/clauses/insert",
            true,
            true,
        ));
    }
    if !document_template_clause_compatible(&request.clause, &request.template_type) {
        issues.push(document_template_batch11_issue(
            "document_template_clause_incompatible",
            "Clause compatibility does not match the selected template type.",
            "POST /api/document-templates/:template_id/clauses/insert",
            true,
            false,
        ));
    }
    if request.clause.restricted
        && request
            .reason
            .as_deref()
            .map(str::trim)
            .is_none_or(str::is_empty)
    {
        issues.push(document_template_batch11_issue(
            "document_template_restricted_clause_reason_required",
            "Restricted clauses require a reason before insertion.",
            "POST /api/document-templates/:template_id/clauses/insert",
            true,
            false,
        ));
    }

    let mut draft = request.draft;
    let inserted = issues.is_empty();
    if inserted {
        draft.legal_sections.push(DocumentTemplateLegalSection {
            section_type: request.clause.clause_type.trim().to_ascii_lowercase(),
            label: request.clause.label.trim().to_string(),
            body: request.clause.body.trim().to_string(),
            version: request.clause.version.trim().to_string(),
            approval_status: Some("approved".to_string()),
            expires_at: request.clause.expires_at.clone(),
        });
    }

    Ok(DocumentTemplateClauseInsertionResponse {
        template_id: template_id.to_string(),
        inserted,
        draft,
        issues,
        audit_operation: "document_template_clause_inserted",
    })
}

fn document_template_conditions_in_text(text: &str, conditions: &mut Vec<String>) {
    let mut rest = text;
    while let Some(start) = rest.find("[[if ") {
        let after_start = &rest[start + 5..];
        let Some(condition_end) = after_start.find("]]") else {
            break;
        };
        let condition = after_start[..condition_end].trim();
        if !condition.is_empty() && !conditions.iter().any(|value| value == condition) {
            conditions.push(condition.to_string());
        }
        rest = &after_start[condition_end + 2..];
    }
}

fn document_template_conditions_in_draft(draft: &DocumentTemplateEditorDraft) -> Vec<String> {
    let mut conditions = Vec::new();
    for text in document_template_draft_performance_texts(draft) {
        document_template_conditions_in_text(text, &mut conditions);
    }
    conditions
}

fn document_template_condition_governance(
    template_id: &str,
    request: DocumentTemplateConditionGovernanceRequest,
) -> DocumentTemplateConditionGovernanceResponse {
    let conditions = document_template_conditions_in_draft(&request.draft);
    let mut issues = Vec::new();
    if let Err(error) = validate_document_template_conditionals(&request.draft) {
        issues.push(document_template_batch11_issue(
            error,
            "Conditional syntax or allowed condition set failed validation.",
            "POST /api/document-templates/:template_id/conditions/validate",
            true,
            false,
        ));
    }
    let sample_keys = request
        .sample_data_keys
        .iter()
        .map(|value| value.trim().to_ascii_lowercase())
        .collect::<Vec<_>>();
    for condition in &conditions {
        if !sample_keys
            .iter()
            .any(|sample| sample == &condition.to_ascii_lowercase())
        {
            issues.push(document_template_batch11_issue(
                "document_template_condition_sample_data_required",
                format!("Safe sample data is required for condition {condition}."),
                "POST /api/document-templates/:template_id/conditions/validate",
                true,
                false,
            ));
        }
    }
    if !conditions.is_empty() && request.selected_record_ids.is_empty() {
        issues.push(document_template_batch11_issue(
            "document_template_condition_selected_record_required",
            "Conditions must be tested against selected source records before publish.",
            "POST /api/document-templates/:template_id/conditions/validate",
            true,
            false,
        ));
    }
    if request
        .fallback_behavior
        .as_deref()
        .map(str::trim)
        .is_some_and(|fallback| !matches!(fallback, "fail_closed" | "explicit_default"))
    {
        issues.push(document_template_batch11_issue(
            "invalid_document_template_condition_fallback",
            "Conditional fallback must fail closed or use an explicit default.",
            "POST /api/document-templates/:template_id/conditions/validate",
            true,
            false,
        ));
    }
    let render_output = if conditions.is_empty() {
        format!(
            "{} has no conditional sections.",
            request.template_type.trim()
        )
    } else {
        format!(
            "{} condition(s) tested for {} selected record(s).",
            conditions.len(),
            request.selected_record_ids.len()
        )
    };

    DocumentTemplateConditionGovernanceResponse {
        template_id: template_id.trim().to_string(),
        valid: issues.is_empty(),
        publish_blocked: !issues.is_empty(),
        tested_conditions: conditions,
        tested_records: request.selected_record_ids,
        render_output,
        issues,
        audit_operation: "document_template_condition_governance_validated",
    }
}

fn document_template_signature_governance(
    template_id: &str,
    request: DocumentTemplateSignatureGovernanceRequest,
) -> Result<DocumentTemplateSignatureGovernanceResponse, &'static str> {
    let readiness = document_template_e_signature_readiness(
        template_id,
        &request.draft,
        &request.required_document_mappings,
    )?;
    let required_roles =
        document_template_required_signature_roles(&request.template_type).to_vec();
    let mut missing_required_roles = Vec::new();
    for role in &required_roles {
        if !request
            .draft
            .signature_blocks
            .iter()
            .any(|block| block.required && block.role.trim().eq_ignore_ascii_case(role))
        {
            missing_required_roles.push(*role);
        }
    }
    let signature_date_rule = request
        .signature_date_rule
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("signed_at")
        .to_string();
    let mut issues = readiness
        .issues
        .iter()
        .map(|issue| {
            document_template_batch11_issue(
                *issue,
                "Signature readiness issue blocks provider send.",
                "POST /api/document-templates/:template_id/signatures/validate",
                true,
                false,
            )
        })
        .collect::<Vec<_>>();
    if !matches!(
        signature_date_rule.as_str(),
        "signed_at" | "system_timestamp" | "signature_date_required"
    ) {
        issues.push(document_template_batch11_issue(
            "invalid_document_template_signature_date_rule",
            "Signature date rule must use signed_at, system_timestamp, or signature_date_required.",
            "POST /api/document-templates/:template_id/signatures/validate",
            true,
            false,
        ));
    }
    for role in &missing_required_roles {
        issues.push(document_template_batch11_issue(
            "document_template_signature_required_role_missing",
            format!("Required signer role {role} is missing."),
            "POST /api/document-templates/:template_id/signatures/validate",
            true,
            false,
        ));
    }
    for expected_label in request.signer_labels.iter().map(|label| label.trim()) {
        if !expected_label.is_empty()
            && !request
                .draft
                .signature_blocks
                .iter()
                .any(|block| block.label.trim().eq_ignore_ascii_case(expected_label))
        {
            issues.push(document_template_batch11_issue(
                "document_template_signature_label_missing",
                format!("Expected signer label {expected_label} is missing."),
                "POST /api/document-templates/:template_id/signatures/validate",
                true,
                false,
            ));
        }
    }
    let optional_roles = document_template_signature_roles()
        .into_iter()
        .filter(|role| !required_roles.iter().any(|required| required == role))
        .collect::<Vec<_>>();

    Ok(DocumentTemplateSignatureGovernanceResponse {
        template_id: template_id.trim().to_string(),
        readiness,
        required_roles,
        optional_roles,
        missing_required_roles,
        signature_date_rule,
        publish_blocked: !issues.is_empty(),
        issues,
        audit_operation: "document_template_signature_governance_validated",
    })
}

fn document_template_compare_input_to_version(
    input: DocumentTemplatePreviewCompareVersionInput,
) -> DocumentTemplateVersionRecord {
    DocumentTemplateVersionRecord {
        template_id: input.template_id.trim().to_string(),
        version: input.version.trim().to_string(),
        previous_version: input.previous_version,
        created_at: "preview_compare",
        actor: "current_user",
        change_summary: input.change_summary,
        draft: input.draft,
    }
}

fn document_template_preview_compare(
    template_id: &str,
    request: DocumentTemplatePreviewCompareRequest,
) -> DocumentTemplatePreviewCompareResponse {
    let from = document_template_compare_input_to_version(request.from_version);
    let to = document_template_compare_input_to_version(request.to_version);
    let comparison = document_template_diff_viewer(
        &from,
        &to,
        request.from_branding.as_ref(),
        request.to_branding.as_ref(),
        &request.from_assignments,
        &request.to_assignments,
    );
    let changed_clauses = comparison
        .diffs
        .iter()
        .filter(|diff| diff.section == "legal_sections")
        .map(|diff| diff.field.clone())
        .collect::<Vec<_>>();
    let changed_variables = comparison
        .diffs
        .iter()
        .filter(|diff| diff.section == "merge_fields")
        .map(|diff| diff.field.clone())
        .collect::<Vec<_>>();
    let signatures_changed = comparison
        .changed_sections
        .iter()
        .any(|section| section == "signature_blocks");
    let terms_changed = comparison
        .changed_sections
        .iter()
        .any(|section| section == "terms" || section.starts_with("legal_sections"));
    let layout_changed = comparison.changed_sections.iter().any(|section| {
        matches!(
            section.as_str(),
            "page_settings" | "header" | "footer" | "logo" | "branding"
        )
    });
    let redaction_changed = !comparison.restricted_changes.is_empty();
    let page_count_changed = layout_changed
        || from.draft.template_body.lines().count() != to.draft.template_body.lines().count();
    let mut generated_document_risk = Vec::new();
    if !changed_clauses.is_empty() {
        generated_document_risk.push("changed_clauses");
    }
    if !changed_variables.is_empty() {
        generated_document_risk.push("changed_variables");
    }
    if redaction_changed {
        generated_document_risk.push("redaction_change");
    }
    if page_count_changed {
        generated_document_risk.push("page_count_change");
    }
    if signatures_changed {
        generated_document_risk.push("signature_change");
    }
    if layout_changed {
        generated_document_risk.push("layout_change");
    }
    let approval_blocked = !generated_document_risk.is_empty();

    DocumentTemplatePreviewCompareResponse {
        template_id: template_id.trim().to_string(),
        comparison,
        changed_clauses,
        changed_variables,
        redaction_changed,
        page_count_changed,
        signatures_changed,
        terms_changed,
        layout_changed,
        approval_blocked,
        generated_document_risk,
        audit_operation: "document_template_preview_compare_reviewed",
    }
}

fn document_template_dependency_map(
    template_id: &str,
    request: DocumentTemplateDependencyMapRequest,
) -> DocumentTemplateDependencyMapResponse {
    fn push_unique(values: &mut Vec<String>, value: impl Into<String>) {
        let value = value.into();
        if !value.trim().is_empty() && !values.iter().any(|existing| existing == value.trim()) {
            values.push(value.trim().to_string());
        }
    }

    let mut packets = Vec::new();
    let mut customers = Vec::new();
    let mut carriers = Vec::new();
    let mut lanes = Vec::new();
    let mut document_types = Vec::new();
    let mut workflows = Vec::new();
    let mut selection_rules = Vec::new();

    for dependency in &request.dependencies {
        match dependency.component_type.as_str() {
            "packet" | "document_packet" => push_unique(&mut packets, &dependency.component_id),
            "customer" | "customer_rule" => push_unique(&mut customers, &dependency.component_id),
            "carrier" | "carrier_rule" => push_unique(&mut carriers, &dependency.component_id),
            "lane" | "lane_rule" => push_unique(&mut lanes, &dependency.component_id),
            "document_type" => push_unique(&mut document_types, &dependency.component_id),
            "workflow" | "required_document_workflow" => {
                push_unique(&mut workflows, &dependency.component_id)
            }
            "assignment_rule" | "selection_rule" => {
                push_unique(&mut selection_rules, &dependency.component_id)
            }
            _ => {}
        }
    }
    let active_blockers = request
        .dependencies
        .iter()
        .any(|dependency| dependency.active && dependency.blocking);

    DocumentTemplateDependencyMapResponse {
        template_id: template_id.trim().to_string(),
        packets,
        customers,
        carriers,
        lanes,
        document_types,
        workflows,
        generated_documents: request.generated_documents,
        scheduled_jobs: request.scheduled_jobs,
        selection_rules,
        rollback_review_required: active_blockers,
        disable_review_required: active_blockers,
        deprecation_review_required: active_blockers,
        migration_review_required: active_blockers,
        permission_redacted: request.permission_redacted,
        route_documented: "GET /api/document-templates/:template_id/dependency-map",
    }
}

fn document_template_deprecation_workflow(
    template_id: &str,
    request: DocumentTemplateDeprecationWorkflowRequest,
) -> Result<DocumentTemplateDeprecationWorkflowResponse, &'static str> {
    let template_id = template_id.trim();
    if template_id.is_empty() {
        return Err("document_template_deprecation_template_required");
    }
    if request.reason.trim().is_empty() {
        return Err("document_template_deprecation_reason_required");
    }
    if request.owner.trim().is_empty() {
        return Err("document_template_deprecation_owner_required");
    }
    parse_document_template_expiration_date(&request.effective_date)?;

    let mut mappings = request.mappings.clone();
    for workflow_id in &request.affected_workflows {
        if !workflow_id.trim().is_empty()
            && !mappings
                .iter()
                .any(|mapping| mapping.workflow_id == workflow_id.trim())
        {
            mappings.push(DocumentTemplateRequiredDocumentMapping {
                mapping_id: format!("{template_id}:{}", workflow_id.trim()),
                workflow_id: workflow_id.trim().to_string(),
                workflow_name: workflow_id.trim().to_string(),
                template_id: template_id.to_string(),
                load_status: "active".to_string(),
                customer_rule: None,
                document_type: "document_packet".to_string(),
                required: true,
                active: true,
            });
        }
    }
    let deprecation = document_template_deprecation_plan(
        template_id,
        &mappings,
        request.replacement_template_id.as_deref(),
        request.approved_exception.as_deref(),
    )?;
    let affected_workflows = if request.affected_workflows.is_empty() {
        deprecation
            .as_ref()
            .map(|plan| plan.active_workflow_ids.clone())
            .unwrap_or_default()
    } else {
        request.affected_workflows
    };
    let migration_state = request
        .migration_state
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "pending".to_string());
    let mut issues = Vec::new();
    if migration_state == "failed" {
        issues.push(document_template_batch11_issue(
            "document_template_deprecation_migration_failed",
            "Failed migration state blocks deprecation signoff.",
            "POST /api/document-templates/:template_id/deprecation",
            true,
            false,
        ));
    }

    Ok(DocumentTemplateDeprecationWorkflowResponse {
        template_id: template_id.to_string(),
        deprecation,
        effective_date: request.effective_date,
        owner: request.owner,
        affected_workflows,
        generated_documents_preserved: true,
        active_workflows_preserved: true,
        packet_generation_preserved: true,
        audit_lineage_preserved: true,
        migration_state,
        issues,
        audit_operation: "document_template_deprecation_recorded",
    })
}

fn document_template_migration(
    request: DocumentTemplateMigrationRequest,
) -> DocumentTemplateMigrationResponse {
    let mut blockers = Vec::new();
    if request.from_template_id.trim().is_empty() || request.to_template_id.trim().is_empty() {
        blockers.push("document_template_migration_template_required");
    }
    if request.from_template_id.trim() == request.to_template_id.trim() {
        blockers.push("document_template_migration_target_invalid");
    }
    if request.preview_confirmed != Some(true) {
        blockers.push("document_template_migration_preview_required");
    }
    if request
        .rollback_plan
        .as_deref()
        .map(str::trim)
        .is_none_or(str::is_empty)
    {
        blockers.push("document_template_migration_rollback_plan_required");
    }
    if request
        .approved_by
        .as_deref()
        .map(str::trim)
        .is_none_or(str::is_empty)
    {
        blockers.push("document_template_migration_approval_required");
    }
    if request.audit_history.is_empty() {
        blockers.push("document_template_migration_audit_history_required");
    }
    if request.simulate_partial_failure {
        blockers.push("document_template_migration_partial_failure");
    }
    blockers.sort();
    blockers.dedup();
    let migration_allowed = blockers.is_empty();

    DocumentTemplateMigrationResponse {
        from_template_id: request.from_template_id.trim().to_string(),
        to_template_id: request.to_template_id.trim().to_string(),
        migration_allowed,
        moved_workflows: if migration_allowed {
            request.workflows
        } else {
            Vec::new()
        },
        moved_selection_rules: if migration_allowed {
            request.selection_rules
        } else {
            Vec::new()
        },
        moved_customer_scopes: if migration_allowed {
            request.customer_scopes
        } else {
            Vec::new()
        },
        moved_carrier_scopes: if migration_allowed {
            request.carrier_scopes
        } else {
            Vec::new()
        },
        moved_packet_rules: if migration_allowed {
            request.packet_rules
        } else {
            Vec::new()
        },
        rollback_plan: request.rollback_plan,
        partial_failure: request.simulate_partial_failure,
        generated_document_lineage_preserved: migration_allowed,
        blockers,
        audit_operation: "document_template_migration_reviewed",
    }
}

fn document_template_render_performance_guard(
    template_id: &str,
    request: DocumentTemplateRenderPerformanceGuardRequest,
) -> DocumentTemplateRenderPerformanceGuardResponse {
    let limits = request
        .limits
        .unwrap_or_else(document_template_default_performance_limits);
    let assessment =
        document_template_performance_assessment(&request.draft, &request.rendered_parts, &limits);
    DocumentTemplateRenderPerformanceGuardResponse {
        template_id: template_id.trim().to_string(),
        assessment,
        render_timeout_enforced: limits.max_generation_time_ms > 0,
        payload_limit_enforced: limits.max_output_file_size_bytes > 0,
        page_limit_enforced: true,
        asset_limit_enforced: true,
        safe_failure_state: "degraded_no_blank_screen",
        no_blank_screen: true,
    }
}

fn document_template_data_quality_dashboard() -> DocumentTemplateDataQualityDashboardResponse {
    DocumentTemplateDataQualityDashboardResponse {
        issues: vec![
            DocumentTemplateDataQualityIssue {
                code: "missing_approvals",
                label: "Missing approvals",
                remediation_action: "request_approval",
                route: "POST /api/document-templates/:template_id/approval",
                blocks_publish: true,
            },
            DocumentTemplateDataQualityIssue {
                code: "invalid_variables",
                label: "Invalid variables",
                remediation_action: "validate_merge_fields",
                route: "POST /api/document-templates/:template_id/merge-fields/validate",
                blocks_publish: true,
            },
            DocumentTemplateDataQualityIssue {
                code: "stale_legal_terms",
                label: "Stale legal terms",
                remediation_action: "refresh_clause",
                route: "POST /api/document-templates/clauses",
                blocks_publish: true,
            },
            DocumentTemplateDataQualityIssue {
                code: "duplicate_active_templates",
                label: "Duplicate active templates",
                remediation_action: "duplicate_review",
                route: "POST /api/document-templates/duplicate-candidates",
                blocks_publish: true,
            },
            DocumentTemplateDataQualityIssue {
                code: "render_failures",
                label: "Render failures",
                remediation_action: "performance_guard",
                route: "POST /api/document-templates/:template_id/render-performance/validate",
                blocks_publish: true,
            },
            DocumentTemplateDataQualityIssue {
                code: "broken_selection_rules",
                label: "Broken selection rules",
                remediation_action: "resolve_assignment",
                route: "POST /api/document-templates/assignments/resolve",
                blocks_publish: true,
            },
            DocumentTemplateDataQualityIssue {
                code: "deprecated_template_use",
                label: "Deprecated template use",
                remediation_action: "migration_review",
                route: "POST /api/document-templates/:template_id/migration",
                blocks_publish: true,
            },
            DocumentTemplateDataQualityIssue {
                code: "missing_lineage",
                label: "Missing lineage",
                remediation_action: "lineage_review",
                route: "POST /api/documents/generate",
                blocks_publish: true,
            },
        ],
        safe_remediation_actions: vec![
            "request_approval",
            "validate_merge_fields",
            "refresh_clause",
            "duplicate_review",
            "performance_guard",
            "resolve_assignment",
            "migration_review",
            "lineage_review",
            "suppress_false_positive",
        ],
        bulk_review_route: "POST /api/document-templates/data-quality/bulk-review",
        false_positive_suppression_allowed: true,
        tenant_isolation: "company_scope_required",
        audit_operation: "document_template_data_quality_reviewed",
    }
}

fn document_template_data_quality_bulk_review(
    request: DocumentTemplateDataQualityBulkReviewRequest,
) -> DocumentTemplateDataQualityBulkReviewResponse {
    let action = request.action.trim().to_ascii_lowercase();
    let allowed_action = matches!(
        action.as_str(),
        "resolve" | "assign" | "remediate" | "suppress_false_positive"
    );
    let reason_required = action == "suppress_false_positive"
        && request
            .reason
            .as_deref()
            .map(str::trim)
            .is_none_or(str::is_empty);

    DocumentTemplateDataQualityBulkReviewResponse {
        action,
        reviewed_issue_codes: request
            .issue_codes
            .into_iter()
            .map(|code| code.trim().to_ascii_lowercase())
            .filter(|code| !code.is_empty())
            .collect(),
        allowed: allowed_action && !reason_required,
        blocker: if !allowed_action {
            Some("invalid_document_template_data_quality_bulk_action")
        } else if reason_required {
            Some("document_template_data_quality_suppression_reason_required")
        } else {
            None
        },
        audit_operation: "document_template_data_quality_bulk_reviewed",
    }
}

fn document_template_type_gate_records() -> Vec<DocumentTemplateTypeGateRecord> {
    let required_evidence = vec![
        "render evidence",
        "data-source contract evidence",
        "validation evidence",
        "approval evidence",
        "lineage",
        "redaction",
        "export/download",
        "accessibility",
        "route documentation",
    ];
    vec![
        "bol",
        "labels",
        "rate_confirmation",
        "invoice_packet",
        "claim_packet",
        "compliance_packet",
        "customer_packet",
        "carrier_packet",
        "ltl_packet",
        "custom_customer_document",
    ]
    .into_iter()
    .map(|template_type| DocumentTemplateTypeGateRecord {
        template_type,
        route: "POST /api/document-templates/type-gates/:template_type/validate",
        required_evidence: required_evidence.clone(),
    })
    .collect()
}

fn document_template_type_gate_required_evidence(template_type: &str) -> Option<Vec<&'static str>> {
    document_template_type_gate_records()
        .into_iter()
        .find(|gate| gate.template_type == template_type.trim())
        .map(|gate| gate.required_evidence)
}

fn document_template_type_gate_validate(
    template_type: &str,
    request: DocumentTemplateTypeGateValidationRequest,
) -> Result<DocumentTemplateTypeGateValidationResponse, &'static str> {
    let template_type = template_type.trim();
    let required_evidence = document_template_type_gate_required_evidence(template_type)
        .ok_or("invalid_document_template_type_gate")?;
    let provided = request
        .evidence
        .iter()
        .map(|value| value.trim().to_ascii_lowercase())
        .collect::<Vec<_>>();
    let missing_evidence = required_evidence
        .iter()
        .copied()
        .filter(|required| {
            !provided
                .iter()
                .any(|value| value == &required.to_ascii_lowercase())
        })
        .collect::<Vec<_>>();
    let route_documentation_missing = !request
        .route_documentation
        .iter()
        .any(|route| route.contains("/api/document-templates"));
    let stale_evidence = request.stale_evidence.unwrap_or(false);
    let permission_checked = request.permission_checked.unwrap_or(false);
    let release_blocked = !missing_evidence.is_empty()
        || route_documentation_missing
        || stale_evidence
        || !permission_checked;
    let blocker_reason = if !missing_evidence.is_empty() {
        Some("document_template_type_gate_evidence_missing")
    } else if route_documentation_missing {
        Some("document_template_type_gate_route_documentation_missing")
    } else if stale_evidence {
        Some("document_template_type_gate_stale_evidence")
    } else if !permission_checked {
        Some("document_template_type_gate_permission_missing")
    } else {
        None
    };

    Ok(DocumentTemplateTypeGateValidationResponse {
        template_type: template_type.to_string(),
        required_evidence,
        missing_evidence,
        route_documentation_missing,
        stale_evidence,
        permission_checked,
        release_blocked,
        blocker_reason,
        audit_operation: "document_template_type_gate_validated",
    })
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
    deprecation: Option<DocumentTemplateDeprecationPlan>,
) -> Result<DocumentTemplateStateChangeResponse, &'static str> {
    let current_status = normalize_document_template_status(current_status)?;
    let target_status = normalize_document_template_status(target_status)?;
    if current_status == "retired" && target_status != "retired" {
        return Err("document_template_retired_state_final");
    }
    if !document_template_state_transition_allowed(current_status, target_status) {
        return Err("invalid_document_template_state_transition");
    }
    let deprecation_decision = deprecation.as_ref().map(|plan| plan.decision.to_string());

    Ok(DocumentTemplateStateChangeResponse {
        template_id: template_id.to_string(),
        previous_status: current_status.to_string(),
        status: target_status.to_string(),
        generation_allowed: target_status == "active",
        scheduled_review: None,
        recipient_controls: None,
        deprecation,
        audit_event: DocumentTemplateStateAuditEvent {
            operation: "document_template_state_transition",
            template_id: template_id.to_string(),
            from_status: current_status.to_string(),
            to_status: target_status.to_string(),
            reason: reason
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
            deprecation_decision,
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

fn document_template_deprecation_plan(
    template_id: &str,
    mappings: &[DocumentTemplateRequiredDocumentMapping],
    replacement_template_id: Option<&str>,
    approved_exception: Option<&str>,
) -> Result<Option<DocumentTemplateDeprecationPlan>, &'static str> {
    let template_id = template_id.trim();
    let active_workflow_ids = mappings
        .iter()
        .filter(|mapping| mapping.template_id == template_id && mapping.active && mapping.required)
        .map(|mapping| mapping.workflow_id.trim().to_string())
        .filter(|workflow_id| !workflow_id.is_empty())
        .collect::<Vec<_>>();

    if active_workflow_ids.is_empty() {
        return Ok(None);
    }

    let replacement_template_id = replacement_template_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let approved_exception = approved_exception
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    if replacement_template_id.is_none() && approved_exception.is_none() {
        return Err("document_template_deprecation_replacement_or_exception_required");
    }
    if replacement_template_id
        .as_deref()
        .is_some_and(|replacement| replacement == template_id)
    {
        return Err("document_template_deprecation_replacement_invalid");
    }

    let decision = if replacement_template_id.is_some() {
        "replacement_template"
    } else {
        "approved_exception"
    };

    Ok(Some(DocumentTemplateDeprecationPlan {
        template_id: template_id.to_string(),
        warning_required: true,
        active_workflow_count: active_workflow_ids.len(),
        active_workflow_ids,
        replacement_template_id,
        approved_exception,
        decision,
    }))
}

fn document_template_publish_transition(
    template_id: &str,
    current_status: &str,
    target_status: &str,
    template_type: Option<&str>,
    approval_status: Option<&str>,
    last_reviewed_at: Option<&str>,
    next_review_due_at: Option<&str>,
    review_cycle_days: Option<u16>,
    branding: Option<&DocumentTemplateBrandingRecord>,
    recipient_controls: Option<&DocumentTemplateRecipientControls>,
    required_document_mappings: Option<&[DocumentTemplateRequiredDocumentMapping]>,
    reason: Option<&str>,
    replacement_template_id: Option<&str>,
    approved_deprecation_exception: Option<&str>,
    draft: Option<&DocumentTemplateEditorDraft>,
    security_review: Option<&DocumentTemplateSecurityReview>,
) -> Result<DocumentTemplateStateChangeResponse, &'static str> {
    let target = normalize_document_template_status(target_status)?;
    let mut deprecation = None;
    let scheduled_review = document_template_scheduled_review_state(
        template_type.unwrap_or("custom"),
        last_reviewed_at,
        next_review_due_at,
        review_cycle_days,
        Utc::now(),
    )?;
    if target == "active" {
        validate_document_template_publish_approval(
            template_type.unwrap_or("custom"),
            approval_status,
        )?;
        validate_document_template_publish_scheduled_review(
            template_type.unwrap_or("custom"),
            Some(&scheduled_review),
        )?;
        validate_document_template_publish_branding(branding)?;
        validate_document_template_publish_recipient_controls(recipient_controls)?;
        validate_document_template_publish_security_review(draft, security_review)?;
    } else if target == "retired" {
        if let Some(mappings) = required_document_mappings {
            deprecation = document_template_deprecation_plan(
                template_id,
                mappings,
                replacement_template_id,
                approved_deprecation_exception,
            )?;
        }
    } else if target == "archived" {
        if let Some(mappings) = required_document_mappings {
            validate_document_template_archive_dependencies(template_id, mappings)?;
        }
    }
    let mut response = document_template_state_transition(
        template_id,
        current_status,
        target_status,
        reason,
        deprecation,
    )?;
    response.recipient_controls = if target == "active" {
        recipient_controls.map(document_template_recipient_control_summary)
    } else {
        None
    };
    response.scheduled_review = if scheduled_review.review_required {
        Some(scheduled_review)
    } else {
        None
    };
    Ok(response)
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

fn document_template_scheduled_review_required(template_type: &str) -> bool {
    document_template_approval_required(template_type)
        || matches!(template_type.trim(), "legal" | "compliance" | "billing")
}

fn parse_document_template_review_date(value: &str) -> Result<NaiveDate, &'static str> {
    let value = value.trim();
    if value.is_empty() {
        return Err("invalid_document_template_review_date");
    }
    if let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d") {
        return Ok(date);
    }
    DateTime::parse_from_rfc3339(value)
        .map(|date| date.date_naive())
        .map_err(|_| "invalid_document_template_review_date")
}

fn document_template_scheduled_review_state(
    template_type: &str,
    last_reviewed_at: Option<&str>,
    next_review_due_at: Option<&str>,
    review_cycle_days: Option<u16>,
    now: DateTime<Utc>,
) -> Result<DocumentTemplateScheduledReviewState, &'static str> {
    let review_required = document_template_scheduled_review_required(template_type);
    let last_reviewed_date = last_reviewed_at
        .map(parse_document_template_review_date)
        .transpose()?;
    let next_review_date = match next_review_due_at
        .map(parse_document_template_review_date)
        .transpose()?
    {
        Some(date) => Some(date),
        None => match (last_reviewed_date, review_cycle_days) {
            (Some(date), Some(days)) if days > 0 => Some(date + Duration::days(days as i64)),
            _ => None,
        },
    };
    let overdue = review_required
        && next_review_date
            .map(|date| date < now.date_naive())
            .unwrap_or(true);
    let next_review_due_at = next_review_date.map(|date| date.format("%Y-%m-%d").to_string());
    let message = if !review_required {
        None
    } else if overdue {
        Some(match next_review_due_at.as_deref() {
            Some(date) => format!("Scheduled review overdue: {date}"),
            None => "Scheduled review is required before publish.".to_string(),
        })
    } else {
        next_review_due_at
            .as_deref()
            .map(|date| format!("Next scheduled review: {date}"))
    };

    Ok(DocumentTemplateScheduledReviewState {
        review_required,
        last_reviewed_at: last_reviewed_date.map(|date| date.format("%Y-%m-%d").to_string()),
        next_review_due_at,
        review_cycle_days,
        overdue,
        blocks_publish: overdue,
        message,
    })
}

fn validate_document_template_publish_scheduled_review(
    template_type: &str,
    scheduled_review: Option<&DocumentTemplateScheduledReviewState>,
) -> Result<(), &'static str> {
    if !document_template_scheduled_review_required(template_type) {
        return Ok(());
    }

    match scheduled_review {
        Some(review) if review.overdue => Err("document_template_review_overdue"),
        Some(_) => Ok(()),
        None => Err("document_template_review_required"),
    }
}

fn document_template_security_review_requirement(
    draft: &DocumentTemplateEditorDraft,
    review: Option<&DocumentTemplateSecurityReview>,
) -> DocumentTemplateSecurityReviewRequirement {
    let categories = document_template_security_review_categories(draft);
    let required = !categories.is_empty();
    let approved = review.is_some_and(|review| {
        review.approval_state.trim() == "approved"
            && !review.reviewer.trim().is_empty()
            && !review.reviewed_at.trim().is_empty()
    });

    DocumentTemplateSecurityReviewRequirement {
        required,
        categories,
        reviewer: review
            .map(|review| review.reviewer.trim())
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        reviewed_at: review
            .map(|review| review.reviewed_at.trim())
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        findings: review
            .map(|review| {
                review
                    .findings
                    .iter()
                    .map(|finding| finding.trim())
                    .filter(|finding| !finding.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        approval_state: review
            .map(|review| review.approval_state.trim())
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        blocks_publish: required && !approved,
    }
}

fn validate_document_template_publish_security_review(
    draft: Option<&DocumentTemplateEditorDraft>,
    review: Option<&DocumentTemplateSecurityReview>,
) -> Result<(), &'static str> {
    let Some(draft) = draft else {
        return Ok(());
    };
    let requirement = document_template_security_review_requirement(draft, review);
    if !requirement.required {
        return Ok(());
    }
    let Some(review) = review else {
        return Err("document_template_security_review_required");
    };
    if review.reviewer.trim().is_empty()
        || review.reviewed_at.trim().is_empty()
        || review.approval_state.trim() != "approved"
    {
        return Err("document_template_security_review_approval_required");
    }
    Ok(())
}

fn document_template_security_review_categories(
    draft: &DocumentTemplateEditorDraft,
) -> Vec<String> {
    let mut categories = Vec::new();
    let mut push_category = |category: &str| {
        if !categories.iter().any(|existing| existing == category) {
            categories.push(category.to_string());
        }
    };

    let all_text = [
        draft.template_type.as_deref().unwrap_or_default(),
        draft.template_body.as_str(),
        draft.header.as_str(),
        draft.footer.as_str(),
        draft.terms.as_str(),
    ]
    .join(" ")
    .to_ascii_lowercase();

    for field in document_template_merge_fields_used(draft) {
        let group = field.split('.').next().unwrap_or_default();
        let sensitivity = document_template_field_sensitivity_for_value(&field, group).sensitivity;
        if matches!(
            sensitivity,
            "restricted" | "internal" | "accounting-only" | "compliance-only"
        ) {
            push_category("restricted");
        }
        if field.contains("pricing")
            || field.contains("rate")
            || field.contains("cost")
            || field.contains("total")
            || field.contains("payment")
            || field.contains("remittance")
            || field.contains("margin")
        {
            push_category("financial");
        }
        if field.starts_with("compliance.") {
            push_category("compliance");
        }
        if field.contains("tax")
            || field.contains("license")
            || field.contains("credential")
            || field.contains("private_contact")
        {
            push_category("identity");
        }
    }

    if draft
        .legal_sections
        .iter()
        .any(|section| !section.body.trim().is_empty())
        || !draft.terms.trim().is_empty()
        || all_text.contains("legal")
        || all_text.contains("liability")
        || all_text.contains("claim")
    {
        push_category("legal");
    }
    if all_text.contains("compliance")
        || all_text.contains("insurance")
        || all_text.contains("hazmat")
        || draft
            .legal_sections
            .iter()
            .any(|section| section.section_type.contains("compliance"))
    {
        push_category("compliance");
    }
    if all_text.contains("invoice")
        || all_text.contains("payment")
        || all_text.contains("remittance")
        || all_text.contains("rate")
    {
        push_category("financial");
    }
    if all_text.contains("restricted") || all_text.contains("credential") {
        push_category("restricted");
    }

    categories.sort();
    categories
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
        || document_template_customer_terms_change_requires_approval(previous, current)
        || document_template_carrier_terms_change_requires_approval(previous, current)
}

fn document_template_customer_terms_change_requires_approval(
    previous: &DocumentTemplateEditorDraft,
    current: &DocumentTemplateEditorDraft,
) -> bool {
    previous.customer_terms != current.customer_terms
}

fn document_template_carrier_terms_change_requires_approval(
    previous: &DocumentTemplateEditorDraft,
    current: &DocumentTemplateEditorDraft,
) -> bool {
    previous.carrier_terms != current.carrier_terms
}

fn validate_document_template_customer_terms(
    draft: &DocumentTemplateEditorDraft,
) -> Result<(), &'static str> {
    for term in &draft.customer_terms {
        if !term.active {
            continue;
        }
        if !matches!(
            term.term_type.trim(),
            "legal" | "payment" | "service" | "notification"
        ) {
            return Err("invalid_document_template_customer_term_type");
        }
        if term.customer_id.trim().is_empty() {
            return Err("document_template_customer_term_customer_required");
        }
        if term.term_type.trim().is_empty() {
            return Err("document_template_customer_term_type_required");
        }
        if term.label.trim().is_empty() {
            return Err("document_template_customer_term_label_required");
        }
        if term.body.trim().is_empty() {
            return Err("document_template_customer_term_body_required");
        }
        if term.version.trim().is_empty() {
            return Err("document_template_customer_term_version_required");
        }
        if !matches!(
            term.approval_status.as_deref().map(str::trim),
            Some("approved")
        ) {
            return Err("document_template_customer_term_approval_required");
        }
    }
    Ok(())
}

fn validate_document_template_carrier_terms(
    draft: &DocumentTemplateEditorDraft,
) -> Result<(), &'static str> {
    for term in &draft.carrier_terms {
        if !term.active {
            continue;
        }
        if !matches!(
            term.term_type.trim(),
            "carrier_packet" | "rate_confirmation" | "tender" | "insurance" | "service"
        ) {
            return Err("invalid_document_template_carrier_term_type");
        }
        if term.carrier_id.trim().is_empty() {
            return Err("document_template_carrier_term_carrier_required");
        }
        if term.label.trim().is_empty() {
            return Err("document_template_carrier_term_label_required");
        }
        if term.body.trim().is_empty() {
            return Err("document_template_carrier_term_body_required");
        }
        if term.version.trim().is_empty() {
            return Err("document_template_carrier_term_version_required");
        }
        if !matches!(
            term.approval_status.as_deref().map(str::trim),
            Some("approved")
        ) {
            return Err("document_template_carrier_term_approval_required");
        }
    }
    Ok(())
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

fn parse_document_template_approval_requested_at(
    value: &str,
) -> Result<DateTime<Utc>, &'static str> {
    DateTime::parse_from_rfc3339(value.trim())
        .map(|value| value.with_timezone(&Utc))
        .map_err(|_| "invalid_document_template_approval_requested_at")
}

fn document_template_approval_sla_state(
    approval_status: &str,
    approval_requested_at: Option<&str>,
    assigned_approver: Option<&str>,
    task_owner: Option<&str>,
    sla_minutes: Option<u64>,
    now: DateTime<Utc>,
) -> Result<DocumentTemplateApprovalSlaState, &'static str> {
    let assigned_approver = assigned_approver
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let task_owner = task_owner
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let is_waiting = matches!(
        approval_status.trim(),
        "" | "pending" | "requested" | "changes_requested" | "author_responded"
    );
    if !is_waiting {
        return Ok(DocumentTemplateApprovalSlaState {
            approval_age_minutes: None,
            assigned_approver,
            sla_minutes,
            sla_breached: false,
            alert_required: false,
            task_owner,
            message: None,
        });
    }

    let approval_age_minutes = approval_requested_at
        .map(parse_document_template_approval_requested_at)
        .transpose()?
        .map(|requested_at| now.signed_duration_since(requested_at).num_minutes().max(0) as u64);
    let sla_breached = match (approval_age_minutes, sla_minutes) {
        (Some(age), Some(limit)) if limit > 0 => age > limit,
        _ => false,
    };
    let message = if sla_breached {
        let age = approval_age_minutes.unwrap_or_default();
        let approver = assigned_approver
            .as_deref()
            .unwrap_or("unassigned approver");
        Some(format!(
            "Approval SLA breached: waiting {age} minutes for {approver}."
        ))
    } else {
        approval_age_minutes.map(|age| {
            let approver = assigned_approver
                .as_deref()
                .unwrap_or("unassigned approver");
            format!("Approval waiting {age} minutes for {approver}.")
        })
    };

    Ok(DocumentTemplateApprovalSlaState {
        approval_age_minutes,
        assigned_approver,
        sla_minutes,
        sla_breached,
        alert_required: sla_breached,
        task_owner,
        message,
    })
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

fn document_template_optional_trimmed(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn document_template_required_change_request_note(note: &str) -> Result<String, &'static str> {
    let note = note.trim();
    if note.is_empty() {
        return Err("document_template_change_request_note_required");
    }
    Ok(note.to_string())
}

fn document_template_approval_change_request_record(
    template_id: &str,
    template_type: &str,
    note: &str,
    author_response: Option<&str>,
    resolution_note: Option<&str>,
) -> Result<DocumentTemplateApprovalChangeRequest, &'static str> {
    let template_type = validate_document_template_category(template_type)?;
    if !document_template_approval_required(template_type) {
        return Err("document_template_approval_not_required");
    }

    let note = document_template_required_change_request_note(note)?;
    let author_response = document_template_optional_trimmed(author_response);
    let resolution_note = document_template_optional_trimmed(resolution_note);
    let state = if resolution_note.is_some() {
        "resolved"
    } else if author_response.is_some() {
        "author_responded"
    } else {
        "changes_requested"
    };
    let request_id = format!("{}:change-request:1", template_id.trim());
    let mut discussion = vec![DocumentTemplateApprovalDiscussionEntry {
        entry_id: format!("{request_id}:request"),
        action: "request_changes",
        actor_role: "approver",
        author: "current_user",
        message: note.clone(),
        resolution_state: "changes_requested",
        created_at: "pending_persisted_timestamp",
    }];

    if let Some(response) = author_response.clone() {
        discussion.push(DocumentTemplateApprovalDiscussionEntry {
            entry_id: format!("{request_id}:author-response"),
            action: "author_response",
            actor_role: "author",
            author: "template_author",
            message: response,
            resolution_state: "author_responded",
            created_at: "pending_persisted_timestamp",
        });
    }

    if let Some(resolution) = resolution_note {
        discussion.push(DocumentTemplateApprovalDiscussionEntry {
            entry_id: format!("{request_id}:resolution"),
            action: "resolve_changes",
            actor_role: "approver",
            author: "current_user",
            message: resolution,
            resolution_state: "resolved",
            created_at: "pending_persisted_timestamp",
        });
    }

    Ok(DocumentTemplateApprovalChangeRequest {
        request_id,
        template_id: template_id.trim().to_string(),
        template_type: template_type.to_string(),
        state,
        requested_by: "current_user",
        requested_at: "pending_persisted_timestamp",
        author_response,
        resolved_by: (state == "resolved").then_some("current_user"),
        resolved_at: (state == "resolved").then_some("pending_persisted_timestamp"),
        discussion,
    })
}

fn document_template_approval_record_for_change_request(
    change_request: &DocumentTemplateApprovalChangeRequest,
) -> DocumentTemplateApprovalRecord {
    DocumentTemplateApprovalRecord {
        template_id: change_request.template_id.clone(),
        template_type: change_request.template_type.clone(),
        status: change_request.state,
        approver: change_request.requested_by,
        approved_at: change_request.requested_at,
        note: change_request
            .discussion
            .first()
            .map(|entry| entry.message.clone()),
    }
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
        "service_type",
        "commodity",
        "lane",
        "compliance_profile",
        "effective_date",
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
        service_type: document_template_normalized_optional(criteria.service_type),
        commodity: document_template_normalized_optional(criteria.commodity),
        lane: document_template_normalized_optional(criteria.lane),
        compliance_profile: document_template_normalized_optional(criteria.compliance_profile),
        effective_date: document_template_normalized_optional(criteria.effective_date),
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
        (&assignment.service_type, &requested.service_type),
        (&assignment.commodity, &requested.commodity),
        (&assignment.lane, &requested.lane),
        (
            &assignment.compliance_profile,
            &requested.compliance_profile,
        ),
        (&assignment.effective_date, &requested.effective_date),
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

fn document_template_assignment_target<'a>(
    template_id: &str,
    targets: &'a [DocumentTemplateAssignmentTarget],
) -> Option<&'a DocumentTemplateAssignmentTarget> {
    let template_id = template_id.trim();
    targets
        .iter()
        .find(|target| target.template_id.trim().eq_ignore_ascii_case(template_id))
}

fn document_template_assignment_expired(
    target: &DocumentTemplateAssignmentTarget,
    now: &str,
) -> bool {
    let Some(expires_at) = target
        .expires_at
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return false;
    };
    let Ok(expires_at) = DateTime::parse_from_rfc3339(expires_at) else {
        return false;
    };
    let Ok(now) = DateTime::parse_from_rfc3339(now) else {
        return false;
    };
    expires_at < now
}

fn document_template_broken_assignment_reason(
    assignment: &DocumentTemplateAssignmentRecord,
    target: Option<&DocumentTemplateAssignmentTarget>,
    now: &str,
) -> Option<(&'static str, String, Option<String>)> {
    let Some(target) = target else {
        return Some((
            "document_template_assignment_missing_template",
            "Default assignment points to a missing template.".to_string(),
            None,
        ));
    };

    let status = target.status.trim();
    if status.eq_ignore_ascii_case("archived") {
        return Some((
            "document_template_assignment_archived_template",
            "Default assignment points to an archived template.".to_string(),
            Some(target.template_name.clone()),
        ));
    }
    if status.eq_ignore_ascii_case("retired") {
        return Some((
            "document_template_assignment_retired_template",
            "Default assignment points to a retired template.".to_string(),
            Some(target.template_name.clone()),
        ));
    }
    if document_template_assignment_expired(target, now) {
        return Some((
            "document_template_assignment_expired_template",
            "Default assignment points to an expired template.".to_string(),
            Some(target.template_name.clone()),
        ));
    }
    if target
        .approval_status
        .as_deref()
        .map(str::trim)
        .is_some_and(|approval| !approval.eq_ignore_ascii_case("approved"))
    {
        return Some((
            "document_template_assignment_unapproved_template",
            "Default assignment points to a template awaiting approval.".to_string(),
            Some(target.template_name.clone()),
        ));
    }
    if target.approval_status.is_none()
        && document_template_approval_required(
            assignment
                .criteria
                .document_type
                .as_deref()
                .unwrap_or_default(),
        )
    {
        return Some((
            "document_template_assignment_unapproved_template",
            "Default assignment points to a template awaiting approval.".to_string(),
            Some(target.template_name.clone()),
        ));
    }

    None
}

fn document_template_detect_broken_assignments(
    assignments: &[DocumentTemplateAssignmentRecord],
    targets: &[DocumentTemplateAssignmentTarget],
    now: &str,
) -> DocumentTemplateBrokenAssignmentReport {
    let assignments_out = assignments
        .iter()
        .filter(|assignment| assignment.active)
        .filter_map(|assignment| {
            let target = document_template_assignment_target(&assignment.template_id, targets);
            let (reason_code, message, template_name) =
                document_template_broken_assignment_reason(assignment, target, now)?;
            Some(DocumentTemplateBrokenAssignmentIssue {
                assignment_id: assignment.assignment_id.clone(),
                template_id: assignment.template_id.clone(),
                template_name,
                reason_code,
                message,
                route: "/api/document-templates/assignments".to_string(),
                blocks_generation: true,
            })
        })
        .collect::<Vec<_>>();

    DocumentTemplateBrokenAssignmentReport {
        summary: DocumentTemplateBrokenAssignmentSummary {
            total_assignments: assignments
                .iter()
                .filter(|assignment| assignment.active)
                .count(),
            broken_assignments: assignments_out.len(),
            generation_blocking_assignments: assignments_out
                .iter()
                .filter(|assignment| assignment.blocks_generation)
                .count(),
        },
        assignments: assignments_out,
    }
}

fn document_template_apply_assignment_health_to_library(
    templates: &[DocumentTemplateLibraryRecord],
    assignments: &[DocumentTemplateAssignmentRecord],
    targets: &[DocumentTemplateAssignmentTarget],
    now: &str,
) -> Vec<DocumentTemplateLibraryRecord> {
    let report = document_template_detect_broken_assignments(assignments, targets, now);
    templates
        .iter()
        .map(|template| {
            let mut template = template.clone();
            template.assignment_health = report
                .assignments
                .iter()
                .find(|issue| issue.template_id == template.id)
                .map(|issue| DocumentTemplateAssignmentHealth {
                    broken: true,
                    reason: Some(issue.message.clone()),
                    route: Some(issue.route.clone()),
                });
            template
        })
        .collect()
}

fn document_template_validate_resolved_assignment_generation(
    assignments: &[DocumentTemplateAssignmentRecord],
    targets: &[DocumentTemplateAssignmentTarget],
    criteria: &DocumentTemplateAssignmentCriteria,
    now: &str,
) -> Result<DocumentTemplateAssignmentResolvedResponse, &'static str> {
    let resolved = document_template_resolve_default_assignment(assignments, criteria)
        .ok_or("document_template_assignment_not_found")?;
    let target = document_template_assignment_target(&resolved.template_id, targets);
    if let Some((reason_code, _, _)) = assignments
        .iter()
        .find(|assignment| assignment.assignment_id == resolved.assignment_id)
        .and_then(|assignment| document_template_broken_assignment_reason(assignment, target, now))
    {
        return Err(reason_code);
    }
    Ok(resolved)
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentTemplateExpirationState {
    pub template_expires_at: Option<String>,
    pub expired_clause_count: usize,
    pub expiring_clause_count: usize,
    pub expired: bool,
    pub owner_notification_required: bool,
    pub message: Option<String>,
}

fn parse_document_template_expiration_date(value: &str) -> Result<NaiveDate, &'static str> {
    let value = value.trim();
    if value.is_empty() {
        return Err("invalid_document_template_expiration_date");
    }
    if let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d") {
        return Ok(date);
    }
    DateTime::parse_from_rfc3339(value)
        .map(|date| date.date_naive())
        .map_err(|_| "invalid_document_template_expiration_date")
}

fn document_template_expiration_state(
    draft: &DocumentTemplateEditorDraft,
    now: DateTime<Utc>,
) -> Result<DocumentTemplateExpirationState, &'static str> {
    let today = now.date_naive();
    let notification_cutoff = today + Duration::days(30);
    let template_expires_at = draft
        .expires_at
        .as_deref()
        .map(parse_document_template_expiration_date)
        .transpose()?;
    let template_expired = template_expires_at.is_some_and(|date| date < today);
    let template_expiring =
        template_expires_at.is_some_and(|date| date >= today && date <= notification_cutoff);
    let mut expired_clause_count = 0;
    let mut expiring_clause_count = 0;

    for section in &draft.legal_sections {
        let Some(expires_at) = section.expires_at.as_deref() else {
            continue;
        };
        let expires_at = parse_document_template_expiration_date(expires_at)?;
        if expires_at < today {
            expired_clause_count += 1;
        } else if expires_at <= notification_cutoff {
            expiring_clause_count += 1;
        }
    }

    let expired = template_expired || expired_clause_count > 0;
    let owner_notification_required = expired || template_expiring || expiring_clause_count > 0;
    let message = if template_expired {
        template_expires_at.map(|date| format!("Template expired: {}", date.format("%Y-%m-%d")))
    } else if expired_clause_count > 0 {
        Some(format!(
            "{expired_clause_count} legal clause expiration blocks generation."
        ))
    } else if template_expiring {
        template_expires_at
            .map(|date| format!("Template expires soon: {}", date.format("%Y-%m-%d")))
    } else if expiring_clause_count > 0 {
        Some(format!(
            "{expiring_clause_count} legal clause expiration notice."
        ))
    } else {
        None
    };

    Ok(DocumentTemplateExpirationState {
        template_expires_at: template_expires_at.map(|date| date.format("%Y-%m-%d").to_string()),
        expired_clause_count,
        expiring_clause_count,
        expired,
        owner_notification_required,
        message,
    })
}

fn validate_document_template_generation_expiration(
    draft: &DocumentTemplateEditorDraft,
    allow_expired_generation: bool,
    now: DateTime<Utc>,
) -> Result<(), &'static str> {
    if allow_expired_generation {
        return Ok(());
    }
    let state = document_template_expiration_state(draft, now)?;
    if state.template_expires_at.as_deref().is_some_and(|date| {
        parse_document_template_expiration_date(date).is_ok_and(|date| date < now.date_naive())
    }) {
        return Err("document_template_expired");
    }
    if state.expired_clause_count > 0 {
        return Err("document_template_clause_expired");
    }
    Ok(())
}

fn document_template_generation_watermarks(
    template_status: Option<&str>,
    generation_context: Option<&str>,
    internal_only: bool,
) -> Result<Vec<DocumentTemplateAppliedWatermark>, &'static str> {
    let mut watermarks = Vec::new();
    if template_status
        .map(str::trim)
        .is_some_and(|status| status.eq_ignore_ascii_case("draft"))
    {
        push_document_template_watermark(&mut watermarks, "draft")?;
    }

    if let Some(context) = generation_context {
        for token in context
            .split(|ch: char| ch == ',' || ch == ';' || ch.is_whitespace())
            .map(str::trim)
            .filter(|token| !token.is_empty())
        {
            push_document_template_watermark(&mut watermarks, token)?;
        }
    }

    if internal_only {
        push_document_template_watermark(&mut watermarks, "internal_only")?;
    }

    watermarks.sort_by_key(|watermark| document_template_watermark_rank(&watermark.code));
    Ok(watermarks)
}

fn push_document_template_watermark(
    watermarks: &mut Vec<DocumentTemplateAppliedWatermark>,
    code: &str,
) -> Result<(), &'static str> {
    let code = normalize_document_template_watermark_code(code)?;
    if watermarks.iter().any(|watermark| watermark.code == code) {
        return Ok(());
    }
    watermarks.push(DocumentTemplateAppliedWatermark {
        code: code.to_string(),
        label: document_template_watermark_label(code).to_string(),
        blocks_external_send: code == "internal_only",
    });
    Ok(())
}

fn normalize_document_template_watermark_code(code: &str) -> Result<&'static str, &'static str> {
    match code.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "draft" => Ok("draft"),
        "void" => Ok("void"),
        "duplicate" => Ok("duplicate"),
        "revised" => Ok("revised"),
        "internal_only" => Ok("internal_only"),
        "sample" => Ok("sample"),
        _ => Err("invalid_document_template_watermark"),
    }
}

fn document_template_watermark_label(code: &str) -> &'static str {
    match code {
        "draft" => "DRAFT",
        "void" => "VOID",
        "duplicate" => "DUPLICATE",
        "revised" => "REVISED",
        "internal_only" => "INTERNAL ONLY",
        "sample" => "SAMPLE",
        _ => "WATERMARK",
    }
}

fn document_template_watermark_rank(code: &str) -> usize {
    match code {
        "draft" => 0,
        "void" => 1,
        "duplicate" => 2,
        "revised" => 3,
        "internal_only" => 4,
        "sample" => 5,
        _ => usize::MAX,
    }
}

fn validate_document_template_watermark_external_send(
    watermarks: &[DocumentTemplateAppliedWatermark],
    recipient_mode: DocumentTemplateRecipientMode,
) -> Result<(), &'static str> {
    if recipient_mode.external()
        && watermarks
            .iter()
            .any(|watermark| watermark.blocks_external_send)
    {
        Err("document_template_internal_only_watermark_external_send_blocked")
    } else {
        Ok(())
    }
}

fn document_template_generation_queue_create(
    request: DocumentTemplateGenerationQueueRequest,
) -> Result<DocumentTemplateGenerationQueueResponse, &'static str> {
    let template_id = request.template_id.trim();
    if template_id.is_empty() {
        return Err("document_template_generation_queue_template_required");
    }
    let template_version = request.template_version.trim();
    if template_version.is_empty() {
        return Err("document_template_generation_queue_version_required");
    }
    let output_format = request.output_format.trim().to_ascii_lowercase();
    if !matches!(output_format.as_str(), "pdf" | "docx") {
        return Err("invalid_document_template_generation_queue_format");
    }
    let requested_by = request.requested_by.trim();
    if requested_by.is_empty() {
        return Err("document_template_generation_queue_actor_required");
    }
    let mut load_ids = request
        .load_ids
        .iter()
        .map(|load_id| load_id.trim())
        .filter(|load_id| !load_id.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    load_ids.sort();
    load_ids.dedup();
    if load_ids.is_empty() {
        return Err("document_template_generation_queue_load_required");
    }

    let jobs = load_ids
        .iter()
        .enumerate()
        .map(|(index, load_id)| DocumentTemplateGenerationQueueJob {
            job_id: format!(
                "dtq-{}-{}",
                safe_document_template_file_part(template_id),
                index + 1
            ),
            template_id: template_id.to_string(),
            template_version: template_version.to_string(),
            load_id: load_id.clone(),
            output_format: output_format.clone(),
            status: "queued".to_string(),
            failure_reason: None,
            retry_count: 0,
            generated_document_id: None,
        })
        .collect::<Vec<_>>();

    let mut response = DocumentTemplateGenerationQueueResponse {
        queue_id: format!("dtq-{}", safe_document_template_file_part(template_id)),
        queue_state: "queued".to_string(),
        requested_by: requested_by.to_string(),
        status_counts: DocumentTemplateGenerationQueueStatusCounts::default(),
        jobs,
    };
    document_template_generation_queue_refresh_status(&mut response);
    Ok(response)
}

fn document_template_generation_queue_refresh_status(
    queue: &mut DocumentTemplateGenerationQueueResponse,
) {
    let mut counts = DocumentTemplateGenerationQueueStatusCounts::default();
    for job in &queue.jobs {
        match job.status.as_str() {
            "running" => counts.running += 1,
            "retrying" => counts.retrying += 1,
            "failed" => counts.failed += 1,
            "complete" => counts.complete += 1,
            _ => counts.queued += 1,
        }
    }
    queue.queue_state = if counts.running > 0 {
        "running"
    } else if counts.retrying > 0 {
        "retrying"
    } else if counts.failed > 0 {
        "failed"
    } else if counts.complete == queue.jobs.len() && !queue.jobs.is_empty() {
        "complete"
    } else {
        "queued"
    }
    .to_string();
    queue.status_counts = counts;
}

fn document_template_generation_queue_job_mut<'a>(
    queue: &'a mut DocumentTemplateGenerationQueueResponse,
    load_id: &str,
) -> Result<&'a mut DocumentTemplateGenerationQueueJob, &'static str> {
    let load_id = load_id.trim();
    queue
        .jobs
        .iter_mut()
        .find(|job| job.load_id == load_id)
        .ok_or("document_template_generation_queue_job_not_found")
}

fn document_template_generation_queue_mark_running(
    queue: &mut DocumentTemplateGenerationQueueResponse,
    load_id: &str,
) -> Result<(), &'static str> {
    let job = document_template_generation_queue_job_mut(queue, load_id)?;
    if !matches!(job.status.as_str(), "queued" | "retrying") {
        return Err("invalid_document_template_generation_queue_state");
    }
    job.status = "running".to_string();
    job.failure_reason = None;
    document_template_generation_queue_refresh_status(queue);
    Ok(())
}

fn document_template_generation_queue_mark_complete(
    queue: &mut DocumentTemplateGenerationQueueResponse,
    load_id: &str,
    generated_document_id: &str,
) -> Result<(), &'static str> {
    let generated_document_id = generated_document_id.trim();
    if generated_document_id.is_empty() {
        return Err("document_template_generation_queue_document_required");
    }
    let job = document_template_generation_queue_job_mut(queue, load_id)?;
    if job.status != "running" {
        return Err("invalid_document_template_generation_queue_state");
    }
    job.status = "complete".to_string();
    job.failure_reason = None;
    job.generated_document_id = Some(generated_document_id.to_string());
    document_template_generation_queue_refresh_status(queue);
    Ok(())
}

fn document_template_generation_queue_mark_retrying(
    queue: &mut DocumentTemplateGenerationQueueResponse,
    load_id: &str,
    failure_reason: &str,
) -> Result<(), &'static str> {
    let failure_reason = failure_reason.trim();
    if failure_reason.is_empty() {
        return Err("document_template_generation_queue_failure_reason_required");
    }
    let job = document_template_generation_queue_job_mut(queue, load_id)?;
    if job.status == "complete" {
        return Err("invalid_document_template_generation_queue_state");
    }
    job.status = "retrying".to_string();
    job.failure_reason = Some(failure_reason.chars().take(500).collect());
    job.retry_count += 1;
    document_template_generation_queue_refresh_status(queue);
    Ok(())
}

fn document_template_generation_queue_mark_failed(
    queue: &mut DocumentTemplateGenerationQueueResponse,
    load_id: &str,
    failure_reason: &str,
) -> Result<(), &'static str> {
    let failure_reason = failure_reason.trim();
    if failure_reason.is_empty() {
        return Err("document_template_generation_queue_failure_reason_required");
    }
    let job = document_template_generation_queue_job_mut(queue, load_id)?;
    if job.status == "complete" {
        return Err("invalid_document_template_generation_queue_state");
    }
    job.status = "failed".to_string();
    job.failure_reason = Some(failure_reason.chars().take(500).collect());
    document_template_generation_queue_refresh_status(queue);
    Ok(())
}

fn validate_document_template_publish_recipient_controls(
    controls: Option<&DocumentTemplateRecipientControls>,
) -> Result<(), &'static str> {
    let Some(controls) = controls else {
        return Err("document_template_recipient_controls_required");
    };
    if document_template_recipient_control_summary(controls)
        .allowed_recipients
        .is_empty()
    {
        return Err("document_template_recipient_required");
    }
    Ok(())
}

fn validate_document_template_recipient_allowed(
    controls: Option<&DocumentTemplateRecipientControls>,
    recipient_mode: DocumentTemplateRecipientMode,
) -> Result<(), &'static str> {
    let Some(controls) = controls else {
        return Ok(());
    };
    let allowed = match recipient_mode {
        DocumentTemplateRecipientMode::Internal => controls.internal_users,
        DocumentTemplateRecipientMode::Customer => controls.customer,
        DocumentTemplateRecipientMode::Carrier => controls.carrier,
        DocumentTemplateRecipientMode::Driver => controls.driver,
        DocumentTemplateRecipientMode::Accounting => controls.accounting,
        DocumentTemplateRecipientMode::Compliance => controls.compliance,
    };
    if allowed {
        Ok(())
    } else {
        Err("document_template_recipient_not_allowed")
    }
}

fn document_template_recipient_control_summary(
    controls: &DocumentTemplateRecipientControls,
) -> DocumentTemplateRecipientControlSummary {
    let mut allowed_recipients = Vec::new();
    for (allowed, name) in [
        (controls.customer, "customer"),
        (controls.carrier, "carrier"),
        (controls.driver, "driver"),
        (controls.internal_users, "internal_users"),
        (controls.accounting, "accounting"),
        (controls.compliance, "compliance"),
    ] {
        if allowed {
            allowed_recipients.push(name.to_string());
        }
    }
    DocumentTemplateRecipientControlSummary {
        external_recipients_allowed: controls.customer || controls.carrier || controls.driver,
        allowed_recipients,
    }
}

fn validate_document_template_editor_draft(
    draft: &DocumentTemplateEditorDraft,
) -> Result<(), &'static str> {
    if draft.template_body.trim().is_empty() {
        return Err("document_template_body_required");
    }
    if let Some(expires_at) = draft.expires_at.as_deref() {
        parse_document_template_expiration_date(expires_at)?;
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
        if let Some(expires_at) = section.expires_at.as_deref() {
            parse_document_template_expiration_date(expires_at)?;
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
    validate_document_template_customer_terms(draft)?;
    validate_document_template_carrier_terms(draft)?;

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
    for term in &draft.customer_terms {
        document_template_validate_conditional_text(&term.body)?;
    }
    for term in &draft.carrier_terms {
        document_template_validate_conditional_text(&term.body)?;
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

fn document_template_e_signature_readiness(
    template_id: &str,
    draft: &DocumentTemplateEditorDraft,
    required_document_mappings: &[DocumentTemplateRequiredDocumentMapping],
) -> Result<DocumentTemplateESignatureReadiness, &'static str> {
    let template_id = template_id.trim();
    if template_id.is_empty() {
        return Err("document_template_e_signature_template_required");
    }
    validate_document_template_editor_draft(draft)?;

    let mut signer_roles = Vec::new();
    let mut signature_fields = Vec::new();
    let mut routing_order = Vec::new();
    for (index, block) in draft.signature_blocks.iter().enumerate() {
        let role = block.role.trim().to_string();
        let label = block.label.trim().to_string();
        let routing_index = index + 1;
        signer_roles.push(DocumentTemplateESignatureSignerRole {
            role: role.clone(),
            label: label.clone(),
            routing_order: routing_index,
            required: block.required,
        });
        signature_fields.push(DocumentTemplateESignatureField {
            field_id: format!(
                "{}-signature-{}-{}",
                safe_document_template_file_part(template_id).to_ascii_lowercase(),
                safe_document_template_file_part(&role).to_ascii_lowercase(),
                routing_index
            ),
            role: role.clone(),
            label,
            routing_order: routing_index,
            required: block.required,
        });
        routing_order.push(role);
    }

    let mut required_documents = required_document_mappings
        .iter()
        .filter(|mapping| {
            mapping.template_id.trim() == template_id && mapping.required && mapping.active
        })
        .map(|mapping| mapping.document_type.trim().to_ascii_lowercase())
        .filter(|document_type| !document_type.is_empty())
        .collect::<Vec<_>>();
    required_documents.sort();
    required_documents.dedup();

    let mut issues = Vec::new();
    if signer_roles.is_empty() {
        issues.push("document_template_e_signature_signer_required");
    }
    if signature_fields.is_empty() {
        issues.push("document_template_e_signature_field_required");
    }

    Ok(DocumentTemplateESignatureReadiness {
        template_id: template_id.to_string(),
        integration_ready: issues.is_empty(),
        provider_send_allowed: false,
        signer_roles,
        signature_fields,
        routing_order,
        required_documents,
        issues,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DocumentTemplateRecipientMode {
    Internal,
    Customer,
    Carrier,
    Driver,
    Accounting,
    Compliance,
}

impl DocumentTemplateRecipientMode {
    fn parse(value: Option<&str>) -> Result<Self, &'static str> {
        match value.map(str::trim).filter(|value| !value.is_empty()) {
            None | Some("internal") => Ok(Self::Internal),
            Some("internal_users") => Ok(Self::Internal),
            Some("customer") => Ok(Self::Customer),
            Some("carrier") => Ok(Self::Carrier),
            Some("driver") => Ok(Self::Driver),
            Some("accounting") => Ok(Self::Accounting),
            Some("compliance") => Ok(Self::Compliance),
            Some(_) => Err("invalid_document_template_recipient_mode"),
        }
    }

    fn external(self) -> bool {
        matches!(self, Self::Customer | Self::Carrier | Self::Driver)
    }

    fn key(self) -> &'static str {
        match self {
            Self::Internal => "internal",
            Self::Customer => "customer",
            Self::Carrier => "carrier",
            Self::Driver => "driver",
            Self::Accounting => "accounting",
            Self::Compliance => "compliance",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DocumentTemplateSampleDataSurface {
    Preview,
    Generation,
    ExternalSend,
    AuditAsReal,
}

const DOCUMENT_TEMPLATE_SAMPLE_PREVIEW_NOTICE: &str =
    "Sample preview only. Not valid for generation, send, or audit.";

fn validate_document_template_sample_data_policy(
    surface: DocumentTemplateSampleDataSurface,
    sample_data: bool,
) -> Result<(), &'static str> {
    if !sample_data {
        return Ok(());
    }

    match surface {
        DocumentTemplateSampleDataSurface::Preview => Ok(()),
        DocumentTemplateSampleDataSurface::Generation => {
            Err("document_template_sample_data_generation_blocked")
        }
        DocumentTemplateSampleDataSurface::ExternalSend => {
            Err("document_template_sample_data_send_blocked")
        }
        DocumentTemplateSampleDataSurface::AuditAsReal => {
            Err("document_template_sample_data_audit_blocked")
        }
    }
}

fn document_template_request_uses_sample_data(
    sample_data: Option<bool>,
    generation_context: Option<&str>,
) -> bool {
    sample_data.unwrap_or(false)
        || generation_context.is_some_and(|context| {
            context
                .split(|ch: char| ch == ',' || ch == ';' || ch.is_whitespace())
                .any(|token| token.trim().eq_ignore_ascii_case("sample"))
        })
}

fn document_template_sample_preview_data(
    template_type: &str,
) -> Result<HashMap<String, String>, &'static str> {
    let template_type = template_type.trim();
    if template_type.is_empty() {
        return Err("document_template_sample_template_type_required");
    }

    Ok(HashMap::from([
        ("load.number".to_string(), "SAMPLE-LOAD".to_string()),
        ("load.status".to_string(), "Sample only".to_string()),
        ("customer.name".to_string(), "Sample Customer".to_string()),
        ("carrier.name".to_string(), "Sample Carrier".to_string()),
        ("pricing.total_rate".to_string(), "0.00".to_string()),
        (
            "company.legal_name".to_string(),
            "Sample Company".to_string(),
        ),
        (
            "document.generated_at".to_string(),
            "2026-05-31T12:00:00Z".to_string(),
        ),
        ("document.type".to_string(), template_type.to_string()),
    ]))
}

fn render_document_template_preview_sample(
    template_id: &str,
    draft: &DocumentTemplateEditorDraft,
    load_data: &HashMap<String, String>,
    recipient_mode: DocumentTemplateRecipientMode,
) -> DocumentTemplatePreviewResponse {
    let mut preview = render_document_template_preview_for_recipient(
        template_id,
        "sample-design-preview",
        draft,
        load_data,
        recipient_mode,
    );
    preview.sample_preview = true;
    preview.sample_notice = Some(DOCUMENT_TEMPLATE_SAMPLE_PREVIEW_NOTICE.to_string());
    preview
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DocumentTemplateFieldSensitivityLevel {
    sensitivity: &'static str,
    external_visibility: bool,
}

const DOCUMENT_TEMPLATE_MERGE_FIELDS: [DocumentTemplateMergeFieldRecord; 55] = [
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
    DocumentTemplateMergeFieldRecord {
        group: "compliance",
        value: "compliance.regulatory_note",
        label: "Regulatory Note",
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

fn document_template_merge_field_sensitivity(
    field: &DocumentTemplateMergeFieldRecord,
) -> &'static str {
    document_template_field_sensitivity_for_value(field.value, field.group).sensitivity
}

fn document_template_field_sensitivity_for_value(
    value: &str,
    group: &str,
) -> DocumentTemplateFieldSensitivityLevel {
    let sensitivity = match value {
        "credentials.api_key"
        | "customer.private_contact_email"
        | "carrier.private_contact_email" => "restricted",
        "internal.notes" => "internal",
        "accounting.internal_cost" => "accounting-only",
        "compliance.regulatory_note" => "compliance-only",
        "carrier.name" | "carrier.mc_number" | "carrier.contact_email" => "carrier-visible",
        "pricing.margin" | "calc.margin_total" => "internal",
        _ if group == "accounting" => "accounting-only",
        _ if group == "compliance" => "compliance-only",
        _ if group == "credentials" => "restricted",
        _ if group == "internal" => "internal",
        _ if group == "carrier" => "carrier-visible",
        _ => "customer-visible",
    };

    DocumentTemplateFieldSensitivityLevel {
        sensitivity,
        external_visibility: matches!(sensitivity, "customer-visible" | "carrier-visible"),
    }
}

fn document_template_merge_field_data_type(value: &str) -> &'static str {
    if value.ends_with("_at") || value.ends_with("_time") {
        "datetime"
    } else if value.contains("amount")
        || value.contains("cost")
        || value.contains("rate")
        || value.contains("total")
        || value.contains("linehaul")
        || value.contains("surcharge")
        || value.contains("margin")
    {
        "currency"
    } else if value.ends_with("weight") || value.ends_with("pieces") || value.ends_with("sequence")
    {
        "number"
    } else {
        "string"
    }
}

fn document_template_merge_field_example_value(value: &str) -> &'static str {
    match value {
        "load.number" => "SBR-1001",
        "load.status" => "covered",
        "load.mode" => "truckload",
        "stop.pickup_city" => "Chicago",
        "stop.delivery_city" => "Dallas",
        "stop.appointment_time" => "2026-05-31T10:00:00Z",
        "customer.name" => "Acme Foods",
        "carrier.name" => "Northstar Carrier",
        "pricing.total_rate" => "2250.00",
        "company.legal_name" => "Saber Logistics LLC",
        _ => "Example value",
    }
}

fn document_template_merge_field_external_visibility(sensitivity: &str, group: &str) -> bool {
    matches!(sensitivity, "customer-visible" | "carrier-visible")
        && !matches!(group, "internal" | "credentials" | "accounting")
}

fn document_template_field_sensitivity_level(
    field: &str,
) -> Option<DocumentTemplateFieldSensitivityLevel> {
    let field = field.trim();
    DOCUMENT_TEMPLATE_MERGE_FIELDS
        .iter()
        .find(|record| record.value == field)
        .map(|record| document_template_field_sensitivity_for_value(record.value, record.group))
}

fn document_template_field_visible_for_recipient(
    field: &str,
    recipient_mode: DocumentTemplateRecipientMode,
) -> bool {
    let Some(level) = document_template_field_sensitivity_level(field) else {
        return false;
    };

    match level.sensitivity {
        "restricted" => false,
        "internal" => matches!(recipient_mode, DocumentTemplateRecipientMode::Internal),
        "customer-visible" => matches!(
            recipient_mode,
            DocumentTemplateRecipientMode::Internal
                | DocumentTemplateRecipientMode::Customer
                | DocumentTemplateRecipientMode::Carrier
                | DocumentTemplateRecipientMode::Driver
        ),
        "carrier-visible" => matches!(
            recipient_mode,
            DocumentTemplateRecipientMode::Internal | DocumentTemplateRecipientMode::Carrier
        ),
        "accounting-only" => matches!(
            recipient_mode,
            DocumentTemplateRecipientMode::Internal | DocumentTemplateRecipientMode::Accounting
        ),
        "compliance-only" => matches!(
            recipient_mode,
            DocumentTemplateRecipientMode::Internal | DocumentTemplateRecipientMode::Compliance
        ),
        _ => false,
    }
}

fn document_template_merge_field_catalog() -> Vec<DocumentTemplateMergeFieldCatalogRecord> {
    DOCUMENT_TEMPLATE_MERGE_FIELDS
        .iter()
        .map(|field| {
            let sensitivity = document_template_merge_field_sensitivity(field);
            DocumentTemplateMergeFieldCatalogRecord {
                group: field.group.to_string(),
                value: field.value.to_string(),
                label: field.label.to_string(),
                data_type: document_template_merge_field_data_type(field.value).to_string(),
                source: field.group.to_string(),
                sensitivity: sensitivity.to_string(),
                external_visibility: document_template_merge_field_external_visibility(
                    sensitivity,
                    field.group,
                ),
                example_value: document_template_merge_field_example_value(field.value).to_string(),
                version: 1,
                active: true,
                retired_at: None,
            }
        })
        .collect()
}

fn validate_document_template_merge_field_catalog_record(
    field: &DocumentTemplateMergeFieldCatalogRecord,
) -> Result<(), &'static str> {
    if field.group.trim().is_empty()
        || field.value.trim().is_empty()
        || field.label.trim().is_empty()
        || field.source.trim().is_empty()
        || field.example_value.trim().is_empty()
    {
        return Err("document_template_merge_field_catalog_required");
    }
    if !field
        .value
        .chars()
        .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '.' | '_'))
        || !field.value.contains('.')
    {
        return Err("invalid_document_template_merge_field_catalog_value");
    }
    if !matches!(
        field.data_type.as_str(),
        "string" | "number" | "date" | "datetime" | "boolean" | "currency"
    ) {
        return Err("invalid_document_template_merge_field_data_type");
    }
    if !matches!(
        field.sensitivity.as_str(),
        "internal"
            | "customer-visible"
            | "carrier-visible"
            | "accounting-only"
            | "compliance-only"
            | "restricted"
    ) {
        return Err("invalid_document_template_merge_field_sensitivity");
    }
    if field.external_visibility
        && matches!(
            field.sensitivity.as_str(),
            "internal" | "accounting-only" | "compliance-only" | "restricted"
        )
    {
        return Err("document_template_merge_field_external_visibility_forbidden");
    }
    Ok(())
}

fn document_template_merge_field_catalog_operation(
    action: &str,
) -> Result<&'static str, &'static str> {
    match action.trim() {
        "create" => Ok("document_template_merge_field_created"),
        "update" => Ok("document_template_merge_field_updated"),
        "retire" => Ok("document_template_merge_field_retired"),
        "restore" => Ok("document_template_merge_field_restored"),
        _ => Err("invalid_document_template_merge_field_catalog_action"),
    }
}

fn document_template_apply_merge_field_catalog_mutation(
    current_catalog: Vec<DocumentTemplateMergeFieldCatalogRecord>,
    request: DocumentTemplateMergeFieldCatalogMutationRequest,
    actor: &str,
) -> Result<DocumentTemplateMergeFieldCatalogMutationResponse, &'static str> {
    let operation = document_template_merge_field_catalog_operation(&request.action)?;
    let mut catalog = if current_catalog.is_empty() {
        request.current_catalog
    } else {
        current_catalog
    };
    if catalog.is_empty() {
        catalog = document_template_merge_field_catalog();
    }
    let mut field = request.field;
    field.group = field.group.trim().to_string();
    field.value = field.value.trim().to_string();
    field.label = field.label.trim().to_string();
    field.data_type = field.data_type.trim().to_string();
    field.source = field.source.trim().to_string();
    field.sensitivity = field.sensitivity.trim().to_string();
    field.example_value = field.example_value.trim().to_string();

    let existing_index = catalog
        .iter()
        .position(|existing| existing.value.eq_ignore_ascii_case(&field.value));

    match request.action.trim() {
        "create" => {
            if existing_index.is_some() {
                return Err("document_template_merge_field_already_exists");
            }
            field.version = 1;
            field.active = true;
            field.retired_at = None;
            validate_document_template_merge_field_catalog_record(&field)?;
            catalog.push(field.clone());
        }
        "update" => {
            let Some(index) = existing_index else {
                return Err("document_template_merge_field_not_found");
            };
            validate_document_template_merge_field_catalog_record(&field)?;
            field.version = catalog[index].version.saturating_add(1);
            field.active = true;
            field.retired_at = None;
            catalog[index] = field.clone();
        }
        "retire" => {
            let Some(index) = existing_index else {
                return Err("document_template_merge_field_not_found");
            };
            field = catalog[index].clone();
            field.version = field.version.saturating_add(1);
            field.active = false;
            field.retired_at = Some("pending_persisted_timestamp".to_string());
            catalog[index] = field.clone();
        }
        "restore" => {
            let Some(index) = existing_index else {
                return Err("document_template_merge_field_not_found");
            };
            field = catalog[index].clone();
            field.version = field.version.saturating_add(1);
            field.active = true;
            field.retired_at = None;
            catalog[index] = field.clone();
        }
        _ => return Err("invalid_document_template_merge_field_catalog_action"),
    }

    Ok(DocumentTemplateMergeFieldCatalogMutationResponse {
        audit_event: DocumentTemplateMergeFieldCatalogAuditEvent {
            operation,
            field_value: field.value.clone(),
            actor: actor.trim().to_string(),
            version: field.version,
            reason: request
                .reason
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
            route: "PUT /api/document-templates/merge-fields",
        },
        field,
        catalog,
    })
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

    let singleton_fields = document_template_merge_fields_used_for_singleton_validation(draft);
    for field in singleton_merge_fields() {
        if singleton_fields
            .iter()
            .filter(|used| used.as_str() == *field)
            .count()
            > 1
        {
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
    !document_template_field_visible_for_recipient(field, recipient_mode)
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
    fields.extend(
        draft
            .customer_terms
            .iter()
            .flat_map(|term| document_template_text_merge_fields(&term.body)),
    );
    fields.extend(
        draft
            .carrier_terms
            .iter()
            .flat_map(|term| document_template_text_merge_fields(&term.body)),
    );
    fields
}

fn document_template_merge_fields_used_for_singleton_validation(
    draft: &DocumentTemplateEditorDraft,
) -> Vec<String> {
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
        &document_template_controlled_legal_text(draft, &load_data),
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
        sample_preview: false,
        sample_notice: None,
    }
}

fn document_template_controlled_legal_text(
    draft: &DocumentTemplateEditorDraft,
    load_data: &HashMap<String, String>,
) -> String {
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
    sections.extend(
        draft
            .customer_terms
            .iter()
            .filter(|term| document_template_customer_term_matches_load(term, load_data))
            .map(|term| format!("{}\n{}", term.label.trim(), term.body.trim())),
    );
    sections.extend(
        draft
            .carrier_terms
            .iter()
            .filter(|term| document_template_carrier_term_matches_load(term, load_data))
            .map(|term| format!("{}\n{}", term.label.trim(), term.body.trim())),
    );
    sections.join("\n\n")
}

fn document_template_customer_term_matches_load(
    term: &DocumentTemplateCustomerTerm,
    load_data: &HashMap<String, String>,
) -> bool {
    if !term.active || term.approval_status.as_deref().map(str::trim) != Some("approved") {
        return false;
    }
    let customer_id = load_data
        .get("customer.id")
        .map(String::as_str)
        .unwrap_or_default()
        .trim();
    let customer_name = load_data
        .get("customer.name")
        .map(String::as_str)
        .unwrap_or_default()
        .trim();

    (!term.customer_id.trim().is_empty() && term.customer_id.trim() == customer_id)
        || (!term.customer_name.trim().is_empty()
            && term
                .customer_name
                .trim()
                .eq_ignore_ascii_case(customer_name))
}

fn document_template_carrier_term_matches_load(
    term: &DocumentTemplateCarrierTerm,
    load_data: &HashMap<String, String>,
) -> bool {
    if !term.active || term.approval_status.as_deref().map(str::trim) != Some("approved") {
        return false;
    }
    let carrier_id = load_data
        .get("carrier.id")
        .map(String::as_str)
        .unwrap_or_default()
        .trim();
    let carrier_name = load_data
        .get("carrier.name")
        .map(String::as_str)
        .unwrap_or_default()
        .trim();

    (!term.carrier_id.trim().is_empty() && term.carrier_id.trim() == carrier_id)
        || (!term.carrier_name.trim().is_empty()
            && term.carrier_name.trim().eq_ignore_ascii_case(carrier_name))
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
    watermarks: Vec<DocumentTemplateAppliedWatermark>,
) -> Result<DocumentTemplateGeneratedDocumentMetadata, &'static str> {
    document_template_pdf_generation_contract_for_recipient(
        template_id,
        load_id,
        draft,
        load_data,
        existing_file_names,
        watermarks,
        DocumentTemplateRecipientMode::Internal,
    )
}

fn document_template_pdf_generation_contract_for_recipient(
    template_id: &str,
    load_id: Uuid,
    draft: &DocumentTemplateEditorDraft,
    load_data: &HashMap<String, String>,
    existing_file_names: &[String],
    watermarks: Vec<DocumentTemplateAppliedWatermark>,
    recipient_mode: DocumentTemplateRecipientMode,
) -> Result<DocumentTemplateGeneratedDocumentMetadata, &'static str> {
    validate_document_template_output_redaction(draft, recipient_mode)?;
    let preview = render_document_template_preview_for_recipient(
        template_id,
        &load_id.to_string(),
        draft,
        load_data,
        recipient_mode,
    );
    let output_validation = document_template_validate_rendered_output("pdf", draft, &preview);
    document_template_require_output_validation(&output_validation, "document_template_pdf")?;
    let rendered_parts = vec![
        preview.rendered_header.clone(),
        preview.rendered_body.clone(),
        preview.rendered_footer.clone(),
        preview.rendered_terms.clone(),
    ];
    let performance_limits = document_template_performance_assessment(
        draft,
        &rendered_parts,
        &document_template_default_performance_limits(),
    );
    validate_document_template_performance_limits(&performance_limits)?;
    let quality_check =
        document_template_accessibility_print_quality_check(DocumentTemplateQualityCheckRequest {
            template_type: draft
                .template_type
                .as_deref()
                .unwrap_or("custom")
                .to_string(),
            page_settings: draft.page_settings.clone(),
            rendered_body: preview.rendered_body.clone(),
            rendered_header: preview.rendered_header.clone(),
            rendered_footer: preview.rendered_footer.clone(),
            rendered_terms: preview.rendered_terms.clone(),
        });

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

    let generated_document_id = Uuid::new_v4().to_string();
    let file_name = document_template_output_file_name(
        load_number,
        template_type,
        customer_name,
        generated_date,
        "pdf",
        existing_file_names,
    );

    Ok(DocumentTemplateGeneratedDocumentMetadata {
        id: generated_document_id.clone(),
        template_id: template_id.to_string(),
        load_id: load_id.to_string(),
        file_name,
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
        legal_sections_preserved: document_template_has_controlled_terms(draft),
        watermarks,
        storage_policy: document_template_output_storage_policy(
            &generated_document_id,
            &load_id.to_string(),
            load_data,
            "application/pdf",
        ),
        immutable_snapshot: document_template_generated_document_snapshot(
            template_id,
            "draft",
            draft,
            load_data,
            &[
                preview.rendered_header.as_str(),
                preview.rendered_body.as_str(),
                preview.rendered_footer.as_str(),
                preview.rendered_terms.as_str(),
            ],
            "pdf",
        ),
        regeneration_policy: document_template_regeneration_policy("generated"),
        external_send_policy: document_template_external_send_policy(None),
        email_body_policy: document_template_email_body_policy(),
        output_validation,
        performance_limits,
        quality_check,
    })
}

fn document_template_output_storage_policy(
    generated_document_id: &str,
    load_id: &str,
    load_data: &HashMap<String, String>,
    content_type: &'static str,
) -> DocumentTemplateOutputStoragePolicy {
    let mut linked_records = vec![
        DocumentTemplateOutputStorageLink {
            record_type: "document".to_string(),
            record_id: generated_document_id.to_string(),
        },
        DocumentTemplateOutputStorageLink {
            record_type: "load".to_string(),
            record_id: load_id.to_string(),
        },
    ];

    for (record_type, data_key) in [
        ("customer", "customer.id"),
        ("customer", "customer.name"),
        ("carrier", "carrier.id"),
        ("carrier", "carrier.name"),
        ("invoice", "invoice.id"),
        ("task", "task.id"),
    ] {
        if linked_records
            .iter()
            .any(|link| link.record_type == record_type)
        {
            continue;
        }
        if let Some(record_id) = load_data
            .get(data_key)
            .map(String::as_str)
            .filter(|value| !value.trim().is_empty())
        {
            linked_records.push(DocumentTemplateOutputStorageLink {
                record_type: record_type.to_string(),
                record_id: record_id.trim().to_string(),
            });
        }
    }

    DocumentTemplateOutputStoragePolicy {
        storage_scope: "documents",
        storage_state: "linked",
        content_type,
        retention_policy: "standard_document_retention",
        purge_policy: "purge_after_retention_unless_legal_hold",
        legal_hold_state: load_data
            .get("document.legal_hold")
            .map(String::as_str)
            .filter(|value| matches!(value.trim(), "true" | "legal_hold" | "on_hold"))
            .map(|_| "legal_hold")
            .unwrap_or("not_on_hold"),
        purge_blocked: true,
        linked_records,
    }
}

fn document_template_generated_document_snapshot(
    template_id: &str,
    template_version: &str,
    draft: &DocumentTemplateEditorDraft,
    load_data: &HashMap<String, String>,
    rendered_parts: &[&str],
    output_format: &str,
) -> DocumentTemplateImmutableGeneratedSnapshot {
    let actor = load_data
        .get("document.generated_by")
        .or_else(|| load_data.get("actor.email"))
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("system")
        .trim()
        .to_string();
    let generated_at = load_data
        .get("document.generated_at")
        .or_else(|| load_data.get("load.date"))
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("pending-date")
        .trim()
        .to_string();

    DocumentTemplateImmutableGeneratedSnapshot {
        immutable: true,
        template_id: template_id.to_string(),
        template_version: template_version.to_string(),
        data_snapshot_hash: document_template_data_snapshot_hash(load_data),
        generated_file_hash: document_template_generated_file_hash(
            template_id,
            template_version,
            draft,
            rendered_parts,
            output_format,
        ),
        actor,
        generated_at,
        edit_policy: "append_only_generated_document".to_string(),
    }
}

fn document_template_data_snapshot_hash(load_data: &HashMap<String, String>) -> String {
    let mut pairs = load_data.iter().collect::<Vec<_>>();
    pairs.sort_by(|left, right| left.0.cmp(right.0));
    let mut snapshot = String::new();
    for (key, value) in pairs {
        snapshot.push_str(key.trim());
        snapshot.push('=');
        snapshot.push_str(value.trim());
        snapshot.push('\n');
    }
    document_template_hash_text("data", &snapshot)
}

fn document_template_generated_file_hash(
    template_id: &str,
    template_version: &str,
    draft: &DocumentTemplateEditorDraft,
    rendered_parts: &[&str],
    output_format: &str,
) -> String {
    let mut snapshot = String::new();
    snapshot.push_str(template_id.trim());
    snapshot.push('\n');
    snapshot.push_str(template_version.trim());
    snapshot.push('\n');
    snapshot.push_str(output_format.trim());
    snapshot.push('\n');
    snapshot.push_str(draft.template_type.as_deref().unwrap_or("custom").trim());
    snapshot.push('\n');
    for part in rendered_parts {
        snapshot.push_str(part);
        snapshot.push('\n');
    }
    document_template_hash_text("file", &snapshot)
}

fn document_template_hash_text(kind: &str, value: &str) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    kind.hash(&mut hasher);
    value.hash(&mut hasher);
    format!("dt-{kind}-{:016x}", hasher.finish())
}

fn validate_document_template_generated_document_immutable(
    snapshot: &DocumentTemplateImmutableGeneratedSnapshot,
    requested_template_id: &str,
    requested_template_version: &str,
    requested_data_snapshot_hash: &str,
    requested_file_hash: &str,
) -> Result<(), &'static str> {
    if !snapshot.immutable {
        return Err("document_template_generated_document_mutable");
    }
    if snapshot.template_id != requested_template_id
        || snapshot.template_version != requested_template_version
        || snapshot.data_snapshot_hash != requested_data_snapshot_hash
    {
        return Err("document_template_generated_document_snapshot_mismatch");
    }
    if snapshot.generated_file_hash != requested_file_hash {
        return Err("document_template_generated_document_file_hash_mismatch");
    }
    Ok(())
}

fn document_template_regeneration_policy(
    current_status: &str,
) -> DocumentTemplateRegenerationPolicy {
    let status = current_status.trim().to_ascii_lowercase();
    let allowed_actions = match status.as_str() {
        "voided" | "superseded" | "purged" | "deleted" => Vec::new(),
        "failed" => vec!["regenerate".to_string(), "duplicate".to_string()],
        _ => vec![
            "regenerate".to_string(),
            "revise".to_string(),
            "void".to_string(),
            "supersede".to_string(),
            "duplicate".to_string(),
        ],
    };

    DocumentTemplateRegenerationPolicy {
        allowed_actions,
        reason_required_actions: vec![
            "revise".to_string(),
            "void".to_string(),
            "supersede".to_string(),
        ],
        audit_required: true,
        preserve_original_document: true,
    }
}

fn document_template_regeneration_decision(
    request: DocumentTemplateRegenerationDecisionRequest,
) -> Result<DocumentTemplateRegenerationDecision, &'static str> {
    if request.generated_document_id.trim().is_empty() {
        return Err("document_template_regeneration_document_required");
    }
    if request.actor.trim().is_empty() {
        return Err("document_template_regeneration_actor_required");
    }
    if !request.immutable_snapshot.immutable {
        return Err("document_template_regeneration_immutable_snapshot_required");
    }

    let action = request.action.trim().to_ascii_lowercase();
    let policy = document_template_regeneration_policy(&request.current_status);
    if !policy
        .allowed_actions
        .iter()
        .any(|allowed| allowed == &action)
    {
        return Err("document_template_regeneration_action_not_allowed");
    }

    let reason_required = policy
        .reason_required_actions
        .iter()
        .any(|required| required == &action);
    let reason = request
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    if reason_required && reason.is_none() {
        return Err("document_template_regeneration_reason_required");
    }

    let (next_status, audit_operation) = match action.as_str() {
        "regenerate" => ("regenerated", "document_template_generation_regenerated"),
        "revise" => ("revision_required", "document_template_generation_revised"),
        "void" => ("voided", "document_template_generation_voided"),
        "supersede" => ("superseded", "document_template_generation_superseded"),
        "duplicate" => ("duplicated", "document_template_generation_duplicated"),
        _ => return Err("document_template_regeneration_action_not_allowed"),
    };

    Ok(DocumentTemplateRegenerationDecision {
        generated_document_id: request.generated_document_id.trim().to_string(),
        action,
        allowed: true,
        reason_required,
        reason,
        actor: request.actor.trim().to_string(),
        next_status,
        audit_required: policy.audit_required,
        audit_operation,
        preserve_original_document: policy.preserve_original_document,
    })
}

fn document_template_external_send_policy(
    controls: Option<&DocumentTemplateRecipientControls>,
) -> DocumentTemplateExternalSendPolicy {
    let fallback = DocumentTemplateRecipientControls {
        customer: true,
        carrier: true,
        driver: true,
        internal_users: true,
        accounting: true,
        compliance: true,
    };
    let controls = controls.unwrap_or(&fallback);
    let mut allowed_recipients = Vec::new();
    for (allowed, label) in [
        (controls.customer, "customer"),
        (controls.carrier, "carrier"),
        (controls.driver, "driver"),
        (controls.accounting, "accounting"),
        (controls.compliance, "compliance"),
    ] {
        if allowed {
            allowed_recipients.push(label.to_string());
        }
    }

    DocumentTemplateExternalSendPolicy {
        allowed_recipients,
        delivery_states: vec![
            "queued".to_string(),
            "sent".to_string(),
            "failed".to_string(),
            "blocked".to_string(),
        ],
        message_id_required: true,
        audit_required: true,
    }
}

fn document_template_external_send_decision(
    request: DocumentTemplateExternalSendRequest,
) -> Result<DocumentTemplateExternalSendRecord, &'static str> {
    validate_document_template_sample_data_policy(
        DocumentTemplateSampleDataSurface::ExternalSend,
        request.sample_data,
    )?;
    if request.generated_document_id.trim().is_empty() {
        return Err("document_template_external_send_document_required");
    }
    if request.recipient.trim().is_empty() {
        return Err("document_template_external_send_recipient_required");
    }
    if request.actor.trim().is_empty() {
        return Err("document_template_external_send_actor_required");
    }
    let message_id = request
        .message_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or("document_template_external_send_message_required")?;
    if !request.immutable_snapshot.immutable {
        return Err("document_template_external_send_immutable_snapshot_required");
    }
    validate_document_template_recipient_allowed(
        Some(&request.recipient_controls),
        request.recipient_mode,
    )?;
    validate_document_template_watermark_external_send(
        &request.watermarks,
        request.recipient_mode,
    )?;

    Ok(DocumentTemplateExternalSendRecord {
        generated_document_id: request.generated_document_id.trim().to_string(),
        recipient_type: request.recipient_mode.key().to_string(),
        recipient: request.recipient.trim().to_string(),
        delivery_state: "sent",
        sent_at: request.immutable_snapshot.generated_at.clone(),
        actor: request.actor.trim().to_string(),
        message_id: message_id.to_string(),
        audit_required: true,
        audit_operation: "document_template_external_sent",
    })
}

fn document_template_email_body_policy() -> DocumentTemplateEmailBodyPolicy {
    DocumentTemplateEmailBodyPolicy {
        separate_template_required: true,
        approval_required: true,
        document_body_reuse_blocked: true,
    }
}

fn document_template_email_body_template_selection(
    recipient_type: &str,
    document_type: &str,
    draft: &DocumentTemplateEditorDraft,
    template: Option<&DocumentTemplateEmailBodyTemplate>,
) -> Result<DocumentTemplateEmailBodyTemplateSelection, &'static str> {
    let template = template.ok_or("document_template_email_body_required")?;
    let recipient_type = recipient_type.trim().to_ascii_lowercase();
    let document_type = document_type.trim().to_ascii_lowercase();
    if recipient_type.is_empty() {
        return Err("document_template_email_body_recipient_required");
    }
    if document_type.is_empty() {
        return Err("document_template_email_body_document_type_required");
    }
    if template.recipient_type.trim().to_ascii_lowercase() != recipient_type
        || template.document_type.trim().to_ascii_lowercase() != document_type
    {
        return Err("document_template_email_body_template_mismatch");
    }
    if template.subject.trim().is_empty() {
        return Err("document_template_email_body_subject_required");
    }
    if template.body.trim().is_empty() {
        return Err("document_template_email_body_required");
    }
    if template.approval_status.trim() != "approved"
        || template
            .approved_by
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
        || template
            .approved_at
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
    {
        return Err("document_template_email_body_approval_required");
    }
    if normalize_document_template_message_body(&template.body)
        == normalize_document_template_message_body(&draft.template_body)
    {
        return Err("document_template_email_body_reuses_document_body");
    }

    Ok(DocumentTemplateEmailBodyTemplateSelection {
        template_id: template.template_id.trim().to_string(),
        recipient_type,
        document_type,
        subject: template.subject.trim().to_string(),
        approved: true,
        approval_status: template.approval_status.trim().to_string(),
        approved_by: template
            .approved_by
            .as_deref()
            .map(str::trim)
            .map(str::to_string),
        approved_at: template
            .approved_at
            .as_deref()
            .map(str::trim)
            .map(str::to_string),
        document_body_reuse_blocked: true,
    })
}

fn normalize_document_template_message_body(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn document_template_render_engine_failure_fallback(
    output_format: &str,
    template_id: &str,
    load_id: &str,
    failure_reason: &str,
    correlation_id: Option<&str>,
    retry_count: u32,
) -> Result<DocumentTemplateRenderFailureFallback, &'static str> {
    let output_format = match output_format.trim().to_ascii_lowercase().as_str() {
        "pdf" => "pdf",
        "docx" => "docx",
        _ => return Err("invalid_document_template_render_format"),
    };
    let template_id = template_id.trim();
    let load_id = load_id.trim();
    let failure_reason = failure_reason.trim();
    if template_id.is_empty() {
        return Err("document_template_render_template_required");
    }
    if load_id.is_empty() {
        return Err("document_template_render_load_required");
    }
    if failure_reason.is_empty() {
        return Err("document_template_render_failure_reason_required");
    }

    let operator_label = output_format.to_ascii_uppercase();
    Ok(DocumentTemplateRenderFailureFallback {
        output_format: output_format.to_string(),
        template_id: template_id.to_string(),
        load_id: load_id.to_string(),
        operator_state: "render_failed",
        operator_message: format!("{operator_label} render failed. Try again later."),
        failure_reason: failure_reason.chars().take(500).collect(),
        correlation_id: correlation_id
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        retry_available: retry_count < 3,
        retry_count,
        metadata_recorded: false,
        generated_document_id: None,
    })
}

fn validate_document_template_render_failure_not_saved(
    fallback: &DocumentTemplateRenderFailureFallback,
) -> Result<(), &'static str> {
    if fallback.operator_state == "render_failed"
        && !fallback.metadata_recorded
        && fallback.generated_document_id.is_none()
    {
        return Ok(());
    }
    Err("document_template_render_failure_saved_incomplete_document")
}

fn document_template_default_performance_limits() -> DocumentTemplatePerformanceLimits {
    DocumentTemplatePerformanceLimits {
        max_complexity_score: 3_000,
        max_repeat_depth: 1,
        max_output_file_size_bytes: 10 * 1024 * 1024,
        max_generation_time_ms: 15_000,
    }
}

fn document_template_performance_assessment(
    draft: &DocumentTemplateEditorDraft,
    rendered_parts: &[String],
    limits: &DocumentTemplatePerformanceLimits,
) -> DocumentTemplatePerformanceAssessment {
    let draft_texts = document_template_draft_performance_texts(draft);
    let draft_bytes = draft_texts.iter().map(|text| text.len()).sum::<usize>();
    let merge_field_count = draft_texts
        .iter()
        .map(|text| document_template_text_merge_fields(text).len())
        .sum::<usize>();
    let repeat_section_count = draft_texts
        .iter()
        .map(|text| text.matches("[[repeat ").count())
        .sum::<usize>();
    let conditional_count = draft_texts
        .iter()
        .map(|text| text.matches("[[if ").count())
        .sum::<usize>();
    let table_count = draft_texts
        .iter()
        .map(|text| text.matches("[[table ").count())
        .sum::<usize>();
    let repeat_depth = draft_texts
        .iter()
        .map(|text| document_template_repeat_depth(text))
        .max()
        .unwrap_or(0);
    let rendered_bytes = rendered_parts.iter().map(|part| part.len()).sum::<usize>();
    let estimated_output_file_size_bytes = rendered_bytes.saturating_add(128);
    let complexity_score = draft_bytes / 3
        + merge_field_count * 25
        + repeat_section_count * 60
        + conditional_count * 35
        + table_count * 75
        + repeat_depth * 30
        + draft.legal_sections.len() * 40
        + draft.signature_blocks.len() * 20;
    let estimated_generation_time_ms =
        complexity_score.saturating_mul(2) + estimated_output_file_size_bytes / 8;
    let mut issues = Vec::new();

    push_document_template_performance_issue(
        &mut issues,
        complexity_score,
        limits.max_complexity_score,
        "document_template_complexity_limit_exceeded",
        "document_template_complexity_limit_warning",
        "Template complexity score",
        "template_body",
    );
    push_document_template_performance_issue(
        &mut issues,
        repeat_depth,
        limits.max_repeat_depth,
        "document_template_repeating_depth_limit_exceeded",
        "document_template_repeating_depth_limit_warning",
        "Nested repeating section depth",
        "template_body",
    );
    push_document_template_performance_issue(
        &mut issues,
        estimated_output_file_size_bytes,
        limits.max_output_file_size_bytes,
        "document_template_output_file_size_limit_exceeded",
        "document_template_output_file_size_limit_warning",
        "Estimated output file size",
        "output",
    );
    push_document_template_performance_issue(
        &mut issues,
        estimated_generation_time_ms,
        limits.max_generation_time_ms,
        "document_template_generation_time_limit_exceeded",
        "document_template_generation_time_limit_warning",
        "Estimated generation time",
        "generation",
    );

    let generation_blocked = issues.iter().any(|issue| issue.blocks_generation);
    DocumentTemplatePerformanceAssessment {
        complexity_score,
        repeat_depth,
        estimated_output_file_size_bytes,
        estimated_generation_time_ms,
        limits: limits.clone(),
        generation_blocked,
        issues,
    }
}

fn push_document_template_performance_issue(
    issues: &mut Vec<DocumentTemplatePerformanceLimitIssue>,
    actual: usize,
    limit: usize,
    block_code: &'static str,
    warning_code: &'static str,
    label: &'static str,
    field: &'static str,
) {
    if limit == 0 {
        return;
    }
    let (code, blocks_generation) = if actual > limit {
        (block_code, true)
    } else if actual.saturating_mul(100) >= limit.saturating_mul(80) {
        (warning_code, false)
    } else {
        return;
    };
    issues.push(DocumentTemplatePerformanceLimitIssue {
        code,
        message: format!("{label} {actual} is near or above limit {limit}."),
        field: Some(field),
        blocks_generation,
    });
}

fn validate_document_template_performance_limits(
    assessment: &DocumentTemplatePerformanceAssessment,
) -> Result<(), &'static str> {
    if assessment.generation_blocked {
        Err("document_template_performance_limit_exceeded")
    } else {
        Ok(())
    }
}

fn document_template_draft_performance_texts(draft: &DocumentTemplateEditorDraft) -> Vec<&str> {
    let mut texts = vec![
        draft.template_body.as_str(),
        draft.header.as_str(),
        draft.footer.as_str(),
        draft.terms.as_str(),
    ];
    texts.extend(
        draft
            .legal_sections
            .iter()
            .map(|section| section.body.as_str()),
    );
    texts.extend(draft.customer_terms.iter().map(|term| term.body.as_str()));
    texts.extend(draft.carrier_terms.iter().map(|term| term.body.as_str()));
    texts
}

fn document_template_repeat_depth(text: &str) -> usize {
    let mut depth = 0usize;
    let mut max_depth = 0usize;
    for token in text.match_indices("[[") {
        let rest = &text[token.0..];
        if rest.starts_with("[[repeat ") {
            depth += 1;
            max_depth = max_depth.max(depth);
        } else if rest.starts_with("[[endrepeat]]") {
            depth = depth.saturating_sub(1);
        }
    }
    max_depth
}

fn document_template_accessibility_print_quality_check(
    request: DocumentTemplateQualityCheckRequest,
) -> DocumentTemplateQualityCheckResult {
    let all_text = [
        request.rendered_body.as_str(),
        request.rendered_header.as_str(),
        request.rendered_footer.as_str(),
        request.rendered_terms.as_str(),
    ]
    .join("\n");
    let mut issues = Vec::new();

    let readable_font_size =
        document_template_min_declared_number(&all_text, "font-size").unwrap_or(12.0) >= 10.0;
    if !readable_font_size {
        issues.push(DocumentTemplateQualityIssue {
            code: "document_template_font_size_too_small",
            message: "Minimum font size is below 10px.".to_string(),
            field: Some("body".to_string()),
        });
    }

    let margins = [
        request.page_settings.margin_top,
        request.page_settings.margin_right,
        request.page_settings.margin_bottom,
        request.page_settings.margin_left,
    ];
    let margins_valid = margins.iter().all(|margin| (24..=96).contains(margin));
    if !margins_valid {
        issues.push(DocumentTemplateQualityIssue {
            code: "document_template_margin_too_small",
            message: "Print margins must stay between 24pt and 96pt.".to_string(),
            field: Some("page_settings".to_string()),
        });
    }

    let contrast_valid =
        document_template_min_declared_number(&all_text, "contrast").unwrap_or(7.0) >= 4.5;
    if !contrast_valid {
        issues.push(DocumentTemplateQualityIssue {
            code: "document_template_contrast_too_low",
            message: "Text contrast is below 4.5:1.".to_string(),
            field: Some("body".to_string()),
        });
    }

    let page_header_valid = !request.rendered_header.trim().is_empty();
    if !page_header_valid {
        issues.push(DocumentTemplateQualityIssue {
            code: "document_template_page_header_required",
            message: "Generated PDFs require a readable page header.".to_string(),
            field: Some("header".to_string()),
        });
    }

    let print_layout_valid = !document_template_has_unresolved_print_layout_marker(&all_text);
    if !print_layout_valid {
        issues.push(DocumentTemplateQualityIssue {
            code: "document_template_print_layout_marker_unresolved",
            message: "Print layout still contains unresolved page or table markers.".to_string(),
            field: Some("body".to_string()),
        });
    }

    let pdf_print_clean = !document_template_has_unclean_pdf_output(&all_text);
    if !pdf_print_clean {
        issues.push(DocumentTemplateQualityIssue {
            code: "document_template_pdf_print_not_clean",
            message: "Generated PDF output still contains unresolved or redacted placeholders."
                .to_string(),
            field: Some("terms".to_string()),
        });
    }

    let document_type_qa_valid = document_template_common_type_qa_valid(
        request.template_type.as_str(),
        request.rendered_body.as_str(),
    );
    if !document_type_qa_valid {
        issues.push(DocumentTemplateQualityIssue {
            code: "document_template_common_type_qa_failed",
            message: format!(
                "{} quality checks require the expected document details.",
                request.template_type.trim()
            ),
            field: Some("body".to_string()),
        });
    }

    DocumentTemplateQualityCheckResult {
        passed: issues.is_empty(),
        readable_font_size,
        margins_valid,
        contrast_valid,
        page_header_valid,
        print_layout_valid,
        pdf_print_clean,
        document_type_qa_valid,
        issues,
    }
}

fn document_template_min_declared_number(text: &str, label: &str) -> Option<f32> {
    let normalized = text.to_ascii_lowercase();
    let mut rest = normalized.as_str();
    let mut min_value: Option<f32> = None;
    while let Some(start) = rest.find(label) {
        let after_label = &rest[start + label.len()..];
        let after_separator = after_label
            .trim_start_matches(|ch: char| ch.is_whitespace() || matches!(ch, ':' | '='));
        let number = after_separator
            .chars()
            .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
            .collect::<String>();
        if let Ok(value) = number.parse::<f32>() {
            min_value = Some(min_value.map_or(value, |current| current.min(value)));
        }
        if after_label.is_empty() {
            break;
        }
        rest = &after_label[1..];
    }
    min_value
}

fn document_template_has_unresolved_print_layout_marker(text: &str) -> bool {
    [
        "[[page_break]]",
        "[[section_break]]",
        "[[keep_with_next]]",
        "[[endkeep]]",
        "[[table ",
        "[[endtable]]",
    ]
    .iter()
    .any(|marker| text.contains(marker))
}

fn document_template_has_unclean_pdf_output(text: &str) -> bool {
    ["{{", "}}", "[Missing:", "[Redacted:"]
        .iter()
        .any(|marker| text.contains(marker))
}

fn document_template_common_type_qa_valid(template_type: &str, rendered_body: &str) -> bool {
    let normalized_type = template_type.trim().to_ascii_lowercase();
    let normalized_body = rendered_body.to_ascii_lowercase();
    match normalized_type.as_str() {
        "invoice" => {
            normalized_body.contains("invoice")
                && (normalized_body.contains("total") || normalized_body.contains('$'))
        }
        "bol" => {
            normalized_body.contains("pickup")
                && (normalized_body.contains("delivery")
                    || normalized_body.contains("shipper")
                    || normalized_body.contains("consignee"))
        }
        "rate_confirmation" => {
            normalized_body.contains("rate")
                && (normalized_body.contains("carrier")
                    || normalized_body.contains("confirmation")
                    || normalized_body.contains("load"))
        }
        _ => true,
    }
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

fn document_template_has_controlled_terms(draft: &DocumentTemplateEditorDraft) -> bool {
    !draft.terms.trim().is_empty()
        || !draft.legal_sections.is_empty()
        || draft.customer_terms.iter().any(|term| term.active)
        || draft.carrier_terms.iter().any(|term| term.active)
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
    watermarks: Vec<DocumentTemplateAppliedWatermark>,
) -> Result<DocumentTemplateDocxExportResponse, &'static str> {
    document_template_docx_export_contract_for_recipient(
        template_id,
        load_id,
        draft,
        load_data,
        existing_file_names,
        watermarks,
        DocumentTemplateRecipientMode::Internal,
    )
}

fn document_template_docx_export_contract_for_recipient(
    template_id: &str,
    load_id: Uuid,
    draft: &DocumentTemplateEditorDraft,
    load_data: &HashMap<String, String>,
    existing_file_names: &[String],
    watermarks: Vec<DocumentTemplateAppliedWatermark>,
    recipient_mode: DocumentTemplateRecipientMode,
) -> Result<DocumentTemplateDocxExportResponse, &'static str> {
    validate_document_template_output_redaction(draft, recipient_mode)?;
    let template_type = draft
        .template_type
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("custom");

    if !document_template_docx_export_permitted(template_type) {
        return Err("document_template_docx_export_not_permitted");
    }

    let preview = render_document_template_preview_for_recipient(
        template_id,
        &load_id.to_string(),
        draft,
        load_data,
        recipient_mode,
    );
    let output_validation = document_template_validate_rendered_output("docx", draft, &preview);
    document_template_require_output_validation(&output_validation, "document_template_docx")?;
    let rendered_parts = vec![
        preview.rendered_header.clone(),
        preview.rendered_body.clone(),
        preview.rendered_footer.clone(),
        preview.rendered_terms.clone(),
    ];
    let performance_limits = document_template_performance_assessment(
        draft,
        &rendered_parts,
        &document_template_default_performance_limits(),
    );
    validate_document_template_performance_limits(&performance_limits)?;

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

    let generated_document_id = Uuid::new_v4().to_string();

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
        legal_sections_preserved: document_template_has_controlled_terms(draft),
        signature_blocks_preserved: !draft.signature_blocks.is_empty(),
        watermarks,
        storage_policy: document_template_output_storage_policy(
            &generated_document_id,
            &load_id.to_string(),
            load_data,
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        ),
        immutable_snapshot: document_template_generated_document_snapshot(
            template_id,
            "draft",
            draft,
            load_data,
            &[
                preview.rendered_header.as_str(),
                preview.rendered_body.as_str(),
                preview.rendered_footer.as_str(),
                preview.rendered_terms.as_str(),
            ],
            "docx",
        ),
        regeneration_policy: document_template_regeneration_policy("generated"),
        external_send_policy: document_template_external_send_policy(None),
        email_body_policy: document_template_email_body_policy(),
        output_validation,
        performance_limits,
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
        fields: document_template_merge_field_catalog(),
    })
    .into_response()
}

async fn save_document_template_merge_field_catalog(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentTemplateMergeFieldCatalogMutationRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "edit") {
        return response;
    }

    let catalog = if request.current_catalog.is_empty() {
        document_template_merge_field_catalog()
    } else {
        request.current_catalog.clone()
    };
    let response =
        match document_template_apply_merge_field_catalog_mutation(catalog, request, &user.email) {
            Ok(response) => response,
            Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
        };

    let correlation_id = correlation_id_from_headers(&headers);
    let audit_action = match response.audit_event.operation {
        "document_template_merge_field_created" => "merge_field_create",
        "document_template_merge_field_updated" => "merge_field_update",
        "document_template_merge_field_retired" => "merge_field_retire",
        "document_template_merge_field_restored" => "merge_field_restore",
        _ => "merge_field_update",
    };
    if let Err(error) = write_document_template_audit(
        state.db.as_ref(),
        &user,
        audit_action,
        &response.field.value,
        Some(&response.field.version.to_string()),
        correlation_id.as_deref(),
        serde_json::json!({
            "operation": response.audit_event.operation,
            "field_value": response.field.value.as_str(),
            "field_label": response.field.label.as_str(),
            "field_version": response.field.version,
            "reason": response.audit_event.reason.as_deref(),
        }),
    )
    .await
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
    }

    Json(response).into_response()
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

async fn list_document_template_clauses_route(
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

    match document_template_clause_library_review(Vec::new(), None) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn save_document_template_clause_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentTemplateClauseMutationRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "edit") {
        return response;
    }

    match document_template_save_clause(request) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn approve_document_template_clause_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(clause_id): Path<String>,
    Json(request): Json<DocumentTemplateClauseApprovalRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "approve") {
        return response;
    }
    if request.clause.clause_id.trim() != clause_id.trim() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "document_template_clause_route_mismatch",
        );
    }

    match document_template_approve_clause(request) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn review_document_template_duplicates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentTemplateDuplicateReviewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "edit") {
        return response;
    }

    match document_template_duplicate_review(request) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn get_document_template_data_quality(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "analytics") {
        return response;
    }

    Json(document_template_data_quality_dashboard()).into_response()
}

async fn review_document_template_data_quality_bulk(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentTemplateDataQualityBulkReviewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "edit") {
        return response;
    }

    Json(document_template_data_quality_bulk_review(request)).into_response()
}

async fn get_document_template_failure_matrix(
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

    Json(document_template_route_failure_matrix()).into_response()
}

async fn list_document_template_type_gates(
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

    Json(DocumentTemplateTypeGateListResponse {
        gates: document_template_type_gate_records(),
    })
    .into_response()
}

async fn validate_document_template_type_gate_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_type): Path<String>,
    Json(request): Json<DocumentTemplateTypeGateValidationRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "publish") {
        return response;
    }

    match document_template_type_gate_validate(&template_type, request) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn get_document_template_visual_contract(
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

    Json(document_template_visual_contract()).into_response()
}

async fn get_document_template_accessibility_contract(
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

    Json(document_template_accessibility_contract()).into_response()
}

async fn get_document_template_post_deploy_smoke_contract(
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

    Json(document_template_post_deploy_smoke_contract()).into_response()
}

async fn review_document_template_production_gate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentTemplateProductionGateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "publish") {
        return response;
    }

    Json(document_template_production_gate(request)).into_response()
}

async fn get_document_template_admin_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if !has_permission(&user, "document_templates.admin") && !has_permission(&user, "search.admin")
    {
        return api_error(
            StatusCode::FORBIDDEN,
            "document_template_admin_permission_required",
        );
    }

    Json(DocumentTemplateAdminSettingsResponse {
        settings: document_template_default_admin_settings(),
        audit_event: DocumentTemplateAdminSettingsAuditEvent {
            operation: "document_template_admin_settings_read",
            actor: user.email,
            changed_fields: Vec::new(),
            correlation_id: correlation_id_from_headers(&headers),
        },
    })
    .into_response()
}

async fn save_document_template_admin_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(mut request): Json<DocumentTemplateAdminSettingsSaveRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let permissions = user.permissions.clone();
    request.actor = user.email.clone();
    request.correlation_id = correlation_id_from_headers(&headers);

    match document_template_save_admin_settings(
        request,
        Some(&document_template_default_admin_settings()),
        &permissions,
    ) {
        Ok(response) => {
            if let Err(error) = write_document_template_audit(
                state.db.as_ref(),
                &user,
                "admin_settings",
                "global",
                None,
                response.audit_event.correlation_id.as_deref(),
                serde_json::json!({
                    "changed_fields": response.audit_event.changed_fields.clone(),
                    "retention_policy": response.settings.retention_policy.as_str(),
                    "allowed_file_types": response.settings.allowed_file_types.clone(),
                    "watermark_defaults": response.settings.watermark_defaults.clone(),
                    "approval_required_template_types": response.settings.approval_required_template_types.clone(),
                    "generation_limits": response.settings.generation_limits.clone(),
                }),
            )
            .await
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
            }
            Json(response).into_response()
        }
        Err("document_template_admin_permission_required") => api_error(
            StatusCode::FORBIDDEN,
            "document_template_admin_permission_required",
        ),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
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
        backup_owner: None,
        reviewer: None,
        approver: None,
        updated_at: "pending_persisted_timestamp".to_string(),
        usage_count: 0,
        customer: None,
        carrier: None,
        branch: None,
        approval_state: Some("pending".to_string()),
        assignment_health: None,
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

    if let Err(response) = require_document_template_action_permission(&user, "export") {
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

    if let Err(response) = require_document_template_action_permission(&user, "import") {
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

async fn generate_document_template_attachment_bundle_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentTemplateAttachmentBundleRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "export") {
        return response;
    }

    let correlation_id = correlation_id_from_headers(&headers);
    let response =
        match document_template_attachment_bundle_generate(request, correlation_id.as_deref()) {
            Ok(response) => response,
            Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
        };

    if let Err(error) = write_document_template_audit(
        state.db.as_ref(),
        &user,
        "download",
        &response.package_id,
        Some("attachment_bundle"),
        correlation_id.as_deref(),
        serde_json::json!({
            "load_id": response.load_id.as_str(),
            "package_name": response.package_name.as_str(),
            "document_ids": response.audit_event.document_ids,
            "template_ids": response.audit_event.template_ids,
            "item_count": response.item_count,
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

async fn list_document_template_dependencies(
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

    Json(DocumentTemplateDependencyInspectorResponse {
        template_id,
        dependencies: Vec::new(),
        blocking_component_ids: Vec::new(),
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

    Json(
        document_template_archive_dependency_check_with_shared_components(
            &template_id,
            &request.mappings,
            request.dependencies.as_deref().unwrap_or(&[]),
        ),
    )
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

async fn get_document_template_usage_analytics(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Query(query): Query<DocumentTemplateUsageAnalyticsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "analytics") {
        return response;
    }

    match document_template_usage_analytics(&template_id, query.period.as_deref(), &[], &[], &[]) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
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

    if let Err(response) = require_document_template_action_permission(&user, "view") {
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

async fn validate_document_template_legal_brand_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateLegalBrandComplianceRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    match document_template_legal_brand_compliance(&template_id, request) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn preview_document_template_localization_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateLocalizationPreviewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    match document_template_localization_preview(&template_id, request) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn insert_document_template_clause_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateClauseInsertionRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "edit") {
        return response;
    }

    match document_template_insert_clause(&template_id, request) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn validate_document_template_condition_governance_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateConditionGovernanceRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    Json(document_template_condition_governance(
        &template_id,
        request,
    ))
    .into_response()
}

async fn validate_document_template_signature_governance_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateSignatureGovernanceRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    match document_template_signature_governance(&template_id, request) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn compare_document_template_preview_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplatePreviewCompareRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    Json(document_template_preview_compare(&template_id, request)).into_response()
}

async fn get_document_template_dependency_map_route(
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

    Json(document_template_dependency_map(
        &template_id,
        DocumentTemplateDependencyMapRequest::default(),
    ))
    .into_response()
}

async fn deprecate_document_template_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateDeprecationWorkflowRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "archive") {
        return response;
    }

    match document_template_deprecation_workflow(&template_id, request) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn migrate_document_template_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateMigrationRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "rollback") {
        return response;
    }
    if request.from_template_id.trim() != template_id.trim() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "document_template_migration_route_mismatch",
        );
    }

    Json(document_template_migration(request)).into_response()
}

async fn validate_document_template_render_performance_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateRenderPerformanceGuardRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "test_render") {
        return response;
    }

    Json(document_template_render_performance_guard(
        &template_id,
        request,
    ))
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
            );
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
            );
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
    if let Err(error) = validate_document_template_recipient_allowed(
        request.recipient_controls.as_ref(),
        recipient_mode,
    ) {
        return api_error(StatusCode::FORBIDDEN, error);
    }
    if let Err(error) = validate_document_template_output_redaction(&draft, recipient_mode) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    let uses_sample_data = document_template_request_uses_sample_data(
        request.sample_data,
        request.generation_context.as_deref(),
    );
    if let Err(error) = validate_document_template_sample_data_policy(
        DocumentTemplateSampleDataSurface::Preview,
        uses_sample_data,
    ) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    if uses_sample_data {
        let load_data = match document_template_sample_preview_data(
            draft.template_type.as_deref().unwrap_or("custom"),
        ) {
            Ok(load_data) => load_data,
            Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
        };
        return Json(render_document_template_preview_sample(
            &template_id,
            &draft,
            &load_data,
            recipient_mode,
        ))
        .into_response();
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
            );
        }
        Err(_) => {
            return api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "document_template_preview_data_unavailable",
            );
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
            );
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
            );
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
    if let Err(error) = validate_document_template_recipient_allowed(
        request.recipient_controls.as_ref(),
        recipient_mode,
    ) {
        return api_error(StatusCode::FORBIDDEN, error);
    }
    if let Err(error) = validate_document_template_output_redaction(&draft, recipient_mode) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    let uses_sample_data = document_template_request_uses_sample_data(
        request.sample_data,
        request.generation_context.as_deref(),
    );
    if let Err(error) = validate_document_template_sample_data_policy(
        DocumentTemplateSampleDataSurface::Generation,
        uses_sample_data,
    ) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(error) = validate_document_template_generation_status(
        request.template_status.as_deref().unwrap_or("active"),
        request.allow_inactive_generation.unwrap_or(false),
    ) {
        return api_error(StatusCode::FORBIDDEN, error);
    }
    if let Err(error) = validate_document_template_generation_expiration(
        &draft,
        request.allow_expired_generation.unwrap_or(false),
        Utc::now(),
    ) {
        return api_error(StatusCode::FORBIDDEN, error);
    }
    let watermarks = match document_template_generation_watermarks(
        request.template_status.as_deref(),
        request.generation_context.as_deref(),
        request.internal_only.unwrap_or(false),
    ) {
        Ok(watermarks) => watermarks,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if let Err(error) =
        validate_document_template_watermark_external_send(&watermarks, recipient_mode)
    {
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
            );
        }
        Err(_) => {
            return api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "document_template_pdf_data_unavailable",
            );
        }
    };

    let existing_file_names =
        match document_template_existing_output_file_names(db, company_name, load_id).await {
            Ok(file_names) => file_names,
            Err(_) => {
                return api_error(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "document_template_output_names_unavailable",
                );
            }
        };

    let document = match document_template_pdf_generation_contract_for_recipient(
        &template_id,
        load_id,
        &draft,
        &load_data,
        &existing_file_names,
        watermarks,
        recipient_mode,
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
            );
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
                    "watermarks": document.watermarks.iter().map(|watermark| watermark.code.as_str()).collect::<Vec<_>>(),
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

    if let Err(response) = require_document_template_action_permission(&user, "export") {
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
            );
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
            );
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
    if let Err(error) = validate_document_template_recipient_allowed(
        request.recipient_controls.as_ref(),
        recipient_mode,
    ) {
        return api_error(StatusCode::FORBIDDEN, error);
    }
    if let Err(error) = validate_document_template_output_redaction(&draft, recipient_mode) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    let uses_sample_data = document_template_request_uses_sample_data(
        request.sample_data,
        request.generation_context.as_deref(),
    );
    if let Err(error) = validate_document_template_sample_data_policy(
        DocumentTemplateSampleDataSurface::Generation,
        uses_sample_data,
    ) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(error) = validate_document_template_generation_status(
        request.template_status.as_deref().unwrap_or("active"),
        request.allow_inactive_generation.unwrap_or(false),
    ) {
        return api_error(StatusCode::FORBIDDEN, error);
    }
    if let Err(error) = validate_document_template_generation_expiration(
        &draft,
        request.allow_expired_generation.unwrap_or(false),
        Utc::now(),
    ) {
        return api_error(StatusCode::FORBIDDEN, error);
    }
    let watermarks = match document_template_generation_watermarks(
        request.template_status.as_deref(),
        request.generation_context.as_deref(),
        request.internal_only.unwrap_or(false),
    ) {
        Ok(watermarks) => watermarks,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if let Err(error) =
        validate_document_template_watermark_external_send(&watermarks, recipient_mode)
    {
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
            );
        }
        Err(_) => {
            return api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "document_template_docx_data_unavailable",
            );
        }
    };

    let existing_file_names =
        match document_template_existing_output_file_names(db, company_name, load_id).await {
            Ok(file_names) => file_names,
            Err(_) => {
                return api_error(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "document_template_output_names_unavailable",
                );
            }
        };

    match document_template_docx_export_contract_for_recipient(
        &template_id,
        load_id,
        &draft,
        &load_data,
        &existing_file_names,
        watermarks,
        recipient_mode,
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
                    "watermarks": export.watermarks.iter().map(|watermark| watermark.code.as_str()).collect::<Vec<_>>(),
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

async fn bulk_document_template_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DocumentTemplateBulkActionRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let required_action = match document_template_bulk_required_action(&request.action) {
        Ok(action) => action,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if let Err(response) = require_document_template_action_permission(&user, required_action) {
        return response;
    }

    let permissions = vec![document_template_permission_for_action(required_action)
        .unwrap_or(SEARCH_DOCUMENTS)
        .to_string()];
    match document_template_bulk_action_response(&request, &permissions) {
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn get_document_template_validation_dashboard(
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

    Json(document_template_validation_dashboard(&[])).into_response()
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

    if let Err(response) = require_document_template_action_permission(&user, "rollback") {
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

async fn review_document_template_impact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Json(request): Json<DocumentTemplateImpactReviewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let required_action = match document_template_impact_action_permission(&request.action) {
        Ok((required_action, _)) => required_action,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if let Err(response) = require_document_template_action_permission(&user, required_action) {
        return response;
    }

    match document_template_impact_review(&template_id, request) {
        Ok(response) => Json(response).into_response(),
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
        "disabled" => "disable",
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
        request.last_reviewed_at.as_deref(),
        request.next_review_due_at.as_deref(),
        request.review_cycle_days,
        request.branding.as_ref(),
        request.recipient_controls.as_ref(),
        request.required_document_mappings.as_deref(),
        request.reason.as_deref(),
        request.replacement_template_id.as_deref(),
        request.approved_deprecation_exception.as_deref(),
        request.draft.as_ref(),
        request.security_review.as_ref(),
    ) {
        Ok(transition) => {
            let audit_action = match transition.status.as_str() {
                "active" => "publish",
                "disabled" => "disable",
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
                    "deprecation_decision": transition.audit_event.deprecation_decision.as_deref(),
                    "deprecation": transition.deprecation.as_ref(),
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

    let action = request
        .action
        .as_deref()
        .map(str::trim)
        .unwrap_or("approve");
    let approval_result = match action {
        "approve" | "" => document_template_approval_record(
            &template_id,
            &request.template_type,
            request.note.as_deref().unwrap_or_default(),
        )
        .map(|approval| (approval, None)),
        "request_changes" | "author_response" | "resolve_changes" => {
            document_template_approval_change_request_record(
                &template_id,
                &request.template_type,
                request.note.as_deref().unwrap_or_default(),
                request.author_response.as_deref(),
                request.resolution_note.as_deref(),
            )
            .map(|change_request| {
                (
                    document_template_approval_record_for_change_request(&change_request),
                    Some(change_request),
                )
            })
        }
        _ => Err("invalid_document_template_approval_action"),
    };

    match approval_result {
        Ok((approval, change_request)) => {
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
                    "approval_action": action,
                    "note": approval.note.as_deref(),
                    "existing_change_request_id": request.change_request_id.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                    "change_request_id": change_request.as_ref().map(|request| request.request_id.as_str()),
                    "change_request_state": change_request.as_ref().map(|request| request.state),
                    "discussion_entry_count": change_request.as_ref().map(|request| request.discussion.len()),
                }),
            )
            .await
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, error);
            }
            Json(DocumentTemplateApprovalResponse {
                template_id,
                approval,
                change_request,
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

async fn get_document_template_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<String>,
    Query(query): Query<DocumentTemplateDetailQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_document_template_action_permission(&user, "view") {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .and_then(normalize_document_template_scope_value)
    else {
        return api_error(
            StatusCode::FORBIDDEN,
            "document_template_company_scope_required",
        );
    };
    let branch = query
        .branch
        .as_deref()
        .and_then(normalize_document_template_scope_value);
    let scoped_templates = document_template_seed_library_records(&company_name);

    match document_template_detail_response(
        &company_name,
        branch.as_deref(),
        &template_id,
        query.version.as_deref(),
        &scoped_templates,
    ) {
        Ok(response) if response.state.code == "not_found" => {
            (StatusCode::NOT_FOUND, Json(response)).into_response()
        }
        Ok(response) if response.state.code == "invalid_version" => {
            (StatusCode::BAD_REQUEST, Json(response)).into_response()
        }
        Ok(response) => Json(response).into_response(),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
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

    let Some(company_name) = user
        .company_name
        .as_deref()
        .and_then(normalize_document_template_scope_value)
    else {
        return api_error(
            StatusCode::FORBIDDEN,
            "document_template_company_scope_required",
        );
    };

    let branch = query
        .branch
        .as_deref()
        .and_then(normalize_document_template_scope_value);
    let scoped_templates = document_template_seed_library_records(&company_name);
    let filters = DocumentTemplateLibraryFilters {
        query: query.q,
        template_type: query.template_type,
        status: query.status,
        owner: query.owner,
        customer: query.customer,
        carrier: query.carrier,
        branch: query.branch,
        usage: query.usage,
        approval_state: query.approval_state,
        updated: query.updated,
    };
    let templates = match document_template_filter_library(
        &scoped_templates,
        &company_name,
        branch.as_deref(),
        &filters,
        &Utc::now().to_rfc3339(),
    ) {
        Ok(templates) => templates,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    Json(DocumentTemplateListResponse { templates }).into_response()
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
            backup_owner: Some("Backup Lead".to_string()),
            reviewer: Some("Legal Reviewer".to_string()),
            approver: Some("Ops Approver".to_string()),
            updated_at: "2026-05-27T22:10:00Z".to_string(),
            usage_count: 9,
            customer: None,
            carrier: None,
            branch: None,
            approval_state: Some("approved".to_string()),
            assignment_health: None,
        };

        assert_eq!(record.template_name, "BOL Standard");
        assert_eq!(record.category, "bol");
        assert_eq!(record.document_type, "bol");
        assert_eq!(record.status, "active");
        assert_eq!(record.version, "v2");
        assert_eq!(record.owner.as_deref(), Some("Ops Lead"));
        assert_eq!(record.backup_owner.as_deref(), Some("Backup Lead"));
        assert_eq!(record.reviewer.as_deref(), Some("Legal Reviewer"));
        assert_eq!(record.approver.as_deref(), Some("Ops Approver"));
        assert_eq!(record.usage_count, 9);
    }

    #[test]
    fn document_template_library_filters_search_supported_fields_and_reject_invalid_values() {
        let records = vec![
            DocumentTemplateScopedLibraryRecord {
                company_name: "Saber Logistics".to_string(),
                branch: Some("Dallas".to_string()),
                template: DocumentTemplateLibraryRecord {
                    id: "tmpl-rate".to_string(),
                    template_name: "Carrier Rate Confirmation".to_string(),
                    category: "rate_confirmation".to_string(),
                    document_type: "rate_confirmation".to_string(),
                    status: "active".to_string(),
                    version: "v3".to_string(),
                    owner: Some("ops@saber.test".to_string()),
                    backup_owner: None,
                    reviewer: Some("legal@saber.test".to_string()),
                    approver: Some("approver@saber.test".to_string()),
                    updated_at: "2026-05-30T12:00:00Z".to_string(),
                    usage_count: 12,
                    customer: Some("Acme Foods".to_string()),
                    carrier: Some("Blue Line Trucking".to_string()),
                    branch: Some("Dallas".to_string()),
                    approval_state: Some("approved".to_string()),
                    assignment_health: None,
                },
            },
            DocumentTemplateScopedLibraryRecord {
                company_name: "Saber Logistics".to_string(),
                branch: Some("Austin".to_string()),
                template: DocumentTemplateLibraryRecord {
                    id: "tmpl-invoice".to_string(),
                    template_name: "Customer Invoice".to_string(),
                    category: "invoice".to_string(),
                    document_type: "invoice".to_string(),
                    status: "draft".to_string(),
                    version: "v1".to_string(),
                    owner: Some("billing@saber.test".to_string()),
                    backup_owner: None,
                    reviewer: None,
                    approver: None,
                    updated_at: "2026-04-10T12:00:00Z".to_string(),
                    usage_count: 0,
                    customer: Some("Northwind".to_string()),
                    carrier: Some("Any Carrier".to_string()),
                    branch: Some("Austin".to_string()),
                    approval_state: Some("pending".to_string()),
                    assignment_health: None,
                },
            },
        ];

        let filters = DocumentTemplateLibraryFilters {
            query: Some("rate acme".to_string()),
            template_type: Some("rate_confirmation".to_string()),
            status: Some("active".to_string()),
            owner: Some("ops@saber.test".to_string()),
            customer: Some("acme".to_string()),
            carrier: Some("blue line".to_string()),
            branch: Some("Dallas".to_string()),
            usage: Some("used".to_string()),
            approval_state: Some("approved".to_string()),
            updated: Some("last_7_days".to_string()),
        };

        let matches = document_template_filter_library(
            &records,
            "Saber Logistics",
            Some("Dallas"),
            &filters,
            "2026-05-31T00:00:00Z",
        )
        .expect("valid filters");

        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].id, "tmpl-rate");

        let invalid = DocumentTemplateLibraryFilters {
            status: Some("active;drop".to_string()),
            usage: Some("all_time".to_string()),
            updated: Some("someday".to_string()),
            ..Default::default()
        };
        assert_eq!(
            document_template_filter_library(
                &records,
                "Saber Logistics",
                Some("Dallas"),
                &invalid,
                "2026-05-31T00:00:00Z",
            )
            .unwrap_err(),
            "invalid_document_template_filter"
        );
    }

    #[test]
    fn document_template_bulk_actions_validate_each_template_and_report_partial_results() {
        let templates = vec![
            DocumentTemplateBulkTemplateInput {
                template_id: "tmpl-active".to_string(),
                template_name: "Active invoice".to_string(),
                status: "active".to_string(),
                template_type: "invoice".to_string(),
                owner: Some("ops@saber.test".to_string()),
                approval_status: Some("approved".to_string()),
                usage_count: 12,
            },
            DocumentTemplateBulkTemplateInput {
                template_id: "tmpl-retired".to_string(),
                template_name: "Retired invoice".to_string(),
                status: "retired".to_string(),
                template_type: "invoice".to_string(),
                owner: Some("ops@saber.test".to_string()),
                approval_status: Some("approved".to_string()),
                usage_count: 2,
            },
        ];
        let request = DocumentTemplateBulkActionRequest {
            action: "archive".to_string(),
            templates,
            owner: None,
            reason: Some("Quarterly cleanup".to_string()),
        };

        let response = document_template_bulk_action_response(
            &request,
            &["document_templates.archive".to_string()],
        )
        .expect("archive bulk action should be permitted");

        assert_eq!(response.action, "archive");
        assert_eq!(response.summary.total, 2);
        assert_eq!(response.summary.succeeded, 1);
        assert_eq!(response.summary.failed, 1);
        assert_eq!(response.results[0].status, "succeeded");
        assert_eq!(
            response.results[0].operation,
            "document_template_bulk_archived"
        );
        assert_eq!(response.results[1].status, "failed");
        assert_eq!(
            response.results[1].error.as_deref(),
            Some("document_template_retired_state_final")
        );
    }

    #[test]
    fn document_template_bulk_actions_gate_permissions_and_required_inputs() {
        let templates = vec![DocumentTemplateBulkTemplateInput {
            template_id: "tmpl-assign".to_string(),
            template_name: "Rate confirmation".to_string(),
            status: "active".to_string(),
            template_type: "rate_confirmation".to_string(),
            owner: None,
            approval_status: None,
            usage_count: 0,
        }];
        let missing_owner = DocumentTemplateBulkActionRequest {
            action: "assign_owner".to_string(),
            templates: templates.clone(),
            owner: None,
            reason: None,
        };

        let response = document_template_bulk_action_response(
            &missing_owner,
            &["document_templates.edit".to_string()],
        )
        .expect("bulk assign route is permitted");
        assert_eq!(response.summary.failed, 1);
        assert_eq!(
            response.results[0].error.as_deref(),
            Some("document_template_bulk_owner_required")
        );

        let allowed = DocumentTemplateBulkActionRequest {
            action: "assign_owner".to_string(),
            templates,
            owner: Some("new-owner@saber.test".to_string()),
            reason: None,
        };
        assert_eq!(
            document_template_bulk_action_response(
                &allowed,
                &["document_templates.view".to_string()]
            )
            .unwrap_err(),
            "document_template_permission_forbidden"
        );
    }

    #[test]
    fn document_template_validation_dashboard_lists_publish_and_generation_blockers_with_links() {
        let output_validation = DocumentTemplateOutputValidationResult {
            format: "pdf",
            passed: false,
            issues: vec![DocumentTemplateOutputValidationIssue {
                code: "document_template_output_unresolved_marker",
                message: "Rendered body still contains unresolved template output.".to_string(),
                field: Some("body".to_string()),
            }],
        };
        let dashboard = document_template_validation_dashboard(&[
            DocumentTemplateValidationDashboardTemplateInput {
                template_id: "tmpl-invoice".to_string(),
                template_name: "Customer Invoice".to_string(),
                status: "draft".to_string(),
                template_type: "invoice".to_string(),
                approval_status: Some("pending".to_string()),
                approval_requested_at: None,
                assigned_approver: None,
                approval_task_owner: None,
                approval_sla_minutes: None,
                approval_sla: None,
                scheduled_review: None,
                expired: false,
                assignment_valid: false,
                dependency_blocked: true,
                output_validation,
            },
            DocumentTemplateValidationDashboardTemplateInput {
                template_id: "tmpl-ready".to_string(),
                template_name: "Ready BOL".to_string(),
                status: "active".to_string(),
                template_type: "bol".to_string(),
                approval_status: None,
                approval_requested_at: None,
                assigned_approver: None,
                approval_task_owner: None,
                approval_sla_minutes: None,
                approval_sla: None,
                scheduled_review: Some(DocumentTemplateScheduledReviewState {
                    review_required: true,
                    last_reviewed_at: Some("2026-05-01".to_string()),
                    next_review_due_at: Some("2026-08-01".to_string()),
                    review_cycle_days: Some(90),
                    overdue: false,
                    blocks_publish: false,
                    message: Some("Next scheduled review: 2026-08-01".to_string()),
                }),
                expired: false,
                assignment_valid: true,
                dependency_blocked: false,
                output_validation: DocumentTemplateOutputValidationResult {
                    format: "pdf",
                    passed: true,
                    issues: Vec::new(),
                },
            },
        ]);

        assert_eq!(dashboard.summary.total_templates, 2);
        assert_eq!(dashboard.summary.blocked_templates, 1);
        assert_eq!(dashboard.templates.len(), 1);
        let blocked = &dashboard.templates[0];
        assert_eq!(blocked.template_id, "tmpl-invoice");
        assert!(blocked.publish_blocked);
        assert!(blocked.generation_blocked);
        assert!(blocked.issues.iter().any(|issue| {
            issue.kind == "approval"
                && issue.blocks_publish
                && issue.route == "/api/document-templates/tmpl-invoice/approval"
        }));
        assert!(blocked.issues.iter().any(|issue| {
            issue.kind == "assignment"
                && issue.route == "/document-templates?selected_id=tmpl-invoice&panel=assignments"
        }));
        assert!(blocked.issues.iter().any(|issue| {
            issue.kind == "dependency"
                && issue.route == "/api/document-templates/tmpl-invoice/archive-check"
        }));
        assert!(blocked.issues.iter().any(|issue| {
            issue.kind == "output"
                && issue.blocks_generation
                && issue.route == "/document-templates?selected_id=tmpl-invoice&field=body"
        }));
    }

    #[test]
    fn document_template_ownership_contract_tracks_roles_and_requires_handoff_before_owner_deactivation(
    ) {
        let template = DocumentTemplateLibraryRecord {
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
            customer: None,
            carrier: None,
            branch: None,
            approval_state: Some("approved".to_string()),
            assignment_health: None,
        };

        let ownership =
            document_template_ownership_profile(&template).expect("complete ownership profile");
        assert_eq!(ownership.owner.as_deref(), Some("owner@saber.test"));
        assert_eq!(ownership.backup_owner.as_deref(), Some("backup@saber.test"));
        assert_eq!(ownership.reviewer.as_deref(), Some("reviewer@saber.test"));
        assert_eq!(ownership.approver.as_deref(), Some("approver@saber.test"));

        let no_handoff = DocumentTemplateOwnerDeactivationRequest {
            deactivated_owner: "owner@saber.test".to_string(),
            replacement_owner: None,
            templates: vec![template.clone()],
        };
        assert_eq!(
            validate_document_template_owner_deactivation_handoff(&no_handoff).unwrap_err(),
            "document_template_owner_handoff_required"
        );

        let with_handoff = DocumentTemplateOwnerDeactivationRequest {
            deactivated_owner: "owner@saber.test".to_string(),
            replacement_owner: Some("new-owner@saber.test".to_string()),
            templates: vec![template],
        };
        let handoff = validate_document_template_owner_deactivation_handoff(&with_handoff)
            .expect("replacement owner should allow handoff");
        assert_eq!(handoff.deactivated_owner, "owner@saber.test");
        assert_eq!(handoff.replacement_owner, "new-owner@saber.test");
        assert_eq!(handoff.template_ids, vec!["tmpl-ownership"]);
        assert_eq!(handoff.audit_operation, "document_template_owner_handoff");
    }

    #[test]
    fn document_template_multi_company_and_branch_scope_filters_library_and_blocks_cross_scope_writes(
    ) {
        let scoped_template = |id: &str,
                               company_name: &str,
                               branch: Option<&str>|
         -> DocumentTemplateScopedLibraryRecord {
            DocumentTemplateScopedLibraryRecord {
                company_name: company_name.to_string(),
                branch: branch.map(str::to_string),
                template: DocumentTemplateLibraryRecord {
                    id: id.to_string(),
                    template_name: format!("Template {id}"),
                    category: "bol".to_string(),
                    document_type: "bol".to_string(),
                    status: "active".to_string(),
                    version: "v1".to_string(),
                    owner: Some("Ops Lead".to_string()),
                    backup_owner: None,
                    reviewer: None,
                    approver: None,
                    updated_at: "2026-05-31T12:00:00Z".to_string(),
                    usage_count: 0,
                    customer: None,
                    carrier: None,
                    branch: branch.map(str::to_string),
                    approval_state: Some("approved".to_string()),
                    assignment_health: None,
                },
            }
        };

        let records = vec![
            scoped_template("tmpl-chicago", "Saber Logistics", Some("chicago")),
            scoped_template("tmpl-detroit", "Saber Logistics", Some("detroit")),
            scoped_template("tmpl-global", "Saber Logistics", None),
            scoped_template("tmpl-other-company", "Other Brokerage", Some("chicago")),
        ];

        let visible = document_template_filter_library_for_scope(
            &records,
            "Saber Logistics",
            Some("chicago"),
        )
        .into_iter()
        .map(|template| template.id)
        .collect::<Vec<_>>();

        assert_eq!(visible, vec!["tmpl-chicago", "tmpl-global"]);
        assert_eq!(
            validate_document_template_scope_access(
                "Saber Logistics",
                Some("chicago"),
                &records[1]
            ),
            Err("document_template_branch_scope_forbidden")
        );
        assert_eq!(
            validate_document_template_scope_access(
                "Saber Logistics",
                Some("chicago"),
                &records[3]
            ),
            Err("document_template_cross_company_forbidden")
        );
        assert_eq!(
            validate_document_template_scope_access("", Some("chicago"), &records[0]),
            Err("document_template_company_scope_required")
        );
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
            expires_at: None,
            header: "Saber Logistics".to_string(),
            footer: "Generated by Saber TMS".to_string(),
            logo_url: Some("/brand/logo.png".to_string()),
            signature_blocks: vec![DocumentTemplateSignatureBlock {
                role: "carrier".to_string(),
                label: "Carrier Signature".to_string(),
                required: true,
            }],
            legal_sections: vec![],
            customer_terms: vec![],
            carrier_terms: vec![],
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
                    expires_at: None,
                },
                DocumentTemplateLegalSection {
                    section_type: "insurance_language".to_string(),
                    label: "Insurance".to_string(),
                    body: "Carrier must maintain required insurance.".to_string(),
                    version: "v3".to_string(),
                    approval_status: Some("approved".to_string()),
                    expires_at: None,
                },
                DocumentTemplateLegalSection {
                    section_type: "payment_terms".to_string(),
                    label: "Payment Terms".to_string(),
                    body: "Payment due in 30 days.".to_string(),
                    version: "v2".to_string(),
                    approval_status: Some("approved".to_string()),
                    expires_at: None,
                },
                DocumentTemplateLegalSection {
                    section_type: "claims_language".to_string(),
                    label: "Claims".to_string(),
                    body: "Claims must be filed in writing.".to_string(),
                    version: "v1".to_string(),
                    approval_status: Some("approved".to_string()),
                    expires_at: None,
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
                expires_at: None,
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
                expires_at: None,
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
                expires_at: None,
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
                expires_at: None,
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
    fn document_template_customer_specific_terms_resolve_and_require_approval_for_changes() {
        let original = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body:
                "{{load.number}} {{customer.name}} {{pricing.total_rate}} {{company.legal_name}}"
                    .to_string(),
            terms: "Standard terms apply.".to_string(),
            customer_terms: vec![DocumentTemplateCustomerTerm {
                customer_id: "cust-acme".to_string(),
                customer_name: "Acme Foods".to_string(),
                term_type: "payment".to_string(),
                label: "Acme Payment Terms".to_string(),
                body: "Acme pays net 45 to {{company.legal_name}}.".to_string(),
                version: "v1".to_string(),
                approval_status: Some("approved".to_string()),
                active: true,
            }],
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = HashMap::from([
            ("load.number".to_string(), "SBR-321".to_string()),
            ("customer.id".to_string(), "cust-acme".to_string()),
            ("customer.name".to_string(), "Acme Foods".to_string()),
            ("pricing.total_rate".to_string(), "1250".to_string()),
            (
                "company.legal_name".to_string(),
                "Saber Logistics".to_string(),
            ),
            (
                "document.generated_at".to_string(),
                "2026-05-31T12:00:00Z".to_string(),
            ),
        ]);

        let preview =
            render_document_template_preview("tmpl-invoice", "load-321", &original, &load_data);

        assert_eq!(validate_document_template_editor_draft(&original), Ok(()));
        assert!(preview.rendered_terms.contains("Standard terms apply."));
        assert!(preview.rendered_terms.contains("Acme Payment Terms"));
        assert!(preview
            .rendered_terms
            .contains("Acme pays net 45 to Saber Logistics."));

        let pdf = document_template_pdf_generation_contract(
            "tmpl-invoice",
            Uuid::from_u128(321),
            &original,
            &load_data,
            &[],
            Vec::new(),
        )
        .expect("approved customer terms should render for generation");
        assert!(pdf.legal_sections_preserved);

        let changed = DocumentTemplateEditorDraft {
            customer_terms: vec![DocumentTemplateCustomerTerm {
                body: "Acme pays net 60.".to_string(),
                version: "v2".to_string(),
                approval_status: Some("pending".to_string()),
                ..original.customer_terms[0].clone()
            }],
            ..original.clone()
        };

        assert!(document_template_customer_terms_change_requires_approval(
            &original, &changed
        ));
        assert_eq!(
            validate_document_template_customer_terms(&changed),
            Err("document_template_customer_term_approval_required")
        );
    }

    #[test]
    fn document_template_carrier_specific_terms_resolve_and_require_approval_for_changes() {
        let original = DocumentTemplateEditorDraft {
            template_type: Some("rate_confirmation".to_string()),
            template_body: "{{load.number}} {{carrier.name}} {{pricing.total_rate}}".to_string(),
            carrier_terms: vec![DocumentTemplateCarrierTerm {
                carrier_id: "carrier-abc".to_string(),
                carrier_name: "ABC Trucking".to_string(),
                term_type: "rate_confirmation".to_string(),
                label: "ABC Rate Terms".to_string(),
                body: "Carrier accepts tender terms under {{carrier.mc_number}}.".to_string(),
                version: "v1".to_string(),
                approval_status: Some("approved".to_string()),
                active: true,
            }],
            signature_blocks: vec![DocumentTemplateSignatureBlock {
                role: "carrier".to_string(),
                label: "Carrier Signature".to_string(),
                required: true,
            }],
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = HashMap::from([
            ("load.number".to_string(), "SBR-654".to_string()),
            ("carrier.id".to_string(), "carrier-abc".to_string()),
            ("carrier.name".to_string(), "ABC Trucking".to_string()),
            ("carrier.mc_number".to_string(), "MC-123456".to_string()),
            ("pricing.total_rate".to_string(), "1500".to_string()),
            (
                "document.generated_at".to_string(),
                "2026-05-31T12:00:00Z".to_string(),
            ),
        ]);

        let preview =
            render_document_template_preview("tmpl-rate", "load-654", &original, &load_data);

        assert_eq!(validate_document_template_editor_draft(&original), Ok(()));
        assert!(preview.rendered_terms.contains("ABC Rate Terms"));
        assert!(preview
            .rendered_terms
            .contains("Carrier accepts tender terms under MC-123456."));

        let pdf = document_template_pdf_generation_contract(
            "tmpl-rate",
            Uuid::from_u128(654),
            &original,
            &load_data,
            &[],
            Vec::new(),
        )
        .expect("approved carrier terms should render for generation");
        assert!(pdf.legal_sections_preserved);

        let changed = DocumentTemplateEditorDraft {
            carrier_terms: vec![DocumentTemplateCarrierTerm {
                body: "Carrier accepts revised tender terms.".to_string(),
                version: "v2".to_string(),
                approval_status: Some("pending".to_string()),
                ..original.carrier_terms[0].clone()
            }],
            ..original.clone()
        };

        assert!(document_template_carrier_terms_change_requires_approval(
            &original, &changed
        ));
        assert_eq!(
            validate_document_template_carrier_terms(&changed),
            Err("document_template_carrier_term_approval_required")
        );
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
    fn document_template_e_signature_readiness_maps_signers_fields_order_and_required_documents() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("rate_confirmation".to_string()),
            template_body:
                "Rate confirmation {{load.number}} {{carrier.name}} {{pricing.total_rate}}"
                    .to_string(),
            signature_blocks: vec![
                DocumentTemplateSignatureBlock {
                    role: "internal".to_string(),
                    label: "Broker approval".to_string(),
                    required: false,
                },
                DocumentTemplateSignatureBlock {
                    role: "carrier".to_string(),
                    label: "Carrier signature".to_string(),
                    required: true,
                },
            ],
            ..DocumentTemplateEditorDraft::default()
        };
        let mappings = vec![DocumentTemplateRequiredDocumentMapping {
            mapping_id: "map-rate-confirmation".to_string(),
            workflow_id: "dispatch-ready".to_string(),
            workflow_name: "Dispatch ready".to_string(),
            template_id: "tmpl-rate".to_string(),
            load_status: "covered".to_string(),
            customer_rule: None,
            document_type: "rate_confirmation".to_string(),
            required: true,
            active: true,
        }];

        let readiness = document_template_e_signature_readiness("tmpl-rate", &draft, &mappings)
            .expect("e-signature readiness should validate metadata");

        assert!(readiness.integration_ready);
        assert!(!readiness.provider_send_allowed);
        assert_eq!(
            readiness
                .signer_roles
                .iter()
                .map(|role| (role.role.as_str(), role.routing_order, role.required))
                .collect::<Vec<_>>(),
            vec![("internal", 1, false), ("carrier", 2, true)]
        );
        assert_eq!(
            readiness
                .signature_fields
                .iter()
                .map(|field| (field.field_id.as_str(), field.role.as_str(), field.required))
                .collect::<Vec<_>>(),
            vec![
                ("tmpl-rate-signature-internal-1", "internal", false),
                ("tmpl-rate-signature-carrier-2", "carrier", true)
            ]
        );
        assert_eq!(
            readiness.routing_order,
            vec!["internal".to_string(), "carrier".to_string()]
        );
        assert_eq!(
            readiness.required_documents,
            vec!["rate_confirmation".to_string()]
        );
        assert!(readiness.issues.is_empty());

        let invalid = DocumentTemplateEditorDraft {
            template_type: Some("rate_confirmation".to_string()),
            template_body:
                "Rate confirmation {{load.number}} {{carrier.name}} {{pricing.total_rate}}"
                    .to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        assert_eq!(
            document_template_e_signature_readiness("tmpl-rate", &invalid, &mappings).unwrap_err(),
            "document_template_signature_block_required"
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
                "compliance",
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
    fn document_template_merge_field_catalog_records_management_metadata() {
        let catalog = document_template_merge_field_catalog();
        let load_number = catalog
            .iter()
            .find(|field| field.value == "load.number")
            .expect("load number field");

        assert_eq!(load_number.label, "Load Number");
        assert_eq!(load_number.data_type, "string");
        assert_eq!(load_number.source, "load");
        assert_eq!(load_number.sensitivity, "customer-visible");
        assert!(load_number.external_visibility);
        assert_eq!(load_number.example_value, "SBR-1001");
        assert_eq!(load_number.version, 1);
        assert!(load_number.active);
        assert_eq!(load_number.retired_at, None);
    }

    #[test]
    fn document_template_merge_field_catalog_versions_create_update_retire_and_restore() {
        let catalog = document_template_merge_field_catalog();
        let created = document_template_apply_merge_field_catalog_mutation(
            catalog.clone(),
            DocumentTemplateMergeFieldCatalogMutationRequest {
                action: "create".to_string(),
                field: DocumentTemplateMergeFieldCatalogRecord {
                    group: "load".to_string(),
                    value: "load.dispatch_note".to_string(),
                    label: "Dispatch Note".to_string(),
                    data_type: "string".to_string(),
                    source: "load".to_string(),
                    sensitivity: "internal".to_string(),
                    external_visibility: false,
                    example_value: "Call before arrival".to_string(),
                    version: 0,
                    active: true,
                    retired_at: None,
                },
                current_catalog: Vec::new(),
                reason: Some("New operations note field".to_string()),
            },
            "ops@saber.test",
        )
        .expect("create should succeed");
        assert_eq!(created.field.version, 1);
        assert_eq!(
            created.audit_event.operation,
            "document_template_merge_field_created"
        );

        let mut update_field = created.field.clone();
        update_field.label = "Dispatch Instructions".to_string();
        let updated = document_template_apply_merge_field_catalog_mutation(
            created.catalog.clone(),
            DocumentTemplateMergeFieldCatalogMutationRequest {
                action: "update".to_string(),
                field: update_field,
                current_catalog: Vec::new(),
                reason: Some("Clarify label".to_string()),
            },
            "ops@saber.test",
        )
        .expect("update should succeed");
        assert_eq!(updated.field.version, 2);
        assert_eq!(updated.field.label, "Dispatch Instructions");
        assert_eq!(
            updated.audit_event.operation,
            "document_template_merge_field_updated"
        );

        let retired = document_template_apply_merge_field_catalog_mutation(
            updated.catalog.clone(),
            DocumentTemplateMergeFieldCatalogMutationRequest {
                action: "retire".to_string(),
                field: updated.field.clone(),
                current_catalog: Vec::new(),
                reason: Some("No longer approved".to_string()),
            },
            "ops@saber.test",
        )
        .expect("retire should succeed");
        assert_eq!(retired.field.version, 3);
        assert!(!retired.field.active);
        assert_eq!(
            retired.field.retired_at.as_deref(),
            Some("pending_persisted_timestamp")
        );
        assert_eq!(
            retired.audit_event.operation,
            "document_template_merge_field_retired"
        );

        let restored = document_template_apply_merge_field_catalog_mutation(
            retired.catalog,
            DocumentTemplateMergeFieldCatalogMutationRequest {
                action: "restore".to_string(),
                field: retired.field,
                current_catalog: Vec::new(),
                reason: Some("Approved again".to_string()),
            },
            "ops@saber.test",
        )
        .expect("restore should succeed");
        assert_eq!(restored.field.version, 4);
        assert!(restored.field.active);
        assert_eq!(restored.field.retired_at, None);
        assert_eq!(
            restored.audit_event.operation,
            "document_template_merge_field_restored"
        );
    }

    #[test]
    fn document_template_field_sensitivity_levels_cover_catalog_and_recipient_visibility() {
        let catalog = document_template_merge_field_catalog();
        let levels = catalog
            .iter()
            .map(|field| field.sensitivity.as_str())
            .collect::<std::collections::BTreeSet<_>>();

        assert_eq!(
            levels,
            std::collections::BTreeSet::from([
                "internal",
                "customer-visible",
                "carrier-visible",
                "accounting-only",
                "compliance-only",
                "restricted",
            ])
        );
        assert_eq!(
            document_template_field_sensitivity_level("pricing.total_rate")
                .map(|level| level.sensitivity),
            Some("customer-visible")
        );
        assert_eq!(
            document_template_field_sensitivity_level("carrier.mc_number")
                .map(|level| level.sensitivity),
            Some("carrier-visible")
        );
        assert!(document_template_field_visible_for_recipient(
            "accounting.internal_cost",
            DocumentTemplateRecipientMode::Accounting
        ));
        assert!(document_template_field_visible_for_recipient(
            "compliance.regulatory_note",
            DocumentTemplateRecipientMode::Compliance
        ));
        assert!(!document_template_field_visible_for_recipient(
            "credentials.api_key",
            DocumentTemplateRecipientMode::Internal
        ));
    }

    #[test]
    fn document_template_field_sensitivity_enforces_recipient_specific_visibility() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("custom".to_string()),
            template_body: concat!(
                "{{load.number}} ",
                "{{pricing.total_rate}} ",
                "{{carrier.mc_number}} ",
                "{{accounting.internal_cost}} ",
                "{{compliance.regulatory_note}} ",
                "{{internal.notes}} ",
                "{{credentials.api_key}}"
            )
            .to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let customer_issues = validate_document_template_redaction_for_recipient(
            &draft,
            DocumentTemplateRecipientMode::Customer,
        );
        assert!(customer_issues.iter().any(|issue| {
            issue.field.as_deref() == Some("carrier.mc_number")
                && issue.code == "restricted_merge_field_for_recipient"
        }));
        assert!(customer_issues.iter().any(|issue| {
            issue.field.as_deref() == Some("accounting.internal_cost")
                && issue.code == "restricted_merge_field_for_recipient"
        }));

        let carrier_issues = validate_document_template_redaction_for_recipient(
            &draft,
            DocumentTemplateRecipientMode::Carrier,
        );
        assert!(carrier_issues.iter().any(|issue| {
            issue.field.as_deref() == Some("accounting.internal_cost")
                && issue.code == "restricted_merge_field_for_recipient"
        }));

        let accounting_issues = validate_document_template_redaction_for_recipient(
            &draft,
            DocumentTemplateRecipientMode::Accounting,
        );
        assert!(accounting_issues.iter().any(|issue| {
            issue.field.as_deref() == Some("compliance.regulatory_note")
                && issue.code == "restricted_merge_field_for_recipient"
        }));
        assert!(accounting_issues.iter().any(|issue| {
            issue.field.as_deref() == Some("credentials.api_key")
                && issue.code == "restricted_merge_field_for_recipient"
        }));
    }

    #[test]
    fn document_template_field_sensitivity_blocks_preview_generation_and_export_for_recipient() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body:
                "{{load.number}} {{customer.name}} {{pricing.total_rate}} {{company.legal_name}} {{accounting.internal_cost}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = HashMap::from([
            ("load.number".to_string(), "SBR-777".to_string()),
            ("customer.name".to_string(), "Acme Foods".to_string()),
            ("pricing.total_rate".to_string(), "1750".to_string()),
            (
                "company.legal_name".to_string(),
                "Saber Logistics".to_string(),
            ),
            ("accounting.internal_cost".to_string(), "1400".to_string()),
            (
                "document.generated_at".to_string(),
                "2026-05-31T12:00:00Z".to_string(),
            ),
        ]);

        let preview = render_document_template_preview_for_recipient(
            "tmpl-invoice",
            "load-777",
            &draft,
            &load_data,
            DocumentTemplateRecipientMode::Customer,
        );
        assert!(preview.rendered_body.contains("[Redacted: Internal Cost]"));
        assert_eq!(
            validate_document_template_output_redaction(
                &draft,
                DocumentTemplateRecipientMode::Customer
            ),
            Err("document_template_restricted_field_for_recipient")
        );
        assert_eq!(
            document_template_pdf_generation_contract_for_recipient(
                "tmpl-invoice",
                Uuid::from_u128(777),
                &draft,
                &load_data,
                &[],
                Vec::new(),
                DocumentTemplateRecipientMode::Customer,
            )
            .unwrap_err(),
            "document_template_restricted_field_for_recipient"
        );
        assert_eq!(
            document_template_docx_export_contract_for_recipient(
                "tmpl-invoice",
                Uuid::from_u128(777),
                &draft,
                &load_data,
                &[],
                Vec::new(),
                DocumentTemplateRecipientMode::Customer,
            )
            .unwrap_err(),
            "document_template_restricted_field_for_recipient"
        );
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
            Vec::new(),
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
    fn document_template_output_storage_policy_links_generated_pdf_and_docx_retention() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body: "Invoice {{load.number}} for {{customer.name}} total $1,250.00"
                .to_string(),
            header: "Saber Logistics Invoice".to_string(),
            footer: "Generated from template".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let load_id = Uuid::from_u128(88);
        let load_data = HashMap::from([
            ("load.number".to_string(), "SBR-555".to_string()),
            ("customer.name".to_string(), "Acme Foods".to_string()),
            (
                "document.generated_at".to_string(),
                "2026-05-31T12:00:00Z".to_string(),
            ),
        ]);

        let pdf = document_template_pdf_generation_contract(
            "tmpl-invoice",
            load_id,
            &draft,
            &load_data,
            &[],
            Vec::new(),
        )
        .expect("pdf generation should attach output storage policy");
        let docx = document_template_docx_export_contract(
            "tmpl-invoice",
            load_id,
            &draft,
            &load_data,
            &[],
            Vec::new(),
        )
        .expect("docx export should attach output storage policy");

        assert_eq!(pdf.storage_policy.storage_scope, "documents");
        assert_eq!(pdf.storage_policy.storage_state, "linked");
        assert_eq!(
            pdf.storage_policy.retention_policy,
            "standard_document_retention"
        );
        assert_eq!(
            pdf.storage_policy.purge_policy,
            "purge_after_retention_unless_legal_hold"
        );
        assert_eq!(pdf.storage_policy.legal_hold_state, "not_on_hold");
        assert!(pdf.storage_policy.purge_blocked);
        assert_eq!(
            pdf.storage_policy.linked_records,
            vec![
                DocumentTemplateOutputStorageLink {
                    record_type: "document".to_string(),
                    record_id: pdf.id.clone(),
                },
                DocumentTemplateOutputStorageLink {
                    record_type: "load".to_string(),
                    record_id: load_id.to_string(),
                },
                DocumentTemplateOutputStorageLink {
                    record_type: "customer".to_string(),
                    record_id: "Acme Foods".to_string(),
                },
            ]
        );
        assert_eq!(docx.storage_policy.content_type, docx.content_type);
        assert!(docx
            .storage_policy
            .linked_records
            .iter()
            .any(|link| link.record_type == "load" && link.record_id == load_id.to_string()));
    }

    #[test]
    fn document_template_generated_document_snapshot_preserves_immutable_generation_evidence() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body: "Invoice {{load.number}} for {{customer.name}} total $1,250.00"
                .to_string(),
            header: "Saber Logistics Invoice".to_string(),
            footer: "Generated from template".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let load_id = Uuid::from_u128(89);
        let load_data = HashMap::from([
            ("load.number".to_string(), "SBR-889".to_string()),
            ("customer.name".to_string(), "Acme Foods".to_string()),
            (
                "document.generated_at".to_string(),
                "2026-05-31T12:00:00Z".to_string(),
            ),
            (
                "document.generated_by".to_string(),
                "ops@saber.test".to_string(),
            ),
        ]);

        let generated = document_template_pdf_generation_contract(
            "tmpl-invoice",
            load_id,
            &draft,
            &load_data,
            &[],
            Vec::new(),
        )
        .expect("pdf generation should attach immutable snapshot");

        assert!(generated.immutable_snapshot.immutable);
        assert_eq!(generated.immutable_snapshot.template_id, "tmpl-invoice");
        assert_eq!(generated.immutable_snapshot.template_version, "draft");
        assert_eq!(generated.immutable_snapshot.actor, "ops@saber.test");
        assert_eq!(
            generated.immutable_snapshot.generated_at,
            "2026-05-31T12:00:00Z"
        );
        assert!(!generated.immutable_snapshot.data_snapshot_hash.is_empty());
        assert!(!generated.immutable_snapshot.generated_file_hash.is_empty());
        assert_eq!(
            validate_document_template_generated_document_immutable(
                &generated.immutable_snapshot,
                "tmpl-invoice",
                "draft",
                &generated.immutable_snapshot.data_snapshot_hash,
                &generated.immutable_snapshot.generated_file_hash,
            ),
            Ok(())
        );

        let mut edited_draft = draft.clone();
        edited_draft.template_body.push_str(" Late fee waived.");
        let edited = document_template_pdf_generation_contract(
            "tmpl-invoice",
            load_id,
            &edited_draft,
            &load_data,
            &[],
            Vec::new(),
        )
        .expect("edited generation should produce a new immutable snapshot");

        assert_ne!(
            edited.immutable_snapshot.generated_file_hash,
            generated.immutable_snapshot.generated_file_hash
        );
        assert_eq!(
            validate_document_template_generated_document_immutable(
                &generated.immutable_snapshot,
                "tmpl-invoice",
                "draft",
                &generated.immutable_snapshot.data_snapshot_hash,
                &edited.immutable_snapshot.generated_file_hash,
            ),
            Err("document_template_generated_document_file_hash_mismatch")
        );
    }

    #[test]
    fn document_template_regeneration_rules_gate_revision_void_supersede_and_audit() {
        let snapshot = DocumentTemplateImmutableGeneratedSnapshot {
            immutable: true,
            template_id: "tmpl-invoice".to_string(),
            template_version: "draft".to_string(),
            data_snapshot_hash: "dt-data-original".to_string(),
            generated_file_hash: "dt-file-original".to_string(),
            actor: "ops@saber.test".to_string(),
            generated_at: "2026-05-31T12:00:00Z".to_string(),
            edit_policy: "append_only_generated_document".to_string(),
        };

        let missing_revision_reason =
            document_template_regeneration_decision(DocumentTemplateRegenerationDecisionRequest {
                generated_document_id: "doc-1".to_string(),
                current_status: "generated".to_string(),
                action: "revise".to_string(),
                reason: None,
                actor: "ops@saber.test".to_string(),
                immutable_snapshot: snapshot.clone(),
            })
            .expect_err("revise must require a reason");
        assert_eq!(
            missing_revision_reason,
            "document_template_regeneration_reason_required"
        );

        let revised =
            document_template_regeneration_decision(DocumentTemplateRegenerationDecisionRequest {
                generated_document_id: "doc-1".to_string(),
                current_status: "generated".to_string(),
                action: "revise".to_string(),
                reason: Some("Customer requested corrected billing address".to_string()),
                actor: "ops@saber.test".to_string(),
                immutable_snapshot: snapshot.clone(),
            })
            .expect("revision with reason should be allowed");
        assert_eq!(revised.next_status, "revision_required");
        assert_eq!(
            revised.audit_operation,
            "document_template_generation_revised"
        );
        assert!(revised.audit_required);
        assert!(revised.preserve_original_document);

        let duplicated =
            document_template_regeneration_decision(DocumentTemplateRegenerationDecisionRequest {
                generated_document_id: "doc-1".to_string(),
                current_status: "sent".to_string(),
                action: "duplicate".to_string(),
                reason: None,
                actor: "ops@saber.test".to_string(),
                immutable_snapshot: snapshot.clone(),
            })
            .expect("duplicate should be allowed without a reason");
        assert_eq!(duplicated.next_status, "duplicated");
        assert_eq!(duplicated.reason_required, false);

        let voided_without_reason =
            document_template_regeneration_decision(DocumentTemplateRegenerationDecisionRequest {
                generated_document_id: "doc-1".to_string(),
                current_status: "sent".to_string(),
                action: "void".to_string(),
                reason: None,
                actor: "ops@saber.test".to_string(),
                immutable_snapshot: snapshot.clone(),
            })
            .expect_err("void must require a reason");
        assert_eq!(
            voided_without_reason,
            "document_template_regeneration_reason_required"
        );

        let superseded =
            document_template_regeneration_decision(DocumentTemplateRegenerationDecisionRequest {
                generated_document_id: "doc-1".to_string(),
                current_status: "sent".to_string(),
                action: "supersede".to_string(),
                reason: Some("Updated rate confirmation replaced sent copy".to_string()),
                actor: "ops@saber.test".to_string(),
                immutable_snapshot: snapshot,
            })
            .expect("supersede with reason should be allowed");
        assert_eq!(superseded.next_status, "superseded");
        assert_eq!(
            superseded.audit_operation,
            "document_template_generation_superseded"
        );

        let policy = document_template_regeneration_policy("generated");
        assert!(policy.allowed_actions.contains(&"regenerate".to_string()));
        assert!(policy.allowed_actions.contains(&"revise".to_string()));
        assert!(policy.reason_required_actions.contains(&"void".to_string()));
        assert!(policy.audit_required);
    }

    #[test]
    fn document_template_external_send_workflow_records_delivery_and_blocks_unpermitted_sends() {
        let snapshot = DocumentTemplateImmutableGeneratedSnapshot {
            immutable: true,
            template_id: "tmpl-invoice".to_string(),
            template_version: "draft".to_string(),
            data_snapshot_hash: "dt-data-send".to_string(),
            generated_file_hash: "dt-file-send".to_string(),
            actor: "ops@saber.test".to_string(),
            generated_at: "2026-05-31T12:00:00Z".to_string(),
            edit_policy: "append_only_generated_document".to_string(),
        };
        let controls = DocumentTemplateRecipientControls {
            customer: true,
            carrier: false,
            driver: false,
            internal_users: true,
            accounting: true,
            compliance: false,
        };

        let sent = document_template_external_send_decision(DocumentTemplateExternalSendRequest {
            generated_document_id: "doc-1".to_string(),
            recipient_mode: DocumentTemplateRecipientMode::Customer,
            recipient: "billing@acme.test".to_string(),
            actor: "ops@saber.test".to_string(),
            message_id: Some("msg-123".to_string()),
            sample_data: false,
            recipient_controls: controls.clone(),
            watermarks: Vec::new(),
            immutable_snapshot: snapshot.clone(),
        })
        .expect("customer send should be recorded when permitted");

        assert_eq!(sent.recipient_type, "customer");
        assert_eq!(sent.delivery_state, "sent");
        assert_eq!(sent.sent_at, "2026-05-31T12:00:00Z");
        assert_eq!(sent.actor, "ops@saber.test");
        assert_eq!(sent.message_id, "msg-123");
        assert_eq!(sent.audit_operation, "document_template_external_sent");
        assert!(sent.audit_required);

        let blocked_recipient =
            document_template_external_send_decision(DocumentTemplateExternalSendRequest {
                generated_document_id: "doc-1".to_string(),
                recipient_mode: DocumentTemplateRecipientMode::Carrier,
                recipient: "carrier@example.test".to_string(),
                actor: "ops@saber.test".to_string(),
                message_id: Some("msg-124".to_string()),
                sample_data: false,
                recipient_controls: controls.clone(),
                watermarks: Vec::new(),
                immutable_snapshot: snapshot.clone(),
            })
            .expect_err("carrier send should be blocked by controls");
        assert_eq!(blocked_recipient, "document_template_recipient_not_allowed");

        let blocked_watermark =
            document_template_external_send_decision(DocumentTemplateExternalSendRequest {
                generated_document_id: "doc-1".to_string(),
                recipient_mode: DocumentTemplateRecipientMode::Customer,
                recipient: "billing@acme.test".to_string(),
                actor: "ops@saber.test".to_string(),
                message_id: Some("msg-125".to_string()),
                sample_data: false,
                recipient_controls: controls.clone(),
                watermarks: vec![DocumentTemplateAppliedWatermark {
                    code: "internal_only".to_string(),
                    label: "INTERNAL ONLY".to_string(),
                    blocks_external_send: true,
                }],
                immutable_snapshot: snapshot.clone(),
            })
            .expect_err("internal-only watermark should block external send");
        assert_eq!(
            blocked_watermark,
            "document_template_internal_only_watermark_external_send_blocked"
        );

        let missing_message =
            document_template_external_send_decision(DocumentTemplateExternalSendRequest {
                generated_document_id: "doc-1".to_string(),
                recipient_mode: DocumentTemplateRecipientMode::Accounting,
                recipient: "ap@saber.test".to_string(),
                actor: "ops@saber.test".to_string(),
                message_id: None,
                sample_data: false,
                recipient_controls: controls,
                watermarks: Vec::new(),
                immutable_snapshot: snapshot,
            })
            .expect_err("send evidence must include a message id");
        assert_eq!(
            missing_message,
            "document_template_external_send_message_required"
        );
    }

    #[test]
    fn document_template_email_body_templates_require_approval_and_block_document_body_reuse() {
        let approved = DocumentTemplateEmailBodyTemplate {
            template_id: "email-customer-invoice".to_string(),
            recipient_type: "customer".to_string(),
            document_type: "invoice".to_string(),
            subject: "Invoice {{load.number}} is ready".to_string(),
            body: "Hello, your invoice is attached for review.".to_string(),
            approval_status: "approved".to_string(),
            approved_by: Some("manager@saber.test".to_string()),
            approved_at: Some("2026-05-31T12:00:00Z".to_string()),
        };
        let draft = DocumentTemplateEditorDraft {
            template_body: "Invoice {{load.number}} total {{calc.grand_total}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };

        let selection = document_template_email_body_template_selection(
            "customer",
            "invoice",
            &draft,
            Some(&approved),
        )
        .expect("approved matching email body should be selected");
        assert_eq!(selection.template_id, "email-customer-invoice");
        assert_eq!(selection.recipient_type, "customer");
        assert_eq!(selection.document_type, "invoice");
        assert!(selection.approved);
        assert!(selection.document_body_reuse_blocked);
        assert_eq!(selection.approval_status, "approved");

        let unapproved = DocumentTemplateEmailBodyTemplate {
            approval_status: "draft".to_string(),
            approved_by: None,
            approved_at: None,
            ..approved.clone()
        };
        assert_eq!(
            document_template_email_body_template_selection(
                "customer",
                "invoice",
                &draft,
                Some(&unapproved),
            ),
            Err("document_template_email_body_approval_required")
        );

        let reused_document_body = DocumentTemplateEmailBodyTemplate {
            body: draft.template_body.clone(),
            ..approved
        };
        assert_eq!(
            document_template_email_body_template_selection(
                "customer",
                "invoice",
                &draft,
                Some(&reused_document_body),
            ),
            Err("document_template_email_body_reuses_document_body")
        );
    }

    #[test]
    fn document_template_security_review_blocks_publish_for_sensitive_templates() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body:
                "Invoice {{pricing.total_rate}} {{credentials.api_key}} compliance terms"
                    .to_string(),
            legal_sections: vec![DocumentTemplateLegalSection {
                section_type: "liability".to_string(),
                label: "Liability".to_string(),
                body: "Legal liability terms".to_string(),
                version: "v1".to_string(),
                approval_status: Some("approved".to_string()),
                expires_at: None,
            }],
            ..DocumentTemplateEditorDraft::default()
        };

        let requirement = document_template_security_review_requirement(&draft, None);
        assert!(requirement.required);
        assert!(requirement.blocks_publish);
        assert!(requirement.categories.contains(&"financial".to_string()));
        assert!(requirement.categories.contains(&"legal".to_string()));
        assert!(requirement.categories.contains(&"restricted".to_string()));
        assert_eq!(
            validate_document_template_publish_security_review(Some(&draft), None),
            Err("document_template_security_review_required")
        );

        let pending = DocumentTemplateSecurityReview {
            reviewer: "security@saber.test".to_string(),
            reviewed_at: "2026-05-31T12:00:00Z".to_string(),
            findings: vec!["Credentials field requires redaction".to_string()],
            approval_state: "pending".to_string(),
        };
        assert_eq!(
            validate_document_template_publish_security_review(Some(&draft), Some(&pending)),
            Err("document_template_security_review_approval_required")
        );

        let approved = DocumentTemplateSecurityReview {
            approval_state: "approved".to_string(),
            ..pending
        };
        let approved_requirement =
            document_template_security_review_requirement(&draft, Some(&approved));
        assert!(!approved_requirement.blocks_publish);
        assert_eq!(
            approved_requirement.reviewer.as_deref(),
            Some("security@saber.test")
        );
        assert_eq!(
            validate_document_template_publish_security_review(Some(&draft), Some(&approved)),
            Ok(())
        );

        let branding = complete_document_template_branding_record();
        let blocked_publish = document_template_publish_transition(
            "tmpl-secure",
            "draft",
            "active",
            Some("invoice"),
            Some("approved"),
            Some("2026-05-31"),
            Some("2026-06-30"),
            Some(30),
            Some(&branding),
            Some(&DocumentTemplateRecipientControls {
                customer: true,
                carrier: false,
                driver: false,
                internal_users: true,
                accounting: true,
                compliance: true,
            }),
            None,
            Some("Ready"),
            None,
            None,
            Some(&draft),
            None,
        );
        assert_eq!(
            blocked_publish.unwrap_err(),
            "document_template_security_review_required"
        );
    }

    #[test]
    fn document_template_render_engine_failure_fallback_preserves_retry_and_blocks_save() {
        let fallback = document_template_render_engine_failure_fallback(
            "pdf",
            "tmpl-invoice",
            "load-77",
            "Chromium renderer timed out while creating PDF bytes",
            Some("corr-render-77"),
            1,
        )
        .expect("pdf render failure should produce fallback");

        assert_eq!(fallback.output_format, "pdf");
        assert_eq!(fallback.operator_state, "render_failed");
        assert_eq!(
            fallback.failure_reason,
            "Chromium renderer timed out while creating PDF bytes"
        );
        assert_eq!(fallback.correlation_id.as_deref(), Some("corr-render-77"));
        assert!(fallback.retry_available);
        assert_eq!(fallback.retry_count, 1);
        assert!(!fallback.metadata_recorded);
        assert!(fallback.generated_document_id.is_none());
        assert_eq!(
            validate_document_template_render_failure_not_saved(&fallback),
            Ok(())
        );

        let docx = document_template_render_engine_failure_fallback(
            "docx",
            "tmpl-invoice",
            "load-77",
            "DOCX render worker failed",
            Some("corr-docx-77"),
            3,
        )
        .expect("docx render failure should produce fallback");
        assert!(!docx.retry_available);
        assert_eq!(
            docx.operator_message,
            "DOCX render failed. Try again later."
        );

        let mut invalid = fallback.clone();
        invalid.metadata_recorded = true;
        invalid.generated_document_id = Some("doc-incomplete".to_string());
        assert_eq!(
            validate_document_template_render_failure_not_saved(&invalid),
            Err("document_template_render_failure_saved_incomplete_document")
        );

        let mut metadata_only = fallback.clone();
        metadata_only.metadata_recorded = true;
        assert_eq!(
            validate_document_template_render_failure_not_saved(&metadata_only),
            Err("document_template_render_failure_saved_incomplete_document")
        );

        let mut document_id_only = fallback.clone();
        document_id_only.generated_document_id = Some("doc-incomplete".to_string());
        assert_eq!(
            validate_document_template_render_failure_not_saved(&document_id_only),
            Err("document_template_render_failure_saved_incomplete_document")
        );
    }

    #[test]
    fn document_template_performance_limits_block_complex_nested_and_slow_outputs() {
        let limits = DocumentTemplatePerformanceLimits {
            max_complexity_score: 120,
            max_repeat_depth: 1,
            max_output_file_size_bytes: 512,
            max_generation_time_ms: 250,
        };
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body: format!(
                "{}\n[[repeat stops]]{{{{stop.city}}}}\n[[repeat accessorials]]{{{{accessorial.amount}}}}[[endrepeat]]\n[[endrepeat]]",
                "{{load.number}} ".repeat(12)
            ),
            legal_sections: vec![DocumentTemplateLegalSection {
                section_type: "payment_terms".to_string(),
                label: "Payment".to_string(),
                body: "Payment terms ".repeat(20),
                version: "v1".to_string(),
                approval_status: Some("approved".to_string()),
                expires_at: None,
            }],
            ..DocumentTemplateEditorDraft::default()
        };
        let rendered = vec!["x".repeat(900)];

        let assessment = document_template_performance_assessment(&draft, &rendered, &limits);

        assert!(assessment.generation_blocked);
        assert!(assessment.complexity_score > limits.max_complexity_score);
        assert_eq!(assessment.repeat_depth, 2);
        assert!(assessment.estimated_output_file_size_bytes > limits.max_output_file_size_bytes);
        assert!(assessment.estimated_generation_time_ms > limits.max_generation_time_ms);
        assert!(assessment.issues.iter().any(|issue| {
            issue.code == "document_template_complexity_limit_exceeded" && issue.blocks_generation
        }));
        assert!(assessment.issues.iter().any(|issue| {
            issue.code == "document_template_repeating_depth_limit_exceeded"
                && issue.blocks_generation
        }));
        assert!(assessment.issues.iter().any(|issue| {
            issue.code == "document_template_output_file_size_limit_exceeded"
                && issue.blocks_generation
        }));
        assert!(assessment.issues.iter().any(|issue| {
            issue.code == "document_template_generation_time_limit_exceeded"
                && issue.blocks_generation
        }));
        assert_eq!(
            validate_document_template_performance_limits(&assessment),
            Err("document_template_performance_limit_exceeded")
        );

        let warning_limits = DocumentTemplatePerformanceLimits {
            max_complexity_score: 900,
            max_repeat_depth: 3,
            max_output_file_size_bytes: 2_000,
            max_generation_time_ms: 2_000,
        };
        let warning = document_template_performance_assessment(&draft, &rendered, &warning_limits);
        assert!(!warning.generation_blocked);
        assert!(warning.issues.iter().any(|issue| {
            issue.code == "document_template_complexity_limit_warning" && !issue.blocks_generation
        }));
        assert_eq!(
            validate_document_template_performance_limits(&warning),
            Ok(())
        );
    }

    #[test]
    fn document_template_admin_settings_gate_defaults_and_audit_changes() {
        let request = DocumentTemplateAdminSettingsSaveRequest {
            settings: DocumentTemplateAdminSettings {
                branding_defaults: Some(complete_document_template_branding_record()),
                page_settings: DocumentTemplatePageSettings {
                    page_size: "a4".to_string(),
                    orientation: "landscape".to_string(),
                    margin_top: 42,
                    margin_right: 42,
                    margin_bottom: 42,
                    margin_left: 42,
                },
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
                generation_limits: DocumentTemplatePerformanceLimits {
                    max_complexity_score: 2_400,
                    max_repeat_depth: 1,
                    max_output_file_size_bytes: 4_000_000,
                    max_generation_time_ms: 8_000,
                },
            },
            actor: "admin@saber.test".to_string(),
            correlation_id: Some("corr-settings-1".to_string()),
        };

        assert_eq!(
            document_template_save_admin_settings(
                request.clone(),
                Some(&document_template_default_admin_settings()),
                &["document_templates.edit".to_string()]
            ),
            Err("document_template_admin_permission_required")
        );

        let response = document_template_save_admin_settings(
            request,
            Some(&document_template_default_admin_settings()),
            &["document_templates.admin".to_string()],
        )
        .expect("admin settings should save with admin permission");

        assert_eq!(response.settings.page_settings.page_size, "a4");
        assert_eq!(
            response.settings.generation_limits.max_generation_time_ms,
            8_000
        );
        assert!(response
            .settings
            .allowed_file_types
            .iter()
            .any(|content_type| {
                content_type
                    == "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            }));
        assert_eq!(
            response.audit_event.operation,
            "document_template_admin_settings_updated"
        );
        assert_eq!(response.audit_event.actor, "admin@saber.test");
        assert_eq!(
            response.audit_event.correlation_id.as_deref(),
            Some("corr-settings-1")
        );
        assert!(response
            .audit_event
            .changed_fields
            .contains(&"page_settings".to_string()));
        assert!(response
            .audit_event
            .changed_fields
            .contains(&"generation_limits".to_string()));

        let invalid_file_type = DocumentTemplateAdminSettingsSaveRequest {
            settings: DocumentTemplateAdminSettings {
                allowed_file_types: vec!["application/x-msdownload".to_string()],
                ..response.settings.clone()
            },
            actor: "admin@saber.test".to_string(),
            correlation_id: None,
        };
        assert_eq!(
            document_template_save_admin_settings(
                invalid_file_type,
                None,
                &["search.admin".to_string()]
            ),
            Err("invalid_document_template_allowed_file_type")
        );
    }

    #[test]
    fn document_template_release_acceptance_checklist_covers_production_gates() {
        let checklist =
            include_str!("../../../docs/document-templates-release-acceptance-checklist.md");
        for required in [
            "route docs",
            "tests",
            "permissions",
            "migrations",
            "audit",
            "redaction",
            "preview",
            "generation",
            "approval",
            "smoke checks",
            "release blocked",
        ] {
            assert!(
                checklist.contains(required),
                "missing release checklist gate: {required}"
            );
        }
    }

    #[test]
    fn document_templates_production_planning_contract_is_documented_and_route_backed() {
        let routes = include_str!("../../../apiroutes.md").to_ascii_lowercase();

        assert!(routes.contains("doc templates production planning contract"));

        for route in [
            "get /api/document-templates",
            "post /api/document-templates",
            "post /api/document-templates/bulk",
            "get /api/document-templates/validation-dashboard",
            "get /api/document-templates/categories",
            "get /api/document-templates/merge-fields",
            "get /api/document-templates/permissions",
            "get /api/document-templates/settings",
            "put /api/document-templates/settings",
            "post /api/document-templates/import",
            "get /api/document-templates/clauses",
            "post /api/document-templates/clauses",
            "post /api/document-templates/clauses/:clause_id/approval",
            "post /api/document-templates/duplicate-candidates",
            "get /api/document-templates/data-quality",
            "post /api/document-templates/data-quality/bulk-review",
            "get /api/document-templates/failure-matrix",
            "get /api/document-templates/type-gates",
            "post /api/document-templates/type-gates/:template_type/validate",
            "get /api/document-templates/visual-contract",
            "get /api/document-templates/accessibility",
            "get /api/document-templates/post-deploy-smoke",
            "post /api/document-templates/production-gate",
            "post /api/document-templates/attachment-bundles",
            "get /api/document-templates/assignments",
            "put /api/document-templates/assignments",
            "post /api/document-templates/assignments/resolve",
            "get /api/document-templates/required-documents",
            "put /api/document-templates/required-documents",
            "get /api/document-templates/:template_id/editor",
            "put /api/document-templates/:template_id/editor",
            "post /api/document-templates/:template_id/merge-fields/validate",
            "post /api/document-templates/:template_id/legal-brand/validate",
            "post /api/document-templates/:template_id/localization/preview",
            "post /api/document-templates/:template_id/clauses/insert",
            "post /api/document-templates/:template_id/conditions/validate",
            "post /api/document-templates/:template_id/signatures/validate",
            "post /api/document-templates/:template_id/preview/compare",
            "get /api/document-templates/:template_id/dependency-map",
            "post /api/document-templates/:template_id/deprecation",
            "post /api/document-templates/:template_id/migration",
            "post /api/document-templates/:template_id/render-performance/validate",
            "post /api/document-templates/:template_id/preview",
            "post /api/document-templates/:template_id/generate/pdf",
            "post /api/document-templates/:template_id/generation-queue",
            "post /api/document-templates/:template_id/export/docx",
            "post /api/document-templates/:template_id/export",
            "get /api/document-templates/:template_id/versions",
            "post /api/document-templates/:template_id/versions/compare",
            "post /api/document-templates/:template_id/rollback",
            "post /api/document-templates/:template_id/impact-review",
            "post /api/document-templates/:template_id/clone",
            "get /api/document-templates/:template_id/required-documents",
            "get /api/document-templates/:template_id/dependencies",
            "post /api/document-templates/:template_id/archive-check",
            "get /api/document-templates/:template_id/usage",
            "post /api/document-templates/:template_id/usage",
            "get /api/document-templates/:template_id/analytics",
            "get /api/document-templates/:template_id/branding",
            "put /api/document-templates/:template_id/branding",
            "post /api/document-templates/:template_id/state",
            "post /api/document-templates/:template_id/approval",
            "delete /api/document-templates/:template_id",
        ] {
            assert!(
                routes.contains(route),
                "doc templates planning missing route {route}"
            );
        }

        for frontend_contract in [
            "template library",
            "categories",
            "merge fields",
            "permissions",
            "settings",
            "import",
            "attachment bundles",
            "assignments",
            "required documents",
            "editor",
            "validation",
            "preview",
            "pdf generation",
            "queue",
            "docx export",
            "package export",
            "versions",
            "compare",
            "rollback",
            "impact review",
            "clause library",
            "clause insertion",
            "conditional governance",
            "signature governance",
            "preview compare",
            "dependency map",
            "deprecation workflow",
            "migration tool",
            "performance guard",
            "data quality",
            "type gates",
            "duplicate review",
            "legal brand",
            "localization",
            "failure matrix",
            "visual contract",
            "accessibility",
            "post-deploy smoke",
            "production gate",
            "clone",
            "dependencies",
            "archive check",
            "usage",
            "analytics",
            "branding",
            "state",
            "approval",
            "delete",
            "health",
            "output validation",
            "audit",
            "empty/loading/error/degraded/permission states",
        ] {
            assert!(
                routes.contains(frontend_contract),
                "doc templates planning missing frontend contract {frontend_contract}"
            );
        }

        for requirement in [
            "approval for customer-facing",
            "carrier-facing",
            "billing",
            "legal",
            "compliance templates",
            "sensitivity-aware merge field catalog",
            "recipient/persona preview",
            "immutable generated documents except versioned correction flows",
            "export redaction",
            "retry/fallback states",
            "company scope",
            "permission gates",
            "route-owned audit evidence",
        ] {
            assert!(
                routes.contains(requirement),
                "doc templates planning missing requirement {requirement}"
            );
        }
    }

    #[test]
    fn document_template_accessibility_and_print_quality_checks_cover_common_document_types() {
        let good = document_template_accessibility_print_quality_check(
            DocumentTemplateQualityCheckRequest {
                template_type: "invoice".to_string(),
                page_settings: DocumentTemplatePageSettings {
                    margin_top: 36,
                    margin_right: 36,
                    margin_bottom: 36,
                    margin_left: 36,
                    ..DocumentTemplatePageSettings::default()
                },
                rendered_body:
                    "Invoice INV-1001\nTotal due $1,250.00\nfont-size: 12px\ncontrast: 7.0"
                        .to_string(),
                rendered_header: "Saber Logistics Invoice".to_string(),
                rendered_footer: "Page 1 of 1".to_string(),
                rendered_terms: "Payment due on receipt.".to_string(),
            },
        );

        assert!(good.passed);
        assert!(good.readable_font_size);
        assert!(good.margins_valid);
        assert!(good.contrast_valid);
        assert!(good.page_header_valid);
        assert!(good.print_layout_valid);
        assert!(good.pdf_print_clean);
        assert!(good.document_type_qa_valid);
        assert!(good.issues.is_empty());

        let bad = document_template_accessibility_print_quality_check(
            DocumentTemplateQualityCheckRequest {
                template_type: "bol".to_string(),
                page_settings: DocumentTemplatePageSettings {
                    margin_top: 12,
                    margin_right: 12,
                    margin_bottom: 12,
                    margin_left: 12,
                    ..DocumentTemplatePageSettings::default()
                },
                rendered_body:
                    "Freight document\nfont-size: 8px\ncontrast: 3.1\n[[page_break]] {{load.number}}"
                        .to_string(),
                rendered_header: " ".to_string(),
                rendered_footer: "Page 1".to_string(),
                rendered_terms: "[Missing: customer name]".to_string(),
            },
        );

        assert!(!bad.passed);
        let issue_codes = bad
            .issues
            .iter()
            .map(|issue| issue.code)
            .collect::<Vec<_>>();
        for required in [
            "document_template_font_size_too_small",
            "document_template_margin_too_small",
            "document_template_contrast_too_low",
            "document_template_page_header_required",
            "document_template_print_layout_marker_unresolved",
            "document_template_pdf_print_not_clean",
            "document_template_common_type_qa_failed",
        ] {
            assert!(
                issue_codes.contains(&required),
                "missing quality issue {required}"
            );
        }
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
            Vec::new(),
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
    fn document_template_generation_queue_tracks_batch_status_failure_and_retry_count() {
        let request = DocumentTemplateGenerationQueueRequest {
            template_id: "tmpl-rate-confirmation".to_string(),
            template_version: "v7".to_string(),
            load_ids: vec![
                "load-1001".to_string(),
                "load-1002".to_string(),
                "load-1003".to_string(),
            ],
            output_format: "pdf".to_string(),
            requested_by: "ops@saber.test".to_string(),
        };

        let mut queue = document_template_generation_queue_create(request)
            .expect("valid batch generation should queue jobs");
        assert_eq!(queue.queue_state, "queued");
        assert_eq!(queue.jobs.len(), 3);
        assert_eq!(queue.status_counts.queued, 3);
        assert!(queue.jobs.iter().all(|job| job.retry_count == 0));

        document_template_generation_queue_mark_running(&mut queue, "load-1001")
            .expect("queued job can start");
        document_template_generation_queue_mark_complete(
            &mut queue,
            "load-1001",
            "generated-doc-1001",
        )
        .expect("running job can complete");
        document_template_generation_queue_mark_retrying(
            &mut queue,
            "load-1002",
            "render worker timeout",
        )
        .expect("queued job can retry after transient failure");
        document_template_generation_queue_mark_failed(
            &mut queue,
            "load-1003",
            "missing required carrier data",
        )
        .expect("queued job can fail with reason");

        assert_eq!(queue.queue_state, "retrying");
        assert_eq!(queue.status_counts.complete, 1);
        assert_eq!(queue.status_counts.retrying, 1);
        assert_eq!(queue.status_counts.failed, 1);
        let retrying = queue
            .jobs
            .iter()
            .find(|job| job.load_id == "load-1002")
            .expect("retrying job exists");
        assert_eq!(retrying.retry_count, 1);
        assert_eq!(
            retrying.failure_reason.as_deref(),
            Some("render worker timeout")
        );
        let failed = queue
            .jobs
            .iter()
            .find(|job| job.load_id == "load-1003")
            .expect("failed job exists");
        assert_eq!(
            failed.failure_reason.as_deref(),
            Some("missing required carrier data")
        );
    }

    #[test]
    fn document_template_generation_applies_watermarks_and_blocks_internal_only_external_send() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("bol".to_string()),
            template_body: "BOL {{load.number}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let mut load_data = HashMap::new();
        load_data.insert("load.number".to_string(), "LD-9001".to_string());
        load_data.insert("customer.name".to_string(), "Acme".to_string());
        load_data.insert(
            "document.generated_at".to_string(),
            "2026-05-31".to_string(),
        );

        let watermarks = document_template_generation_watermarks(
            Some(" draft "),
            Some(" duplicate revised sample void "),
            true,
        )
        .expect("supported watermark context should resolve");

        assert_eq!(
            watermarks
                .iter()
                .map(|watermark| watermark.code.as_str())
                .collect::<Vec<_>>(),
            vec![
                "draft",
                "void",
                "duplicate",
                "revised",
                "internal_only",
                "sample"
            ]
        );
        assert_eq!(
            validate_document_template_watermark_external_send(
                &watermarks,
                DocumentTemplateRecipientMode::Customer,
            ),
            Err("document_template_internal_only_watermark_external_send_blocked")
        );
        assert_eq!(
            validate_document_template_watermark_external_send(
                &watermarks,
                DocumentTemplateRecipientMode::Internal,
            ),
            Ok(())
        );

        let generated = document_template_pdf_generation_contract(
            "tmpl-bol",
            Uuid::nil(),
            &draft,
            &load_data,
            &[],
            watermarks.clone(),
        )
        .expect("watermarked pdf generation contract should be valid");
        assert_eq!(generated.watermarks, watermarks);
    }

    #[test]
    fn document_template_sample_data_policy_marks_design_preview_and_blocks_generation() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("custom".to_string()),
            template_body: "Preview {{load.number}} for {{customer.name}}".to_string(),
            ..DocumentTemplateEditorDraft::default()
        };
        let load_data = document_template_sample_preview_data("custom")
            .expect("sample preview data should be available for design");

        let preview = render_document_template_preview_sample(
            "tmpl-sample",
            &draft,
            &load_data,
            DocumentTemplateRecipientMode::Internal,
        );

        assert!(preview.sample_preview);
        assert_eq!(
            preview.sample_notice.as_deref(),
            Some("Sample preview only. Not valid for generation, send, or audit.")
        );
        assert!(preview.rendered_body.contains("SAMPLE-LOAD"));
        assert_eq!(
            validate_document_template_sample_data_policy(
                DocumentTemplateSampleDataSurface::Preview,
                true
            ),
            Ok(())
        );
        assert_eq!(
            validate_document_template_sample_data_policy(
                DocumentTemplateSampleDataSurface::Generation,
                true
            ),
            Err("document_template_sample_data_generation_blocked")
        );
        assert_eq!(
            validate_document_template_sample_data_policy(
                DocumentTemplateSampleDataSurface::ExternalSend,
                true
            ),
            Err("document_template_sample_data_send_blocked")
        );
        assert_eq!(
            validate_document_template_sample_data_policy(
                DocumentTemplateSampleDataSurface::AuditAsReal,
                true
            ),
            Err("document_template_sample_data_audit_blocked")
        );
    }

    #[test]
    fn document_template_attachment_bundle_preserves_order_metadata_and_audit() {
        let response = document_template_attachment_bundle_generate(
            DocumentTemplateAttachmentBundleRequest {
                load_id: " load-7788 ".to_string(),
                package_name: " Driver settlement packet ".to_string(),
                requested_by: " ops@saber.test ".to_string(),
                items: vec![
                    DocumentTemplateAttachmentBundleItemRequest {
                        package_order: 30,
                        item_type: "existing_document".to_string(),
                        template_id: None,
                        template_version: None,
                        document_id: "doc-pod".to_string(),
                        file_name: "POD.pdf".to_string(),
                        document_type: "pod".to_string(),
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
                ],
            },
            Some("corr-123"),
        )
        .expect("mixed generated and existing attachments should bundle");

        assert_eq!(response.load_id, "load-7788");
        assert_eq!(response.package_name, "Driver settlement packet");
        assert_eq!(response.item_count, 3);
        assert_eq!(
            response
                .items
                .iter()
                .map(|item| item.document_id.as_str())
                .collect::<Vec<_>>(),
            vec!["doc-rate", "doc-bol", "doc-pod"]
        );
        assert_eq!(response.items[0].template_id.as_deref(), Some("tmpl-rate"));
        assert_eq!(response.items[0].template_version.as_deref(), Some("v4"));
        assert_eq!(response.items[1].file_name, "BOL.pdf");
        assert_eq!(
            response.audit_event.operation,
            "document_template_attachment_bundle_generated"
        );
        assert_eq!(response.audit_event.document_ids.len(), 3);
        assert_eq!(
            response.audit_event.correlation_id.as_deref(),
            Some("corr-123")
        );

        let invalid = document_template_attachment_bundle_generate(
            DocumentTemplateAttachmentBundleRequest {
                load_id: "load-1".to_string(),
                package_name: "Broken".to_string(),
                requested_by: "ops@saber.test".to_string(),
                items: vec![DocumentTemplateAttachmentBundleItemRequest {
                    package_order: 1,
                    item_type: "generated_template".to_string(),
                    template_id: None,
                    template_version: Some("v1".to_string()),
                    document_id: "doc-1".to_string(),
                    file_name: "Rate.pdf".to_string(),
                    document_type: "rate_confirmation".to_string(),
                    content_type: "application/pdf".to_string(),
                }],
            },
            None,
        );
        assert_eq!(
            invalid.unwrap_err(),
            "document_template_attachment_bundle_template_required"
        );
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
            Vec::new(),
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
                &[],
                Vec::new(),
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
            Vec::new(),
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
                &[],
                Vec::new(),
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
            Vec::new(),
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
                &[],
                Vec::new(),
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
                    expires_at: None,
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
                    expires_at: None,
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
            None,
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
            document_template_state_transition("tmpl-1", "active", "draft", None, None)
                .unwrap_err(),
            "invalid_document_template_state_transition"
        );
        assert_eq!(
            document_template_state_transition("tmpl-1", "archived", "active", None, None)
                .unwrap_err(),
            "invalid_document_template_state_transition"
        );
        assert_eq!(
            document_template_state_transition("tmpl-1", "retired", "active", None, None)
                .unwrap_err(),
            "document_template_retired_state_final"
        );
        assert_eq!(
            document_template_state_transition("tmpl-1", "draft", "retired", None, None)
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
    fn document_template_expiration_blocks_generation_and_notifies_owner() {
        let now = DateTime::parse_from_rfc3339("2026-06-01T12:00:00Z")
            .expect("fixed test date")
            .with_timezone(&Utc);
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body: "Invoice terms".to_string(),
            expires_at: Some("2026-05-31".to_string()),
            legal_sections: vec![DocumentTemplateLegalSection {
                section_type: "payment_terms".to_string(),
                label: "Payment terms".to_string(),
                body: "Pay within 30 days.".to_string(),
                version: "v1".to_string(),
                approval_status: Some("approved".to_string()),
                expires_at: Some("2026-06-10".to_string()),
            }],
            ..Default::default()
        };

        let state =
            document_template_expiration_state(&draft, now).expect("expiration should evaluate");
        assert!(state.expired);
        assert_eq!(state.template_expires_at.as_deref(), Some("2026-05-31"));
        assert_eq!(state.expiring_clause_count, 1);
        assert!(state.owner_notification_required);
        assert_eq!(
            validate_document_template_generation_expiration(&draft, false, now),
            Err("document_template_expired")
        );
        assert_eq!(
            validate_document_template_generation_expiration(&draft, true, now),
            Ok(())
        );

        let mut clause_expired = draft.clone();
        clause_expired.expires_at = Some("2026-07-01".to_string());
        clause_expired.legal_sections[0].expires_at = Some("2026-05-20".to_string());
        assert_eq!(
            validate_document_template_generation_expiration(&clause_expired, false, now),
            Err("document_template_clause_expired")
        );
    }

    #[test]
    fn document_template_deprecation_planning_warns_and_requires_replacement_or_exception() {
        let mappings = vec![DocumentTemplateRequiredDocumentMapping {
            mapping_id: "map-1".to_string(),
            workflow_id: "wf-billing".to_string(),
            workflow_name: "Billing packet".to_string(),
            template_id: "tmpl-invoice".to_string(),
            load_status: "delivered".to_string(),
            customer_rule: Some("customer:acme".to_string()),
            document_type: "invoice".to_string(),
            required: true,
            active: true,
        }];

        assert_eq!(
            document_template_publish_transition(
                "tmpl-invoice",
                "active",
                "retired",
                Some("invoice"),
                Some("approved"),
                None,
                None,
                None,
                None,
                None,
                Some(&mappings),
                Some("Retiring outdated invoice wording"),
                None,
                None,
                None,
                None,
            )
            .unwrap_err(),
            "document_template_deprecation_replacement_or_exception_required"
        );

        let transition = document_template_publish_transition(
            "tmpl-invoice",
            "active",
            "retired",
            Some("invoice"),
            Some("approved"),
            None,
            None,
            None,
            None,
            None,
            Some(&mappings),
            Some("Retiring outdated invoice wording"),
            Some("tmpl-invoice-v2"),
            None,
            None,
            None,
        )
        .expect("replacement should permit controlled retirement");

        let deprecation = transition
            .deprecation
            .expect("retirement should return deprecation decision");
        assert_eq!(transition.status, "retired");
        assert!(deprecation.warning_required);
        assert_eq!(
            deprecation.replacement_template_id.as_deref(),
            Some("tmpl-invoice-v2")
        );
        assert_eq!(deprecation.active_workflow_count, 1);
        assert_eq!(
            transition.audit_event.deprecation_decision.as_deref(),
            Some("replacement_template")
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
    fn document_template_approval_change_requests_preserve_discussion_history() {
        let change_request = document_template_approval_change_request_record(
            "tmpl-1",
            "invoice",
            "Update the payment terms before approval.",
            Some("Payment terms updated in section 4."),
            Some("Requested changes verified."),
        )
        .expect("change request discussion should be accepted");

        assert_eq!(change_request.template_id, "tmpl-1");
        assert_eq!(change_request.template_type, "invoice");
        assert_eq!(change_request.state, "resolved");
        assert_eq!(
            change_request.author_response.as_deref(),
            Some("Payment terms updated in section 4.")
        );
        assert_eq!(change_request.discussion.len(), 3);
        assert_eq!(change_request.discussion[0].action, "request_changes");
        assert_eq!(change_request.discussion[0].actor_role, "approver");
        assert_eq!(
            change_request.discussion[0].message,
            "Update the payment terms before approval."
        );
        assert_eq!(change_request.discussion[1].action, "author_response");
        assert_eq!(change_request.discussion[1].actor_role, "author");
        assert_eq!(change_request.discussion[2].action, "resolve_changes");
        assert_eq!(change_request.discussion[2].resolution_state, "resolved");

        assert_eq!(
            document_template_approval_change_request_record("tmpl-1", "invoice", "", None, None),
            Err("document_template_change_request_note_required")
        );
    }

    #[test]
    fn document_template_approval_sla_tracks_age_approver_and_breach_alerts() {
        let now = DateTime::parse_from_rfc3339("2026-06-01T12:00:00Z")
            .expect("fixed test date")
            .with_timezone(&Utc);
        let breached = document_template_approval_sla_state(
            "pending",
            Some("2026-06-01T08:30:00Z"),
            Some("approver@saber.test"),
            Some("owner@saber.test"),
            Some(120),
            now,
        )
        .expect("sla should evaluate");

        assert_eq!(breached.approval_age_minutes, Some(210));
        assert_eq!(
            breached.assigned_approver.as_deref(),
            Some("approver@saber.test")
        );
        assert!(breached.sla_breached);
        assert!(breached.alert_required);
        assert_eq!(breached.task_owner.as_deref(), Some("owner@saber.test"));
        assert_eq!(
            breached.message.as_deref(),
            Some("Approval SLA breached: waiting 210 minutes for approver@saber.test.")
        );

        let approved = document_template_approval_sla_state(
            "approved",
            Some("2026-06-01T08:30:00Z"),
            Some("approver@saber.test"),
            Some("owner@saber.test"),
            Some(120),
            now,
        )
        .expect("approved templates should not breach");
        assert_eq!(approved.approval_age_minutes, None);
        assert!(!approved.sla_breached);
        assert!(!approved.alert_required);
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
    fn document_template_scheduled_review_blocks_publish_when_overdue() {
        let now = DateTime::parse_from_rfc3339("2026-06-01T12:00:00Z")
            .expect("fixed test date")
            .with_timezone(&Utc);

        let overdue = document_template_scheduled_review_state(
            "invoice",
            None,
            Some("2026-05-31"),
            Some(365),
            now,
        )
        .expect("review state should evaluate");
        assert!(overdue.review_required);
        assert_eq!(overdue.next_review_due_at.as_deref(), Some("2026-05-31"));
        assert!(overdue.overdue);
        assert_eq!(
            validate_document_template_publish_scheduled_review("invoice", Some(&overdue)),
            Err("document_template_review_overdue")
        );

        let current = document_template_scheduled_review_state(
            "invoice",
            Some("2026-05-20"),
            None,
            Some(30),
            now,
        )
        .expect("review state should derive next due date");
        assert_eq!(current.next_review_due_at.as_deref(), Some("2026-06-19"));
        assert!(!current.overdue);
        assert_eq!(
            validate_document_template_publish_scheduled_review("invoice", Some(&current)),
            Ok(())
        );
        assert_eq!(
            validate_document_template_publish_scheduled_review("custom", None),
            Ok(())
        );
    }

    #[test]
    fn document_template_health_status_classifies_ready_blocked_and_expired_states() {
        let ready = document_template_health_status(DocumentTemplateHealthInput {
            status: "active",
            approval_required: true,
            approval_status: Some("approved"),
            assignment_valid: true,
            dependency_blocked: false,
            output_valid: true,
            expired: false,
        });
        assert_eq!(ready.code, "ready");
        assert_eq!(ready.label, "Ready");

        let needs_approval = document_template_health_status(DocumentTemplateHealthInput {
            status: "draft",
            approval_required: true,
            approval_status: Some("pending"),
            assignment_valid: true,
            dependency_blocked: false,
            output_valid: true,
            expired: false,
        });
        assert_eq!(needs_approval.code, "needs_approval");

        let broken_assignment = document_template_health_status(DocumentTemplateHealthInput {
            status: "active",
            approval_required: false,
            approval_status: None,
            assignment_valid: false,
            dependency_blocked: false,
            output_valid: true,
            expired: false,
        });
        assert_eq!(broken_assignment.code, "broken_assignment");

        let expired = document_template_health_status(DocumentTemplateHealthInput {
            status: "active",
            approval_required: false,
            approval_status: None,
            assignment_valid: true,
            dependency_blocked: false,
            output_valid: true,
            expired: true,
        });
        assert_eq!(expired.code, "expired");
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
    fn document_template_external_recipient_controls_block_unauthorized_send_and_publish() {
        let controls = DocumentTemplateRecipientControls {
            customer: true,
            carrier: false,
            driver: true,
            internal_users: true,
            accounting: false,
            compliance: false,
        };

        assert_eq!(
            validate_document_template_recipient_allowed(
                Some(&controls),
                DocumentTemplateRecipientMode::Customer,
            ),
            Ok(())
        );
        assert_eq!(
            validate_document_template_recipient_allowed(
                Some(&controls),
                DocumentTemplateRecipientMode::Carrier,
            ),
            Err("document_template_recipient_not_allowed")
        );
        assert_eq!(
            validate_document_template_publish_recipient_controls(None),
            Err("document_template_recipient_controls_required")
        );
        assert_eq!(
            validate_document_template_publish_recipient_controls(Some(
                &DocumentTemplateRecipientControls {
                    customer: false,
                    carrier: false,
                    driver: false,
                    internal_users: false,
                    accounting: false,
                    compliance: false,
                }
            )),
            Err("document_template_recipient_required")
        );

        let branding = complete_document_template_branding_record();
        let transition = document_template_publish_transition(
            "tmpl-customer-quote",
            "draft",
            "active",
            Some("customer_quote"),
            Some("approved"),
            Some("2026-05-01"),
            Some("2026-12-31"),
            Some(365),
            Some(&branding),
            Some(&controls),
            None,
            Some("Ready"),
            None,
            None,
            None,
            None,
        )
        .expect("publish should accept declared recipient controls");
        assert_eq!(
            transition
                .recipient_controls
                .as_ref()
                .expect("controls returned")
                .allowed_recipients,
            vec!["customer", "driver", "internal_users"]
        );
    }

    #[test]
    fn document_template_observability_tracks_metrics_logs_and_repeated_failure_alerts() {
        let event =
            document_template_observability_event(DocumentTemplateObservabilityEventInput {
                template_id: "tmpl-invoice".to_string(),
                template_version: "v12".to_string(),
                operation: "generate_pdf".to_string(),
                result: "failure".to_string(),
                failure_reason: Some("document_template_pdf_missing_data".to_string()),
                render_time_ms: Some(1840),
                approval_delay_minutes: Some(95),
                usage_count: 42,
                output_validation_failed: true,
                actor: "ops@saber.test".to_string(),
                route: "POST /api/document-templates/:template_id/generate/pdf".to_string(),
                correlation_id: Some("corr-docobs-1".to_string()),
            })
            .expect("observability event should normalize");

        assert_eq!(event.source, "saber_tms");
        assert_eq!(event.scope, "document_templates");
        assert_eq!(event.result, "failure");
        assert_eq!(
            event.failure_reason.as_deref(),
            Some("document_template_pdf_missing_data")
        );
        assert_eq!(event.render_time_ms, Some(1840));
        assert!(event.output_validation_failed);

        let metric_names = document_template_metric_samples(&event)
            .iter()
            .map(|sample| sample.name)
            .collect::<Vec<_>>();
        for required in [
            "document_templates_generation_failures_total",
            "document_templates_render_time_ms",
            "document_templates_approval_delay_minutes",
            "document_templates_usage_count",
            "document_templates_output_validation_failures_total",
        ] {
            assert!(
                metric_names.contains(&required),
                "missing metric {required}"
            );
        }

        let alert = document_template_observability_alert_policy()
            .into_iter()
            .find(|policy| policy.signal == "repeated_generation_failures")
            .expect("repeated generation failure alert policy");
        assert_eq!(alert.metric, "document_templates_generation_failures_total");
        assert_eq!(
            alert.threshold,
            "3 failures for the same template in 15 minutes"
        );
        assert_eq!(
            document_template_repeated_generation_failure_alert(
                "tmpl-invoice",
                &[event.clone(), event.clone(), event]
            )
            .as_ref()
            .map(|alert| alert.signal.to_string()),
            Some("repeated_generation_failures".to_string())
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
                "service_type",
                "commodity",
                "lane",
                "compliance_profile",
                "effective_date",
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
                    service_type: Some("expedited".to_string()),
                    commodity: Some("frozen food".to_string()),
                    lane: Some("chicago-detroit".to_string()),
                    compliance_profile: Some("food-grade".to_string()),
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
            service_type: Some("expedited".to_string()),
            commodity: Some("frozen food".to_string()),
            lane: Some("chicago-detroit".to_string()),
            compliance_profile: Some("food-grade".to_string()),
            document_type: Some("invoice".to_string()),
            ..DocumentTemplateAssignmentCriteria::default()
        };

        let resolved = document_template_resolve_default_assignment(&assignments, &criteria)
            .expect("specific default should resolve");

        assert_eq!(resolved.template_id, "tmpl-reefer");
        assert_eq!(resolved.assignment_id, "assign-customer-reefer-invoice");
        assert_eq!(resolved.matched_specificity, 9);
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
                service_type: Some(" expedited ".to_string()),
                commodity: Some(" frozen food ".to_string()),
                lane: Some(" chicago-detroit ".to_string()),
                compliance_profile: Some(" food-grade ".to_string()),
                effective_date: Some(" 2026-06-17 ".to_string()),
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
            response.assignment.criteria.service_type.as_deref(),
            Some("expedited")
        );
        assert_eq!(
            response.assignment.criteria.commodity.as_deref(),
            Some("frozen food")
        );
        assert_eq!(
            response.assignment.criteria.lane.as_deref(),
            Some("chicago-detroit")
        );
        assert_eq!(
            response.assignment.criteria.compliance_profile.as_deref(),
            Some("food-grade")
        );
        assert_eq!(
            response.assignment.criteria.effective_date.as_deref(),
            Some("2026-06-17")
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
    fn document_template_broken_assignment_detection_flags_bad_default_targets() {
        let assignments = vec![
            document_template_default_assignment_record(
                "assign-archived",
                "tmpl-archived",
                DocumentTemplateAssignmentCriteria {
                    document_type: Some("invoice".to_string()),
                    ..DocumentTemplateAssignmentCriteria::default()
                },
            ),
            document_template_default_assignment_record(
                "assign-missing",
                "tmpl-missing",
                DocumentTemplateAssignmentCriteria {
                    customer_id: Some("cust-1".to_string()),
                    document_type: Some("invoice".to_string()),
                    ..DocumentTemplateAssignmentCriteria::default()
                },
            ),
            document_template_default_assignment_record(
                "assign-expired",
                "tmpl-expired",
                DocumentTemplateAssignmentCriteria {
                    carrier_id: Some("carrier-1".to_string()),
                    document_type: Some("invoice".to_string()),
                    ..DocumentTemplateAssignmentCriteria::default()
                },
            ),
            document_template_default_assignment_record(
                "assign-unapproved",
                "tmpl-unapproved",
                DocumentTemplateAssignmentCriteria {
                    branch: Some("chicago".to_string()),
                    document_type: Some("invoice".to_string()),
                    ..DocumentTemplateAssignmentCriteria::default()
                },
            ),
        ];
        let templates = vec![
            DocumentTemplateAssignmentTarget {
                template_id: "tmpl-archived".to_string(),
                template_name: "Archived invoice".to_string(),
                status: "archived".to_string(),
                approval_status: Some("approved".to_string()),
                expires_at: None,
            },
            DocumentTemplateAssignmentTarget {
                template_id: "tmpl-expired".to_string(),
                template_name: "Expired invoice".to_string(),
                status: "active".to_string(),
                approval_status: Some("approved".to_string()),
                expires_at: Some("2026-05-01T00:00:00Z".to_string()),
            },
            DocumentTemplateAssignmentTarget {
                template_id: "tmpl-unapproved".to_string(),
                template_name: "Unapproved invoice".to_string(),
                status: "active".to_string(),
                approval_status: Some("pending".to_string()),
                expires_at: None,
            },
        ];

        let report = document_template_detect_broken_assignments(
            &assignments,
            &templates,
            "2026-05-31T00:00:00Z",
        );

        assert_eq!(report.summary.total_assignments, 4);
        assert_eq!(report.summary.broken_assignments, 4);
        assert!(report.assignments.iter().any(|issue| {
            issue.assignment_id == "assign-archived"
                && issue.reason_code == "document_template_assignment_archived_template"
        }));
        assert!(report.assignments.iter().any(|issue| {
            issue.assignment_id == "assign-missing"
                && issue.reason_code == "document_template_assignment_missing_template"
        }));
        assert!(report.assignments.iter().any(|issue| {
            issue.assignment_id == "assign-expired"
                && issue.reason_code == "document_template_assignment_expired_template"
        }));
        assert!(report.assignments.iter().any(|issue| {
            issue.assignment_id == "assign-unapproved"
                && issue.reason_code == "document_template_assignment_unapproved_template"
        }));
    }

    #[test]
    fn document_template_broken_assignment_health_surfaces_on_library_records() {
        let template = DocumentTemplateLibraryRecord {
            id: "tmpl-archived".to_string(),
            template_name: "Archived invoice".to_string(),
            category: "invoice".to_string(),
            document_type: "invoice".to_string(),
            status: "archived".to_string(),
            version: "v4".to_string(),
            owner: Some("ops@saber.test".to_string()),
            backup_owner: None,
            reviewer: None,
            approver: Some("approver@saber.test".to_string()),
            updated_at: "2026-05-31T12:00:00Z".to_string(),
            usage_count: 8,
            customer: None,
            carrier: None,
            branch: None,
            approval_state: Some("approved".to_string()),
            assignment_health: None,
        };
        let assignments = vec![document_template_default_assignment_record(
            "assign-archived",
            "tmpl-archived",
            DocumentTemplateAssignmentCriteria {
                document_type: Some("invoice".to_string()),
                ..DocumentTemplateAssignmentCriteria::default()
            },
        )];
        let targets = vec![DocumentTemplateAssignmentTarget {
            template_id: "tmpl-archived".to_string(),
            template_name: "Archived invoice".to_string(),
            status: "archived".to_string(),
            approval_status: Some("approved".to_string()),
            expires_at: None,
        }];

        let templates = document_template_apply_assignment_health_to_library(
            &[template],
            &assignments,
            &targets,
            "2026-05-31T00:00:00Z",
        );

        assert_eq!(
            templates[0].assignment_health,
            Some(DocumentTemplateAssignmentHealth {
                broken: true,
                reason: Some("Default assignment points to an archived template.".to_string()),
                route: Some("/api/document-templates/assignments".to_string()),
            })
        );
    }

    #[test]
    fn document_template_broken_assignment_blocks_generation_for_resolved_default() {
        let assignments = vec![document_template_default_assignment_record(
            "assign-retired",
            "tmpl-retired",
            DocumentTemplateAssignmentCriteria {
                document_type: Some("invoice".to_string()),
                ..DocumentTemplateAssignmentCriteria::default()
            },
        )];
        let templates = vec![DocumentTemplateAssignmentTarget {
            template_id: "tmpl-retired".to_string(),
            template_name: "Retired invoice".to_string(),
            status: "retired".to_string(),
            approval_status: Some("approved".to_string()),
            expires_at: None,
        }];
        let criteria = DocumentTemplateAssignmentCriteria {
            document_type: Some("invoice".to_string()),
            ..DocumentTemplateAssignmentCriteria::default()
        };

        assert_eq!(
            document_template_validate_resolved_assignment_generation(
                &assignments,
                &templates,
                &criteria,
                "2026-05-31T00:00:00Z",
            )
            .unwrap_err(),
            "document_template_assignment_retired_template"
        );
    }

    #[test]
    fn document_template_clone_creates_new_draft_and_preserves_source_content() {
        let source_draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body:
                "Invoice {{load.number}} for {{customer.name}} total {{pricing.total_rate}}"
                    .to_string(),
            expires_at: None,
            header: "Saber Logistics".to_string(),
            footer: "Thank you".to_string(),
            logo_url: Some("/assets/company-logo.png".to_string()),
            signature_blocks: vec![DocumentTemplateSignatureBlock {
                role: "customer".to_string(),
                label: "Customer Signature".to_string(),
                required: true,
            }],
            legal_sections: vec![],
            customer_terms: vec![],
            carrier_terms: vec![],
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
                expires_at: None,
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
            backup_owner: Some("backup@sabertms.com".to_string()),
            reviewer: Some("legal@sabertms.com".to_string()),
            approver: Some("approver@sabertms.com".to_string()),
            updated_at: "2026-05-31T12:00:00Z".to_string(),
            usage_count: 4,
            customer: None,
            carrier: None,
            branch: None,
            approval_state: Some("approved".to_string()),
            assignment_health: None,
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
                expires_at: None,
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
            backup_owner: None,
            reviewer: None,
            approver: None,
            updated_at: "2026-05-31T12:00:00Z".to_string(),
            usage_count: 4,
            customer: None,
            carrier: None,
            branch: None,
            approval_state: Some("approved".to_string()),
            assignment_health: None,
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
    fn document_template_disaster_recovery_backup_restores_when_permitted_and_audits() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body:
                "Invoice {{load.number}} for {{customer.name}} total {{pricing.total_rate}} {{company.legal_name}}"
                    .to_string(),
            legal_sections: vec![DocumentTemplateLegalSection {
                section_type: "payment_terms".to_string(),
                label: "Payment Terms".to_string(),
                body: "Payment due in 30 days.".to_string(),
                version: "v3".to_string(),
                approval_status: Some("approved".to_string()),
                expires_at: None,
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
            backup_owner: Some("backup@sabertms.com".to_string()),
            reviewer: Some("legal@sabertms.com".to_string()),
            approver: Some("approver@sabertms.com".to_string()),
            updated_at: "2026-05-31T12:00:00Z".to_string(),
            usage_count: 4,
            customer: None,
            carrier: None,
            branch: None,
            approval_state: Some("approved".to_string()),
            assignment_health: None,
        };
        let assignment = document_template_default_assignment_record(
            "assign-invoice",
            "tmpl-invoice",
            DocumentTemplateAssignmentCriteria {
                branch: Some("chicago".to_string()),
                document_type: Some("invoice".to_string()),
                ..DocumentTemplateAssignmentCriteria::default()
            },
        );
        let branding = complete_document_template_branding_record();

        let backup = document_template_disaster_recovery_backup(
            "dr-2026-05-31",
            template,
            vec![version],
            vec![assignment],
            Some(branding.clone()),
            "ops@sabertms.com",
        )
        .expect("backup should capture restorable template state");

        assert_eq!(backup.backup_id, "dr-2026-05-31");
        assert_eq!(backup.package.versions.len(), 1);
        assert_eq!(backup.package.legal_sections.len(), 1);
        assert_eq!(backup.package.assignment_rules.len(), 1);
        assert_eq!(
            backup
                .branding
                .as_ref()
                .map(|branding| branding.legal_name.as_str()),
            Some("Saber Logistics LLC")
        );
        assert_eq!(
            backup.audit_event.operation,
            "document_template_backup_created"
        );
        assert_eq!(backup.audit_event.assignment_count, 1);
        assert_eq!(backup.audit_event.legal_section_count, 1);

        let restored = document_template_disaster_recovery_restore(
            backup.clone(),
            DocumentTemplateRestorePolicy {
                allow_restore: true,
                target_template_name: Some("Restored Invoice".to_string()),
                reason: "Regional DR restore".to_string(),
                actor: "admin@sabertms.com".to_string(),
            },
        )
        .expect("permitted restore should validate backup package");

        assert_eq!(restored.template.template_name, "Restored Invoice");
        assert_eq!(restored.version.version, "v1");
        assert_eq!(restored.assignment_rules_restored, 1);
        assert_eq!(restored.legal_sections_restored, 1);
        assert!(restored.branding_restored);
        assert_eq!(
            restored.audit_event.operation,
            "document_template_backup_restored"
        );
        assert_eq!(
            restored.audit_event.reason.as_deref(),
            Some("Regional DR restore")
        );

        assert_eq!(
            document_template_disaster_recovery_restore(
                backup,
                DocumentTemplateRestorePolicy {
                    allow_restore: false,
                    target_template_name: None,
                    reason: " ".to_string(),
                    actor: "admin@sabertms.com".to_string(),
                },
            )
            .unwrap_err(),
            "document_template_restore_not_permitted"
        );
    }

    #[test]
    fn document_template_seed_strategy_validates_base_templates_and_preserves_company_edits() {
        let seed_templates = document_template_required_seed_templates();
        let validation = document_template_validate_seed_templates(&seed_templates);

        assert!(validation.valid);
        assert!(validation.errors.is_empty());
        assert_eq!(
            seed_templates
                .iter()
                .map(|template| template.template_type.as_str())
                .collect::<Vec<_>>(),
            vec!["bol", "rate_confirmation", "invoice"]
        );

        let strategy = document_template_seed_strategy(
            "Saber Logistics",
            vec![
                DocumentTemplateSeedExistingTemplate {
                    template_id: "tmpl-company-invoice".to_string(),
                    company_name: "Saber Logistics".to_string(),
                    template_type: "invoice".to_string(),
                    source: "company_edit".to_string(),
                    edited_by_company: true,
                },
                DocumentTemplateSeedExistingTemplate {
                    template_id: "tmpl-base-bol".to_string(),
                    company_name: "Saber Logistics".to_string(),
                    template_type: "bol".to_string(),
                    source: "base_seed".to_string(),
                    edited_by_company: false,
                },
            ],
        )
        .expect("valid seed strategy");

        assert!(strategy.generation_enabled);
        assert_eq!(strategy.seed_templates.len(), 3);
        assert!(strategy.validation.valid);
        assert_eq!(
            strategy
                .actions
                .iter()
                .map(|action| (action.template_type.as_str(), action.action))
                .collect::<Vec<_>>(),
            vec![
                ("bol", "refresh_base_seed"),
                ("rate_confirmation", "insert_base_seed"),
                ("invoice", "skip_company_edited")
            ]
        );
        assert!(strategy.preserve_company_edits);

        let mut invalid_seed = seed_templates[0].clone();
        invalid_seed.draft.template_body = " ".to_string();
        let invalid = document_template_validate_seed_templates(&[invalid_seed]);
        assert!(!invalid.valid);
        assert!(invalid.errors.contains(&"document_template_body_required"));

        let migration = include_str!("../../migrations/0100_document_template_seed_strategy.sql");
        assert!(migration.contains("document_template_seed_templates"));
        assert!(migration.contains("on conflict (company_name, template_type) do nothing"));
        assert!(migration.contains("edited_by_company"));
    }

    #[test]
    fn document_template_batch08_detail_response_is_reload_safe_and_route_backed() {
        let scoped_templates = document_template_seed_library_records("Saber Logistics");
        assert_eq!(scoped_templates.len(), 3);

        let detail = document_template_detail_response(
            "Saber Logistics",
            None,
            "base-bol",
            Some("v1"),
            &scoped_templates,
        )
        .expect("base seed detail should render");

        assert_eq!(detail.template_id, "base-bol");
        assert_eq!(detail.state.code, "ready");
        assert!(detail.state.reload_safe);
        assert!(!detail.state.blocks_generation);
        assert_eq!(
            detail
                .template
                .as_ref()
                .map(|template| template.document_type.as_str()),
            Some("bol")
        );
        assert_eq!(detail.scope.company_name, "saber logistics");
        assert_eq!(detail.editor.template_id, "base-bol");
        assert!(detail.preview.as_ref().is_some_and(|preview| {
            preview.sample_preview && preview.rendered_body.contains("BOL")
        }));
        assert_eq!(detail.versions.len(), 1);
        assert_eq!(detail.versions[0].version, "v1");
        assert!(detail
            .variable_registry
            .iter()
            .any(|field| field.value == "load.number"));
        assert!(detail.data_source_contracts.contains(&"ltl_orders"));
        assert!(detail.data_source_contracts.contains(&"edi_tenders"));
        assert_eq!(
            detail.routes.detail_route,
            "/api/document-templates/base-bol"
        );
        assert_eq!(
            detail.routes.generated_documents_route,
            "/api/documents?source=generated_template&template_id=base-bol"
        );
        assert!(detail.usage.usage.is_empty());
        assert!(detail.linked_generated_documents.is_empty());
        assert_eq!(detail.audit[0].operation, "document_template_detail_viewed");

        let invalid_version = document_template_detail_response(
            "Saber Logistics",
            None,
            "base-bol",
            Some("bad"),
            &scoped_templates,
        )
        .expect("invalid version should return plain state");
        assert_eq!(invalid_version.state.code, "invalid_version");
        assert!(invalid_version.state.blocks_generation);

        let missing = document_template_detail_response(
            "Saber Logistics",
            None,
            "missing-template",
            None,
            &scoped_templates,
        )
        .expect("missing template should return plain state");
        assert_eq!(missing.state.code, "not_found");
        assert!(missing.template.is_none());
        assert!(missing.state.message.contains("company scope"));
    }

    #[test]
    fn document_templates_batch08_contract_is_documented_and_checked() {
        let contract = include_str!("../../../docs/document-templates-batch08-core-contract.md")
            .to_ascii_lowercase();
        let routes = include_str!("../../../apiroutes.md").to_ascii_lowercase();
        let package_json = include_str!("../../../package.json").to_ascii_lowercase();
        let backend_source = include_str!("document_templates.rs").to_ascii_lowercase();

        for route in [
            "get /api/document-templates",
            "post /api/document-templates",
            "get /api/document-templates/:template_id",
            "get /api/document-templates/categories",
            "get /api/document-templates/merge-fields",
            "put /api/document-templates/merge-fields",
            "get /api/document-templates/permissions",
            "get /api/document-templates/settings",
            "put /api/document-templates/settings",
            "get /api/document-templates/:template_id/editor",
            "put /api/document-templates/:template_id/editor",
            "post /api/document-templates/:template_id/merge-fields/validate",
            "post /api/document-templates/:template_id/preview",
            "post /api/document-templates/:template_id/generate/pdf",
            "get /api/document-templates/:template_id/versions",
            "post /api/document-templates/:template_id/versions/compare",
            "post /api/document-templates/:template_id/rollback",
            "post /api/document-templates/:template_id/state",
            "post /api/document-templates/:template_id/approval",
            "get /api/document-templates/:template_id/usage",
            "post /api/document-templates/:template_id/usage",
            "get /api/document-templates/:template_id/dependencies",
            "get /api/document-templates/:template_id/required-documents",
            "post /api/documents/generate",
            "get /api/documents?source=generated_template&template_id={template_id}",
        ] {
            assert!(
                contract.contains(route),
                "batch 08 contract missing route {route}"
            );
            assert!(routes.contains(route), "apiroutes missing route {route}");
        }

        for required in [
            "v1 production surface",
            "reload-safe detail route",
            "structured editor",
            "variable registry",
            "data-source contracts",
            "versioning",
            "approval workflow",
            "test render",
            "active",
            "draft",
            "needs_review",
            "approved",
            "rejected",
            "disabled",
            "archived",
            "no placeholder rows",
            "no demo rows",
            "invalid_version",
            "document_template_permission_forbidden",
            "ltl_orders",
            "edi_tenders",
            "source_data_snapshot",
            "generated_document_id",
            "sample_preview",
            "layout warnings",
        ] {
            assert!(
                contract.contains(required),
                "batch 08 contract missing {required}"
            );
        }

        for required in [
            "get_document_template_detail",
            "documenttemplatedetailresponse",
            "document_template_detail_response",
            "document_template_seed_library_records",
            "document_template_data_source_contracts",
            "/api/document-templates/:template_id",
        ] {
            assert!(
                backend_source.contains(required),
                "backend missing batch 08 term {required}"
            );
        }

        assert!(routes.contains("docs/document-templates-batch08-core-contract.md"));
        assert!(routes.contains("scripts/document-templates-batch08-check.ps1"));
        assert!(routes.contains("test:document-templates:batch08"));
        assert!(package_json.contains("test:document-templates:batch08"));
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
    fn document_template_dependency_tracking_blocks_shared_component_changes_and_feeds_inspector() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("invoice".to_string()),
            template_body:
                "{{load.number}} {{customer.name}} {{pricing.total_rate}} {{company.legal_name}}"
                    .to_string(),
            legal_sections: vec![DocumentTemplateLegalSection {
                section_type: "payment_terms".to_string(),
                label: "Payment Terms".to_string(),
                body: "Pay within 30 days.".to_string(),
                version: "v3".to_string(),
                approval_status: Some("approved".to_string()),
                expires_at: None,
            }],
            ..DocumentTemplateEditorDraft::default()
        };
        let branding = DocumentTemplateBrandingRecord {
            logo_url: "/brand/acme.png".to_string(),
            legal_name: "Saber Logistics".to_string(),
            identity_status: "current".to_string(),
            ..DocumentTemplateBrandingRecord::default()
        };
        let assignments = vec![DocumentTemplateAssignmentRecord {
            assignment_id: "assign-acme".to_string(),
            template_id: "tmpl-invoice".to_string(),
            criteria: DocumentTemplateAssignmentCriteria {
                customer_id: Some("customer-acme".to_string()),
                document_type: Some("invoice".to_string()),
                ..DocumentTemplateAssignmentCriteria::default()
            },
            active: true,
        }];
        let mappings = vec![DocumentTemplateRequiredDocumentMapping {
            mapping_id: "map-1".to_string(),
            workflow_id: "wf-billing".to_string(),
            workflow_name: "Billing packet".to_string(),
            template_id: "tmpl-invoice".to_string(),
            load_status: "delivered".to_string(),
            customer_rule: Some("customer:acme".to_string()),
            document_type: "invoice".to_string(),
            required: true,
            active: true,
        }];

        let inspector = document_template_dependency_inspector(
            "tmpl-invoice",
            &draft,
            Some(&branding),
            &assignments,
            &mappings,
        );

        assert_eq!(inspector.template_id, "tmpl-invoice");
        assert!(inspector
            .dependencies
            .iter()
            .any(|dependency| dependency.component_type == "legal_clause"
                && dependency.component_id == "payment_terms:v3"));
        assert!(inspector
            .dependencies
            .iter()
            .any(|dependency| dependency.component_type == "branding_block"
                && dependency.component_id == "company_branding:Saber Logistics"));
        assert!(inspector
            .dependencies
            .iter()
            .any(|dependency| dependency.component_type == "merge_field_set"
                && dependency.component_id == "merge_fields:pricing"));
        assert!(inspector
            .dependencies
            .iter()
            .any(|dependency| dependency.component_type == "customer_rule"
                && dependency.component_id == "customer:acme"));
        assert!(inspector
            .dependencies
            .iter()
            .any(|dependency| dependency.component_type == "assignment_rule"
                && dependency.component_id == "assign-acme"));
        assert!(inspector
            .blocking_component_ids
            .contains(&"payment_terms:v3".to_string()));

        assert_eq!(
            validate_document_template_shared_component_edit(
                "payment_terms:v3",
                &inspector.dependencies
            ),
            Err("document_template_shared_component_has_active_dependencies")
        );

        let check = document_template_archive_dependency_check_with_shared_components(
            "tmpl-invoice",
            &mappings,
            &inspector.dependencies,
        );
        assert!(check.blocked);
        assert!(check
            .blocking_dependencies
            .iter()
            .any(|dependency| dependency.component_type == "legal_clause"));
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
    fn document_template_impact_review_requires_reason_confirmation_and_specific_permission() {
        let review = document_template_impact_review(
            " tmpl-invoice ",
            DocumentTemplateImpactReviewRequest {
                action: " rollback ".to_string(),
                reason: None,
                confirmed: Some(false),
                generated_documents: vec![" doc-1 ".to_string()],
                active_generation_flows: vec![" billing-packet ".to_string()],
                customers: vec![" customer-acme ".to_string()],
                carriers: vec![" carrier-north ".to_string()],
                document_packets: vec![" packet-1 ".to_string()],
                scheduled_jobs: vec![" job-nightly ".to_string()],
            },
        )
        .expect("impact review should produce blockers");

        assert_eq!(review.action, "rollback");
        assert_eq!(review.required_permission, "document_templates.rollback");
        assert_eq!(
            review.audit_operation,
            "document_template_rollback_impact_reviewed"
        );
        assert!(review.confirmation_required);
        assert!(review.reason_required);
        assert!(!review.allowed);
        assert!(review
            .blockers
            .contains(&"document_template_impact_reason_required"));
        assert!(review
            .blockers
            .contains(&"document_template_impact_confirmation_required"));

        let allowed = document_template_impact_review(
            "tmpl-invoice",
            DocumentTemplateImpactReviewRequest {
                action: "archive".to_string(),
                reason: Some("Replaced by customer-specific template".to_string()),
                confirmed: Some(true),
                ..DocumentTemplateImpactReviewRequest::default()
            },
        )
        .expect("confirmed archive review should be allowed");
        assert!(allowed.allowed);
        assert_eq!(allowed.required_permission, "document_templates.archive");
        assert_eq!(allowed.blockers, Vec::<&'static str>::new());
    }

    #[test]
    fn document_template_usage_analytics_summarizes_redacted_operational_signals() {
        let usage = vec![
            DocumentTemplateUsageRecord {
                usage_id: "usage-1".to_string(),
                template_id: "tmpl-invoice".to_string(),
                template_version: "v2".to_string(),
                generated_document_id: "doc-1".to_string(),
                load_id: "load-1".to_string(),
                document_type: "invoice".to_string(),
                actor: "ops@sabertms.com".to_string(),
                generated_at: "2026-06-17T12:00:00Z".to_string(),
            },
            DocumentTemplateUsageRecord {
                usage_id: "usage-2".to_string(),
                template_id: "tmpl-invoice".to_string(),
                template_version: "v2".to_string(),
                generated_document_id: "doc-2".to_string(),
                load_id: "load-2".to_string(),
                document_type: "invoice".to_string(),
                actor: "ops@sabertms.com".to_string(),
                generated_at: "2026-06-17T12:05:00Z".to_string(),
            },
        ];
        let events = vec![
            document_template_observability_event(DocumentTemplateObservabilityEventInput {
                template_id: "tmpl-invoice".to_string(),
                template_version: "v2".to_string(),
                operation: "generate_pdf".to_string(),
                result: "failure".to_string(),
                failure_reason: Some("render_timeout".to_string()),
                render_time_ms: Some(2500),
                approval_delay_minutes: Some(90),
                usage_count: 1,
                output_validation_failed: true,
                actor: "ops@sabertms.com".to_string(),
                route: "/api/document-templates/tmpl-invoice/generate/pdf".to_string(),
                correlation_id: Some("corr-1".to_string()),
            })
            .expect("event should normalize"),
            document_template_observability_event(DocumentTemplateObservabilityEventInput {
                template_id: "tmpl-invoice".to_string(),
                template_version: "v2".to_string(),
                operation: "selection_override".to_string(),
                result: "success".to_string(),
                failure_reason: None,
                render_time_ms: None,
                approval_delay_minutes: Some(30),
                usage_count: 1,
                output_validation_failed: false,
                actor: "ops@sabertms.com".to_string(),
                route: "/api/document-templates/assignments/resolve".to_string(),
                correlation_id: Some("corr-2".to_string()),
            })
            .expect("event should normalize"),
        ];
        let templates = vec![
            DocumentTemplateLibraryRecord {
                id: "tmpl-invoice".to_string(),
                template_name: "Invoice".to_string(),
                category: "invoice".to_string(),
                document_type: "invoice".to_string(),
                status: "active".to_string(),
                version: "v2".to_string(),
                owner: Some("ops@sabertms.com".to_string()),
                backup_owner: None,
                reviewer: None,
                approver: None,
                updated_at: "2026-06-17T12:00:00Z".to_string(),
                usage_count: 12,
                customer: None,
                carrier: None,
                branch: None,
                approval_state: Some("approved".to_string()),
                assignment_health: None,
            },
            DocumentTemplateLibraryRecord {
                id: "tmpl-draft".to_string(),
                template_name: "Draft Invoice".to_string(),
                category: "invoice".to_string(),
                document_type: "invoice".to_string(),
                status: "draft".to_string(),
                version: "v1".to_string(),
                owner: None,
                backup_owner: None,
                reviewer: None,
                approver: None,
                updated_at: "2026-06-17T12:00:00Z".to_string(),
                usage_count: 3,
                customer: None,
                carrier: None,
                branch: None,
                approval_state: None,
                assignment_health: None,
            },
        ];

        let analytics = document_template_usage_analytics(
            "tmpl-invoice",
            Some("last_30_days"),
            &usage,
            &events,
            &templates,
        )
        .expect("analytics should summarize");

        assert_eq!(analytics.period, "last_30_days");
        assert_eq!(analytics.usage_events, 2);
        assert_eq!(analytics.generated_document_count, 2);
        assert_eq!(analytics.failed_generations, 1);
        assert_eq!(analytics.render_errors, 1);
        assert_eq!(analytics.output_validation_failures, 1);
        assert_eq!(analytics.override_frequency, 1);
        assert_eq!(analytics.average_approval_cycle_minutes, Some(60));
        assert_eq!(analytics.stale_template_count, 1);
        assert_eq!(
            analytics.most_used_templates,
            vec![
                "Invoice (tmpl-invoice)".to_string(),
                "Draft Invoice (tmpl-draft)".to_string()
            ]
        );
        assert!(analytics.redacted_for_permissions);
        assert!(!analytics.empty);
    }

    #[test]
    fn document_template_duplicate_review_detects_conflicts_and_requires_decision_reason() {
        let templates = vec![
            DocumentTemplateLibraryRecord {
                id: "tmpl-1".to_string(),
                template_name: "Invoice".to_string(),
                category: "invoice".to_string(),
                document_type: "invoice".to_string(),
                status: "active".to_string(),
                version: "v1".to_string(),
                owner: Some("ops@saber.test".to_string()),
                backup_owner: None,
                reviewer: None,
                approver: None,
                updated_at: "2026-06-17T12:00:00Z".to_string(),
                usage_count: 1,
                customer: Some("acme".to_string()),
                carrier: None,
                branch: Some("chicago".to_string()),
                approval_state: Some("approved".to_string()),
                assignment_health: None,
            },
            DocumentTemplateLibraryRecord {
                id: "tmpl-2".to_string(),
                template_name: "Invoice".to_string(),
                category: "invoice".to_string(),
                document_type: "invoice".to_string(),
                status: "active".to_string(),
                version: "v2".to_string(),
                owner: Some("ops@saber.test".to_string()),
                backup_owner: None,
                reviewer: None,
                approver: None,
                updated_at: "2026-06-17T12:00:00Z".to_string(),
                usage_count: 0,
                customer: Some("acme".to_string()),
                carrier: None,
                branch: Some("chicago".to_string()),
                approval_state: Some("approved".to_string()),
                assignment_health: None,
            },
        ];
        let assignments = vec![
            DocumentTemplateAssignmentRecord {
                assignment_id: "assign-1".to_string(),
                template_id: "tmpl-1".to_string(),
                criteria: DocumentTemplateAssignmentCriteria {
                    customer_id: Some("acme".to_string()),
                    document_type: Some("invoice".to_string()),
                    ..DocumentTemplateAssignmentCriteria::default()
                },
                active: true,
            },
            DocumentTemplateAssignmentRecord {
                assignment_id: "assign-2".to_string(),
                template_id: "tmpl-2".to_string(),
                criteria: DocumentTemplateAssignmentCriteria {
                    customer_id: Some("acme".to_string()),
                    document_type: Some("invoice".to_string()),
                    ..DocumentTemplateAssignmentCriteria::default()
                },
                active: true,
            },
        ];
        let merge_fields = vec![
            DocumentTemplateMergeFieldCatalogRecord {
                group: "Load".to_string(),
                value: "load.number".to_string(),
                label: "Load Number".to_string(),
                data_type: "string".to_string(),
                source: "loads".to_string(),
                sensitivity: "standard".to_string(),
                external_visibility: true,
                example_value: "LD-1".to_string(),
                version: 1,
                active: true,
                retired_at: None,
            },
            DocumentTemplateMergeFieldCatalogRecord {
                group: "Load".to_string(),
                value: "load.number".to_string(),
                label: "Load Number Copy".to_string(),
                data_type: "string".to_string(),
                source: "loads".to_string(),
                sensitivity: "standard".to_string(),
                external_visibility: true,
                example_value: "LD-2".to_string(),
                version: 2,
                active: true,
                retired_at: None,
            },
        ];

        let review = document_template_duplicate_review(DocumentTemplateDuplicateReviewRequest {
            templates: templates.clone(),
            assignments: assignments.clone(),
            merge_fields: merge_fields.clone(),
            decision: None,
        })
        .expect("review should detect duplicates");

        assert!(review.release_blocked);
        assert!(review
            .issues
            .iter()
            .any(|issue| issue.issue_type == "duplicate_name"));
        assert!(review
            .issues
            .iter()
            .any(|issue| issue.issue_type == "same_document_type_scope_conflict"));
        assert!(review
            .issues
            .iter()
            .any(|issue| issue.issue_type == "duplicate_variable"));
        assert!(review
            .issues
            .iter()
            .any(|issue| issue.issue_type == "conflicting_selection_rule"));
        assert_eq!(
            review.allowed_decisions,
            vec!["merge", "rename", "disable", "keep_separate"]
        );
        assert_eq!(
            review.audit_operation,
            "document_template_duplicate_reviewed"
        );

        for action in ["merge", "rename", "disable", "keep_separate"] {
            let reviewed =
                document_template_duplicate_review(DocumentTemplateDuplicateReviewRequest {
                    templates: templates.clone(),
                    assignments: assignments.clone(),
                    merge_fields: merge_fields.clone(),
                    decision: Some(DocumentTemplateDuplicateDecisionRequest {
                        action: action.to_string(),
                        reason: Some(format!("Reviewed {action} duplicate handling")),
                    }),
                })
                .expect("supported duplicate decision should be recorded");
            assert_eq!(reviewed.decision_recorded, Some(action));
            assert!(!reviewed.release_blocked);
        }

        assert_eq!(
            document_template_duplicate_review(DocumentTemplateDuplicateReviewRequest {
                templates,
                assignments,
                merge_fields,
                decision: Some(DocumentTemplateDuplicateDecisionRequest {
                    action: "merge".to_string(),
                    reason: None,
                }),
            })
            .unwrap_err(),
            "document_template_duplicate_decision_reason_required"
        );
    }

    #[test]
    fn document_template_legal_brand_compliance_blocks_publish_when_required_evidence_is_missing() {
        let mut draft = DocumentTemplateEditorDraft {
            template_type: Some("customer_quote".to_string()),
            template_body: "Quote body".to_string(),
            header: "Header".to_string(),
            footer: "Footer".to_string(),
            logo_url: Some("placeholder-logo.png".to_string()),
            signature_blocks: Vec::new(),
            legal_sections: Vec::new(),
            terms: String::new(),
            ..DocumentTemplateEditorDraft::default()
        };
        let blocked = document_template_legal_brand_compliance(
            "tmpl-quote",
            DocumentTemplateLegalBrandComplianceRequest {
                template_type: "customer_quote".to_string(),
                draft: draft.clone(),
                branding: Some(DocumentTemplateBrandingRecord {
                    legal_name: "Saber Logistics".to_string(),
                    identity_status: "stale".to_string(),
                    ..DocumentTemplateBrandingRecord::default()
                }),
                customer_legal_language: None,
            },
        )
        .expect("legal brand check should respond");

        assert!(blocked.publish_blocked);
        for required in [
            "document_template_approved_logo_required",
            "document_template_brand_identity_current_required",
            "document_template_legal_terms_required",
            "document_template_required_footer_block_missing",
            "document_template_approved_disclaimer_required",
            "document_template_signature_clause_required",
            "document_template_customer_legal_language_required",
        ] {
            assert!(
                blocked.issues.iter().any(|issue| issue.code == required),
                "missing legal/brand blocker {required}"
            );
        }

        draft.logo_url = Some("/assets/saber-logo.png".to_string());
        draft.footer = "Saber Logistics footer".to_string();
        draft.terms = "Approved terms".to_string();
        draft.signature_blocks = vec![DocumentTemplateSignatureBlock {
            role: "customer".to_string(),
            label: "Customer Signature".to_string(),
            required: true,
        }];
        draft.legal_sections = vec![DocumentTemplateLegalSection {
            section_type: "disclaimer".to_string(),
            label: "Approved Disclaimer".to_string(),
            body: "Approved disclaimer".to_string(),
            version: "v1".to_string(),
            approval_status: Some("approved".to_string()),
            expires_at: None,
        }];
        let valid = document_template_legal_brand_compliance(
            "tmpl-quote",
            DocumentTemplateLegalBrandComplianceRequest {
                template_type: "customer_quote".to_string(),
                draft,
                branding: Some(DocumentTemplateBrandingRecord {
                    legal_name: "Saber Logistics".to_string(),
                    identity_status: "current".to_string(),
                    ..DocumentTemplateBrandingRecord::default()
                }),
                customer_legal_language: Some("Customer approved language".to_string()),
            },
        )
        .expect("complete legal brand check should pass");
        assert!(valid.valid);
        assert!(!valid.publish_blocked);
    }

    #[test]
    fn document_template_localization_preview_formats_and_blocks_ambiguous_values() {
        let preview = document_template_localization_preview(
            "tmpl-bol",
            DocumentTemplateLocalizationPreviewRequest {
                locale: Some("fr-FR".to_string()),
                timezone: None,
                currency: Some("EUR".to_string()),
                unit_system: Some("metric".to_string()),
                appointment_start_utc: Some("2026-06-17T15:00:00Z".to_string()),
                appointment_end_utc: Some("2026-06-17T16:00:00Z".to_string()),
                amount_cents: Some(12345),
                distance_miles: Some(100.0),
                address: Some("100 Main St  Chicago, IL".to_string()),
                phone: Some("3125550101".to_string()),
            },
        )
        .expect("localization preview should render");

        assert_eq!(preview.locale, "en-US");
        assert_eq!(preview.currency, "USD");
        assert_eq!(preview.formatted_currency.as_deref(), Some("$123.45 USD"));
        assert_eq!(preview.formatted_distance.as_deref(), Some("160.9 km"));
        assert_eq!(preview.formatted_phone.as_deref(), Some("(312) 555-0101"));
        assert!(preview
            .blockers
            .contains(&"document_template_locale_fallback_applied"));
        assert!(preview
            .blockers
            .contains(&"document_template_appointment_timezone_required"));
        assert!(preview
            .blockers
            .contains(&"invalid_document_template_currency"));
    }

    #[test]
    fn document_template_release_contracts_cover_failure_visual_accessibility_smoke_and_gate() {
        let failure = document_template_route_failure_matrix();
        for state in [
            "empty",
            "loading",
            "degraded",
            "unauthorized",
            "forbidden",
            "validation failure",
            "conflict",
            "render failure",
            "server failure",
            "unavailable",
            "stale-source",
        ] {
            assert!(failure.covered_states.contains(&state));
        }
        for key in [
            "list",
            "detail",
            "create",
            "edit",
            "validate",
            "preview",
            "test_render",
            "approve",
            "publish",
            "disable",
            "archive",
            "rollback",
            "import",
            "export",
            "usage_analytics",
            "selection",
        ] {
            assert!(
                failure.routes.iter().any(|route| route.key == key),
                "missing failure-matrix key {key}"
            );
        }
        assert!(failure.no_blank_screen);

        let visual = document_template_visual_contract();
        assert!(visual.no_raw_api_labels);
        assert!(visual.forbidden_ui_states.contains(&"overlapping labels"));
        assert!(visual.required_viewports.contains(&"tablet"));

        let accessibility = document_template_accessibility_contract();
        assert!(accessibility.no_inaccessible_actions);
        assert!(accessibility.required_checks.contains(&"accessible names"));
        assert!(accessibility
            .required_checks
            .contains(&"contrast compliance"));

        let smoke = document_template_post_deploy_smoke_contract();
        assert!(smoke.routes.contains(&"/document-templates"));
        assert!(smoke.required_evidence.contains(&"image tag"));
        assert!(smoke.blocker_checks.contains(&"route coverage mismatch"));

        let blocked = document_template_production_gate(DocumentTemplateProductionGateRequest {
            evidence: vec!["route documentation".to_string()],
        });
        assert!(blocked.release_blocked);
        assert!(blocked.missing_evidence.contains(&"owner approval"));

        let passed = document_template_production_gate(DocumentTemplateProductionGateRequest {
            evidence: document_template_production_gate_required_evidence()
                .into_iter()
                .map(str::to_string)
                .collect(),
        });
        assert!(!passed.release_blocked);
        assert!(passed.missing_evidence.is_empty());
    }

    fn batch11_clause(
        clause_id: &str,
        approval_state: &str,
    ) -> DocumentTemplateClauseLibraryRecord {
        DocumentTemplateClauseLibraryRecord {
            clause_id: clause_id.to_string(),
            clause_type: "payment_terms".to_string(),
            label: "Payment Terms".to_string(),
            body: "Approved payment terms".to_string(),
            owner: "legal@saber.test".to_string(),
            approval_state: approval_state.to_string(),
            version: "v1".to_string(),
            scope: "company".to_string(),
            restricted: false,
            compatible_template_types: vec!["invoice_packet".to_string()],
            expires_at: Some("2026-12-31".to_string()),
            audit_history: Vec::new(),
        }
    }

    #[test]
    fn document_template_batch11_clause_library_versions_approves_and_blocks_insertion_risks() {
        let approved_clause = batch11_clause("clause-payment", "approved");
        let library = document_template_clause_library_review(
            vec![approved_clause.clone()],
            Some("2026-06-17"),
        )
        .expect("clause library should review");
        assert!(library.issues.is_empty());
        assert!(library.allowed_actions.contains(&"insert"));

        let created = document_template_save_clause(DocumentTemplateClauseMutationRequest {
            clause: approved_clause.clone(),
            reason: None,
            now: Some("2026-06-17".to_string()),
        })
        .expect("new clause should be created");
        assert_eq!(created.operation, "document_template_clause_created");

        let mut versioned_clause = approved_clause.clone();
        versioned_clause.version = "v2".to_string();
        versioned_clause
            .audit_history
            .push("document_template_clause_created".to_string());
        let versioned = document_template_save_clause(DocumentTemplateClauseMutationRequest {
            clause: versioned_clause,
            reason: Some("Updated customer payment language".to_string()),
            now: Some("2026-06-17".to_string()),
        })
        .expect("versioned clause should require and accept reason");
        assert!(versioned.versioned);

        let mut pending = approved_clause.clone();
        pending.approval_state = "pending".to_string();
        let approved = document_template_approve_clause(DocumentTemplateClauseApprovalRequest {
            clause: pending,
            action: "approve".to_string(),
            reason: Some("Legal reviewed".to_string()),
            now: Some("2026-06-17".to_string()),
        })
        .expect("clause approval should pass");
        assert_eq!(approved.clause.approval_state, "approved");

        let inserted = document_template_insert_clause(
            "tmpl-invoice",
            DocumentTemplateClauseInsertionRequest {
                clause: approved_clause.clone(),
                template_type: "invoice_packet".to_string(),
                draft: DocumentTemplateEditorDraft::default(),
                reason: None,
                now: Some("2026-06-17".to_string()),
            },
        )
        .expect("approved compatible clause should insert");
        assert!(inserted.inserted);
        assert_eq!(inserted.draft.legal_sections.len(), 1);

        let mut blocked_clause = approved_clause.clone();
        blocked_clause.approval_state = "draft".to_string();
        blocked_clause.expires_at = Some("2026-01-01".to_string());
        blocked_clause.compatible_template_types = vec!["carrier_packet".to_string()];
        blocked_clause.restricted = true;
        let blocked = document_template_insert_clause(
            "tmpl-invoice",
            DocumentTemplateClauseInsertionRequest {
                clause: blocked_clause,
                template_type: "invoice_packet".to_string(),
                draft: DocumentTemplateEditorDraft::default(),
                reason: None,
                now: Some("2026-06-17".to_string()),
            },
        )
        .expect("blocked insertion should return issues");
        assert!(!blocked.inserted);
        for code in [
            "document_template_clause_unapproved",
            "document_template_clause_expired",
            "document_template_clause_incompatible",
            "document_template_restricted_clause_reason_required",
        ] {
            assert!(
                blocked.issues.iter().any(|issue| issue.code == code),
                "missing blocked clause issue {code}"
            );
        }
    }

    #[test]
    fn document_template_batch11_conditions_and_signatures_block_unsafe_publish_paths() {
        let draft = DocumentTemplateEditorDraft {
            template_type: Some("rate_confirmation".to_string()),
            template_body: "[[if detention]]Detention applies[[endif]] {{load.number}}".to_string(),
            signature_blocks: vec![DocumentTemplateSignatureBlock {
                role: "carrier".to_string(),
                label: "Carrier Signature".to_string(),
                required: true,
            }],
            ..DocumentTemplateEditorDraft::default()
        };
        let valid = document_template_condition_governance(
            "tmpl-rate",
            DocumentTemplateConditionGovernanceRequest {
                template_type: "rate_confirmation".to_string(),
                draft: draft.clone(),
                sample_data_keys: vec!["detention".to_string()],
                selected_record_ids: vec!["load-1".to_string()],
                fallback_behavior: Some("fail_closed".to_string()),
            },
        );
        assert!(valid.valid);
        assert_eq!(valid.tested_conditions, vec!["detention".to_string()]);
        assert!(valid.render_output.contains("1 condition"));

        let blocked = document_template_condition_governance(
            "tmpl-rate",
            DocumentTemplateConditionGovernanceRequest {
                template_type: "rate_confirmation".to_string(),
                draft: draft.clone(),
                sample_data_keys: Vec::new(),
                selected_record_ids: Vec::new(),
                fallback_behavior: Some("silent".to_string()),
            },
        );
        assert!(blocked.publish_blocked);
        for code in [
            "document_template_condition_sample_data_required",
            "document_template_condition_selected_record_required",
            "invalid_document_template_condition_fallback",
        ] {
            assert!(
                blocked.issues.iter().any(|issue| issue.code == code),
                "missing conditional issue {code}"
            );
        }

        let signature = document_template_signature_governance(
            "tmpl-rate",
            DocumentTemplateSignatureGovernanceRequest {
                template_type: "rate_confirmation".to_string(),
                draft: draft.clone(),
                required_document_mappings: Vec::new(),
                signature_date_rule: Some("signed_at".to_string()),
                signer_labels: vec!["Carrier Signature".to_string()],
            },
        )
        .expect("signature governance should pass");
        assert!(!signature.publish_blocked);
        assert_eq!(signature.required_roles, vec!["carrier"]);
        assert_eq!(
            signature.readiness.routing_order,
            vec!["carrier".to_string()]
        );

        let invalid_date = document_template_signature_governance(
            "tmpl-rate",
            DocumentTemplateSignatureGovernanceRequest {
                signature_date_rule: Some("manual".to_string()),
                ..DocumentTemplateSignatureGovernanceRequest {
                    template_type: "rate_confirmation".to_string(),
                    draft: draft.clone(),
                    required_document_mappings: Vec::new(),
                    signer_labels: Vec::new(),
                    signature_date_rule: None,
                }
            },
        )
        .expect("invalid date rule should return issue");
        assert!(invalid_date.publish_blocked);
        assert!(invalid_date
            .issues
            .iter()
            .any(|issue| issue.code == "invalid_document_template_signature_date_rule"));

        let missing_carrier = DocumentTemplateEditorDraft {
            template_type: Some("rate_confirmation".to_string()),
            template_body: "{{load.number}}".to_string(),
            signature_blocks: vec![DocumentTemplateSignatureBlock {
                role: "internal".to_string(),
                label: "Internal Signature".to_string(),
                required: true,
            }],
            ..DocumentTemplateEditorDraft::default()
        };
        assert_eq!(
            document_template_signature_governance(
                "tmpl-rate",
                DocumentTemplateSignatureGovernanceRequest {
                    template_type: "rate_confirmation".to_string(),
                    draft: missing_carrier,
                    required_document_mappings: Vec::new(),
                    signature_date_rule: Some("signed_at".to_string()),
                    signer_labels: Vec::new(),
                }
            )
            .unwrap_err(),
            "document_template_signature_block_required"
        );
    }

    #[test]
    fn document_template_batch11_compare_dependency_deprecation_and_migration_are_gated() {
        let from = DocumentTemplatePreviewCompareVersionInput {
            template_id: "tmpl-invoice".to_string(),
            version: "v1".to_string(),
            previous_version: None,
            change_summary: "Original".to_string(),
            draft: DocumentTemplateEditorDraft {
                template_body: "Invoice {{load.number}}".to_string(),
                terms: "Old terms".to_string(),
                ..DocumentTemplateEditorDraft::default()
            },
        };
        let to = DocumentTemplatePreviewCompareVersionInput {
            template_id: "tmpl-invoice".to_string(),
            version: "v2".to_string(),
            previous_version: Some("v1".to_string()),
            change_summary: "Updated".to_string(),
            draft: DocumentTemplateEditorDraft {
                template_body: "Invoice {{load.number}}\n{{pricing.margin}}".to_string(),
                terms: "New terms".to_string(),
                legal_sections: vec![DocumentTemplateLegalSection {
                    section_type: "payment_terms".to_string(),
                    label: "Payment".to_string(),
                    body: "Updated legal payment terms".to_string(),
                    version: "v2".to_string(),
                    approval_status: Some("approved".to_string()),
                    expires_at: None,
                }],
                signature_blocks: vec![DocumentTemplateSignatureBlock {
                    role: "customer".to_string(),
                    label: "Customer Signature".to_string(),
                    required: true,
                }],
                ..DocumentTemplateEditorDraft::default()
            },
        };
        let compare = document_template_preview_compare(
            "tmpl-invoice",
            DocumentTemplatePreviewCompareRequest {
                from_version: from,
                to_version: to,
                from_branding: None,
                to_branding: None,
                from_assignments: Vec::new(),
                to_assignments: Vec::new(),
            },
        );
        assert!(compare.approval_blocked);
        assert!(compare.redaction_changed);
        assert!(compare.page_count_changed);
        assert!(compare.signatures_changed);
        assert!(compare.terms_changed);
        assert!(compare.generated_document_risk.contains(&"changed_clauses"));

        let dependency = document_template_dependency_map(
            "tmpl-invoice",
            DocumentTemplateDependencyMapRequest {
                dependencies: vec![
                    DocumentTemplateDependencyRecord {
                        dependency_id: "dep-packet".to_string(),
                        template_id: "tmpl-invoice".to_string(),
                        component_type: "packet".to_string(),
                        component_id: "invoice-packet".to_string(),
                        label: "Invoice Packet".to_string(),
                        source: "packets".to_string(),
                        active: true,
                        blocking: true,
                    },
                    DocumentTemplateDependencyRecord {
                        dependency_id: "dep-customer".to_string(),
                        template_id: "tmpl-invoice".to_string(),
                        component_type: "customer_rule".to_string(),
                        component_id: "customer:acme".to_string(),
                        label: "ACME".to_string(),
                        source: "assignments".to_string(),
                        active: true,
                        blocking: true,
                    },
                    DocumentTemplateDependencyRecord {
                        dependency_id: "dep-selection".to_string(),
                        template_id: "tmpl-invoice".to_string(),
                        component_type: "selection_rule".to_string(),
                        component_id: "assign-acme".to_string(),
                        label: "ACME selection".to_string(),
                        source: "assignments".to_string(),
                        active: true,
                        blocking: true,
                    },
                ],
                generated_documents: vec!["doc-1".to_string()],
                scheduled_jobs: vec!["job-1".to_string()],
                permission_redacted: true,
            },
        );
        assert!(dependency.rollback_review_required);
        assert_eq!(dependency.packets, vec!["invoice-packet".to_string()]);
        assert_eq!(dependency.customers, vec!["customer:acme".to_string()]);
        assert_eq!(dependency.selection_rules, vec!["assign-acme".to_string()]);
        assert!(dependency.permission_redacted);

        let deprecation = document_template_deprecation_workflow(
            "tmpl-invoice",
            DocumentTemplateDeprecationWorkflowRequest {
                replacement_template_id: Some("tmpl-invoice-v2".to_string()),
                effective_date: "2026-07-01".to_string(),
                reason: "Replace stale invoice packet".to_string(),
                owner: "owner@saber.test".to_string(),
                affected_workflows: vec!["wf-billing".to_string()],
                generated_documents: vec!["doc-1".to_string()],
                migration_state: Some("pending".to_string()),
                ..DocumentTemplateDeprecationWorkflowRequest::default()
            },
        )
        .expect("deprecation workflow should pass with replacement");
        assert!(deprecation.deprecation.is_some());
        assert!(deprecation.generated_documents_preserved);
        assert_eq!(
            deprecation.affected_workflows,
            vec!["wf-billing".to_string()]
        );

        let migration = document_template_migration(DocumentTemplateMigrationRequest {
            from_template_id: "tmpl-invoice".to_string(),
            to_template_id: "tmpl-invoice-v2".to_string(),
            workflows: vec!["wf-billing".to_string()],
            selection_rules: vec!["assign-acme".to_string()],
            customer_scopes: vec!["customer:acme".to_string()],
            carrier_scopes: vec!["carrier:best".to_string()],
            packet_rules: vec!["invoice-packet".to_string()],
            preview_confirmed: Some(true),
            rollback_plan: Some("Rollback to tmpl-invoice".to_string()),
            approved_by: Some("approver@saber.test".to_string()),
            audit_history: vec!["previewed".to_string()],
            simulate_partial_failure: false,
        });
        assert!(migration.migration_allowed);
        assert!(migration.generated_document_lineage_preserved);
        assert_eq!(
            migration.moved_selection_rules,
            vec!["assign-acme".to_string()]
        );

        let blocked_migration = document_template_migration(DocumentTemplateMigrationRequest {
            from_template_id: "tmpl-invoice".to_string(),
            to_template_id: "tmpl-invoice".to_string(),
            simulate_partial_failure: true,
            ..DocumentTemplateMigrationRequest::default()
        });
        assert!(!blocked_migration.migration_allowed);
        assert!(blocked_migration
            .blockers
            .contains(&"document_template_migration_partial_failure"));
        assert!(blocked_migration
            .blockers
            .contains(&"document_template_migration_target_invalid"));
    }

    #[test]
    fn document_template_batch11_performance_quality_and_type_gates_block_missing_evidence() {
        let guard = document_template_render_performance_guard(
            "tmpl-heavy",
            DocumentTemplateRenderPerformanceGuardRequest {
                draft: DocumentTemplateEditorDraft {
                    template_body: format!(
                        "{} [[repeat stops]]{{{{stop.city}}}} [[repeat accessorials]]{{{{accessorial.amount}}}}[[endrepeat]] [[endrepeat]]",
                        "{{load.number}} ".repeat(40)
                    ),
                    ..DocumentTemplateEditorDraft::default()
                },
                rendered_parts: vec!["x".repeat(900)],
                limits: Some(DocumentTemplatePerformanceLimits {
                    max_complexity_score: 100,
                    max_repeat_depth: 1,
                    max_output_file_size_bytes: 512,
                    max_generation_time_ms: 100,
                }),
            },
        );
        assert!(guard.assessment.generation_blocked);
        assert!(guard.no_blank_screen);
        assert_eq!(guard.safe_failure_state, "degraded_no_blank_screen");

        let quality = document_template_data_quality_dashboard();
        for code in [
            "missing_approvals",
            "invalid_variables",
            "stale_legal_terms",
            "duplicate_active_templates",
            "render_failures",
            "broken_selection_rules",
            "deprecated_template_use",
            "missing_lineage",
        ] {
            assert!(
                quality.issues.iter().any(|issue| issue.code == code),
                "missing data quality issue {code}"
            );
        }
        assert!(quality.false_positive_suppression_allowed);

        let suppressed = document_template_data_quality_bulk_review(
            DocumentTemplateDataQualityBulkReviewRequest {
                issue_codes: vec!["missing_approvals".to_string()],
                action: "suppress_false_positive".to_string(),
                reason: None,
            },
        );
        assert!(!suppressed.allowed);
        assert_eq!(
            suppressed.blocker,
            Some("document_template_data_quality_suppression_reason_required")
        );

        let gates = document_template_type_gate_records();
        assert_eq!(gates.len(), 10);
        assert!(gates.iter().any(|gate| gate.template_type == "ltl_packet"));
        let evidence = gates
            .iter()
            .find(|gate| gate.template_type == "bol")
            .expect("bol gate")
            .required_evidence
            .iter()
            .map(|value| (*value).to_string())
            .collect::<Vec<_>>();
        let passed = document_template_type_gate_validate(
            "bol",
            DocumentTemplateTypeGateValidationRequest {
                evidence,
                route_documentation: vec!["/api/document-templates/type-gates".to_string()],
                permission_checked: Some(true),
                stale_evidence: Some(false),
            },
        )
        .expect("complete type gate should pass");
        assert!(!passed.release_blocked);

        let blocked = document_template_type_gate_validate(
            "invoice_packet",
            DocumentTemplateTypeGateValidationRequest {
                evidence: vec!["render evidence".to_string()],
                route_documentation: Vec::new(),
                permission_checked: Some(false),
                stale_evidence: Some(true),
            },
        )
        .expect("missing gate evidence should respond");
        assert!(blocked.release_blocked);
        assert!(blocked.missing_evidence.contains(&"route documentation"));
        assert_eq!(
            blocked.blocker_reason,
            Some("document_template_type_gate_evidence_missing")
        );
    }

    #[test]
    fn document_template_permissions_separate_expected_actions() {
        assert_eq!(
            document_template_permission_catalog()
                .iter()
                .map(|permission| permission.action)
                .collect::<Vec<_>>(),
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
        assert_eq!(
            document_template_permission_for_action("approve"),
            Ok("document_templates.approve")
        );
        assert_eq!(
            document_template_permission_for_action("generate"),
            Ok("document_templates.generate")
        );
        assert_eq!(
            document_template_permission_for_action("import"),
            Ok("document_templates.import")
        );
        assert_eq!(
            document_template_permission_for_action("export"),
            Ok("document_templates.export")
        );
        assert_eq!(
            document_template_permission_for_action("rollback"),
            Ok("document_templates.rollback")
        );
        assert_eq!(
            document_template_permission_for_action("analytics"),
            Ok("document_templates.analytics")
        );
        assert_eq!(
            document_template_permission_for_action("admin"),
            Ok("document_templates.admin")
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
    fn document_template_api_contract_matrix_covers_routes_errors_permissions_audit_and_docs() {
        let contracts = document_template_api_contract_matrix();
        let route_keys = contracts
            .iter()
            .map(|contract| (contract.method, contract.path))
            .collect::<Vec<_>>();

        for required in [
            ("POST", "/api/document-templates"),
            ("PUT", "/api/document-templates/:template_id/editor"),
            ("POST", "/api/document-templates/:template_id/preview"),
            ("POST", "/api/document-templates/:template_id/generate/pdf"),
            ("POST", "/api/document-templates/:template_id/state"),
            ("POST", "/api/document-templates/:template_id/clone"),
            ("POST", "/api/document-templates/:template_id/rollback"),
            ("POST", "/api/document-templates/:template_id/impact-review"),
            ("POST", "/api/document-templates/import"),
            ("POST", "/api/document-templates/:template_id/export"),
            ("GET", "/api/document-templates/:template_id/analytics"),
            ("GET", "/api/document-templates/clauses"),
            ("POST", "/api/document-templates/clauses"),
            (
                "POST",
                "/api/document-templates/clauses/:clause_id/approval",
            ),
            (
                "POST",
                "/api/document-templates/:template_id/clauses/insert",
            ),
            (
                "POST",
                "/api/document-templates/:template_id/conditions/validate",
            ),
            (
                "POST",
                "/api/document-templates/:template_id/signatures/validate",
            ),
            (
                "POST",
                "/api/document-templates/:template_id/preview/compare",
            ),
            ("GET", "/api/document-templates/:template_id/dependency-map"),
            ("POST", "/api/document-templates/:template_id/deprecation"),
            ("POST", "/api/document-templates/:template_id/migration"),
            (
                "POST",
                "/api/document-templates/:template_id/render-performance/validate",
            ),
            ("GET", "/api/document-templates/data-quality"),
            ("POST", "/api/document-templates/data-quality/bulk-review"),
            ("GET", "/api/document-templates/type-gates"),
            (
                "POST",
                "/api/document-templates/type-gates/:template_type/validate",
            ),
            ("POST", "/api/document-templates/duplicate-candidates"),
            (
                "POST",
                "/api/document-templates/:template_id/legal-brand/validate",
            ),
            (
                "POST",
                "/api/document-templates/:template_id/localization/preview",
            ),
            ("GET", "/api/document-templates/failure-matrix"),
            ("GET", "/api/document-templates/visual-contract"),
            ("GET", "/api/document-templates/accessibility"),
            ("GET", "/api/document-templates/post-deploy-smoke"),
            ("POST", "/api/document-templates/production-gate"),
            ("PUT", "/api/document-templates/assignments"),
            ("PUT", "/api/document-templates/merge-fields"),
        ] {
            assert!(
                route_keys.contains(&required),
                "missing route contract {required:?}"
            );
        }

        let publish = contracts
            .iter()
            .find(|contract| contract.action == "publish")
            .expect("publish contract");
        assert_eq!(publish.permission, "document_templates.publish");
        assert_eq!(publish.audit_operation, Some("document_template_published"));
        assert!(publish
            .stable_errors
            .contains(&"document_template_permission_forbidden"));
        assert!(publish
            .stable_errors
            .contains(&"document_template_approval_required"));

        let generate = contracts
            .iter()
            .find(|contract| contract.action == "generate")
            .expect("generate contract");
        assert_eq!(generate.permission, "document_templates.generate");
        assert!(generate
            .stable_errors
            .contains(&"document_template_pdf_output_validation_failed"));
        assert_eq!(
            document_template_audit_operation("generate"),
            Ok((
                "POST /api/document-templates/:template_id/generate/pdf",
                "document_template_generated"
            ))
        );

        let import = contracts
            .iter()
            .find(|contract| contract.action == "import")
            .expect("import contract");
        assert_eq!(import.permission, "document_templates.import");

        let export = contracts
            .iter()
            .find(|contract| contract.action == "export")
            .expect("export contract");
        assert_eq!(export.permission, "document_templates.export");

        let rollback = contracts
            .iter()
            .find(|contract| contract.path == "/api/document-templates/:template_id/rollback")
            .expect("rollback contract");
        assert_eq!(rollback.permission, "document_templates.rollback");

        let analytics = contracts
            .iter()
            .find(|contract| contract.action == "analytics")
            .expect("analytics contract");
        assert_eq!(analytics.permission, "document_templates.analytics");

        let docs = include_str!("../../../apiroutes.md");
        for contract in &contracts {
            assert!(
                docs.contains(contract.path),
                "apiroutes.md missing {} {}",
                contract.method,
                contract.path
            );
            assert!(
                document_template_permission_for_action(contract.action).is_ok(),
                "missing permission action {}",
                contract.action
            );
            assert!(
                contract.stable_errors.contains(&"authentication_required"),
                "missing auth stable error for {}",
                contract.action
            );
            assert!(
                contract
                    .stable_errors
                    .contains(&"document_template_permission_forbidden"),
                "missing permission stable error for {}",
                contract.action
            );
        }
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
                "merge_field_create",
                "PUT /api/document-templates/merge-fields",
                "document_template_merge_field_created",
            ),
            (
                "merge_field_update",
                "PUT /api/document-templates/merge-fields",
                "document_template_merge_field_updated",
            ),
            (
                "merge_field_retire",
                "PUT /api/document-templates/merge-fields",
                "document_template_merge_field_retired",
            ),
            (
                "merge_field_restore",
                "PUT /api/document-templates/merge-fields",
                "document_template_merge_field_restored",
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
