use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map, use_query_map};
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

const CUSTOMER_LIST_ROUTE: &str = "/api/customers?limit=25";
const CUSTOMER_CSRF_HEADER: (&str, &str) = ("x-sabertms-csrf", "customers.v1");
const CUSTOMER_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const CUSTOMER_CREATE_PERMISSION: &str = "customers.create";
const CUSTOMER_EXPORT_PERMISSION: &str = "customers.export";
const CUSTOMER_BILLING_PERMISSION: &str = "customers.billing";
const CUSTOMER_CREDIT_PERMISSION: &str = "customers.credit.read";
const CUSTOMER_ADMIN_PERMISSION: &str = "customers.admin";
const CUSTOMER_SEARCH_ADMIN_PERMISSION: &str = "search.admin";
const CUSTOMER_VALIDATION_ERROR_CODES: &[&str] = &[
    "missing_customer_name",
    "invalid_customer_status",
    "duplicate_customer_name",
    "invalid_customer_contact",
    "invalid_customer_address",
    "invalid_customer_billing_rule",
    "invalid_customer_service_rule",
    "invalid_customer_document_requirement",
    "invalid_customer_tender_rule",
    "invalid_customer_contract",
    "invalid_customer_portal_user_email",
    "duplicate_customer_portal_user_email",
    "invalid_customer_portal_user_status",
    "too_many_customer_portal_users",
    "missing_customer_portal_impersonation_reason",
    "missing_customer_portal_impersonation_target_user",
    "customer_portal_impersonation_permission_denied",
    "customer_portal_impersonation_mutation_not_allowed",
    "customer_portal_impersonation_query_failed",
    "customer_portal_impersonation_start_failed",
    "customer_portal_impersonation_end_failed",
    "customer_portal_impersonation_audit_failed",
    "missing_customer_api_subscription_endpoint",
    "invalid_customer_api_subscription_event_type",
    "invalid_customer_api_subscription_status",
    "duplicate_customer_api_subscription_endpoint",
    "customer_api_subscription_secret_forbidden",
    "customer_api_subscription_secret_redacted",
    "too_many_customer_api_subscriptions",
    "customer_api_subscriptions_query_failed",
    "customer_api_subscriptions_update_failed",
    "customer_api_subscriptions_audit_failed",
    "customer_webhook_deliveries_query_failed",
    "customer_webhook_delivery_retry_failed",
    "customer_webhook_delivery_suppression_failed",
    "customer_webhook_delivery_audit_failed",
    "missing_customer_webhook_delivery_reason",
    "customer_webhook_delivery_payload_redacted",
    "customer_reference_validation_patterns_query_failed",
    "customer_reference_validation_patterns_update_failed",
    "customer_reference_validation_patterns_audit_failed",
    "missing_customer_reference_name",
    "invalid_customer_reference_regex_pattern",
    "invalid_customer_reference_length_rule",
    "duplicate_customer_reference_name",
    "invalid_customer_reference_effective_date_range",
    "too_many_customer_reference_validation_patterns",
    "customer_reference_validation_failed",
    "customer_facility_appointment_scheduling_query_failed",
    "customer_facility_appointment_scheduling_update_failed",
    "customer_facility_appointment_scheduling_audit_failed",
    "missing_customer_facility_scheduling_provider",
    "invalid_customer_facility_scheduling_credentials_reference",
    "invalid_customer_facility_scheduling_rules",
    "customer_facility_scheduling_credentials_redacted",
    "customer_holiday_calendar_import_preview_failed",
    "customer_holiday_calendar_import_failed",
    "customer_holiday_calendar_import_audit_failed",
    "missing_customer_holiday_calendar_import_timezone",
    "invalid_customer_holiday_calendar_import_timezone",
    "invalid_customer_holiday_calendar_import_date",
    "duplicate_customer_holiday_calendar_import_date",
    "customer_holiday_calendar_timezone_conflict",
    "customer_holiday_calendar_inactive",
    "customer_holiday_calendar_location_not_found",
    "too_many_customer_holiday_calendar_import_rows",
    "customer_data_retention_policy_query_failed",
    "customer_data_retention_policy_update_failed",
    "customer_data_retention_policy_audit_failed",
    "invalid_customer_data_retention_period",
    "missing_customer_data_retention_category",
    "invalid_customer_data_retention_category",
    "duplicate_customer_data_retention_category",
    "customer_data_retention_legal_hold_override_required",
    "too_many_customer_data_retention_rules",
    "customer_purge_admin_required",
    "customer_purge_reason_required",
    "customer_purge_confirmation_required",
    "customer_purge_retention_not_eligible",
    "customer_purge_legal_hold_active",
    "customer_purge_active_references",
    "customer_purge_preview_failed",
    "customer_purge_execute_failed",
    "customer_purge_audit_failed",
    "missing_customer_communication_contact",
    "duplicate_customer_communication_contact",
    "invalid_customer_communication_channel",
    "invalid_customer_quiet_hours",
    "invalid_customer_communication_rule",
    "too_many_customer_communication_preferences",
    "missing_customer_communication_template_name",
    "missing_customer_communication_template_body",
    "invalid_customer_communication_template_type",
    "customer_communication_template_approval_required",
    "customer_communication_template_restricted_field_forbidden",
    "duplicate_customer_communication_template_key",
    "too_many_customer_communication_templates",
    "customer_communication_templates_query_failed",
    "customer_communication_templates_update_failed",
    "customer_communication_templates_audit_failed",
    "customer_notification_consent_missing",
    "customer_notification_consent_revoked",
    "customer_notification_consent_required",
    "customer_notification_consents_query_failed",
    "customer_notification_consents_update_failed",
    "customer_notification_consents_audit_failed",
    "missing_customer_notification_consent_contact",
    "invalid_customer_notification_consent_channel",
    "invalid_customer_notification_consent_state",
    "duplicate_customer_notification_consent",
    "too_many_customer_notification_consents",
    "customer_security_incidents_query_failed",
    "customer_security_incidents_update_failed",
    "customer_security_incidents_audit_failed",
    "customer_security_incident_detail_forbidden",
    "missing_customer_security_incident_title",
    "invalid_customer_security_incident_severity",
    "invalid_customer_security_incident_status",
    "duplicate_customer_security_incident_key",
    "too_many_customer_security_incidents",
    "missing_customer_compliance_requirement",
    "duplicate_customer_compliance_requirement",
    "invalid_customer_compliance_record_type",
    "invalid_customer_compliance_status",
    "invalid_customer_compliance_date_range",
    "too_many_customer_compliance_records",
    "missing_customer_carrier_insurance_coverage_type",
    "invalid_customer_carrier_insurance_coverage_type",
    "invalid_customer_carrier_insurance_amount",
    "invalid_customer_carrier_insurance_date_range",
    "duplicate_customer_carrier_insurance_requirement",
    "too_many_customer_carrier_insurance_requirements",
    "missing_customer_carrier_compliance_requirement_type",
    "invalid_customer_carrier_compliance_requirement_type",
    "missing_customer_carrier_compliance_requirement_key",
    "missing_customer_carrier_compliance_requirement_label",
    "duplicate_customer_carrier_compliance_requirement",
    "too_many_customer_carrier_compliance_requirements",
    "invalid_customer_carrier_compliance_date_range",
    "missing_customer_carrier_compliance_override_reason",
    "missing_customer_onboarding_checklist_template_name",
    "missing_customer_onboarding_checklist_item_title",
    "duplicate_customer_onboarding_checklist_template",
    "duplicate_customer_onboarding_checklist_item",
    "too_many_customer_onboarding_checklist_templates",
    "too_many_customer_onboarding_checklist_items",
    "invalid_customer_onboarding_checklist_due_offset",
    "customer_onboarding_checklist_templates_query_failed",
    "customer_onboarding_checklist_templates_update_failed",
    "customer_onboarding_checklist_templates_apply_failed",
    "customer_onboarding_checklist_templates_audit_failed",
    "missing_customer_offboarding_reason",
    "missing_customer_offboarding_effective_date",
    "invalid_customer_offboarding_state",
    "customer_offboarding_blocked",
    "customer_offboarding_workflows_query_failed",
    "customer_offboarding_update_failed",
    "customer_offboarding_audit_failed",
    "invalid_customer_scorecard_period",
    "invalid_customer_scorecard_count",
    "invalid_customer_scorecard_revenue",
    "customer_scorecard_financial_forbidden",
    "missing_customer_claim_number",
    "duplicate_customer_claim_number",
    "invalid_customer_claim_status",
    "invalid_customer_claim_amount",
    "too_many_customer_claims",
    "customer_claim_financial_forbidden",
    "missing_customer_invoice_dispute_number",
    "duplicate_customer_invoice_dispute_number",
    "missing_customer_invoice_dispute_reason",
    "invalid_customer_invoice_dispute_status",
    "invalid_customer_invoice_dispute_amount",
    "too_many_customer_invoice_disputes",
    "too_many_customer_invoice_dispute_documents",
    "customer_invoice_dispute_financial_forbidden",
    "missing_customer_service_failure_number",
    "duplicate_customer_service_failure_number",
    "missing_customer_service_failure_type",
    "invalid_customer_service_failure_status",
    "invalid_customer_service_failure_resolution_date",
    "too_many_customer_service_failures",
    "missing_customer_automation_rule_key",
    "duplicate_customer_automation_rule_key",
    "invalid_customer_automation_rule_type",
    "missing_customer_automation_condition",
    "missing_customer_automation_action",
    "invalid_customer_automation_priority",
    "invalid_customer_automation_escalation",
    "customer_automation_dry_run_required",
    "too_many_customer_automation_rules",
    "missing_customer_approval_type",
    "invalid_customer_approval_type",
    "missing_customer_approval_summary",
    "missing_customer_approval_route",
    "invalid_customer_approval_decision",
    "missing_customer_approval_reason",
    "customer_approval_required",
    "customer_approval_already_decided",
    "missing_customer_governance_source_of_truth",
    "missing_customer_governance_data_steward",
    "missing_customer_governance_accountable_owner",
    "invalid_customer_governance_field",
    "invalid_customer_governance_decision_state",
    "customer_governance_approval_required",
    "customer_change_history_query_failed",
    "customer_change_history_write_failed",
    "missing_customer_relationship_role",
    "invalid_customer_relationship_role",
    "missing_customer_relationship_owner",
    "duplicate_customer_relationship_role",
    "too_many_customer_relationship_roles",
    "customer_relationship_roles_query_failed",
    "customer_relationship_roles_update_failed",
    "customer_relationship_roles_audit_failed",
    "missing_customer_segment_type",
    "invalid_customer_segment_type",
    "missing_customer_custom_segment_name",
    "duplicate_customer_segment",
    "too_many_customer_segments",
    "too_many_customer_segment_rule_links",
    "invalid_customer_segment_saved_view",
    "customer_segments_query_failed",
    "customer_segments_update_failed",
    "customer_segments_audit_failed",
    "missing_customer_margin_policy_approver",
    "invalid_customer_margin_policy_margin",
    "invalid_customer_margin_policy_threshold",
    "invalid_customer_margin_policy_date_range",
    "customer_margin_policy_forbidden",
    "customer_margin_policy_query_failed",
    "customer_margin_policy_update_failed",
    "customer_margin_policy_audit_failed",
    "missing_customer_external_identifier_type",
    "duplicate_customer_external_identifier_type",
    "invalid_customer_external_identifier_type",
    "missing_customer_external_identifier_value",
    "too_many_customer_external_identifiers",
    "customer_external_identifier_forbidden",
    "customer_privacy_classification_forbidden",
    "customer_privacy_classification_query_failed",
    "customer_export_redaction_control_failed",
    "missing_customer_bulk_action_type",
    "invalid_customer_bulk_action_type",
    "missing_customer_bulk_action_customers",
    "too_many_customer_bulk_action_customers",
    "missing_customer_bulk_action_preview_token",
    "customer_bulk_action_preview_required",
    "customer_bulk_action_conflict",
    "missing_customer_sla_calendar_scope",
    "invalid_customer_sla_calendar_scope",
    "missing_customer_sla_calendar_timezone",
    "invalid_customer_sla_calendar_timezone",
    "invalid_customer_sla_business_hours",
    "invalid_customer_sla_weekend_days",
    "invalid_customer_sla_holiday_dates",
    "invalid_customer_sla_quiet_hours",
    "invalid_customer_sla_emergency_contact_window",
    "invalid_customer_sla_calendar_inheritance",
    "customer_sla_calendar_location_not_found",
    "too_many_customer_sla_calendars",
    "customer_permission_denied",
    "customer_cross_company_forbidden",
];
const TABS: &[&str] = &[
    "Customers",
    "Onboarding",
    "Archive",
    "Contacts",
    "Credit",
    "Import",
];
const CUSTOMER_DETAIL_TABS: &[(&str, &str)] = &[
    ("profile", "Profile"),
    ("performance-dashboard", "Performance Dashboard"),
    ("account-health", "Account Health"),
    ("churn-risk", "Churn Risk"),
    ("contacts", "Contacts"),
    ("locations", "Locations"),
    ("hierarchy", "Hierarchy"),
    ("portal-access", "Portal Access"),
    ("portal-impersonation", "Portal Impersonation"),
    ("api-subscriptions", "API Subscriptions"),
    ("webhook-deliveries", "Webhook Deliveries"),
    ("reference-validation", "Reference Validation"),
    ("communication", "Communication"),
    ("communication-templates", "Communication Templates"),
    ("notification-consents", "Notification Consents"),
    ("security-incidents", "Security Incidents"),
    ("compliance", "Compliance"),
    ("carrier-insurance", "Carrier Insurance"),
    ("carrier-compliance", "Carrier Compliance"),
    ("scorecard", "Scorecard"),
    ("margin-policy", "Margin Policy"),
    ("lane-profitability", "Lane Profitability"),
    ("lane-history", "Lane History"),
    ("lane-preferences", "Lane Preferences"),
    ("carrier-preferences", "Carrier Preferences"),
    ("blocked-carriers", "Blocked Carriers"),
    ("commodity-profile", "Commodity Profile"),
    ("restricted-commodities", "Restricted Commodities"),
    ("change-approval-matrix", "Approval Matrix"),
    ("operational-playbook", "Playbook"),
    ("knowledge-base-attachments", "Knowledge Base"),
    ("stale-data-reviews", "Stale Reviews"),
    ("data-ownership-labels", "Ownership"),
    ("claims", "Claims"),
    ("invoice-disputes", "Invoice Disputes"),
    ("service-failures", "Service Failures"),
    ("notification-audit", "Notification Audit"),
    ("automation", "Automation"),
    ("approvals", "Approvals"),
    ("master-data-governance", "Governance"),
    ("change-history", "Change History"),
    ("relationship-roles", "Roles"),
    ("segments", "Segments"),
    ("external-identifiers", "Identifiers"),
    ("privacy", "Privacy"),
    ("billing", "Billing"),
    ("load-defaults", "Load Defaults"),
    ("onboarding-checklist", "Onboarding Checklist"),
    ("offboarding", "Offboarding"),
    ("sla-calendars", "SLA Calendars"),
    ("holiday-import", "Holiday Import"),
    ("data-retention", "Data Retention"),
    ("purge-workflow", "Purge Workflow"),
    ("documents", "Documents"),
    ("service", "Service"),
    ("tenders", "Tenders"),
    ("contracts", "Contracts"),
    ("activity", "Activity"),
    ("audit", "Audit"),
];

fn customer_mutation_headers(
    idempotency_key: &str,
) -> ((&'static str, &'static str), (&'static str, String)) {
    (
        CUSTOMER_CSRF_HEADER,
        (CUSTOMER_IDEMPOTENCY_HEADER, idempotency_key.to_string()),
    )
}

const STATUS_FILTERS: &[(&str, &str)] = &[
    ("", "All statuses"),
    ("active", "Active"),
    ("inactive", "Inactive"),
    ("onboarding", "Onboarding"),
    ("blocked", "Blocked"),
    ("credit_hold", "Credit hold"),
    ("archived", "Archived"),
];
const BOOLEAN_FILTERS: &[(&str, &str)] = &[("", "Any"), ("yes", "Yes")];
const CREDIT_STATUS_FILTERS: &[(&str, &str)] = &[
    ("", "Any credit"),
    ("clear", "Clear"),
    ("pending", "Pending"),
    ("hold", "Hold"),
    ("credit_hold", "Credit hold"),
];
const SETUP_STATE_FILTERS: &[(&str, &str)] = &[
    ("", "Any setup"),
    ("complete", "Complete"),
    ("incomplete", "Incomplete"),
    ("blocked", "Blocked"),
];
const EDI_STATE_FILTERS: &[(&str, &str)] = &[
    ("", "Any EDI/API"),
    ("not_configured", "Not configured"),
    ("healthy", "Healthy"),
    ("degraded", "Degraded"),
    ("failing", "Failing"),
];
const DOCUMENT_STATE_FILTERS: &[(&str, &str)] = &[
    ("", "Any documents"),
    ("ready", "Ready"),
    ("missing", "Missing"),
    ("blocked", "Blocked"),
];
const RISK_STATE_FILTERS: &[(&str, &str)] = &[
    ("", "Any risk"),
    ("clear", "Clear"),
    ("at_risk", "At risk"),
    ("blocked", "Blocked"),
];
const CUSTOMER_SEGMENT_FILTERS: &[(&str, &str)] = &[
    ("", "Any segment"),
    ("strategic", "Strategic"),
    ("transactional", "Transactional"),
    ("high_touch", "High touch"),
    ("enterprise", "Enterprise"),
    ("inactive", "Inactive"),
    ("at_risk", "At risk"),
    ("custom", "Custom"),
];
const CUSTOMER_SAVED_VIEW_FILTERS: &[(&str, &str)] = &[
    ("", "Saved view"),
    ("segment_strategic", "Strategic"),
    ("segment_transactional", "Transactional"),
    ("segment_high_touch", "High touch"),
    ("segment_enterprise", "Enterprise"),
    ("segment_inactive", "Inactive"),
    ("segment_at_risk", "At risk"),
];
const SORT_OPTIONS: &[(&str, &str)] = &[
    ("name_asc", "Name A-Z"),
    ("name_desc", "Name Z-A"),
    ("status_asc", "Status A-Z"),
    ("status_desc", "Status Z-A"),
    ("owner_asc", "Owner A-Z"),
    ("owner_desc", "Owner Z-A"),
    ("open_loads_desc", "Open loads high-low"),
    ("open_loads_asc", "Open loads low-high"),
    ("ar_balance_desc", "AR balance high-low"),
    ("ar_balance_asc", "AR balance low-high"),
    ("credit_status_asc", "Credit status A-Z"),
    ("credit_status_desc", "Credit status Z-A"),
    ("last_shipment_desc", "Last shipment newest"),
    ("last_shipment_asc", "Last shipment oldest"),
    ("updated_desc", "Updated newest"),
    ("updated_asc", "Updated oldest"),
];
const PAGE_LIMITS: &[usize] = &[25, 50, 75, 100];
const COLUMNS: &[&str] = &[
    "Customer",
    "Status",
    "Primary contact",
    "Billing contact",
    "Open loads",
    "Open tasks",
    "Active tenders",
    "AR balance",
    "Credit status",
    "Service level",
    "Last shipment",
    "Account owner",
    "Missing documents",
    "EDI/API",
    "Risk flags",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerBrowserSupportCheck {
    workflow: &'static str,
    supported_browsers: &'static [&'static str],
    desktop_expectation: &'static str,
    mobile_expectation: &'static str,
    unsupported_browser_behavior: &'static str,
    overlap_prevention: &'static str,
    release_blocker: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerBrowserSupportReleaseBlocker {
    workflow: &'static str,
    owner: &'static str,
    condition: &'static str,
    response: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerAccessibilityCheck {
    check_key: &'static str,
    wcag_target: &'static str,
    surface: &'static str,
    keyboard_expectation: &'static str,
    focus_expectation: &'static str,
    screen_reader_expectation: &'static str,
    release_blocker: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerAccessibilityReleaseBlocker {
    check_key: &'static str,
    owner: &'static str,
    condition: &'static str,
    response: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerProductionRunbookSection {
    incident_key: &'static str,
    title: &'static str,
    owner: &'static str,
    diagnosis_steps: &'static [&'static str],
    rollback_or_forward_fix_steps: &'static [&'static str],
    smoke_checks: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerPostDeploySmokeCheck {
    check_key: &'static str,
    route: &'static str,
    owner: &'static str,
    expectation: &'static str,
    evidence: &'static str,
    release_blocker: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerDisasterRecoveryValidationCheck {
    check_key: &'static str,
    route_or_data_class: &'static str,
    owner: &'static str,
    validation_evidence: &'static str,
    tenant_isolation_evidence: &'static str,
    redaction_evidence: &'static str,
    gap_disposition: &'static str,
    signoff_role: &'static str,
    production_blocker: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerReleaseBlocker {
    blocker_key: &'static str,
    owner: &'static str,
    condition: &'static str,
    required_evidence: &'static str,
    signoff_role: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerRouteDocumentationEntry {
    route: &'static str,
    route_kind: &'static str,
    request_fields: &'static str,
    response_fields: &'static str,
    permissions: &'static str,
    stable_errors: &'static str,
    audit_requirement: &'static str,
    dependencies: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[allow(dead_code)]
struct CustomerRecordLock {
    #[serde(default)]
    expected_updated_at: Option<String>,
    #[serde(default)]
    force_overwrite: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[allow(dead_code)]
struct CustomerRecordLockConflict {
    #[serde(default)]
    record_lock: Option<CustomerRecordLock>,
    #[serde(default)]
    error: String,
    #[serde(default)]
    conflict_code: String,
    #[serde(default)]
    customer_section: String,
    #[serde(default)]
    latest_updated_at: Option<String>,
    #[serde(default)]
    warning: String,
    #[serde(default)]
    preservation: String,
}

#[allow(dead_code)]
fn customer_record_lock_operator_warning(conflict: &CustomerRecordLockConflict) -> String {
    list_or_dash(&[
        "record locking".to_string(),
        "concurrent edits".to_string(),
        "expected_updated_at".to_string(),
        "newer data".to_string(),
        "preserve both versions".to_string(),
        "customer_record_lock_conflict".to_string(),
        conflict.conflict_code.clone(),
    ])
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerBulkActionControl {
    action_type: &'static str,
    label: &'static str,
    preview_route: &'static str,
    execute_route: &'static str,
    required_permission: &'static str,
    preview_required: bool,
    conflict_policy: &'static str,
    audit_requirement: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerLegacyMigrationFieldMapping {
    legacy_field: &'static str,
    target_table: &'static str,
    target_field: &'static str,
    validation: &'static str,
    exception_code: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerLegacyMigrationValidationRule {
    rule_key: &'static str,
    source: &'static str,
    stable_error: &'static str,
    exception_report_field: &'static str,
    production_blocker: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerLegacyMigrationRollbackStep {
    step_key: &'static str,
    owner: &'static str,
    action: &'static str,
    evidence: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(dead_code)]
struct CustomerAcceptanceCriterion {
    area: &'static str,
    done_criteria: &'static str,
    measurable_evidence: &'static str,
    linked_tests: &'static str,
    production_review: &'static str,
}

const CUSTOMER_SUPPORTED_BROWSERS: &[&str] = &[
    "Chrome stable",
    "Edge stable",
    "Firefox ESR",
    "Safari current",
    "iOS Safari current",
    "Android Chrome stable",
];

fn customer_browser_support_checks() -> &'static [CustomerBrowserSupportCheck] {
    &[
        CustomerBrowserSupportCheck {
            workflow: "table_scrolling",
            supported_browsers: CUSTOMER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Customer table keeps horizontal overflow inside .table-wrap with stable row height",
            mobile_expectation:
                "Customer table remains horizontally scrollable without trapping page scroll",
            unsupported_browser_behavior:
                "Render authenticated empty/error states only; do not expose demo rows or hidden actions",
            overlap_prevention:
                "Wide table cells must scroll or wrap inside the table container without covering controls",
            release_blocker: true,
        },
        CustomerBrowserSupportCheck {
            workflow: "inspector_scrolling",
            supported_browsers: CUSTOMER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Customer inspector and detail sections own vertical scrolling for long profiles",
            mobile_expectation:
                "Inspector stacks below the table and remains reachable through normal page scroll",
            unsupported_browser_behavior:
                "Inspector may render reduced read-only fields but must not expose restricted values",
            overlap_prevention:
                "Inspector labels and values wrap without overlapping links, headers, or actions",
            release_blocker: true,
        },
        CustomerBrowserSupportCheck {
            workflow: "forms",
            supported_browsers: CUSTOMER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Customer forms preserve CSRF and idempotency headers and keep errors visible",
            mobile_expectation: "Form controls wrap to full-width rows and remain tappable",
            unsupported_browser_behavior:
                "Unsupported form capabilities fail closed with safe route errors",
            overlap_prevention: "Labels, inputs, selects, and validation copy must not overlap",
            release_blocker: true,
        },
        CustomerBrowserSupportCheck {
            workflow: "modals",
            supported_browsers: CUSTOMER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Customer confirmations and future modal bodies remain scroll-contained",
            mobile_expectation:
                "Modal-style confirmations become full-width scrollable sheets when needed",
            unsupported_browser_behavior:
                "Unsupported modal behavior must not leave destructive actions executable while hidden",
            overlap_prevention: "Dialog text and buttons must wrap without covering each other",
            release_blocker: true,
        },
        CustomerBrowserSupportCheck {
            workflow: "filters",
            supported_browsers: CUSTOMER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Customer filter bars preserve route-backed query state and keyboard order",
            mobile_expectation: "Filters wrap into usable rows without horizontal page overflow",
            unsupported_browser_behavior:
                "Unsupported filter widgets fall back to safe route state or clear values",
            overlap_prevention: "Filter labels, inputs, selects, and buttons must not overlap",
            release_blocker: true,
        },
        CustomerBrowserSupportCheck {
            workflow: "exports",
            supported_browsers: CUSTOMER_SUPPORTED_BROWSERS,
            desktop_expectation: "Export control remains permission-gated and reachable",
            mobile_expectation: "Export control remains visible or safely disabled in wrapped tools",
            unsupported_browser_behavior:
                "Unsupported export behavior must not bypass permission or redaction gates",
            overlap_prevention: "Export button must not overlap refresh, filters, or pagination",
            release_blocker: true,
        },
        CustomerBrowserSupportCheck {
            workflow: "mobile_usability",
            supported_browsers: CUSTOMER_SUPPORTED_BROWSERS,
            desktop_expectation: "Desktop layout keeps table and inspector side by side",
            mobile_expectation:
                "Mobile viewport keeps table, inspector, forms, filters, and export controls usable",
            unsupported_browser_behavior:
                "Unsupported mobile engines get safe read-only or unavailable states",
            overlap_prevention:
                "No customer text, buttons, tabs, filters, rows, or inspector content may overlap",
            release_blocker: true,
        },
        CustomerBrowserSupportCheck {
            workflow: "overlap_prevention",
            supported_browsers: CUSTOMER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Long customer names, contacts, addresses, owner labels, and status text wrap or truncate safely",
            mobile_expectation:
                "Narrow widths keep controls stacked and text contained inside its parent",
            unsupported_browser_behavior:
                "Unsupported text layout must fail safe without hiding security or permission errors",
            overlap_prevention:
                "Text and controls must remain readable and non-overlapping at supported widths",
            release_blocker: true,
        },
        CustomerBrowserSupportCheck {
            workflow: "unsupported_browser_behavior",
            supported_browsers: CUSTOMER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Supported browsers complete customer table, inspector, filters, forms, modals, and export checks",
            mobile_expectation:
                "Supported mobile browsers complete read, filter, inspector, and safe action checks",
            unsupported_browser_behavior:
                "Unsupported browsers must not show demo data, cross-company data, stack traces, credentials, or executable hidden mutations",
            overlap_prevention:
                "Unsupported fallback copy must remain contained and must not cover controls",
            release_blocker: true,
        },
    ]
}

fn customer_browser_support_release_blockers() -> &'static [CustomerBrowserSupportReleaseBlocker] {
    &[
        CustomerBrowserSupportReleaseBlocker {
            workflow: "table_scrolling",
            owner: "frontend owner",
            condition: "table scroll fails, traps page scroll, or overlaps controls in any supported browser",
            response: "block release until table layout is fixed or the affected browser is explicitly removed from support",
        },
        CustomerBrowserSupportReleaseBlocker {
            workflow: "inspector_scrolling",
            owner: "frontend owner",
            condition: "inspector content is unreachable, stale, overlapping, or not scroll-contained",
            response: "block release until inspector scrolling and selection behavior are verified",
        },
        CustomerBrowserSupportReleaseBlocker {
            workflow: "forms",
            owner: "frontend owner",
            condition: "customer form controls, errors, CSRF, or idempotency behavior fail in a supported browser",
            response: "block release until form behavior is fixed and retested",
        },
        CustomerBrowserSupportReleaseBlocker {
            workflow: "modals",
            owner: "frontend owner",
            condition: "modal or confirmation content hides actions, traps scroll, or allows hidden destructive actions",
            response: "block release until modal behavior is scroll-contained and safe",
        },
        CustomerBrowserSupportReleaseBlocker {
            workflow: "filters",
            owner: "frontend owner",
            condition: "filters are unreachable, lose route state, or overlap at supported widths",
            response: "block release until filters preserve route state and wrap correctly",
        },
        CustomerBrowserSupportReleaseBlocker {
            workflow: "exports",
            owner: "operations owner",
            condition: "export control is unreachable, unredacted, or permission bypass is possible",
            response: "block release until export behavior is reachable, redacted, and permission-gated",
        },
        CustomerBrowserSupportReleaseBlocker {
            workflow: "mobile_usability",
            owner: "frontend owner",
            condition: "mobile table, inspector, forms, filters, or export controls are unusable",
            response: "block release until mobile checks pass or the browser is removed from support",
        },
        CustomerBrowserSupportReleaseBlocker {
            workflow: "overlap_prevention",
            owner: "frontend owner",
            condition: "customer text, controls, tables, inspector values, or action rows overlap in any supported browser",
            response: "block release until layout constraints, wrapping, or scroll containers prevent incoherent overlap",
        },
        CustomerBrowserSupportReleaseBlocker {
            workflow: "unsupported_browser_behavior",
            owner: "security owner",
            condition: "unsupported browser fallback exposes unsafe data, stack traces, credentials, or hidden mutations",
            response: "block release until fallback behavior fails closed",
        },
    ]
}

fn customer_accessibility_checks() -> &'static [CustomerAccessibilityCheck] {
    &[
        CustomerAccessibilityCheck {
            check_key: "wcag_aa",
            wcag_target: "WCAG 2.2 AA",
            surface: "Customers workspace",
            keyboard_expectation:
                "All route-owned customer controls are reachable without pointer input",
            focus_expectation:
                "Visible focus states are required for tabs, filters, table rows, links, buttons, forms, and modals",
            screen_reader_expectation:
                "Page regions, table, inspector, errors, and disabled controls expose accessible names or text",
            release_blocker: true,
        },
        CustomerAccessibilityCheck {
            check_key: "keyboard_table_navigation",
            wcag_target: "WCAG 2.2 AA",
            surface: "Customer directory table",
            keyboard_expectation:
                "Rows expose grid semantics and focusable selected-row navigation through the customer link",
            focus_expectation: "Focused rows and table links must have visible focus states",
            screen_reader_expectation:
                "Table has an accessible name, column headers, selected state, and empty/error row text",
            release_blocker: true,
        },
        CustomerAccessibilityCheck {
            check_key: "keyboard_filter_navigation",
            wcag_target: "WCAG 2.2 AA",
            surface: "Customer filters and pagination",
            keyboard_expectation:
                "Filter inputs, selects, clear, previous, next, sort, and rows controls follow DOM order",
            focus_expectation:
                "Each filter, select, and pagination button keeps a visible focus state",
            screen_reader_expectation:
                "Each filter control has visible label text and preserves route-backed state",
            release_blocker: true,
        },
        CustomerAccessibilityCheck {
            check_key: "keyboard_inspector_tabs",
            wcag_target: "WCAG 2.2 AA",
            surface: "Customer inspector tabs and related links",
            keyboard_expectation:
                "Inspector tabs and related links are keyboard reachable anchors with stable targets",
            focus_expectation: "Focused inspector tab and related-record links remain visible",
            screen_reader_expectation:
                "Inspector navigation has an aria-label and section headings describe content",
            release_blocker: true,
        },
        CustomerAccessibilityCheck {
            check_key: "keyboard_forms",
            wcag_target: "WCAG 2.2 AA",
            surface: "Customer forms",
            keyboard_expectation:
                "Create, edit, restore, import validation, and rule forms remain keyboard reachable",
            focus_expectation:
                "Focused form controls and disabled controls have visible states and plain-English reasons",
            screen_reader_expectation:
                "Form labels, validation errors, and permission errors are screen-reader usable",
            release_blocker: true,
        },
        CustomerAccessibilityCheck {
            check_key: "keyboard_modals",
            wcag_target: "WCAG 2.2 AA",
            surface: "Customer confirmations and modal-style flows",
            keyboard_expectation:
                "Modal controls are reachable in order and destructive actions are not hidden from keyboard users",
            focus_expectation: "Modal focus states remain visible in scroll-contained bodies",
            screen_reader_expectation:
                "Modal title, body, error, and action labels are available without relying on color alone",
            release_blocker: true,
        },
        CustomerAccessibilityCheck {
            check_key: "visible_focus_states",
            wcag_target: "WCAG 2.2 AA",
            surface: "Customers visual controls",
            keyboard_expectation:
                "Keyboard focus must be testable on tabs, filters, table rows, links, buttons, forms, and modals",
            focus_expectation: "Focus rings must be visible and not depend on subtle color shifts alone",
            screen_reader_expectation: "Focused controls must retain accessible names",
            release_blocker: true,
        },
        CustomerAccessibilityCheck {
            check_key: "screen_reader_labels",
            wcag_target: "WCAG 2.2 AA",
            surface: "Customer labels",
            keyboard_expectation:
                "Labels stay associated with inputs, selects, table headers, tabs, and inspector sections",
            focus_expectation: "Label focus context remains visible near the active control",
            screen_reader_expectation:
                "Labels are visible text or aria labels, not placeholder-only names",
            release_blocker: true,
        },
        CustomerAccessibilityCheck {
            check_key: "screen_reader_errors",
            wcag_target: "WCAG 2.2 AA",
            surface: "Customer errors and validation",
            keyboard_expectation:
                "Errors remain reachable after failed detail, import, restore, and mutation workflows",
            focus_expectation: "Error surfaces do not hide the focused control or next action",
            screen_reader_expectation:
                "Errors use plain English, stable labels, status text, and route-safe correlation context",
            release_blocker: true,
        },
    ]
}

fn customer_accessibility_release_blockers() -> &'static [CustomerAccessibilityReleaseBlocker] {
    &[
        CustomerAccessibilityReleaseBlocker {
            check_key: "wcag_aa",
            owner: "frontend owner",
            condition: "Customers workspace misses WCAG AA target evidence",
            response: "block release until WCAG AA evidence is recorded or the failing workflow is removed from production scope",
        },
        CustomerAccessibilityReleaseBlocker {
            check_key: "keyboard_table_navigation",
            owner: "frontend owner",
            condition: "table rows, links, selected state, or empty/error rows are not keyboard or screen-reader usable",
            response: "block release until table semantics and focus behavior are verified",
        },
        CustomerAccessibilityReleaseBlocker {
            check_key: "keyboard_filter_navigation",
            owner: "frontend owner",
            condition: "filters, sort, pagination, or clear controls are unreachable or lose accessible labels",
            response: "block release until filters preserve keyboard order and labels",
        },
        CustomerAccessibilityReleaseBlocker {
            check_key: "keyboard_inspector_tabs",
            owner: "frontend owner",
            condition: "inspector tabs, anchors, or related links are unreachable or unlabeled",
            response: "block release until inspector navigation is keyboard and screen-reader usable",
        },
        CustomerAccessibilityReleaseBlocker {
            check_key: "keyboard_forms",
            owner: "frontend owner",
            condition: "forms, permission errors, validation errors, disabled reasons, CSRF, or idempotency flows are not accessible",
            response: "block release until form labels and errors are verified",
        },
        CustomerAccessibilityReleaseBlocker {
            check_key: "keyboard_modals",
            owner: "frontend owner",
            condition: "modal-style flows trap focus, hide actions, or omit accessible title/error text",
            response: "block release until modal controls and focus behavior are verified",
        },
        CustomerAccessibilityReleaseBlocker {
            check_key: "visible_focus_states",
            owner: "frontend owner",
            condition: "focus states are missing or too subtle on route-owned controls",
            response: "block release until visible focus states are restored",
        },
        CustomerAccessibilityReleaseBlocker {
            check_key: "screen_reader_labels",
            owner: "frontend owner",
            condition: "labels rely on placeholders only or controls lack accessible names",
            response: "block release until labels are screen-reader usable",
        },
        CustomerAccessibilityReleaseBlocker {
            check_key: "screen_reader_errors",
            owner: "frontend owner",
            condition: "errors are not plain-English, reachable, or screen-reader usable",
            response: "block release until error surfaces expose accessible text",
        },
    ]
}

fn customer_production_runbook_sections() -> &'static [CustomerProductionRunbookSection] {
    &[
        CustomerProductionRunbookSection {
            incident_key: "customer_route_failures",
            title: "Customer route failures",
            owner: "backend owner",
            diagnosis_steps: &[
                "Check authentication, company scope, permission, CSRF, idempotency, and stable error code behavior",
                "Group route observations by route, operation, correlation id, status, and company-safe label",
                "Confirm whether list, detail, contacts, locations, billing, documents, service, tender, contract, audit, archive, or restore routes are affected",
            ],
            rollback_or_forward_fix_steps: &[
                "Prefer forward-fix for isolated validation, permission, or query-shape regressions",
                "Rollback only to a schema-compatible revision after confirming customer migrations remain compatible",
                "Keep Customers unavailable actions disabled until auth, company scope, permissions, and audit evidence recover",
            ],
            smoke_checks: &[
                "GET /api/auth/session returns an authenticated operator",
                "GET /api/customers returns company-scoped rows or an empty customer list",
                "GET /api/customers/:id returns detail for an in-company customer and not_found for a guessed id",
            ],
        },
        CustomerProductionRunbookSection {
            incident_key: "import_failures",
            title: "Import failures",
            owner: "operations owner",
            diagnosis_steps: &[
                "Review customer_import_failures_total, validation errors, parser errors, duplicate lookup errors, and audit failures",
                "Confirm input format, row count, required fields, duplicate keys, and company scope",
                "Check that validation-only routes report created_count zero before any approved import execution",
            ],
            rollback_or_forward_fix_steps: &[
                "Do not retry bulk imports until validation-only smoke passes with the corrected file",
                "Forward-fix parser, duplicate lookup, or row validation regressions before accepting another batch",
                "Rollback only when the current application revision causes repeatable import failures and schema compatibility is confirmed",
            ],
            smoke_checks: &[
                "POST /api/customers/import/validate rejects malformed rows with stable errors",
                "POST /api/customers/import/validate accepts a minimal valid row set without creating records",
                "Import audit evidence records route, actor, row counts, and correlation id",
            ],
        },
        CustomerProductionRunbookSection {
            incident_key: "export_failures",
            title: "Export failures",
            owner: "operations owner",
            diagnosis_steps: &[
                "Review customer_export_failures_total, export row counts, permission state, redaction policy, and audit errors",
                "Confirm export filters are company-scoped and row volume is approved",
                "Verify restricted contact, financial, credit, rate, portal, and identifier fields remain redacted when permission is missing",
            ],
            rollback_or_forward_fix_steps: &[
                "Disable or permission-gate export while redaction, audit, or volume controls are suspect",
                "Forward-fix export filters, redaction, or audit dependencies before retrying",
                "Rollback only when export failures are revision-specific and current schema remains compatible",
            ],
            smoke_checks: &[
                "GET /api/customers/export returns scoped CSV for a permitted operator",
                "GET /api/customers/export is denied or redacted for an operator without export or restricted-field permission",
                "Export audit evidence records actor, filters, row count, redacted fields, and correlation id",
            ],
        },
        CustomerProductionRunbookSection {
            incident_key: "duplicate_merge_issues",
            title: "Duplicate merge issues",
            owner: "data owner",
            diagnosis_steps: &[
                "Review duplicate detection counts, duplicate candidates, merge pair ids, review decisions, and audit evidence",
                "Confirm primary and duplicate customers belong to the same company before any merge action",
                "Check whether duplicate spike alerts correlate with import, search normalization, or address changes",
            ],
            rollback_or_forward_fix_steps: &[
                "Pause merge actions until data owner validates candidate clusters",
                "Forward-fix normalization, candidate scoring, or merge audit gaps before reopening merge workflows",
                "Restore incorrectly merged records from audit snapshots only after database owner review",
            ],
            smoke_checks: &[
                "GET /api/customers/duplicates returns company-scoped candidates only",
                "POST /api/customers/merge rejects cross-company or missing merge pairs",
                "Duplicate review and merge actions write before/after audit evidence",
            ],
        },
        CustomerProductionRunbookSection {
            incident_key: "credit_hold_issues",
            title: "Credit hold issues",
            owner: "finance owner",
            diagnosis_steps: &[
                "Check credit status, status reason, credit field permissions, billing rules, and New Load blocked state",
                "Confirm users without credit permission cannot see restricted credit fields",
                "Review audit evidence for credit limit, payment terms, blocked status, and hold reason changes",
            ],
            rollback_or_forward_fix_steps: &[
                "Do not clear credit hold without authorized finance approval and audit reason",
                "Forward-fix permission, redaction, or status mapping regressions before re-enabling credit actions",
                "Rollback only after confirming no incompatible customer status or billing migration is involved",
            ],
            smoke_checks: &[
                "GET /api/customers/:id redacts credit fields for non-permissioned operators",
                "Credit hold customers show New Load blocked in the customer detail workflow",
                "Authorized credit changes write customer audit evidence with actor, before/after state, and reason",
            ],
        },
        CustomerProductionRunbookSection {
            incident_key: "edi_api_profile_issues",
            title: "EDI/API profile issues",
            owner: "integrations owner",
            diagnosis_steps: &[
                "Review customer_edi_api_setup_failures_total, validation errors, partner id, endpoint, supported documents, and health state",
                "Confirm EDI/API profile routes use customer permission, CSRF, idempotency, company scope, and audit evidence",
                "Check whether failed setup is isolated to validation, persistence, audit, or downstream integration configuration",
            ],
            rollback_or_forward_fix_steps: &[
                "Block customer go-live until EDI/API profile saves and audits successfully",
                "Forward-fix profile validation, persistence, or audit failures before retrying setup",
                "Rollback only when the failure is revision-specific and EDI/API profile migration compatibility is confirmed",
            ],
            smoke_checks: &[
                "GET /api/customers/:id/edi-api-profile returns company-scoped profile or default state",
                "PUT /api/customers/:id/edi-api-profile rejects invalid setup with stable validation errors",
                "Successful EDI/API profile update writes audit evidence and does not expose credentials",
            ],
        },
    ]
}

fn customer_post_deploy_smoke_checks() -> &'static [CustomerPostDeploySmokeCheck] {
    &[
        CustomerPostDeploySmokeCheck {
            check_key: "authenticated_session",
            route: "GET /api/auth/session",
            owner: "qa owner",
            expectation:
                "authenticated operator session returns company scope and customer permissions",
            evidence: "status, company-safe label, permission summary, and correlation id only",
            release_blocker: true,
        },
        CustomerPostDeploySmokeCheck {
            check_key: "customer_list",
            route: "GET /api/customers",
            owner: "qa owner",
            expectation:
                "customer list returns company-scoped rows or empty list without demo records or stack traces",
            evidence: "status, row count, next cursor state, and no-placeholder confirmation",
            release_blocker: true,
        },
        CustomerPostDeploySmokeCheck {
            check_key: "customer_detail",
            route: "GET /api/customers/:id",
            owner: "qa owner",
            expectation:
                "customer detail hydrates selected in-company customer and rejects guessed cross-company ids",
            evidence: "status, selected customer id, section availability, and not_found result for guessed id",
            release_blocker: true,
        },
        CustomerPostDeploySmokeCheck {
            check_key: "contacts_and_locations",
            route: "GET /api/customers/:id/contacts, GET /api/customers/:id/locations",
            owner: "qa owner",
            expectation:
                "detail response includes contacts and locations arrays without placeholder records",
            evidence: "contacts count, locations count, and company-scope confirmation",
            release_blocker: true,
        },
        CustomerPostDeploySmokeCheck {
            check_key: "permission_gated_billing_and_credit_fields",
            route: "GET /api/customers/:id",
            owner: "finance owner",
            expectation:
                "billing and credit fields are visible only to permissioned operators and redacted otherwise",
            evidence: "permission set, redacted-field list, and no restricted values in unpermissioned evidence",
            release_blocker: true,
        },
    ]
}

fn customer_disaster_recovery_validation_checks(
) -> &'static [CustomerDisasterRecoveryValidationCheck] {
    &[
        CustomerDisasterRecoveryValidationCheck {
            check_key: "customer_list_after_restore",
            route_or_data_class: "GET /api/customers",
            owner: "qa owner",
            validation_evidence: "restored customer list row count, filters, pagination, status, owner, setup, document, risk, import-safe empty state, and export availability",
            tenant_isolation_evidence: "same restored operator cannot see another company's customer ids, names, contacts, or external identifiers",
            redaction_evidence: "billing, credit, financial, external identifier, privacy-classified, and notification content fields remain redacted without permission",
            gap_disposition: "record any missing row, stale cursor, permission leak, or redaction mismatch with owner and remediation date",
            signoff_role: "qa owner",
            production_blocker: true,
        },
        CustomerDisasterRecoveryValidationCheck {
            check_key: "customer_detail_sections_after_restore",
            route_or_data_class: "GET /api/customers/:id",
            owner: "customer success owner",
            validation_evidence: "detail, contacts, locations, billing rules, document requirements, service rules, tender rules, contracts, notes, notification audit, tasks, and audit events hydrate from restored data",
            tenant_isolation_evidence: "guessed cross-company customer id returns not_found or forbidden without leaking restored company section values",
            redaction_evidence: "unpermissioned detail redacts credit, billing, rate, invoice, claim, external identifier, sensitive note, notification content, and classified values",
            gap_disposition: "record affected section, restored customer id, route, severity, owner, business impact, and accepted-risk or remediation note",
            signoff_role: "customer success owner",
            production_blocker: true,
        },
        CustomerDisasterRecoveryValidationCheck {
            check_key: "customer_import_export_after_restore",
            route_or_data_class: "POST /api/customers/import/validate, POST /api/customers/import, GET /api/customers/export",
            owner: "operations owner",
            validation_evidence: "import validation, import execution dry-run evidence, export filters, export row count, and export redaction run against restored data",
            tenant_isolation_evidence: "restored import/export routes reject missing company scope and do not include other company rows",
            redaction_evidence: "export payloads retain redacted billing, credit, financial, privacy-classified, notification content, and external identifier fields for unpermissioned users",
            gap_disposition: "record import/export gap, affected row count, blocked action, owner, and signoff disposition",
            signoff_role: "operations owner",
            production_blocker: true,
        },
        CustomerDisasterRecoveryValidationCheck {
            check_key: "customer_audit_after_restore",
            route_or_data_class: "customer activity and search_audit_log evidence",
            owner: "compliance owner",
            validation_evidence: "audit events preserve actor, company, route, operation, record id, changed fields, idempotency key, correlation id, and timestamp after restore",
            tenant_isolation_evidence: "audit reads remain scoped to restored company and do not expose other tenant actors or records",
            redaction_evidence: "audit payloads redact restricted billing, credit, financial, sensitive note, notification content, credential, and provider values",
            gap_disposition: "record each audit gap with compliance owner, severity, affected route, and release decision",
            signoff_role: "compliance owner",
            production_blocker: true,
        },
        CustomerDisasterRecoveryValidationCheck {
            check_key: "customer_recovery_signoff",
            route_or_data_class: "docs/customers-disaster-recovery-validation.md",
            owner: "sre owner",
            validation_evidence: "backup id, restore target, restore started/completed timestamps, migration set, tested revision, validation commands, RTO/RPO result, and restored route evidence",
            tenant_isolation_evidence: "company tenant isolation checklist is complete for list, detail, import, export, notes, audit, and notification routes",
            redaction_evidence: "redaction checklist is complete for restricted customer detail, export, audit, notes, financial, privacy, and notification content fields",
            gap_disposition: "all recovery gaps have owner, severity, affected route/data class, business impact, accepted-risk or remediation note, and signer",
            signoff_role: "sre owner",
            production_blocker: true,
        },
    ]
}

fn customer_release_blockers() -> &'static [CustomerReleaseBlocker] {
    &[
        CustomerReleaseBlocker {
            blocker_key: "failed_tests",
            owner: "engineering owner",
            condition: "customer unit, contract, formatting, smoke, accessibility, browser support, or production readiness checks fail",
            required_evidence: "failing command, route or workflow, owner, remediation plan, rerun evidence, and correlation id when available",
            signoff_role: "engineering owner",
        },
        CustomerReleaseBlocker {
            blocker_key: "missing_route_docs",
            owner: "engineering owner",
            condition: "implemented customer browser or API route is missing from apiroutes.md with permissions, errors, audit, and dependency notes",
            required_evidence: "updated apiroutes.md entry plus source route reference",
            signoff_role: "engineering owner",
        },
        CustomerReleaseBlocker {
            blocker_key: "broken_auth",
            owner: "security owner",
            condition: "authenticated session, CSRF, idempotency, permission, or stable authorization error behavior fails",
            required_evidence: "GET /api/auth/session result, affected route, status, stable error code, and sanitized correlation evidence",
            signoff_role: "security owner",
        },
        CustomerReleaseBlocker {
            blocker_key: "tenant_isolation_failure",
            owner: "security owner",
            condition: "customer list, detail, contacts, locations, import, export, merge, audit, or profile route leaks cross-company data",
            required_evidence: "company-scope check, attempted cross-company id or filter, stable error, and sanitized correlation evidence",
            signoff_role: "security owner",
        },
        CustomerReleaseBlocker {
            blocker_key: "unsafe_migrations",
            owner: "database owner",
            condition: "customer migration lacks manifest coverage, rollback classification, restore-point evidence, or compatibility review",
            required_evidence: "migration manifest, rollback classification, restore-point note, and schema compatibility signoff",
            signoff_role: "database owner",
        },
        CustomerReleaseBlocker {
            blocker_key: "demo_data",
            owner: "qa owner",
            condition: "customer screens, API responses, imports, exports, or smoke evidence contain demo records, placeholder rows, or fake fallbacks",
            required_evidence: "affected route, row count, no-placeholder rerun evidence, and owner remediation note",
            signoff_role: "qa owner",
        },
        CustomerReleaseBlocker {
            blocker_key: "missing_audit",
            owner: "compliance owner",
            condition: "customer create, update, archive, restore, import, export, merge, credit, billing, or EDI/API profile action lacks audit evidence",
            required_evidence: "route, actor, company-safe label, before/after state where allowed, reason, and correlation id",
            signoff_role: "compliance owner",
        },
        CustomerReleaseBlocker {
            blocker_key: "broken_permissions",
            owner: "security owner",
            condition: "customer controls, API routes, billing fields, credit fields, export, merge, archive, restore, or profile actions ignore permissions",
            required_evidence: "permission matrix row, visible control state, API status, stable error, and redaction evidence",
            signoff_role: "security owner",
        },
        CustomerReleaseBlocker {
            blocker_key: "broken_export_redaction",
            owner: "finance owner",
            condition: "customer export, detail, billing, or credit evidence exposes restricted financial, billing, or credit values without permission",
            required_evidence: "permission set, redacted-field list, export route, row count, and no restricted values in sanitized evidence",
            signoff_role: "finance owner",
        },
        CustomerReleaseBlocker {
            blocker_key: "failed_smoke_checks",
            owner: "qa owner",
            condition: "post-deploy smoke fails authenticated session, customer list, customer detail, contacts and locations, or permission-gated billing and credit checks",
            required_evidence: "scripts/customers-post-deploy-smoke.ps1 result, failed check key, route, status, role, and correlation evidence",
            signoff_role: "qa owner",
        },
    ]
}

fn customer_route_documentation_entries() -> &'static [CustomerRouteDocumentationEntry] {
    &[
        CustomerRouteDocumentationEntry {
            route: "/customers",
            route_kind: "browser",
            request_fields: "query filters status, owner, credit_status, setup_state, edi_state, document_state, risk_state, segment, saved_view, q, limit, cursor, sort",
            response_fields: "customer directory, filters, pagination, inspector entry points, safe empty and unavailable states",
            permissions: "authenticated session with search.network or customer permissions surfaced by GET /api/auth/session",
            stable_errors: "not applicable for browser-owned route; API errors render customer_operator_error_message",
            audit_requirement: "no audit for read-only browser navigation",
            dependencies: "GET /api/auth/session, GET /api/customers, GET /api/customers/:id",
        },
        CustomerRouteDocumentationEntry {
            route: "/customers?selected_id={customer_id}",
            route_kind: "browser",
            request_fields: "selected_id plus directory filters",
            response_fields: "selected customer detail tabs for profile, contacts, locations, portal_impersonation_sessions, api_subscriptions, billing, documents, service, tenders, contracts, activity, and audit",
            permissions: "authenticated session with search.network and field-level billing or credit permissions",
            stable_errors: "not_found, customer_permission_denied, customer_cross_company_forbidden, customer_query_failed, customer_portal_impersonation_query_failed, customer_api_subscriptions_query_failed",
            audit_requirement: "no audit for read-only selection; mutations inside tabs audit their API route",
            dependencies: "GET /api/customers, GET /api/customers/:id, tab-specific customer routes",
        },
        CustomerRouteDocumentationEntry {
            route: "/customers?status=archived",
            route_kind: "browser",
            request_fields: "status=archived plus directory filters",
            response_fields: "Customer Archive list, blocked new-load state, restore action state",
            permissions: "authenticated session with search.network; restore requires customers.admin or search.admin",
            stable_errors: "not_found, customer_permission_denied, customer_query_failed",
            audit_requirement: "restore action writes PATCH /api/customers/:id/restore audit evidence",
            dependencies: "GET /api/customers, GET /api/customers/:id, PATCH /api/customers/:id/restore",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers",
            route_kind: "api",
            request_fields: "q, status, owner, credit_status, setup_state, edi_state, document_state, risk_state, segment, saved_view, limit, cursor, sort",
            response_fields: "customers[], next_cursor, limit, sort, operational row fields, redacted billing and credit summaries where required",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, customer_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customers table, contacts, locations, billing, documents, service, tender, risk, and task summaries",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "customer, contacts, locations, hierarchy, portal_access, portal_impersonation_sessions, api_subscriptions, communication_preferences, communication_templates, notification_consents, account_health, churn_risk, compliance_records, carrier_insurance_requirements, carrier_compliance_requirements, scorecard, margin_policy, lane_profitability, lane_history, lane_preferences, carrier_preferences, blocked_carriers, commodity_profile, restricted_commodities, change_approval_matrix, operational_playbook, knowledge_base_attachments, stale_data_reviews, data_ownership_labels, claims, invoice_disputes, service_failures, notification_audit, automation_rules, approval_workflows, master_data_governance, relationship_roles, segments, field_change_history, external_identifiers, privacy_classifications, load_defaults, onboarding_checklist_templates, offboarding_workflow, billing_rules, document_requirements, service_rules, tender_rules, contracts, activity, task_summary, risk_summary, data_quality_issues",
            permissions: "authenticated session, company scope, search.network, field-level billing, credit, sensitive carrier notes, and notification content permissions",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_query_failed, customer_portal_impersonation_query_failed, customer_api_subscriptions_query_failed, customer_carrier_insurance_requirements_query_failed, customer_carrier_compliance_requirements_query_failed, customer_communication_templates_query_failed, customer_notification_consents_query_failed, customer_onboarding_checklist_templates_query_failed, customer_offboarding_workflows_query_failed, customer_scorecard_query_failed, customer_margin_policy_query_failed, customer_lane_profitability_query_failed, customer_lane_history_query_failed, customer_lane_preferences_query_failed, customer_carrier_preferences_query_failed, customer_blocked_carriers_query_failed, customer_commodity_profile_query_failed, customer_restricted_commodities_query_failed, customer_change_approval_matrix_query_failed, customer_operational_playbook_query_failed, customer_knowledge_base_attachments_query_failed, customer_stale_data_reviews_query_failed, customer_data_ownership_labels_query_failed, customer_claims_query_failed, customer_invoice_disputes_query_failed, customer_service_failures_query_failed, customer_notifications_query_failed, customer_automation_rules_query_failed, customer_approval_workflows_query_failed, customer_governance_query_failed, customer_relationship_roles_query_failed, customer_segments_query_failed, customer_change_history_query_failed, customer_external_identifiers_query_failed, customer_privacy_classification_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer profile tables, customer portal impersonation sessions, customer API subscriptions, customer communication templates, customer notification consents, customer account health from scorecards, claims, invoice disputes, service failures, notification audit, setup quality, and volume trend, customer churn risk from declining volume, poor service, disputes, claims, failed tenders, account inactivity, and account owner tasks, financial lane profitability from loads, claims, disputes, pricing workflows, and contracts, customer lane history from loads, load events, service failures, Loads links, Contracts links, and active and inactive lanes, customer lane preferences from customer_lane_preferences with New Load conflicts, tender conflicts, preferred lanes, restricted lanes, preferred equipment, service expectations, and special instructions, customer carrier preferences from customer_carrier_preferences with preferred carriers, backup carriers, customer-specific carrier notes, sensitive carrier notes, and carrier assignment conflicts, customer blocked carriers from customer_blocked_carriers with blocked carriers, reason, effective date, expiration date, approver, authorized override, and assignment blockers, customer commodity profile from customer_commodity_profiles with common commodities, handling requirements, temperature requirements, hazmat state, value risk, packaging notes, New Load defaults, carrier compliance links, and document requirements, customer restricted commodities from customer_restricted_commodities with prohibited commodities, restricted commodity handling rules, New Load block or warn decisions, approval requirements, and overrides, customer change approval matrix from customer_change_approval_matrix with change type, customer segment, risk level, field sensitivity, owner routing, approval queues, and unauthorized approval prevention, customer operational playbook from customer_operational_playbooks with dispatch instructions, escalation rules, after-hours process, facility quirks, document process, billing process, exception handling, and permission-gated sensitive instructions, customer knowledge base attachments from customer_knowledge_base_attachments with SOPs, contracts, routing guides, onboarding docs, compliance docs, customer instructions, Documents links, and permission-gated sensitive attachments, customer stale data reviews from customer_stale_data_reviews for profile, contacts, billing rules, service rules, locations, and contracts with account owner routing, review completion, next review date, stale data state, and audit review outcomes, customer data ownership labels from customer_data_ownership_labels with accountable owner group, supporting owner groups, task queue, approval queue, data quality queue, and audit routing, customer carrier insurance requirements, customer carrier compliance requirements, customer onboarding checklist templates, customer offboarding workflows, customer scorecards, claims, invoice disputes, service failures, customer notification audit, customer automation rules, customer approval workflows, customer master data governance, customer external identifiers, customer privacy classifications, and related customer-owned sections",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers",
            route_kind: "api",
            request_fields: "legal name, status, contacts, locations, billing, service, tender, contract, owner, setup profile, idempotency-key",
            response_fields: "customer and changed_fields",
            permissions: "customers.create, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "missing_customer_name, invalid_customer_status, duplicate_customer_name, customer_permission_denied, customer_cross_company_forbidden",
            audit_requirement: "customer_create audit with actor, company, customer id, changed fields, idempotency key, and correlation id",
            dependencies: "customers table, duplicate check, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "PATCH /api/customers/:id",
            route_kind: "api",
            request_fields: "profile, status, owner, contact, billing-safe profile, service profile, idempotency-key",
            response_fields: "customer and changed_fields",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_update_no_changes, invalid_customer_status, customer_permission_denied, customer_cross_company_forbidden",
            audit_requirement: "customer_update audit with before and after values, changed fields, idempotency key, and correlation id",
            dependencies: "customers table, company scope, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/contacts",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "contacts[]",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_contacts_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and contacts table",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/:id/contacts",
            route_kind: "api",
            request_fields: "name, email, phone, role, preferred_communication_method, inactive, do_not_contact, idempotency-key",
            response_fields: "contact",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_contact, customer_permission_denied, customer_contact_create_failed, customer_contact_create_audit_failed",
            audit_requirement: "customer_contact_create audit with contact profile flags, idempotency key, and correlation id",
            dependencies: "customer existence check, contacts table, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "PATCH /api/customers/:id/contacts/:contact_id",
            route_kind: "api",
            request_fields: "contact fields, inactive, do_not_contact, idempotency-key",
            response_fields: "contact and changed_fields",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_contact, customer_permission_denied, customer_contact_update_failed, customer_contact_update_audit_failed",
            audit_requirement: "customer_contact_update audit with before and after values",
            dependencies: "customer existence check, contacts table, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/locations",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "locations[]",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_locations_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and customer locations",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/:id/locations",
            route_kind: "api",
            request_fields: "facility name, address, city, state, postal_code, country, timezone, contacts, instructions, idempotency-key",
            response_fields: "location",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_address, customer_permission_denied, customer_location_create_failed, customer_location_create_audit_failed",
            audit_requirement: "customer_location_create audit with location profile, idempotency key, and correlation id",
            dependencies: "customer existence check, locations/customer locations, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "PATCH /api/customers/:id/locations/:location_id",
            route_kind: "api",
            request_fields: "location profile fields, address fields, instructions, idempotency-key",
            response_fields: "location and changed_fields",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_address, customer_permission_denied, customer_location_update_failed, customer_location_update_audit_failed",
            audit_requirement: "customer_location_update audit with before and after values",
            dependencies: "customer existence check, locations/customer locations, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/billing-rules",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "billing_rules with restricted values redacted without permission",
            permissions: "customers.billing, customers.admin, or search.admin for restricted billing fields",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_billing_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and billing rules",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/billing-rules",
            route_kind: "api",
            request_fields: "payment terms, invoice delivery, billing contact, billing notes, idempotency-key",
            response_fields: "billing_rules and changed_fields",
            permissions: "customers.billing, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_billing_rule, customer_permission_denied, customer_billing_update_failed, customer_billing_update_audit_failed",
            audit_requirement: "customer_billing_rules_update audit with redacted before and after values",
            dependencies: "customer existence check, billing rules table, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/load-defaults",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "load_defaults with mode, equipment, commodity, temperature, reference, insurance, special-instruction, and override controls",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_load_defaults_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and customer_load_defaults",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/load-defaults",
            route_kind: "api",
            request_fields: "default mode, equipment, commodity, temperature range, reference requirements, insurance requirements, special instructions, override requirement, idempotency-key",
            response_fields: "load_defaults and changed_fields",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_default_mode, invalid_customer_temperature_range, invalid_customer_load_reference_requirement, customer_permission_denied, customer_load_defaults_update_failed, customer_load_defaults_audit_failed",
            audit_requirement: "customer_load_defaults_update audit with before and after values",
            dependencies: "customer existence check, customer_load_defaults table, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/lane-preferences",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "lane_preferences with preferred lanes, restricted lanes, preferred equipment, service expectations, special instructions, New Load conflict summary, and tender conflict summary",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_lane_preferences_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and customer_lane_preferences",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/lane-preferences",
            route_kind: "api",
            request_fields: "preferred lanes, restricted lanes, preferred equipment, service expectations, special instructions, apply-to-New-Load flag, apply-to-tender flag, idempotency-key",
            response_fields: "lane_preferences and changed_fields",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_lane_preference, too_many_customer_lane_preferences, customer_permission_denied, customer_lane_preferences_update_failed, customer_lane_preferences_audit_failed",
            audit_requirement: "customer_lane_preferences_update audit with before and after preference snapshots and changed fields",
            dependencies: "customer existence check, customer_lane_preferences table, New Load conflict checks, tender conflict checks, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/carrier-preferences",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "carrier_preferences with preferred carriers, backup carriers, customer-specific carrier notes, sensitive carrier notes, assignment instructions, and carrier assignment conflict summary",
            permissions: "authenticated session, company scope, search.network; sensitive carrier notes require customers.carrier_preferences.sensitive, customers.admin, or search.admin",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_carrier_preferences_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and customer_carrier_preferences",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/carrier-preferences",
            route_kind: "api",
            request_fields: "preferred carrier ids, backup carrier ids, customer-specific carrier notes, sensitive carrier notes, assignment instructions, apply-to-assignment flag, idempotency-key",
            response_fields: "carrier_preferences and changed_fields",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1; sensitive carrier notes require customers.carrier_preferences.sensitive, customers.admin, or search.admin",
            stable_errors: "not_found, invalid_customer_carrier_preference, too_many_customer_carrier_preferences, customer_permission_denied, customer_carrier_preference_sensitive_forbidden, customer_carrier_preferences_update_failed, customer_carrier_preferences_audit_failed",
            audit_requirement: "customer_carrier_preferences_update audit with preferred carriers, backup carriers, customer-specific carrier notes, changed fields, and sensitive-note presence only",
            dependencies: "customer existence check, customer_carrier_preferences table, carrier assignment checks, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/blocked-carriers",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "blocked_carriers with carrier id, reason, effective date, expiration date, approver, override policy, override reason, notes, and assignment blocked state",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_blocked_carriers_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and customer_blocked_carriers",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/blocked-carriers",
            route_kind: "api",
            request_fields: "blocked carriers with carrier id, reason, effective date, expiration date, approver user id, override allowed flag, override reason, notes, idempotency-key",
            response_fields: "blocked_carriers",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_blocked_carrier_reason, missing_customer_blocked_carrier_approver, missing_customer_blocked_carrier_override_reason, invalid_customer_blocked_carrier, invalid_customer_blocked_carrier_date_range, duplicate_customer_blocked_carrier, too_many_customer_blocked_carriers, customer_permission_denied, customer_blocked_carriers_update_failed, customer_blocked_carriers_audit_failed",
            audit_requirement: "customer_blocked_carriers_update audit with before and after blocks, blocker counts, override counts, approvers, and authorized override evidence",
            dependencies: "customer existence check, customer_blocked_carriers table, carrier assignment blocker checks, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/commodity-profile",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "commodity_profile with common commodities, handling requirements, temperature requirements, hazmat state, value risk, packaging notes, New Load defaults, carrier compliance links, and document requirements",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_commodity_profile_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and customer_commodity_profiles",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/commodity-profile",
            route_kind: "api",
            request_fields: "common commodities, handling requirements, temperature range, hazmat flag, high-value risk flag, packaging notes, carrier compliance requirement keys, document requirement types, apply-to-New-Load flag, idempotency-key",
            response_fields: "commodity_profile",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_commodity_profile, invalid_customer_commodity_temperature_range, too_many_customer_commodity_profile_values, customer_permission_denied, customer_commodity_profile_update_failed, customer_commodity_profile_audit_failed",
            audit_requirement: "customer_commodity_profile_update audit with before and after profile snapshots, New Load default evidence, carrier compliance links, and document requirement links",
            dependencies: "customer existence check, customer_commodity_profiles table, New Load default helpers, customer carrier compliance requirements, document requirements, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/restricted-commodities",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "restricted_commodities with prohibited commodities, restricted commodity handling rules, active state, New Load decision, approval requirement, approver, and override controls",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_restricted_commodities_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and customer_restricted_commodities",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/restricted-commodities",
            route_kind: "api",
            request_fields: "restricted commodities with commodity name, restriction type, handling rule, effective date, expiration date, approval required, approver role, override allowed, override reason required, notes, idempotency-key",
            response_fields: "restricted_commodities",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_restricted_commodity_name, missing_customer_restricted_commodity_handling_rule, missing_customer_restricted_commodity_approver, invalid_customer_restricted_commodity_type, invalid_customer_restricted_commodity_date_range, duplicate_customer_restricted_commodity, too_many_customer_restricted_commodities, customer_permission_denied, customer_restricted_commodities_update_failed, customer_restricted_commodities_audit_failed",
            audit_requirement: "customer_restricted_commodities_update audit with before and after rules, New Load decisions, approval counts, and override evidence",
            dependencies: "customer existence check, customer_restricted_commodities table, New Load block and warning checks, approval override controls, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/change-approval-matrix",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "change_approval_matrix with change type, customer segment, risk level, field sensitivity, approver, approver user, approval queue, active state, sort order, notes, and unauthorized approval controls",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_change_approval_matrix_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_change_approval_matrix, approval requests, owner routing, and unauthorized approval prevention",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/change-approval-matrix",
            route_kind: "api",
            request_fields: "approval matrix rules with change type, customer segment, risk level, field sensitivity, approver role, approver user id, approval queue, active flag, sort order, notes, idempotency-key",
            response_fields: "change_approval_matrix",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_change_approval_matrix_approver, invalid_customer_change_approval_matrix_risk, invalid_customer_change_approval_matrix_sensitivity, duplicate_customer_change_approval_matrix_rule, too_many_customer_change_approval_matrix_rules, customer_permission_denied, customer_change_approval_matrix_update_failed, customer_change_approval_matrix_audit_failed, customer_change_approval_matrix_unauthorized_approval",
            audit_requirement: "customer_change_approval_matrix_update audit with before and after rules, approvers, approval queues, owner routing, and unauthorized approval prevention evidence",
            dependencies: "customer existence check, customer_change_approval_matrix table, approval request routing, unauthorized approval prevention, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/operational-playbook",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "operational_playbook with dispatch instructions, escalation rules, after-hours process, facility quirks, document process, billing process, exception handling, and permission-gated sensitive instructions",
            permissions: "authenticated session, company scope, search.network; sensitive instructions require customers.operational_playbook.sensitive, customers.admin, or search.admin",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_operational_playbook_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_operational_playbooks, and permission-gated sensitive instructions",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/operational-playbook",
            route_kind: "api",
            request_fields: "dispatch instructions, escalation rules, after-hours process, facility quirks, document process, billing process, exception handling, sensitive instructions, idempotency-key",
            response_fields: "operational_playbook",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1; sensitive instructions require customers.operational_playbook.sensitive, customers.admin, or search.admin",
            stable_errors: "not_found, missing_customer_operational_playbook_fields, too_many_customer_operational_playbook_chars, customer_permission_denied, customer_operational_playbook_sensitive_forbidden, customer_operational_playbook_update_failed, customer_operational_playbook_audit_failed",
            audit_requirement: "customer_operational_playbook_update audit with before and after playbook snapshots, process fields, sensitive-instruction presence only, and permission-gate evidence",
            dependencies: "customer existence check, customer_operational_playbooks table, sensitive instruction permission gate, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/knowledge-base-attachments",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "knowledge_base_attachments with SOPs, contracts, routing guides, onboarding docs, compliance docs, customer instructions, Documents links, labels, notes, and permission-gated sensitive attachments",
            permissions: "authenticated session, company scope, search.network; sensitive attachments require customers.knowledge_base_attachments.sensitive, customers.admin, or search.admin",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_knowledge_base_attachments_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_knowledge_base_attachments, Documents, and permission-gated sensitive attachments",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/knowledge-base-attachments",
            route_kind: "api",
            request_fields: "knowledge base attachments with document id, attachment type, label, notes, sensitive flag, idempotency-key",
            response_fields: "knowledge_base_attachments",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1; sensitive attachments require customers.knowledge_base_attachments.sensitive, customers.admin, or search.admin",
            stable_errors: "not_found, customer_knowledge_base_attachment_document_not_found, invalid_customer_knowledge_base_attachment_type, duplicate_customer_knowledge_base_attachment, too_many_customer_knowledge_base_attachments, customer_permission_denied, customer_knowledge_base_attachment_sensitive_forbidden, customer_knowledge_base_attachments_update_failed, customer_knowledge_base_attachments_audit_failed",
            audit_requirement: "customer_knowledge_base_attachments_update audit with before and after attachment snapshots, Documents links, attachment type counts, sensitive attachment counts, and permission-gate evidence",
            dependencies: "customer existence check, customer_knowledge_base_attachments table, Documents scope validation, document_links, sensitive attachment permission gate, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/stale-data-reviews",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "stale_data_reviews for profile, contacts, billing rules, service rules, locations, and contracts with account owner routing, review completion, next review date, policy flags, and stale data state",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_stale_data_reviews_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and customer_stale_data_reviews",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/stale-data-reviews",
            route_kind: "api",
            request_fields: "stale_data_reviews with customer section, account owner user or group, review status, last reviewed date, next review date, review completion date, completion notes, source updated date, idempotency-key",
            response_fields: "stale_data_reviews",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_stale_data_review_section, invalid_customer_stale_data_review_date, missing_customer_stale_data_review_owner, duplicate_customer_stale_data_review, too_many_customer_stale_data_reviews, customer_permission_denied, customer_stale_data_reviews_update_failed, customer_stale_data_reviews_audit_failed",
            audit_requirement: "customer_stale_data_reviews_update audit with before and after review snapshots, account owner routing, review completion, next review date, stale sections, and policy flags",
            dependencies: "customer existence check, customer_stale_data_reviews table, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/data-ownership-labels",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "data_ownership_labels with customer section, accountable owner group, supporting owner groups, task queue, approval queue, data quality queue, escalation owner group, audit owner group, notes, and active state",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_data_ownership_labels_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and customer_data_ownership_labels",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/data-ownership-labels",
            route_kind: "api",
            request_fields: "data_ownership_labels with customer section, accountable owner group, supporting owner groups, task queue, approval queue, data quality queue, escalation owner group, audit owner group, notes, active state, idempotency-key",
            response_fields: "data_ownership_labels",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_data_ownership_section, missing_customer_data_ownership_owner_group, duplicate_customer_data_ownership_label, too_many_customer_data_ownership_labels, customer_permission_denied, customer_data_ownership_labels_update_failed, customer_data_ownership_labels_audit_failed",
            audit_requirement: "customer_data_ownership_labels_update audit with before and after ownership labels, accountable owner group, task queue, approval queue, data quality queue, audit owner group, and active label counts",
            dependencies: "customer existence check, customer_data_ownership_labels table, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/onboarding-checklist-templates",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "onboarding checklist templates with customer type, segment key, active state, items, owner, due offset, generated task id, completion state",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_onboarding_checklist_templates_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_onboarding_checklist_templates, customer_onboarding_checklist_items, generated customer tasks",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/onboarding-checklist-templates",
            route_kind: "api",
            request_fields: "templates with name, customer type, segment key, active state, items, item key, title, task type, queue, owner user id, due offset days, required state, sort order, idempotency-key",
            response_fields: "onboarding checklist templates",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_onboarding_checklist_template_name, missing_customer_onboarding_checklist_item_title, duplicate_customer_onboarding_checklist_template, duplicate_customer_onboarding_checklist_item, too_many_customer_onboarding_checklist_templates, too_many_customer_onboarding_checklist_items, invalid_customer_onboarding_checklist_due_offset, invalid_customer_task_type, invalid_customer_task_queue, customer_permission_denied, customer_onboarding_checklist_templates_update_failed, customer_onboarding_checklist_templates_audit_failed",
            audit_requirement: "customer_onboarding_checklist_templates_update audit with before/after templates, item counts, owner counts, created task counts, and completed item counts",
            dependencies: "customer existence check, customer_onboarding_checklist_templates, customer_onboarding_checklist_items, customer audit, CSRF, idempotency, customer tasks",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/:id/onboarding-checklist-templates/apply",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "templates, created_tasks, open_task_count",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_permission_denied, customer_onboarding_checklist_templates_apply_failed, customer_onboarding_checklist_templates_query_failed, customer_onboarding_checklist_templates_audit_failed",
            audit_requirement: "customer_onboarding_checklist_templates_apply audit with generated task counts and completion state",
            dependencies: "customer existence check, active onboarding checklist templates, checklist items, customer tasks, customer audit, CSRF",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/offboarding",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "offboarding workflow with state, reason, owner, effective_date, open load review, open invoice review, document retention review, portal access removal, and blockers",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_offboarding_workflows_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "customer existence check, customer_offboarding_workflows, loads, invoices, customer_portal_users",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/offboarding",
            route_kind: "api",
            request_fields: "state, reason, owner_user_id, effective_date, open_load_review_completed, open_invoice_review_completed, document_retention_review_completed, portal_access_removed, idempotency-key",
            response_fields: "offboarding workflow and blockers",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_offboarding_reason, missing_customer_offboarding_effective_date, invalid_customer_offboarding_state, customer_offboarding_blocked, customer_permission_denied, customer_offboarding_update_failed, customer_offboarding_audit_failed",
            audit_requirement: "customer_offboarding_update audit with before and after workflow, review flags, blocker count, owner, effective date, and portal access removal evidence",
            dependencies: "customer existence check, customer_offboarding_workflows, loads, invoices, customer_portal_users, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/sla-calendars",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "customer and location SLA calendars with timezone, business hours, weekends, holidays, quiet hours, emergency contact windows, inheritance, and Tracking/Tasks/tender SLA targets",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_sla_calendars_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_sla_calendars table, customer locations",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/sla-calendars",
            route_kind: "api",
            request_fields: "calendars with location id, scope, timezone, business_hours, weekend_days, holiday_dates, quiet_hours, emergency_contact_windows, inheritance flag, Tracking/Tasks/tender SLA flags, notes, idempotency-key",
            response_fields: "sla_calendars and changed_fields",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_sla_calendar_scope, invalid_customer_sla_calendar_scope, missing_customer_sla_calendar_timezone, invalid_customer_sla_calendar_timezone, invalid_customer_sla_business_hours, invalid_customer_sla_weekend_days, invalid_customer_sla_holiday_dates, invalid_customer_sla_quiet_hours, invalid_customer_sla_emergency_contact_window, invalid_customer_sla_calendar_inheritance, customer_sla_calendar_location_not_found, too_many_customer_sla_calendars, customer_permission_denied, customer_sla_calendars_update_failed, customer_sla_calendars_audit_failed",
            audit_requirement: "customer_sla_calendars_update audit with before/after calendars, location ids, inheritance, and Tracking/Tasks/tender SLA link evidence",
            dependencies: "customer existence check, customer_sla_calendars table, customer locations, Tracking SLA timers, Tasks SLA calendars, tender response SLA rules, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/:id/holiday-calendar-import/preview",
            route_kind: "api",
            request_fields: "import name, timezone, source calendar active state, customer and location holidays, row active state, location id, date, label",
            response_fields: "customer_holiday_calendar_import preview with accepted rows, rejected rows, duplicate dates, invalid dates, timezone conflicts, inactive calendars, customer holiday count, and location holiday count",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_holiday_calendar_import_timezone, invalid_customer_holiday_calendar_import_timezone, invalid_customer_holiday_calendar_import_date, duplicate_customer_holiday_calendar_import_date, customer_holiday_calendar_timezone_conflict, customer_holiday_calendar_inactive, customer_holiday_calendar_location_not_found, too_many_customer_holiday_calendar_import_rows, customer_holiday_calendar_import_preview_failed",
            audit_requirement: "Preview changes before import; read-only preview does not mutate calendars",
            dependencies: "customer existence check, customer_sla_calendars table, customer locations",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/:id/holiday-calendar-import",
            route_kind: "api",
            request_fields: "import name, timezone, source calendar active state, accepted customer and location holidays, row active state, location id, date, label, idempotency-key",
            response_fields: "updated sla_calendars and customer_holiday_calendar_import preview",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_holiday_calendar_import_timezone, invalid_customer_holiday_calendar_import_timezone, invalid_customer_holiday_calendar_import_date, duplicate_customer_holiday_calendar_import_date, customer_holiday_calendar_timezone_conflict, customer_holiday_calendar_inactive, customer_holiday_calendar_location_not_found, too_many_customer_holiday_calendar_import_rows, customer_holiday_calendar_import_failed, customer_holiday_calendar_import_audit_failed",
            audit_requirement: "customer_holiday_calendar_import_execute audit with before/after calendars, customer and location holidays, duplicate dates, invalid dates, timezone conflicts, inactive calendars, idempotency key, and correlation id. Audit imported calendar changes.",
            dependencies: "customer existence check, customer_sla_calendars table, customer_holiday_calendar_imports table, customer locations, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/data-retention-policy",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "customer_data_retention_policy with retention periods for profile, contacts, locations, documents, notes, audit, api_events, and portal_users, legal hold overrides, and purge eligibility",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_data_retention_policy_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and customer_data_retention_policies",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/data-retention-policy",
            route_kind: "api",
            request_fields: "retention rules, retention_period_days, global and category legal_hold_override, purge policy, notes, idempotency-key",
            response_fields: "customer_data_retention_policy with computed purge_eligible_after, purge_blocked_reason, legal hold overrides, and purge eligibility",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_data_retention_period, missing_customer_data_retention_category, invalid_customer_data_retention_category, duplicate_customer_data_retention_category, customer_data_retention_legal_hold_override_required, too_many_customer_data_retention_rules, customer_data_retention_policy_update_failed, customer_data_retention_policy_audit_failed",
            audit_requirement: "customer_data_retention_policy_update audit with before/after retention periods, legal hold overrides, purge eligibility, idempotency key, and correlation id",
            dependencies: "customer existence check, customer_data_retention_policies, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/:id/purge/preview",
            route_kind: "api",
            request_fields: "customer id path parameter and idempotency-key",
            response_fields: "customer_purge_workflow preview with retention eligibility, legal hold, active operational references, affected records before purge, blockers, and purge decisions",
            permissions: "customers.admin or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_purge_admin_required, customer_purge_preview_failed, customer_purge_audit_failed",
            audit_requirement: "customer_purge_previewed audit with affected records before purge, active operational references, retention eligibility, legal hold, blockers, idempotency key, and correlation id",
            dependencies: "customer existence check, customer_data_retention_policies, customer_compliance_records, loads, invoices, tasks, customer portal users, customer_purge_workflows, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/:id/purge",
            route_kind: "api",
            request_fields: "reason, confirm=true, idempotency-key",
            response_fields: "customer_purge_workflow executed or blocked decision with retention eligibility, legal hold, active operational references, affected records before purge, blockers, and purge decisions",
            permissions: "customers.admin or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_purge_admin_required, customer_purge_reason_required, customer_purge_confirmation_required, customer_purge_retention_not_eligible, customer_purge_legal_hold_active, customer_purge_active_references, customer_purge_execute_failed, customer_purge_audit_failed",
            audit_requirement: "customer_purge_executed or customer_purge_blocked audit with affected records before purge, active operational references, retention eligibility, legal hold, blockers, idempotency key, and correlation id",
            dependencies: "customer existence check, customer_data_retention_policies, customer_compliance_records, loads, invoices, tasks, customer portal users, customer_purge_workflows, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/portal-access",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "portal users linked to the customer with visible loads, documents, invoices, tenders, and tracking flags",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_portal_access_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and customer_portal_users",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/portal-access",
            route_kind: "api",
            request_fields: "portal users with email, display name, status, visible loads, documents, invoices, tenders, tracking, notes, idempotency-key",
            response_fields: "portal users",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_portal_user_email, duplicate_customer_portal_user_email, invalid_customer_portal_user_status, customer_permission_denied, customer_portal_access_update_failed, customer_portal_access_audit_failed",
            audit_requirement: "customer_portal_access_update audit with before and after values",
            dependencies: "customer existence check, customer_portal_users table, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/:id/portal-impersonation/start",
            route_kind: "api",
            request_fields: "target_portal_user_id, reason, optional allow_mutation",
            response_fields: "portal impersonation session, target portal user, mutation_allowed",
            permissions: "elevated permission customers.portal_impersonation, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_portal_impersonation_reason, missing_customer_portal_impersonation_target_user, customer_portal_impersonation_permission_denied, customer_portal_impersonation_mutation_not_allowed, customer_portal_impersonation_start_failed, customer_portal_impersonation_audit_failed",
            audit_requirement: "customer_portal_impersonation_start audit with actor, target user, reason, mutation_allowed, and correlation id",
            dependencies: "customer existence check, customer_portal_users, customer_portal_impersonation_sessions, customer audit, CSRF",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/:id/portal-impersonation/:session_id/end",
            route_kind: "api",
            request_fields: "optional end reason",
            response_fields: "ended portal impersonation session, target portal user, mutation_allowed",
            permissions: "elevated permission customers.portal_impersonation, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_portal_impersonation_permission_denied, customer_portal_impersonation_end_failed, customer_portal_impersonation_audit_failed",
            audit_requirement: "customer_portal_impersonation_end audit with actor, target user, reason, end state, and correlation id",
            dependencies: "customer existence check, customer_portal_impersonation_sessions, customer audit, CSRF",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/api-subscriptions",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "customer_api_subscriptions with endpoint, event types, status, owner, last delivery state, and redacted secret reference",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_api_subscriptions_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "customer existence check, customer_api_subscriptions, customer subscription redaction policy",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/api-subscriptions",
            route_kind: "api",
            request_fields: "subscriptions with endpoint, event types, status, owner_user_id, last_delivery_state, secret_ref, notes, idempotency-key",
            response_fields: "customer_api_subscriptions with secrets and tokens redacted",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_api_subscription_endpoint, invalid_customer_api_subscription_event_type, invalid_customer_api_subscription_status, duplicate_customer_api_subscription_endpoint, customer_api_subscription_secret_forbidden, too_many_customer_api_subscriptions, customer_permission_denied, customer_api_subscriptions_update_failed, customer_api_subscriptions_audit_failed",
            audit_requirement: "customer_api_subscriptions_update audit with before/after subscriptions, endpoint redaction, secret redaction, event types, status, owner, last delivery state, idempotency key, and correlation id",
            dependencies: "customer existence check, customer_api_subscriptions, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/reference-validation-patterns",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "customer_reference_validation_patterns with required reference names, regex patterns, length rules, uniqueness rules, effective dates, New Load and tender intake applicability, and operator-facing validation errors",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_reference_validation_patterns_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "customer existence check, customer_reference_validation_patterns",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/reference-validation-patterns",
            route_kind: "api",
            request_fields: "patterns with reference_name, regex_pattern, min_length, max_length, unique_per_load, required_for_new_load, required_for_tender_intake, effective_start_date, effective_end_date, operator_error_message, notes, idempotency-key",
            response_fields: "customer_reference_validation_patterns",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_reference_name, invalid_customer_reference_regex_pattern, invalid_customer_reference_length_rule, duplicate_customer_reference_name, invalid_customer_reference_effective_date_range, too_many_customer_reference_validation_patterns, customer_permission_denied, customer_reference_validation_patterns_update_failed, customer_reference_validation_patterns_audit_failed",
            audit_requirement: "customer_reference_validation_patterns_update audit with before/after patterns, required reference names, regex patterns, length rules, uniqueness rules, effective dates, New Load, tender intake, idempotency key, and correlation id",
            dependencies: "customer existence check, customer_reference_validation_patterns, New Load reference validation, tender intake reference validation, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/communication-preferences",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "communication preferences with contact, preferred channel, notification rules, quiet hours, escalation path, after-hours behavior, tracking update and task notification flags",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_communication_preferences_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_communication_preferences",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/communication-preferences",
            route_kind: "api",
            request_fields: "contact id, contact label, preferred channel, notification rules, quiet hours, timezone, escalation path, after-hours behavior, tracking updates, task notifications, inactive, do-not-contact, notes, idempotency-key",
            response_fields: "communication preferences",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_communication_contact, duplicate_customer_communication_contact, invalid_customer_communication_channel, invalid_customer_quiet_hours, invalid_customer_communication_rule, customer_permission_denied, customer_communication_preferences_update_failed, customer_communication_preferences_audit_failed",
            audit_requirement: "customer_communication_preferences_update audit with before and after values",
            dependencies: "customer existence check, customer_communication_preferences table, customer audit, CSRF, idempotency, Tracking customer updates, Tasks notifications",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/communication-templates",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "communication templates for tracking updates, tender responses, document requests, billing notices, and escalation notices with approval status, active state, merge fields, and restricted merge fields redacted where required",
            permissions: "authenticated session, company scope, search.network; restricted merge field content requires notification, billing, credit, invoice, or admin permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_communication_templates_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "customer existence check, customer_communication_templates, customer template redaction policy",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/communication-templates",
            route_kind: "api",
            request_fields: "templates with key, name, type, channel, subject, body, merge fields, restricted merge fields, approval status, active flag, notes, idempotency-key",
            response_fields: "communication templates",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1; restricted merge fields require notification, billing, credit, invoice, or admin permission",
            stable_errors: "not_found, missing_customer_communication_template_name, missing_customer_communication_template_body, invalid_customer_communication_template_type, invalid_customer_communication_channel, customer_communication_template_approval_required, customer_communication_template_restricted_field_forbidden, duplicate_customer_communication_template_key, too_many_customer_communication_templates, customer_permission_denied, customer_communication_templates_update_failed, customer_communication_templates_audit_failed",
            audit_requirement: "customer_communication_templates_update audit with before and after templates, approval status, active count, template type, restricted merge fields, idempotency key, and correlation id",
            dependencies: "customer existence check, customer_communication_templates, customer template redaction policy, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/notification-consents",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "notification_consents with email, SMS, portal, EDI, automated notifications, contact links, communication preferences, consent state, consent source, consented timestamp, revoked timestamp, and prevent sending state",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_notification_consents_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_notification_consents, contacts, customer_communication_preferences",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/notification-consents",
            route_kind: "api",
            request_fields: "consents with contact_id, communication_preference_id, notification_channel, consent_state, consent_source, consented_at, revoked_at, notes, idempotency-key",
            response_fields: "customer_notification_consents for email, SMS, portal, EDI, and automated notifications",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_notification_consent_contact, invalid_customer_notification_consent_channel, invalid_customer_notification_consent_state, duplicate_customer_notification_consent, too_many_customer_notification_consents, customer_notification_consent_missing, customer_notification_consent_revoked, customer_notification_consent_required, customer_permission_denied, customer_notification_consents_update_failed, customer_notification_consents_audit_failed",
            audit_requirement: "customer_notification_consents_update audit with before/after consent state, email, SMS, portal, EDI, automated notifications, communication preferences, revoked state, prevent sending evidence, idempotency key, and correlation id",
            dependencies: "customer existence check, customer_notification_consents, contacts, customer_communication_preferences, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/security-incidents",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "security_incidents with owner, severity, affected systems, status, resolution, portal users, API subscriptions, audit events, tasks, and permission-gated incident details",
            permissions: "authenticated session, company scope, search.network; incident details require customers.security_incidents, customers.admin, or search.admin",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_security_incidents_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "customer existence check, customer_security_incidents, customer portal users, customer_api_subscriptions, search audit events, customer tasks",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/security-incidents",
            route_kind: "api",
            request_fields: "incidents with incident key, title, owner, severity, affected systems, status, resolution, details, portal_user_ids, api_subscription_ids, audit_event_ids, task_ids, opened_at, resolved_at, notes, idempotency-key",
            response_fields: "customer_security_incidents with permission-gated details",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1; incident details require customers.security_incidents, customers.admin, or search.admin",
            stable_errors: "not_found, customer_security_incident_detail_forbidden, missing_customer_security_incident_title, invalid_customer_security_incident_severity, invalid_customer_security_incident_status, duplicate_customer_security_incident_key, too_many_customer_security_incidents, customer_permission_denied, customer_security_incidents_update_failed, customer_security_incidents_audit_failed",
            audit_requirement: "customer_security_incidents_update audit with before/after owner, severity, affected systems, status, resolution, linked portal users, API subscriptions, audit events, tasks, permission-gated details evidence, idempotency key, and correlation id",
            dependencies: "customer existence check, customer_security_incidents, customer portal users, customer_api_subscriptions, search audit events, customer tasks, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/compliance-records",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "compliance records with W-9, customer contract, insurance, tax exemption, data retention, legal hold, document link, expiration, and missing-required state",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_compliance_records_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_compliance_records, Documents links",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/compliance-records",
            route_kind: "api",
            request_fields: "document id, record type, status, document name, requirement label, effective date, expiration date, owner, insurance requirement, data retention requirement, legal hold, missing-required, notes, idempotency-key",
            response_fields: "compliance records",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_compliance_requirement, duplicate_customer_compliance_requirement, invalid_customer_compliance_record_type, invalid_customer_compliance_status, invalid_customer_compliance_date_range, customer_permission_denied, customer_compliance_records_update_failed, customer_compliance_records_audit_failed",
            audit_requirement: "customer_compliance_records_update audit with before and after values",
            dependencies: "customer existence check, customer_compliance_records table, Documents links, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/carrier-insurance-requirements",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "carrier insurance requirements with coverage type, minimum coverage amount, currency, required state, assignment validation, effective dates, blocker message, and notes",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_carrier_insurance_requirements_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_carrier_insurance_requirements table, carrier assignment compliance state used by Loads",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/carrier-insurance-requirements",
            route_kind: "api",
            request_fields: "requirements with coverage type, minimum coverage amount, currency, required flag, validate-before-assignment flag, effective date, expiration date, blocker message, notes, idempotency-key",
            response_fields: "carrier insurance requirements",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_carrier_insurance_coverage_type, invalid_customer_carrier_insurance_coverage_type, invalid_customer_carrier_insurance_amount, invalid_customer_carrier_insurance_date_range, duplicate_customer_carrier_insurance_requirement, too_many_customer_carrier_insurance_requirements, customer_permission_denied, customer_carrier_insurance_requirements_update_failed, customer_carrier_insurance_requirements_audit_failed",
            audit_requirement: "customer_carrier_insurance_requirements_update audit with before/after requirements and assignment blocker counts",
            dependencies: "customer existence check, customer_carrier_insurance_requirements table, customer audit, CSRF, idempotency, Loads carrier assignment blocker surface",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/carrier-compliance-requirements",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "carrier compliance requirements with onboarding, safety, document, equipment, and certification controls plus carrier/document links and override state",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_carrier_compliance_requirements_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_carrier_compliance_requirements table, carrier records, Documents links, Loads carrier assignment blocker surface",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/carrier-compliance-requirements",
            route_kind: "api",
            request_fields: "requirements with type, key, label, required flag, block-assignment flag, carrier id, document id, equipment type, certification type, effective dates, override state, blocker message, notes, idempotency-key",
            response_fields: "carrier compliance requirements",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_carrier_compliance_requirement_type, invalid_customer_carrier_compliance_requirement_type, missing_customer_carrier_compliance_requirement_key, missing_customer_carrier_compliance_requirement_label, duplicate_customer_carrier_compliance_requirement, too_many_customer_carrier_compliance_requirements, invalid_customer_carrier_compliance_date_range, missing_customer_carrier_compliance_override_reason, customer_permission_denied, customer_carrier_compliance_requirements_update_failed, customer_carrier_compliance_requirements_audit_failed",
            audit_requirement: "customer_carrier_compliance_requirements_update audit with before/after requirements, blocker counts, override counts, and carrier/document link counts",
            dependencies: "customer existence check, customer_carrier_compliance_requirements table, carrier records, Documents links, customer audit, CSRF, idempotency, Loads carrier assignment blocker surface",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/scorecard",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "scorecard with on-time pickup, on-time delivery, tender acceptance, claim rate, billing dispute rate, permission-gated revenue, permission-gated margin, shipment volume, service SLA, period, and financial_restricted state",
            permissions: "authenticated session, company scope, search.network; revenue and margin require customers.rates.read, customers.admin, or search.admin",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_scorecard_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_scorecards table, customer rate field permission",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/scorecard",
            route_kind: "api",
            request_fields: "period dates, pickup counts, delivery counts, tender counts, claim counts, billing dispute counts, margin amount, revenue amount, service SLA counts, shipment volume, notes, idempotency-key",
            response_fields: "calculated scorecard",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1; margin fields additionally require customers.rates.read, customers.admin, or search.admin",
            stable_errors: "not_found, invalid_customer_scorecard_period, invalid_customer_scorecard_count, invalid_customer_scorecard_revenue, customer_scorecard_financial_forbidden, customer_permission_denied, customer_scorecard_update_failed, customer_scorecard_audit_failed",
            audit_requirement: "customer_scorecard_update audit with before and after values",
            dependencies: "customer existence check, customer_scorecards table, customer rate field permission, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/margin-policy",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "margin policy with minimum margin, approval threshold, exception approver, effective dates, New Load enforcement, pricing workflow requirement, pricing review queue, notes, and financial_restricted state",
            permissions: "authenticated session, company scope, search.network; margin policy financial fields require customers.rates.read, customers.admin, or search.admin",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_margin_policy_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_margin_policies table, customer rate field permission, New Load pricing workflow",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/margin-policy",
            route_kind: "api",
            request_fields: "minimum margin, approval threshold, exception approver, effective date, expiration date, New Load enforcement flag, pricing workflow required flag, pricing review queue, notes, idempotency-key",
            response_fields: "margin policy",
            permissions: "customers.rates.read, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_margin_policy_approver, invalid_customer_margin_policy_margin, invalid_customer_margin_policy_threshold, invalid_customer_margin_policy_date_range, invalid_customer_task_queue, customer_margin_policy_forbidden, customer_permission_denied, customer_margin_policy_update_failed, customer_margin_policy_audit_failed",
            audit_requirement: "customer_margin_policy_update audit with before/after policy and margin exception controls",
            dependencies: "customer existence check, customer_margin_policies table, customer audit, CSRF, idempotency, New Load route POST /api/loadboard/loads, pricing-review workflow POST /api/loadboard/loads/tenders/:tender_id/pricing-review",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/claims",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "claims linked to customer, load, document, invoice, and task records with status, owner, permission-gated amount, due date, cause, and resolution",
            permissions: "authenticated session, company scope, search.network; amount requires customer invoice, billing, accounting, admin, or search accounting permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_claims_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_claims table, loads, documents, invoices, tasks, financial field permission",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/claims",
            route_kind: "api",
            request_fields: "claim number, status, owner, amount, due date, cause, resolution, notes, linked load id, document id, invoice id, task id, idempotency-key",
            response_fields: "claims",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1; amount fields additionally require customer invoice, billing, accounting, admin, or search accounting permission",
            stable_errors: "not_found, missing_customer_claim_number, duplicate_customer_claim_number, invalid_customer_claim_status, invalid_customer_claim_amount, too_many_customer_claims, customer_claim_financial_forbidden, customer_permission_denied, customer_claims_update_failed, customer_claims_audit_failed",
            audit_requirement: "customer_claims_update audit with before and after values",
            dependencies: "customer existence check, customer_claims table, loads, documents, invoices, tasks, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/invoice-disputes",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "invoice disputes linked to customer invoice and task records with reason, owner, permission-gated amount, status, due date, required documents, and resolution",
            permissions: "authenticated session, company scope, search.network; amount requires customer invoice, billing, accounting, admin, or search accounting permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_invoice_disputes_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_invoice_disputes table, invoices, tasks, financial field permission",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/invoice-disputes",
            route_kind: "api",
            request_fields: "dispute number, dispute reason, owner, amount, status, due date, required document types, resolution, notes, linked invoice id, linked task id, idempotency-key",
            response_fields: "invoice disputes",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1; amount fields additionally require customer invoice, billing, accounting, admin, or search accounting permission",
            stable_errors: "not_found, missing_customer_invoice_dispute_number, duplicate_customer_invoice_dispute_number, missing_customer_invoice_dispute_reason, invalid_customer_invoice_dispute_status, invalid_customer_invoice_dispute_amount, too_many_customer_invoice_disputes, too_many_customer_invoice_dispute_documents, customer_invoice_dispute_financial_forbidden, customer_permission_denied, customer_invoice_disputes_update_failed, customer_invoice_disputes_audit_failed",
            audit_requirement: "customer_invoice_disputes_update audit with before and after values",
            dependencies: "customer existence check, customer_invoice_disputes table, invoices, tasks, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/service-failures",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "service failures linked to customer, load, task, and scorecard records with failure type, root cause, owner, resolution, customer-facing note, and internal note state",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_service_failures_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_service_failures table, loads, tasks, customer_scorecards",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/service-failures",
            route_kind: "api",
            request_fields: "failure number, failure type, status, root cause, owner, resolution, occurred timestamp, resolved timestamp, customer-facing note, internal note, linked load id, linked task id, linked scorecard id, idempotency-key",
            response_fields: "service failures",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_service_failure_number, duplicate_customer_service_failure_number, missing_customer_service_failure_type, invalid_customer_service_failure_status, invalid_customer_service_failure_resolution_date, too_many_customer_service_failures, customer_permission_denied, customer_service_failures_update_failed, customer_service_failures_audit_failed",
            audit_requirement: "customer_service_failures_update audit with before and after values",
            dependencies: "customer existence check, customer_service_failures table, loads, tasks, customer_scorecards, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/automation-rules",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "automation rules for auto-created tasks, customer updates, load blocking, tender handling, document requirements, and escalation",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_automation_rules_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_automation_rules table",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/:id/automation-rules/dry-run",
            route_kind: "api",
            request_fields: "automation rules with rule key, type, enabled state, condition, action, priority, escalation, task type, document types, and notification channels",
            response_fields: "dry-run validation with valid flag, would-enable count, dry-run required count, planned actions, and blockers",
            permissions: "customers.admin or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_automation_rule_key, duplicate_customer_automation_rule_key, invalid_customer_automation_rule_type, missing_customer_automation_condition, missing_customer_automation_action, invalid_customer_automation_priority, invalid_customer_automation_escalation, too_many_customer_automation_rules, customer_permission_denied",
            audit_requirement: "read-only validation; no mutation audit required",
            dependencies: "customer existence check, automation validation, CSRF",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/automation-rules",
            route_kind: "api",
            request_fields: "automation rules with rule key, type, enabled state, dry-run evidence, condition, action, priority, escalation, task type, document types, notification channels, notes, idempotency-key",
            response_fields: "automation rules",
            permissions: "customers.admin or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_automation_rule_key, duplicate_customer_automation_rule_key, invalid_customer_automation_rule_type, missing_customer_automation_condition, missing_customer_automation_action, invalid_customer_automation_priority, invalid_customer_automation_escalation, customer_automation_dry_run_required, too_many_customer_automation_rules, customer_permission_denied, customer_automation_rules_update_failed, customer_automation_rules_audit_failed",
            audit_requirement: "customer_automation_rules_update audit with before and after values",
            dependencies: "customer existence check, customer_automation_rules table, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/approval-workflows",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "approval workflows with protected change type, status, summary, route, requester, approver, decision timestamp, reason, and rejection notes",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_approval_workflows_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_approval_workflows table",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/:id/approval-workflows",
            route_kind: "api",
            request_fields: "approval type, requested change summary, effective route, reason, idempotency-key",
            response_fields: "approval workflow",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_approval_type, invalid_customer_approval_type, missing_customer_approval_summary, missing_customer_approval_route, customer_permission_denied, customer_approval_workflow_create_failed, customer_approval_workflow_audit_failed",
            audit_requirement: "customer_approval_requested audit with requested change evidence",
            dependencies: "customer existence check, customer_approval_workflows table, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "PATCH /api/customers/:id/approval-workflows/:approval_id",
            route_kind: "api",
            request_fields: "approval decision action, reason, rejection notes, idempotency-key",
            response_fields: "approval workflow",
            permissions: "customers.admin or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_approval_decision, missing_customer_approval_reason, customer_approval_already_decided, customer_permission_denied, customer_approval_workflow_update_failed, customer_approval_workflow_audit_failed",
            audit_requirement: "customer_approval_approved or customer_approval_rejected audit with before and after values",
            dependencies: "customer existence check, customer_approval_workflows table, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/master-data-governance",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "master data governance source of truth, data steward, accountable owner, governed fields, approval requirement, linked approval workflow, and last decision state",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_governance_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_master_data_governance table",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/master-data-governance",
            route_kind: "api",
            request_fields: "source of truth, data steward, accountable owner, governed fields, approval required flag, approval workflow id, last decision state, last decision reason, idempotency-key",
            response_fields: "master data governance",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_governance_source_of_truth, missing_customer_governance_data_steward, missing_customer_governance_accountable_owner, invalid_customer_governance_field, invalid_customer_governance_decision_state, customer_governance_approval_required, customer_permission_denied, customer_governance_update_failed, customer_governance_audit_failed",
            audit_requirement: "customer_master_data_governance_update audit with before and after values",
            dependencies: "customer existence check, customer_master_data_governance table, customer approval workflows, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/relationship-roles",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "relationship roles for broker rep, sales rep, operations owner, billing owner, escalation owner, and executive sponsor with owner, task routing, escalation, and notes",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_relationship_roles_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_relationship_roles table",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/relationship-roles",
            route_kind: "api",
            request_fields: "roles with role type, owner user id, owner email, owner name, owner queue, task routing flag, escalation owner flag, notes, idempotency-key",
            response_fields: "relationship roles",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_relationship_role, invalid_customer_relationship_role, missing_customer_relationship_owner, duplicate_customer_relationship_role, too_many_customer_relationship_roles, invalid_customer_task_queue, customer_permission_denied, customer_relationship_roles_update_failed, customer_relationship_roles_audit_failed",
            audit_requirement: "customer_relationship_roles_update audit with before and after role ownership",
            dependencies: "customer existence check, customer_relationship_roles table, task routing defaults, escalation ownership, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/segments",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "segments for strategic, transactional, high-touch, enterprise, inactive, at-risk, and custom segment ownership with service rule, automation rule, and saved-view links",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_segments_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_segments table, segment filters, saved views, customer service rules, customer automation rules",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/segments",
            route_kind: "api",
            request_fields: "segments with segment type, label, custom name, service rule ids, automation rule ids, saved view key, notes, idempotency-key",
            response_fields: "segments",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_segment_type, invalid_customer_segment_type, missing_customer_custom_segment_name, duplicate_customer_segment, too_many_customer_segments, too_many_customer_segment_rule_links, invalid_customer_segment_saved_view, customer_permission_denied, customer_segments_update_failed, customer_segments_audit_failed",
            audit_requirement: "customer_segments_update audit with before/after segments, saved-view keys, service rule links, and automation rule links",
            dependencies: "customer existence check, customer_segments table, customer service rules, customer automation rules, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/external-identifiers",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "external identifiers for accounting system, EDI partner, CRM, STLoads, portal, and legacy import",
            permissions: "customers.edi_api, customers.admin, search.admin, or customer rate field permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_external_identifier_forbidden, customer_external_identifiers_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, customer_external_identifiers table, external identifier permission",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/external-identifiers",
            route_kind: "api",
            request_fields: "identifier type, identifier value, display label, restricted flag, notes, idempotency-key",
            response_fields: "external identifiers",
            permissions: "customers.admin or search.admin with CSRF customers.v1",
            stable_errors: "not_found, missing_customer_external_identifier_type, duplicate_customer_external_identifier_type, invalid_customer_external_identifier_type, missing_customer_external_identifier_value, too_many_customer_external_identifiers, customer_permission_denied, customer_external_identifiers_update_failed, customer_external_identifiers_audit_failed",
            audit_requirement: "customer_external_identifiers_update audit with before and after values",
            dependencies: "customer existence check, customer_external_identifiers table, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/privacy-classification",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "privacy classifications for public, internal, sensitive, financial, contact, and credential-adjacent customer fields with list, detail, export, audit, and search redaction surfaces",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_privacy_classification_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "customer existence check, customer privacy classification contract, redaction policy",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/documents/requirements",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "document_requirements",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_documents_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and document requirements",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/documents/requirements",
            route_kind: "api",
            request_fields: "required document types, expiration rules, custom requirements, idempotency-key",
            response_fields: "document_requirements and changed_fields",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_permission_denied, customer_document_requirements_update_failed, customer_document_requirements_audit_failed",
            audit_requirement: "customer_document_requirements_update audit",
            dependencies: "customer existence check, document requirements, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/service-rules",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "service_rules",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_service_rules_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and service rules",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/service-rules",
            route_kind: "api",
            request_fields: "service level, tracking cadence, appointment rules, instructions, idempotency-key",
            response_fields: "service_rules and changed_fields",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_service_rule, customer_permission_denied, customer_service_rules_update_failed, customer_service_rules_audit_failed",
            audit_requirement: "customer_service_rules_update audit",
            dependencies: "customer existence check, service rules, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/tender-rules",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "tender_rules",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_tender_rules_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and tender rules",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/tender-rules",
            route_kind: "api",
            request_fields: "tender method, response SLA, required references, auto-accept controls, idempotency-key",
            response_fields: "tender_rules and changed_fields",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_tender_rule, customer_permission_denied, customer_tender_rules_update_failed, customer_tender_rules_audit_failed",
            audit_requirement: "customer_tender_rules_update audit",
            dependencies: "customer existence check, tender rules, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/edi-api-profile",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "edi_api_profile or default setup state without credentials",
            permissions: "authenticated session, company scope, search.network plus customer EDI/API permission for restricted setup",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_edi_api_profile_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and EDI/API profile",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/edi-api-profile",
            route_kind: "api",
            request_fields: "partner id, endpoint, supported documents, health state, credential reference, idempotency-key",
            response_fields: "edi_api_profile and changed_fields without secrets",
            permissions: "customers.admin or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_permission_denied, invalid_customer_edi_api_profile, customer_edi_api_profile_update_failed, customer_edi_api_profile_audit_failed",
            audit_requirement: "customer_edi_api_profile_update audit without credentials",
            dependencies: "customer existence check, EDI/API profile, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/contracts",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "contracts[]",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_contracts_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and contracts/rate agreements",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/rate-agreements",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "rate_agreements[]",
            permissions: "authenticated session, company scope, search.network with financial redaction when required",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_rate_agreements_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and rate agreements",
        },
        CustomerRouteDocumentationEntry {
            route: "PUT /api/customers/:id/rate-agreements",
            route_kind: "api",
            request_fields: "rate agreement rows, lanes, effective dates, financial values, idempotency-key",
            response_fields: "rate_agreements and changed_fields",
            permissions: "customers.billing, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, invalid_customer_contract, customer_permission_denied, customer_rate_agreements_update_failed, customer_rate_agreements_audit_failed",
            audit_requirement: "customer_rate_agreements_update audit with restricted financial evidence redacted where required",
            dependencies: "customer existence check, rate agreements, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/activity",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "activity[]",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_activity_query_failed",
            audit_requirement: "read-only route; returns existing audit-derived activity only",
            dependencies: "customer existence check and customer activity/audit",
        },
        CustomerRouteDocumentationEntry {
            route: "PATCH /api/customers/:id/archive",
            route_kind: "api",
            request_fields: "reason, idempotency-key",
            response_fields: "customer, archived state, changed_fields",
            permissions: "customers.admin or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_permission_denied, customer_archive_failed, customer_archive_audit_failed",
            audit_requirement: "customer_archive audit with reason, before and after status, idempotency key, and correlation id",
            dependencies: "customer existence check, customers table, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "PATCH /api/customers/:id/restore",
            route_kind: "api",
            request_fields: "reason, idempotency-key",
            response_fields: "customer, restored state, changed_fields",
            permissions: "customers.admin or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_permission_denied, customer_restore_failed, customer_restore_audit_failed",
            audit_requirement: "customer_restore audit with reason, before and after status, idempotency key, and correlation id",
            dependencies: "customer existence check, customers table, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/duplicates",
            route_kind: "api",
            request_fields: "q, status, limit, cursor",
            response_fields: "duplicate candidates with scores and match reasons",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, customer_duplicates_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer duplicate detection and company-scoped customer rows",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/duplicates/reviews",
            route_kind: "api",
            request_fields: "primary_customer_id, duplicate_customer_id, decision, reason, idempotency-key",
            response_fields: "duplicate review",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, duplicate_customer_required, invalid_duplicate_review_action, customer_permission_denied, customer_duplicate_review_failed, customer_duplicate_review_audit_failed",
            audit_requirement: "customer_duplicate_review audit",
            dependencies: "duplicate candidates, customers table, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/merge/preview",
            route_kind: "api",
            request_fields: "source_customer_id and target_customer_id",
            response_fields: "merge impact preview for loads, tenders, documents, invoices, tasks, contacts, and locations",
            permissions: "customers.admin or search.admin",
            stable_errors: "not_found, customer_merge_duplicate_required, customer_merge_self_reference, customer_permission_denied, customer_merge_preview_failed",
            audit_requirement: "preview may record route evidence when implementation requires review tracking",
            dependencies: "customers table and linked records",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/merge",
            route_kind: "api",
            request_fields: "source_customer_id, target_customer_id, reason, confirm, idempotency-key",
            response_fields: "merge record and impact summary",
            permissions: "customers.admin or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_merge_duplicate_required, customer_merge_self_reference, customer_merge_reason_required, customer_permission_denied, customer_merge_failed, customer_merge_audit_failed",
            audit_requirement: "customer_merge audit with irreversible evidence and impact summary",
            dependencies: "customers table, linked records, customer audit, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/import/validate",
            route_kind: "api",
            request_fields: "CSV or structured import rows, validation_only=true",
            response_fields: "accepted_count, rejected_count, warnings, errors, validation token",
            permissions: "customers.create, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "invalid_customer_contact, invalid_customer_address, duplicate_customer_name, customer_import_validation_failed, customer_import_validation_audit_failed",
            audit_requirement: "customer_import_validate audit with row counts and no created records",
            dependencies: "import parser, duplicate check, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/import",
            route_kind: "api",
            request_fields: "validation_token, rows, idempotency-key",
            response_fields: "imported_count, skipped_count, failed_count, customer_ids",
            permissions: "customers.create, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "customer_import_failed, customer_import_validation_required, customer_permission_denied, customer_import_audit_failed",
            audit_requirement: "customer_import_execute audit with counts, validation token, idempotency key, and correlation id",
            dependencies: "validated import token, customers table, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/export",
            route_kind: "api",
            request_fields: "q, status, owner, limit, format",
            response_fields: "CSV export with redacted restricted billing and credit fields unless permitted",
            permissions: "customers.export, customers.admin, or search.admin; restricted fields require billing or credit permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, customer_export_failed, customer_export_audit_failed, customer_export_redaction_control_failed",
            audit_requirement: "customer_export audit with actor, filters, row count, fields_included, redacted_fields, restricted_groups, redaction_controls_passed, and correlation id",
            dependencies: "customers query, customer privacy classification, export redaction controls, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/bulk-actions/preview",
            route_kind: "api",
            request_fields: "action_type, customer_ids, owner, status, archive_reason, export, service_rule_note, document_requirement_note, reason, idempotency-key",
            response_fields: "preview_token, action_type, status, requested_count, affected_count, skipped_count, affected_customer_ids, skipped_customer_ids, conflict_summary, preview_required",
            permissions: "customers.update for owner/status, customers.admin for archive, customers.export for export, customers.service_rule for service rules, customers.document for document requirements, CSRF customers.v1",
            stable_errors: "missing_customer_bulk_action_type, invalid_customer_bulk_action_type, missing_customer_bulk_action_customers, too_many_customer_bulk_action_customers, invalid_customer_status, customer_bulk_action_conflict, customer_permission_denied",
            audit_requirement: "customer_bulk_action_preview audit with every affected customer id, skipped customer id, conflict summary, idempotency key, and correlation id",
            dependencies: "customers table, customer_bulk_action_runs, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/bulk-actions/execute",
            route_kind: "api",
            request_fields: "preview_token, idempotency-key",
            response_fields: "executed bulk action run with affected_customer_ids, skipped_customer_ids, counts, status, and conflict_summary",
            permissions: "same action-specific permission as preview with CSRF customers.v1",
            stable_errors: "missing_customer_bulk_action_preview_token, customer_bulk_action_preview_required, customer_bulk_action_conflict, customer_permission_denied, customer_bulk_action_execute_failed, customer_bulk_action_audit_failed",
            audit_requirement: "customer_bulk_action_execute audit with every affected customer id and the preview token that authorized execution",
            dependencies: "customer_bulk_action_runs preview, customers table or rule tables, customer audit, CSRF, idempotency",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/onboarding",
            route_kind: "api",
            request_fields: "q, status, owner, limit, cursor",
            response_fields: "onboarding customers and setup blockers",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, customer_onboarding_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customers table, setup state, data quality checks",
        },
        CustomerRouteDocumentationEntry {
            route: "PATCH /api/customers/:id/onboarding",
            route_kind: "api",
            request_fields: "setup state, completed steps, blockers, owner, idempotency-key",
            response_fields: "customer onboarding state and changed_fields",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_permission_denied, customer_onboarding_update_failed, customer_onboarding_audit_failed",
            audit_requirement: "customer_onboarding_update audit",
            dependencies: "customer existence check, setup state, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/loads",
            route_kind: "api",
            request_fields: "customer id path parameter plus paging filters",
            response_fields: "loads[] summary",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_loads_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and loads",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/tenders",
            route_kind: "api",
            request_fields: "customer id path parameter plus paging filters",
            response_fields: "tenders[] summary",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_tenders_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and tenders",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/documents",
            route_kind: "api",
            request_fields: "customer id path parameter plus paging filters",
            response_fields: "documents[] summary",
            permissions: "authenticated session, company scope, search.network or search.documents where required",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_documents_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and documents",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/invoices",
            route_kind: "api",
            request_fields: "customer id path parameter plus paging filters",
            response_fields: "invoices[] summary with financial redaction where required",
            permissions: "authenticated session, company scope, billing or credit permissions for restricted values",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_invoices_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check, invoices, redaction policy",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/notifications",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "notification audit rows with email, portal, EDI, SMS, automated update channels, delivery state, linked load/tender/document/invoice/task ids, and redacted message content",
            permissions: "authenticated session, company scope, search.network; message content requires customers.notifications.read_content or customers.admin",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_notifications_query_failed",
            audit_requirement: "read-only route; delivery state changes are recorded as customer notification audit evidence before this route returns them",
            dependencies: "customer existence check, customer_notification_audit table, loads, tenders, documents, invoices, tasks, automation rules, message content redaction policy",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/change-history",
            route_kind: "api",
            request_fields: "customer id path parameter and optional limit",
            response_fields: "field-level change history with previous value, new value, actor, timestamp, route, reason, redaction flag, correlation id, and idempotency key",
            permissions: "authenticated session, company scope, search.network; restricted previous and new values require the matching billing, credit, contact, or admin permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_change_history_query_failed",
            audit_requirement: "read-only route; rows are written by customer profile mutations",
            dependencies: "customer existence check, customer_field_change_history table, customer field redaction policy",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/notes",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "notes[] with sensitive notes permission-gated",
            permissions: "authenticated session, company scope, search.network; sensitive notes require elevated permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_notes_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and notes",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/:id/notes",
            route_kind: "api",
            request_fields: "note_type, visibility, body, sensitive, task_id, load_id, idempotency-key",
            response_fields: "note",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_permission_denied, customer_note_create_failed, customer_note_audit_failed",
            audit_requirement: "customer_note_create audit",
            dependencies: "customer existence check, notes, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "PATCH /api/customers/:id/notes/:note_id",
            route_kind: "api",
            request_fields: "note fields and idempotency-key",
            response_fields: "note and changed_fields",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_permission_denied, customer_note_update_failed, customer_note_audit_failed",
            audit_requirement: "customer_note_update audit",
            dependencies: "customer existence check, notes, customer audit",
        },
        CustomerRouteDocumentationEntry {
            route: "GET /api/customers/:id/tasks",
            route_kind: "api",
            request_fields: "customer id path parameter",
            response_fields: "tasks[]",
            permissions: "authenticated session, company scope, search.network",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, customer_tasks_query_failed",
            audit_requirement: "read-only route; audit not required",
            dependencies: "customer existence check and tasks",
        },
        CustomerRouteDocumentationEntry {
            route: "POST /api/customers/:id/tasks",
            route_kind: "api",
            request_fields: "title, status, task_type, queue, assigned_user_id, due_at, idempotency-key",
            response_fields: "task",
            permissions: "customers.update, customers.admin, or search.admin with CSRF customers.v1",
            stable_errors: "not_found, customer_permission_denied, customer_task_create_failed, customer_task_audit_failed",
            audit_requirement: "customer_task_create audit",
            dependencies: "customer existence check, tasks, customer audit",
        },
    ]
}

fn customer_bulk_action_controls() -> &'static [CustomerBulkActionControl] {
    &[
        CustomerBulkActionControl {
            action_type: "owner_assignment",
            label: "Assign owner",
            preview_route: "POST /api/customers/bulk-actions/preview",
            execute_route: "POST /api/customers/bulk-actions/execute",
            required_permission: "customers.update",
            preview_required: true,
            conflict_policy:
                "skip already-assigned rows and require operator review before execute",
            audit_requirement: "audit every affected customer id",
        },
        CustomerBulkActionControl {
            action_type: "status_update",
            label: "Update status",
            preview_route: "POST /api/customers/bulk-actions/preview",
            execute_route: "POST /api/customers/bulk-actions/execute",
            required_permission: "customers.update",
            preview_required: true,
            conflict_policy: "block archived rows and rows already in the requested status",
            audit_requirement: "audit every affected customer id",
        },
        CustomerBulkActionControl {
            action_type: "archive",
            label: "Archive",
            preview_route: "POST /api/customers/bulk-actions/preview",
            execute_route: "POST /api/customers/bulk-actions/execute",
            required_permission: "customers.admin",
            preview_required: true,
            conflict_policy: "block already archived and credit-hold rows",
            audit_requirement: "audit every affected customer id",
        },
        CustomerBulkActionControl {
            action_type: "export",
            label: "Export",
            preview_route: "POST /api/customers/bulk-actions/preview",
            execute_route: "POST /api/customers/bulk-actions/execute",
            required_permission: "customers.export",
            preview_required: true,
            conflict_policy: "preview selected company-scoped rows before export audit",
            audit_requirement: "audit every affected customer id",
        },
        CustomerBulkActionControl {
            action_type: "service_rule_update",
            label: "Service rules",
            preview_route: "POST /api/customers/bulk-actions/preview",
            execute_route: "POST /api/customers/bulk-actions/execute",
            required_permission: "customers.service_rule",
            preview_required: true,
            conflict_policy: "preview selected company-scoped rows before rule-note update",
            audit_requirement: "audit every affected customer id",
        },
        CustomerBulkActionControl {
            action_type: "document_requirement_update",
            label: "Document requirements",
            preview_route: "POST /api/customers/bulk-actions/preview",
            execute_route: "POST /api/customers/bulk-actions/execute",
            required_permission: "customers.document",
            preview_required: true,
            conflict_policy: "preview selected company-scoped rows before requirement-note update",
            audit_requirement: "audit every affected customer id",
        },
    ]
}

fn customer_legacy_migration_field_mappings() -> &'static [CustomerLegacyMigrationFieldMapping] {
    &[
        CustomerLegacyMigrationFieldMapping {
            legacy_field: "legacy_customer_id",
            target_table: "customer_external_identifiers",
            target_field: "identifier_type=legacy_import",
            validation: "required for migrated rows; must be company-unique with source system",
            exception_code: "invalid_customer_legacy_external_id",
        },
        CustomerLegacyMigrationFieldMapping {
            legacy_field: "customer_name",
            target_table: "customers",
            target_field: "legal_name/name",
            validation: "required, normalized for duplicate customer detection",
            exception_code: "missing_customer_name",
        },
        CustomerLegacyMigrationFieldMapping {
            legacy_field: "dba_name",
            target_table: "customers",
            target_field: "dba_name",
            validation: "optional, normalized for duplicate customer detection",
            exception_code: "duplicate_customer_name",
        },
        CustomerLegacyMigrationFieldMapping {
            legacy_field: "account_owner",
            target_table: "customers",
            target_field: "account_owner",
            validation: "required when production account ownership is known",
            exception_code: "missing_customer_account_owner",
        },
        CustomerLegacyMigrationFieldMapping {
            legacy_field: "primary_contact_name/email/phone",
            target_table: "contacts",
            target_field: "entity_type=customer contact fields",
            validation: "missing contact creates migration exception before import",
            exception_code: "missing_customer_contact",
        },
        CustomerLegacyMigrationFieldMapping {
            legacy_field: "billing_terms/contact/address",
            target_table: "customer_billing_rules",
            target_field: "payment_terms, billing_contact, invoice rules",
            validation: "invalid billing rules block production import",
            exception_code: "invalid_customer_billing_rule",
        },
        CustomerLegacyMigrationFieldMapping {
            legacy_field: "facility_name/address/timezone",
            target_table: "locations",
            target_field: "customer-linked location profile",
            validation: "missing locations create migration exception before import",
            exception_code: "missing_customer_location",
        },
        CustomerLegacyMigrationFieldMapping {
            legacy_field: "service_level/check_call/document_turnaround",
            target_table: "customer_service_rules",
            target_field: "service and Tracking SLA rule fields",
            validation: "invalid service rules block production import",
            exception_code: "invalid_customer_service_rule",
        },
        CustomerLegacyMigrationFieldMapping {
            legacy_field: "tender_method/response_sla/references",
            target_table: "customer_tender_rules",
            target_field: "tender method, SLA, required references",
            validation: "invalid tender rules block production import",
            exception_code: "invalid_customer_tender_rule",
        },
        CustomerLegacyMigrationFieldMapping {
            legacy_field: "required_documents",
            target_table: "customer_document_requirements",
            target_field: "required_document_types and closeout blocking",
            validation: "invalid document rules block production import",
            exception_code: "invalid_customer_document_requirement",
        },
    ]
}

fn customer_legacy_migration_validation_rules() -> &'static [CustomerLegacyMigrationValidationRule]
{
    &[
        CustomerLegacyMigrationValidationRule {
            rule_key: "duplicate_customers",
            source: "normalized legal name, DBA, billing address, and legacy external id",
            stable_error: "duplicate_customer_name",
            exception_report_field: "duplicate_customer_candidates",
            production_blocker: true,
        },
        CustomerLegacyMigrationValidationRule {
            rule_key: "missing_contacts",
            source: "primary and billing contact fields",
            stable_error: "missing_customer_contact",
            exception_report_field: "missing_contact_rows",
            production_blocker: true,
        },
        CustomerLegacyMigrationValidationRule {
            rule_key: "missing_locations",
            source: "facility name, address, city, state, postal code, country",
            stable_error: "missing_customer_location",
            exception_report_field: "missing_location_rows",
            production_blocker: true,
        },
        CustomerLegacyMigrationValidationRule {
            rule_key: "invalid_billing_rules",
            source: "payment terms, invoice delivery, billing contact, accessorial rules",
            stable_error: "invalid_customer_billing_rule",
            exception_report_field: "invalid_billing_rule_rows",
            production_blocker: true,
        },
        CustomerLegacyMigrationValidationRule {
            rule_key: "invalid_external_ids",
            source: "legacy_customer_id, CRM id, accounting id, EDI partner id",
            stable_error: "invalid_customer_legacy_external_id",
            exception_report_field: "invalid_external_id_rows",
            production_blocker: true,
        },
    ]
}

fn customer_legacy_migration_rollback_steps() -> &'static [CustomerLegacyMigrationRollbackStep] {
    &[
        CustomerLegacyMigrationRollbackStep {
            step_key: "validation_only_first",
            owner: "data migration owner",
            action: "Run validation-only dry run and produce exception report before any customer writes",
            evidence: "migration_run_id, source snapshot id, accepted/rejected counts, created_count=0",
        },
        CustomerLegacyMigrationRollbackStep {
            step_key: "stop_writes",
            owner: "operations owner",
            action: "Stop customer import execution when blocker exceptions remain",
            evidence: "open exception report with owner, due date, and correction path",
        },
        CustomerLegacyMigrationRollbackStep {
            step_key: "rollback",
            owner: "database owner",
            action: "Restore from approved pre-migration snapshot when imported rows are unsafe to forward-fix",
            evidence: "restore point, affected customer ids, external ids, and post-restore smoke checks",
        },
        CustomerLegacyMigrationRollbackStep {
            step_key: "forward_fix",
            owner: "data steward",
            action: "Correct isolated bad rows through approved customer routes with CSRF, idempotency, and audit",
            evidence: "before/after customer ids, changed fields, audit records, and rerun exception report",
        },
    ]
}

#[allow(dead_code)]
fn customer_acceptance_criteria() -> &'static [CustomerAcceptanceCriterion] {
    &[
        CustomerAcceptanceCriterion {
            area: "directory",
            done_criteria: "Customer directory renders real company-scoped rows, route-backed filters, pagination, sort order, safe empty states, and no demo records",
            measurable_evidence: "GET /api/customers route evidence, row count, active filters, selected page limit, no-placeholder confirmation, and accessibility/browser support evidence",
            linked_tests: "customer_directory_cells_map_shell_columns; customer_route_documentation_contract_covers_browser_and_api_routes; scripts/customers-route-documentation-check.ps1",
            production_review: "QA owner reviews directory evidence before production release",
        },
        CustomerAcceptanceCriterion {
            area: "profile",
            done_criteria: "Customer profile detail hydrates the selected company-scoped customer and rejects missing, guessed, or cross-company ids",
            measurable_evidence: "GET /api/customers/:id status, selected customer id, visible profile fields, stable not_found evidence, and correlation id",
            linked_tests: "customer_frontend_api_types_deserialize_backend_envelopes_with_default_arrays; customer_post_deploy_smoke_contract_verifies_session_list_detail_contacts_locations_and_permissioned_fields",
            production_review: "Engineering owner reviews detail and route evidence before production release",
        },
        CustomerAcceptanceCriterion {
            area: "contacts",
            done_criteria: "Customer contacts list, create, and update workflows validate contact fields, respect inactive and do-not-contact flags, and write audit evidence for mutations",
            measurable_evidence: "GET/POST/PATCH contacts route status, contact count, validation error sample, mutation changed_fields, idempotency key, and audit route evidence",
            linked_tests: "customer_route_documentation_contract_covers_browser_and_api_routes; customer_frontend_api_type_contract_covers_required_sections_and_errors",
            production_review: "Operations owner reviews contact evidence before production release",
        },
        CustomerAcceptanceCriterion {
            area: "locations",
            done_criteria: "Customer locations list, create, and update workflows validate address fields, preserve company scope, and show no fake fallback facilities",
            measurable_evidence: "GET/POST/PATCH locations route status, location count, address validation evidence, changed_fields, and customer audit evidence",
            linked_tests: "customer_route_documentation_contract_covers_browser_and_api_routes; customer_post_deploy_smoke_contract_verifies_session_list_detail_contacts_locations_and_permissioned_fields",
            production_review: "Operations owner reviews location evidence before production release",
        },
        CustomerAcceptanceCriterion {
            area: "billing",
            done_criteria: "Billing rules load, save, validate payment and invoice settings, redact restricted values without permission, and audit changes",
            measurable_evidence: "GET/PUT billing route status, permission set, redacted-field list, changed_fields, and audit evidence",
            linked_tests: "customer_permissions_gate_frontend_controls_and_sensitive_values; customer_release_blocker_contract_covers_required_blockers_checklist_and_signoff",
            production_review: "Finance owner reviews billing and redaction evidence before production release",
        },
        CustomerAcceptanceCriterion {
            area: "documents",
            done_criteria: "Document requirements load and save required document types, expiration rules, custom requirements, and linked document summaries without cross-company data",
            measurable_evidence: "GET/PUT document requirements route status, required document count, custom requirement count, changed_fields, and audit evidence",
            linked_tests: "customer_frontend_api_type_contract_covers_required_sections_and_errors; customer_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Compliance owner reviews document evidence before production release",
        },
        CustomerAcceptanceCriterion {
            area: "service rules",
            done_criteria: "Service rules load and save service level, tracking cadence, appointment rules, and customer instructions with stable validation errors",
            measurable_evidence: "GET/PUT service rules route status, changed_fields, validation error sample, and audit evidence",
            linked_tests: "customer_validation_errors_match_backend_contract; customer_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Operations owner reviews service-rule evidence before production release",
        },
        CustomerAcceptanceCriterion {
            area: "tender rules",
            done_criteria: "Tender rules load and save tender method, response SLA, required references, and automation controls without unsafe auto-accept behavior",
            measurable_evidence: "GET/PUT tender rules route status, reference count, automation state, changed_fields, and audit evidence",
            linked_tests: "customer_validation_errors_match_backend_contract; customer_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Operations owner reviews tender-rule evidence before production release",
        },
        CustomerAcceptanceCriterion {
            area: "contracts",
            done_criteria: "Contracts and rate agreements load with financial values permission-gated and rate updates audited with restricted evidence redacted",
            measurable_evidence: "GET contracts, GET/PUT rate agreements route status, agreement count, permission set, redacted financial fields, and audit evidence",
            linked_tests: "customer_route_documentation_contract_covers_browser_and_api_routes; customer_release_blocker_contract_covers_required_blockers_checklist_and_signoff",
            production_review: "Finance owner and legal owner review contract evidence before production release",
        },
        CustomerAcceptanceCriterion {
            area: "audit",
            done_criteria: "Customer create, update, archive, restore, import, export, merge, contacts, locations, billing, documents, service, tender, notes, tasks, and EDI/API profile mutations write sanitized audit evidence",
            measurable_evidence: "search_audit_log route, operation, actor, company-safe label, record id, changed_fields, idempotency key, and correlation id",
            linked_tests: "customer_release_blocker_contract_covers_required_blockers_checklist_and_signoff; customer_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Compliance owner reviews audit evidence before production release",
        },
        CustomerAcceptanceCriterion {
            area: "permissions",
            done_criteria: "Customer browser controls and API routes enforce create, update, export, billing, credit, admin, and search admin permissions consistently",
            measurable_evidence: "permission matrix row, visible control state, API status, stable error code, redacted fields, and denied-action evidence",
            linked_tests: "customer_permissions_gate_frontend_controls_and_sensitive_values; customer_release_blocker_contract_covers_required_blockers_checklist_and_signoff",
            production_review: "Security owner reviews permission evidence before production release",
        },
        CustomerAcceptanceCriterion {
            area: "import",
            done_criteria: "Import validation reports accepted, rejected, warning, and error counts without creating records, and import execution requires a validated token",
            measurable_evidence: "POST /api/customers/import/validate result, created_count=0, validation token state, POST /api/customers/import result, and audit evidence",
            linked_tests: "customer_production_runbook_contract_covers_failures_diagnosis_fix_paths_and_smoke_checks; customer_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Engineering owner reviews import evidence before production release",
        },
        CustomerAcceptanceCriterion {
            area: "export",
            done_criteria: "Export returns scoped CSV for permitted operators, redacts restricted billing and credit fields, caps row volume, and audits filters and row counts",
            measurable_evidence: "GET /api/customers/export status, row count, active filters, redacted_fields, permission set, and customer_export audit evidence",
            linked_tests: "customer_release_blocker_contract_covers_required_blockers_checklist_and_signoff; customer_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Finance owner and security owner review export evidence before production release",
        },
        CustomerAcceptanceCriterion {
            area: "monitoring",
            done_criteria: "Customer production metrics, alerts, runbook, post-deploy smoke, route docs, release blockers, and acceptance criteria gates exist and have owners",
            measurable_evidence: "monitoring alert owner, runbook section, smoke script result, release blocker result, route documentation result, acceptance criteria result, and correlation-safe evidence",
            linked_tests: "customer_production_runbook_contract_covers_failures_diagnosis_fix_paths_and_smoke_checks; customer_post_deploy_smoke_contract_verifies_session_list_detail_contacts_locations_and_permissioned_fields",
            production_review: "Engineering owner and QA owner review monitoring evidence before production release",
        },
    ]
}

#[derive(Clone, Debug, Deserialize)]
struct CustomerListResponse {
    #[serde(default)]
    customers: Vec<CustomerRow>,
    #[serde(default)]
    next_cursor: Option<String>,
    #[serde(default)]
    limit: Option<i64>,
    #[serde(default)]
    sort: Option<String>,
    #[serde(default)]
    contract_version: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    contract: Option<CustomerApiContractMetadata>,
}

const CUSTOMER_API_CONTRACT_VERSION: &str = "customers.v1";

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerApiContractMetadata {
    #[serde(default)]
    name: String,
    #[serde(default)]
    supported_fields: Vec<String>,
    #[serde(default)]
    deprecated_fields: Vec<String>,
    #[serde(default)]
    backward_compatibility: Vec<String>,
}

fn customer_detail_contract_version(version: Option<&str>) -> &str {
    version.unwrap_or(CUSTOMER_API_CONTRACT_VERSION)
}

#[derive(Clone, Debug, Default, Deserialize)]
struct CustomerRow {
    id: String,
    name: String,
    status: String,
    #[serde(default)]
    external_ref: Option<String>,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    phone: Option<String>,
    #[serde(default)]
    primary_contact: Option<String>,
    #[serde(default)]
    billing_contact: Option<String>,
    #[serde(default)]
    open_loads: Option<i64>,
    #[serde(default)]
    open_task_count: Option<i64>,
    #[serde(default)]
    active_tenders: Option<i64>,
    #[serde(default)]
    ar_balance: Option<String>,
    #[serde(default)]
    credit_status: Option<String>,
    #[serde(default)]
    service_level: Option<String>,
    #[serde(default)]
    last_shipment: Option<String>,
    #[serde(default)]
    account_owner: Option<String>,
    #[serde(default)]
    missing_documents: Option<String>,
    #[serde(default)]
    edi_api_status: Option<String>,
    #[serde(default)]
    risk_flags: Option<String>,
    #[serde(default)]
    missing_setup: Option<bool>,
    #[serde(default)]
    region: Option<String>,
    #[serde(default)]
    customer_type: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    legal_name: Option<String>,
    #[serde(default)]
    dba_name: Option<String>,
    #[serde(default)]
    billing_address: Option<String>,
    #[serde(default)]
    shipping_defaults: Option<String>,
    #[serde(default)]
    payment_terms: Option<String>,
    #[serde(default)]
    credit_limit: Option<String>,
    #[serde(default)]
    setup_completeness: Option<String>,
    #[serde(default)]
    status_reason: Option<String>,
    #[serde(default)]
    load_creation_blocked: bool,
    #[serde(default)]
    sandbox_record: bool,
    #[serde(default)]
    sandbox_reason: Option<String>,
    #[serde(default)]
    setup_blockers: Vec<CustomerSetupBlocker>,
    #[serde(default)]
    data_quality_issues: Vec<CustomerDataQualityIssue>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerSetupBlocker {
    key: String,
    label: String,
    section: String,
    link: String,
    #[serde(default)]
    blocks_production: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerDataQualityIssue {
    code: String,
    label: String,
    severity: String,
    owner: String,
    section: String,
    correction_link: String,
    #[serde(default)]
    blocks_production: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct CustomerSessionResponse {
    user: Option<CustomerSessionUser>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct CustomerSessionUser {
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum CustomerShellState {
    Loading,
    Empty,
    Ready,
    Error(String),
    PermissionDenied,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct CustomerFilters {
    q: String,
    status: String,
    credit_status: String,
    setup_state: String,
    edi_state: String,
    document_state: String,
    risk_state: String,
    segment: String,
    saved_view: String,
    missing_setup: bool,
    open_loads: bool,
    tenders: bool,
    edi_enabled: bool,
    documents_missing: bool,
    owner: String,
    region: String,
    customer_type: String,
    selected_id: String,
    sort: String,
    limit: usize,
    cursor: usize,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize)]
struct CustomerDetail {
    id: String,
    name: String,
    status: String,
    external_ref: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    #[serde(default)]
    status_reason: Option<String>,
    #[serde(default)]
    load_creation_blocked: bool,
    #[serde(default)]
    sandbox_record: bool,
    #[serde(default)]
    sandbox_reason: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerDetailResponse {
    #[serde(default)]
    contract_version: Option<String>,
    #[serde(default)]
    contract: Option<CustomerApiContractMetadata>,
    customer: CustomerDetail,
    #[serde(default)]
    contacts: Vec<CustomerContactRecord>,
    #[serde(default)]
    locations: Vec<CustomerLocationRecord>,
    #[serde(default)]
    hierarchy: CustomerHierarchyResponse,
    #[serde(default)]
    portal_access: Vec<CustomerPortalUserRecord>,
    #[serde(default)]
    portal_impersonation_sessions: Vec<CustomerPortalImpersonationSessionRecord>,
    #[serde(default)]
    api_subscriptions: Vec<CustomerApiSubscriptionRecord>,
    #[serde(default)]
    webhook_deliveries: Vec<CustomerWebhookDeliveryRecord>,
    #[serde(default)]
    reference_validation_patterns: Vec<CustomerReferenceValidationPatternRecord>,
    #[serde(default)]
    facility_appointment_scheduling: CustomerFacilityAppointmentSchedulingRecord,
    #[serde(default)]
    data_retention_policy: CustomerDataRetentionPolicyRecord,
    #[serde(default)]
    purge_workflow: CustomerPurgeWorkflowRecord,
    #[serde(default)]
    communication_preferences: Vec<CustomerCommunicationPreferenceRecord>,
    #[serde(default)]
    communication_templates: Vec<CustomerCommunicationTemplateRecord>,
    #[serde(default)]
    notification_consents: Vec<CustomerNotificationConsentRecord>,
    #[serde(default)]
    security_incidents: Vec<CustomerSecurityIncidentRecord>,
    #[serde(default)]
    compliance_records: Vec<CustomerComplianceRecord>,
    #[serde(default)]
    carrier_insurance_requirements: Vec<CustomerCarrierInsuranceRequirementRecord>,
    #[serde(default)]
    carrier_compliance_requirements: Vec<CustomerCarrierComplianceRequirementRecord>,
    #[serde(default)]
    scorecard: CustomerScorecardRecord,
    #[serde(default)]
    margin_policy: CustomerMarginPolicyRecord,
    #[serde(default)]
    lane_profitability: Vec<CustomerLaneProfitabilityRecord>,
    #[serde(default)]
    lane_history: Vec<CustomerLaneHistoryRecord>,
    #[serde(default)]
    claims: Vec<CustomerClaimRecord>,
    #[serde(default)]
    invoice_disputes: Vec<CustomerInvoiceDisputeRecord>,
    #[serde(default)]
    service_failures: Vec<CustomerServiceFailureRecord>,
    #[serde(default)]
    notification_audit: Vec<CustomerNotificationAuditRecord>,
    #[serde(default)]
    automation_rules: Vec<CustomerAutomationRuleRecord>,
    #[serde(default)]
    approval_workflows: Vec<CustomerApprovalWorkflowRecord>,
    #[serde(default)]
    master_data_governance: CustomerMasterDataGovernanceRecord,
    #[serde(default)]
    relationship_roles: Vec<CustomerRelationshipRoleRecord>,
    #[serde(default)]
    segments: Vec<CustomerSegmentRecord>,
    #[serde(default)]
    external_identifiers: Vec<CustomerExternalIdentifierRecord>,
    #[serde(default)]
    privacy_classifications: Vec<CustomerPrivacyClassificationRecord>,
    #[serde(default)]
    load_defaults: CustomerLoadDefaultsRecord,
    #[serde(default)]
    lane_preferences: CustomerLanePreferencesRecord,
    #[serde(default)]
    carrier_preferences: CustomerCarrierPreferencesRecord,
    #[serde(default)]
    blocked_carriers: Vec<CustomerBlockedCarrierRecord>,
    #[serde(default)]
    commodity_profile: CustomerCommodityProfileRecord,
    #[serde(default)]
    restricted_commodities: Vec<CustomerRestrictedCommodityRecord>,
    #[serde(default)]
    change_approval_matrix: Vec<CustomerChangeApprovalMatrixRule>,
    #[serde(default)]
    operational_playbook: Option<CustomerOperationalPlaybookRecord>,
    #[serde(default)]
    knowledge_base_attachments: Vec<CustomerKnowledgeBaseAttachmentRecord>,
    #[serde(default)]
    stale_data_reviews: Vec<CustomerStaleDataReviewRecord>,
    #[serde(default)]
    data_ownership_labels: Vec<CustomerDataOwnershipLabelRecord>,
    #[serde(default)]
    sla_calendars: Vec<CustomerSlaCalendarRecord>,
    #[serde(default)]
    holiday_calendar_import: CustomerHolidayCalendarImportPreview,
    #[serde(default)]
    billing_rules: CustomerBillingRulesRecord,
    #[serde(default)]
    document_requirements: CustomerDocumentRequirementsRecord,
    #[serde(default)]
    service_rules: CustomerServiceRulesRecord,
    #[serde(default)]
    tender_rules: CustomerTenderRulesRecord,
    #[serde(default)]
    contracts: Vec<CustomerContractRecord>,
    #[serde(default)]
    tasks: Vec<CustomerTaskRecord>,
    #[serde(default)]
    onboarding_checklist_templates: Vec<CustomerOnboardingChecklistTemplateRecord>,
    #[serde(default)]
    offboarding_workflow: CustomerOffboardingWorkflowResponse,
    #[serde(default)]
    field_change_history: Vec<CustomerFieldChangeHistoryRecord>,
    #[serde(default)]
    activity: Vec<CustomerActivityRecord>,
    #[serde(default)]
    audit_events: Vec<CustomerActivityRecord>,
    #[serde(default)]
    task_summary: CustomerTaskSummary,
    #[serde(default)]
    risk_summary: CustomerRiskSummary,
    #[serde(default)]
    account_health: CustomerAccountHealthRecord,
    #[serde(default)]
    churn_risk: CustomerChurnRiskRecord,
    #[serde(default)]
    data_quality_issues: Vec<CustomerDataQualityIssue>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerAccountHealthRecord {
    #[serde(default)]
    score: i32,
    #[serde(default)]
    health_state: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    factors: Vec<CustomerAccountHealthFactorRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerAccountHealthFactorRecord {
    factor_key: String,
    label: String,
    status: String,
    #[serde(default)]
    score_impact: i32,
    source_href: String,
    #[serde(default)]
    source_record_ids: Vec<String>,
    evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerChurnRiskRecord {
    #[serde(default)]
    score: i32,
    #[serde(default)]
    at_risk: bool,
    #[serde(default)]
    risk_state: String,
    #[serde(default)]
    at_risk_reason: Option<String>,
    #[serde(default)]
    reasons: Vec<CustomerChurnRiskReasonRecord>,
    #[serde(default)]
    account_owner_task_ids: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerChurnRiskReasonRecord {
    reason_key: String,
    label: String,
    severity: String,
    #[serde(default)]
    score_impact: i32,
    source_href: String,
    #[serde(default)]
    source_record_ids: Vec<String>,
    evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerLaneProfitabilityRecord {
    lane_key: String,
    #[serde(default)]
    origin: Option<String>,
    #[serde(default)]
    destination: Option<String>,
    #[serde(default)]
    volume: i64,
    #[serde(default)]
    average_margin: Option<String>,
    #[serde(default)]
    accessorial_impact: Option<String>,
    #[serde(default)]
    claims_impact: Option<String>,
    #[serde(default)]
    dispute_impact: Option<String>,
    pricing_workflow_href: String,
    contract_href: String,
    #[serde(default)]
    financial_restricted: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerLaneHistoryRecord {
    lane_key: String,
    #[serde(default)]
    origin: Option<String>,
    #[serde(default)]
    destination: Option<String>,
    #[serde(default)]
    equipment: Option<String>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    volume: i64,
    #[serde(default)]
    last_shipment_at: Option<String>,
    #[serde(default)]
    service_performance: Option<String>,
    #[serde(default)]
    active: bool,
    loads_href: String,
    contracts_href: String,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum CustomerLaneHistoryFilter {
    #[default]
    All,
    Active,
    Inactive,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct CustomerHierarchyResponse {
    #[serde(default)]
    parent_accounts: Vec<CustomerHierarchyRecord>,
    #[serde(default)]
    child_accounts: Vec<CustomerHierarchyRecord>,
    #[serde(default)]
    divisions: Vec<CustomerHierarchyRecord>,
    #[serde(default)]
    bill_to_customers: Vec<CustomerHierarchyRecord>,
    #[serde(default)]
    shipper_relationships: Vec<CustomerHierarchyRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerHierarchyRecord {
    id: String,
    customer_id: String,
    related_customer_id: String,
    related_customer_name: String,
    relationship_type: String,
    #[serde(default)]
    relationship_label: Option<String>,
    #[serde(default)]
    active: bool,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CustomerHierarchyValidationEdge {
    customer_id: String,
    related_customer_id: String,
    relationship_type: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerPortalUserRecord {
    id: String,
    customer_id: String,
    email: String,
    #[serde(default)]
    display_name: Option<String>,
    status: String,
    #[serde(default)]
    visible_loads: bool,
    #[serde(default)]
    visible_documents: bool,
    #[serde(default)]
    visible_invoices: bool,
    #[serde(default)]
    visible_tenders: bool,
    #[serde(default)]
    visible_tracking: bool,
    #[serde(default)]
    notes: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerCommunicationPreferenceRecord {
    id: String,
    customer_id: String,
    #[serde(default)]
    contact_id: Option<String>,
    contact_label: String,
    preferred_channel: String,
    #[serde(default)]
    notification_rules: Vec<String>,
    #[serde(default)]
    quiet_hours_start: Option<String>,
    #[serde(default)]
    quiet_hours_end: Option<String>,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    escalation_path: Option<String>,
    #[serde(default)]
    after_hours_behavior: Option<String>,
    #[serde(default)]
    tracking_updates_enabled: bool,
    #[serde(default)]
    task_notifications_enabled: bool,
    #[serde(default)]
    inactive: bool,
    #[serde(default)]
    do_not_contact: bool,
    #[serde(default)]
    notes: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerComplianceRecord {
    id: String,
    customer_id: String,
    #[serde(default)]
    document_id: Option<String>,
    record_type: String,
    status: String,
    #[serde(default)]
    document_name: Option<String>,
    requirement_label: String,
    #[serde(default)]
    effective_date: Option<String>,
    #[serde(default)]
    expiration_date: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    insurance_requirement: Option<String>,
    #[serde(default)]
    data_retention_requirement: Option<String>,
    #[serde(default)]
    legal_hold: bool,
    #[serde(default)]
    missing_required: bool,
    #[serde(default)]
    notes: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerCarrierInsuranceRequirementRecord {
    id: String,
    customer_id: String,
    coverage_type: String,
    #[serde(default)]
    minimum_coverage_amount: Option<String>,
    currency: String,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    validate_before_assignment: bool,
    #[serde(default)]
    effective_date: Option<String>,
    #[serde(default)]
    expiration_date: Option<String>,
    #[serde(default)]
    blocker_message: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerCarrierComplianceRequirementRecord {
    id: String,
    customer_id: String,
    requirement_type: String,
    requirement_key: String,
    requirement_label: String,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    block_assignment: bool,
    #[serde(default)]
    carrier_id: Option<String>,
    #[serde(default)]
    document_id: Option<String>,
    #[serde(default)]
    equipment_type: Option<String>,
    #[serde(default)]
    certification_type: Option<String>,
    #[serde(default)]
    effective_date: Option<String>,
    #[serde(default)]
    expiration_date: Option<String>,
    #[serde(default)]
    override_allowed: bool,
    #[serde(default)]
    override_reason: Option<String>,
    #[serde(default)]
    blocker_message: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerScorecardRecord {
    id: String,
    customer_id: String,
    #[serde(default)]
    period_start: Option<String>,
    #[serde(default)]
    period_end: Option<String>,
    #[serde(default)]
    on_time_pickup_pct: Option<String>,
    #[serde(default)]
    on_time_delivery_pct: Option<String>,
    #[serde(default)]
    tender_acceptance_pct: Option<String>,
    #[serde(default)]
    claim_rate_pct: Option<String>,
    #[serde(default)]
    billing_dispute_rate_pct: Option<String>,
    #[serde(default)]
    margin_pct: Option<String>,
    #[serde(default)]
    revenue_amount: Option<String>,
    #[serde(default)]
    shipment_volume: i64,
    #[serde(default)]
    service_sla_pct: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    financial_restricted: bool,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerMarginPolicyRecord {
    id: String,
    customer_id: String,
    #[serde(default)]
    minimum_margin_pct: Option<String>,
    #[serde(default)]
    approval_threshold_amount: Option<String>,
    #[serde(default)]
    exception_approver: Option<String>,
    #[serde(default)]
    effective_date: Option<String>,
    #[serde(default)]
    expiration_date: Option<String>,
    #[serde(default)]
    new_load_enforcement: bool,
    #[serde(default)]
    pricing_workflow_required: bool,
    #[serde(default)]
    pricing_review_queue: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    financial_restricted: bool,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerClaimRecord {
    id: String,
    customer_id: String,
    #[serde(default)]
    load_id: Option<String>,
    #[serde(default)]
    document_id: Option<String>,
    #[serde(default)]
    invoice_id: Option<String>,
    #[serde(default)]
    task_id: Option<String>,
    claim_number: String,
    status: String,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    amount: Option<String>,
    #[serde(default)]
    due_date: Option<String>,
    #[serde(default)]
    cause: Option<String>,
    #[serde(default)]
    resolution: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    financial_restricted: bool,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerInvoiceDisputeRecord {
    id: String,
    customer_id: String,
    #[serde(default)]
    invoice_id: Option<String>,
    #[serde(default)]
    task_id: Option<String>,
    dispute_number: String,
    dispute_reason: String,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    amount: Option<String>,
    status: String,
    #[serde(default)]
    due_date: Option<String>,
    #[serde(default)]
    required_document_types: Vec<String>,
    #[serde(default)]
    resolution: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    financial_restricted: bool,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerServiceFailureRecord {
    id: String,
    customer_id: String,
    #[serde(default)]
    load_id: Option<String>,
    #[serde(default)]
    task_id: Option<String>,
    #[serde(default)]
    scorecard_id: Option<String>,
    failure_number: String,
    failure_type: String,
    status: String,
    #[serde(default)]
    root_cause: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    resolution: Option<String>,
    #[serde(default)]
    occurred_at: Option<String>,
    #[serde(default)]
    resolved_at: Option<String>,
    #[serde(default)]
    customer_facing_note: Option<String>,
    #[serde(default)]
    internal_note: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerNotificationAuditRecord {
    id: String,
    customer_id: String,
    channel: String,
    notification_type: String,
    #[serde(default)]
    recipient_label: Option<String>,
    #[serde(default)]
    message_subject: Option<String>,
    #[serde(default)]
    message_content: Option<String>,
    #[serde(default)]
    message_content_redacted: bool,
    delivery_state: String,
    #[serde(default)]
    delivery_state_reason: Option<String>,
    state_changed_at: String,
    #[serde(default)]
    state_changed_by: Option<String>,
    #[serde(default)]
    load_id: Option<String>,
    #[serde(default)]
    tender_id: Option<String>,
    #[serde(default)]
    document_id: Option<String>,
    #[serde(default)]
    invoice_id: Option<String>,
    #[serde(default)]
    task_id: Option<String>,
    #[serde(default)]
    automation_rule_id: Option<String>,
    #[serde(default)]
    provider_message_id: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerAutomationRuleRecord {
    id: String,
    customer_id: String,
    rule_key: String,
    rule_type: String,
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    dry_run_required: bool,
    #[serde(default)]
    dry_run_passed: bool,
    condition_summary: String,
    action_summary: String,
    #[serde(default)]
    priority: i32,
    #[serde(default)]
    escalation_minutes: Option<i32>,
    #[serde(default)]
    task_type: Option<String>,
    #[serde(default)]
    document_types: Vec<String>,
    #[serde(default)]
    notification_channels: Vec<String>,
    #[serde(default)]
    last_dry_run_at: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerApprovalWorkflowRecord {
    id: String,
    customer_id: String,
    approval_type: String,
    status: String,
    requested_change_summary: String,
    effective_route: String,
    #[serde(default)]
    requested_by: Option<String>,
    #[serde(default)]
    approver: Option<String>,
    requested_at: String,
    #[serde(default)]
    approved_at: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    rejection_notes: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerMasterDataGovernanceRecord {
    id: String,
    customer_id: String,
    source_of_truth: String,
    data_steward: String,
    accountable_owner: String,
    #[serde(default)]
    governed_fields: Vec<String>,
    #[serde(default = "customer_governance_default_approval_required")]
    approval_required: bool,
    #[serde(default)]
    approval_workflow_id: Option<String>,
    #[serde(default)]
    last_decision_state: Option<String>,
    #[serde(default)]
    last_decision_at: Option<String>,
    #[serde(default)]
    last_decision_by: Option<String>,
    #[serde(default)]
    last_decision_reason: Option<String>,
    created_at: String,
    updated_at: String,
}

fn customer_governance_default_approval_required() -> bool {
    true
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerRelationshipRoleRecord {
    id: String,
    customer_id: String,
    role_type: String,
    #[serde(default)]
    owner_user_id: Option<String>,
    #[serde(default)]
    owner_email: Option<String>,
    #[serde(default)]
    owner_name: Option<String>,
    #[serde(default)]
    owner_queue: Option<String>,
    #[serde(default)]
    routes_tasks: bool,
    #[serde(default)]
    escalation_owner: bool,
    #[serde(default)]
    notes: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerSegmentRecord {
    id: String,
    customer_id: String,
    segment_type: String,
    segment_label: String,
    #[serde(default)]
    custom_segment_name: Option<String>,
    #[serde(default)]
    service_rule_ids: Vec<String>,
    #[serde(default)]
    automation_rule_ids: Vec<String>,
    #[serde(default)]
    saved_view_key: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerExternalIdentifierRecord {
    id: String,
    customer_id: String,
    identifier_type: String,
    identifier_value: String,
    #[serde(default)]
    display_label: Option<String>,
    #[serde(default)]
    restricted: bool,
    #[serde(default)]
    notes: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerPrivacyClassificationRecord {
    field_name: String,
    classification: String,
    #[serde(default)]
    applies_to: Vec<String>,
    #[serde(default)]
    redaction_permission: Option<String>,
    redacted_placeholder: String,
    #[serde(default)]
    audit_redacted: bool,
    #[serde(default)]
    search_redacted: bool,
    #[serde(default)]
    export_redacted: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct CustomerArchiveResponse {
    customer: CustomerDetail,
    #[serde(default)]
    policy: Option<CustomerDeletionPolicyRecord>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerDeletionPolicyRecord {
    #[serde(default)]
    loads: i64,
    #[serde(default)]
    tenders: i64,
    #[serde(default)]
    invoices: i64,
    #[serde(default)]
    documents: i64,
    #[serde(default)]
    tasks: i64,
}

#[derive(Clone, Debug, Serialize)]
struct CustomerArchiveRequest {
    reason: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerContactRecord {
    id: String,
    customer_id: String,
    name: String,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    phone: Option<String>,
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    preferred_communication_method: Option<String>,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    do_not_contact: bool,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerLocationRecord {
    id: String,
    customer_id: String,
    facility_name: String,
    location_type: String,
    #[serde(default)]
    address: Option<String>,
    #[serde(default)]
    original_address: Option<String>,
    #[serde(default)]
    normalized_address: Option<String>,
    #[serde(default)]
    city: Option<String>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    postal_code: Option<String>,
    #[serde(default)]
    country: Option<String>,
    #[serde(default)]
    address_validation_state: Option<String>,
    #[serde(default)]
    address_correction_required: bool,
    #[serde(default)]
    address_validation_errors: Vec<String>,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    hours: Option<String>,
    #[serde(default)]
    appointment_rules: Option<String>,
    #[serde(default)]
    dock_rules: Option<String>,
    #[serde(default)]
    accessorial_defaults: Option<String>,
    #[serde(default)]
    facility_contact: Option<String>,
    #[serde(default)]
    latitude: Option<f64>,
    #[serde(default)]
    longitude: Option<f64>,
    #[serde(default)]
    geofence_radius_meters: Option<i32>,
    #[serde(default)]
    geofence_enabled: bool,
    #[serde(default)]
    geofence_source: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerBillingRulesRecord {
    #[serde(default)]
    id: Option<String>,
    customer_id: String,
    #[serde(default)]
    payment_terms: Option<String>,
    #[serde(default)]
    invoice_delivery_method: Option<String>,
    #[serde(default)]
    billing_contact: Option<String>,
    #[serde(default)]
    po_reference_required: bool,
    #[serde(default)]
    reference_requirements: Option<String>,
    #[serde(default)]
    invoice_backup_requirements: Option<String>,
    #[serde(default)]
    consolidated_invoicing: bool,
    #[serde(default)]
    dispute_rules: Option<String>,
    #[serde(default)]
    accessorial_approval_required: bool,
    #[serde(default)]
    accessorial_approval_rules: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerLoadDefaultsRecord {
    #[serde(default)]
    id: Option<String>,
    customer_id: String,
    #[serde(default)]
    default_mode: Option<String>,
    #[serde(default)]
    default_equipment_type: Option<String>,
    #[serde(default)]
    default_commodity: Option<String>,
    #[serde(default)]
    temperature_min_f: Option<String>,
    #[serde(default)]
    temperature_max_f: Option<String>,
    #[serde(default)]
    reference_requirements: Vec<String>,
    #[serde(default)]
    insurance_requirements: Option<String>,
    #[serde(default)]
    special_instructions: Option<String>,
    #[serde(default = "customer_load_defaults_override_required")]
    override_permission_required: bool,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

fn customer_load_defaults_override_required() -> bool {
    true
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerCarrierPreferencesRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    customer_id: String,
    #[serde(default)]
    preferred_carrier_ids: Vec<String>,
    #[serde(default)]
    backup_carrier_ids: Vec<String>,
    #[serde(default)]
    preferred_carrier_notes: Option<String>,
    #[serde(default)]
    backup_carrier_notes: Option<String>,
    #[serde(default)]
    sensitive_carrier_notes: Option<String>,
    #[serde(default)]
    assignment_instructions: Option<String>,
    #[serde(default)]
    apply_to_assignment: bool,
    #[serde(default)]
    sensitive_notes_restricted: bool,
    #[serde(default)]
    assignment_conflict_summary: Vec<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerBlockedCarrierRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    customer_id: String,
    #[serde(default)]
    carrier_id: String,
    #[serde(default)]
    block_reason: String,
    #[serde(default)]
    effective_date: String,
    #[serde(default)]
    expiration_date: Option<String>,
    #[serde(default)]
    approver_user_id: String,
    #[serde(default)]
    override_allowed: bool,
    #[serde(default)]
    override_reason: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    assignment_blocked: bool,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerCommodityProfileRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    customer_id: String,
    #[serde(default)]
    common_commodities: Vec<String>,
    #[serde(default)]
    handling_requirements: Vec<String>,
    #[serde(default)]
    temperature_min_f: Option<String>,
    #[serde(default)]
    temperature_max_f: Option<String>,
    #[serde(default)]
    hazmat_required: bool,
    #[serde(default)]
    high_value_risk: bool,
    #[serde(default)]
    packaging_notes: Option<String>,
    #[serde(default)]
    carrier_compliance_requirement_keys: Vec<String>,
    #[serde(default)]
    document_requirement_types: Vec<String>,
    #[serde(default)]
    apply_to_new_load: bool,
    #[serde(default)]
    new_load_default_summary: Vec<String>,
    #[serde(default)]
    carrier_compliance_links: Vec<String>,
    #[serde(default)]
    document_requirement_links: Vec<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerRestrictedCommodityRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    customer_id: String,
    #[serde(default)]
    commodity_name: String,
    #[serde(default)]
    restriction_type: String,
    #[serde(default)]
    handling_rule: String,
    #[serde(default)]
    effective_date: Option<String>,
    #[serde(default)]
    expiration_date: Option<String>,
    #[serde(default)]
    approval_required: bool,
    #[serde(default)]
    approver_role: Option<String>,
    #[serde(default)]
    override_allowed: bool,
    #[serde(default)]
    override_reason_required: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    new_load_decision: String,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerChangeApprovalMatrixRule {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    customer_id: String,
    #[serde(default)]
    change_type: String,
    #[serde(default)]
    customer_segment: String,
    #[serde(default)]
    risk_level: String,
    #[serde(default)]
    field_sensitivity: String,
    #[serde(default)]
    approver_role: String,
    #[serde(default)]
    approver_user_id: Option<String>,
    #[serde(default)]
    approval_queue: String,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    sort_order: i32,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerOperationalPlaybookRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    customer_id: String,
    #[serde(default)]
    dispatch_instructions: Option<String>,
    #[serde(default)]
    escalation_rules: Option<String>,
    #[serde(default)]
    after_hours_process: Option<String>,
    #[serde(default)]
    facility_quirks: Option<String>,
    #[serde(default)]
    document_process: Option<String>,
    #[serde(default)]
    billing_process: Option<String>,
    #[serde(default)]
    exception_handling: Option<String>,
    #[serde(default)]
    sensitive_instructions: Option<String>,
    #[serde(default)]
    sensitive_instructions_restricted: bool,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerKnowledgeBaseAttachmentRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    customer_id: String,
    #[serde(default)]
    document_id: String,
    #[serde(default)]
    file_name: Option<String>,
    #[serde(default)]
    document_type: Option<String>,
    #[serde(default)]
    attachment_type: String,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    sensitive: bool,
    #[serde(default)]
    sensitive_restricted: bool,
    #[serde(default)]
    linked_by_user_id: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerStaleDataReviewRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    customer_id: String,
    #[serde(default)]
    customer_section: String,
    #[serde(default)]
    owner_user_id: Option<String>,
    #[serde(default)]
    owner_group: Option<String>,
    #[serde(default)]
    review_status: String,
    #[serde(default)]
    last_reviewed_at: Option<String>,
    #[serde(default)]
    next_review_at: String,
    #[serde(default)]
    completed_at: Option<String>,
    #[serde(default)]
    completion_notes: Option<String>,
    #[serde(default)]
    source_updated_at: Option<String>,
    #[serde(default)]
    stale: bool,
    #[serde(default)]
    policy_flags: Vec<String>,
    #[serde(default)]
    route_owner: String,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerDataOwnershipLabelRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    customer_id: String,
    #[serde(default)]
    customer_section: String,
    #[serde(default)]
    accountable_owner_group: String,
    #[serde(default)]
    supporting_owner_groups: Vec<String>,
    #[serde(default)]
    task_queue: Option<String>,
    #[serde(default)]
    approval_queue: Option<String>,
    #[serde(default)]
    data_quality_queue: Option<String>,
    #[serde(default)]
    escalation_owner_group: Option<String>,
    #[serde(default)]
    audit_owner_group: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerLanePreferencesRecord {
    #[serde(default)]
    id: Option<String>,
    customer_id: String,
    #[serde(default)]
    preferred_lanes: Vec<String>,
    #[serde(default)]
    restricted_lanes: Vec<String>,
    #[serde(default)]
    preferred_equipment: Vec<String>,
    #[serde(default)]
    service_expectations: Option<String>,
    #[serde(default)]
    special_instructions: Option<String>,
    #[serde(default)]
    apply_to_new_load: bool,
    #[serde(default)]
    apply_to_tender: bool,
    #[serde(default)]
    new_load_conflict_summary: Vec<String>,
    #[serde(default)]
    tender_conflict_summary: Vec<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerSlaCalendarRecord {
    #[serde(default)]
    id: Option<String>,
    customer_id: String,
    #[serde(default)]
    location_id: Option<String>,
    calendar_scope: String,
    timezone: String,
    #[serde(default)]
    business_hours: serde_json::Value,
    #[serde(default)]
    weekend_days: Vec<String>,
    #[serde(default)]
    holiday_dates: Vec<String>,
    #[serde(default)]
    quiet_hours: serde_json::Value,
    #[serde(default)]
    emergency_contact_windows: serde_json::Value,
    #[serde(default)]
    inherits_from_customer: bool,
    #[serde(default)]
    inherited_calendar_id: Option<String>,
    #[serde(default)]
    applies_to_tracking_sla: bool,
    #[serde(default)]
    applies_to_task_sla: bool,
    #[serde(default)]
    applies_to_tender_sla: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct CustomerHolidayCalendarImportPreview {
    #[serde(default)]
    import_name: Option<String>,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    accepted_holidays: Vec<CustomerHolidayCalendarImportAcceptedHoliday>,
    #[serde(default)]
    rejected_holidays: Vec<CustomerHolidayCalendarImportRejectedHoliday>,
    #[serde(default)]
    duplicate_dates: Vec<String>,
    #[serde(default)]
    timezone_conflicts: Vec<String>,
    #[serde(default)]
    inactive_calendars: Vec<String>,
    #[serde(default)]
    customer_holiday_count: usize,
    #[serde(default)]
    location_holiday_count: usize,
    #[serde(default)]
    applies_to_customer_calendar: bool,
    #[serde(default)]
    applies_to_location_calendars: bool,
    #[serde(default)]
    validation_only: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct CustomerHolidayCalendarImportAcceptedHoliday {
    calendar_scope: String,
    #[serde(default)]
    location_id: Option<String>,
    date: String,
    #[serde(default)]
    label: Option<String>,
    timezone: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct CustomerHolidayCalendarImportRejectedHoliday {
    row_number: usize,
    #[serde(default)]
    calendar_scope: Option<String>,
    #[serde(default)]
    location_id: Option<String>,
    #[serde(default)]
    date: Option<String>,
    reason: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerDocumentRequirementsRecord {
    #[serde(default)]
    id: Option<String>,
    customer_id: String,
    #[serde(default)]
    required_document_types: Vec<String>,
    #[serde(default)]
    custom_document_requirements: Vec<String>,
    #[serde(default)]
    closeout_blocking: bool,
    #[serde(default)]
    documents_integration_enabled: bool,
    #[serde(default)]
    loads_closeout_integration_enabled: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerServiceRulesRecord {
    #[serde(default)]
    id: Option<String>,
    customer_id: String,
    #[serde(default)]
    check_call_frequency_minutes: Option<i32>,
    #[serde(default)]
    customer_update_sla_minutes: Option<i32>,
    #[serde(default)]
    tracking_visibility_required: bool,
    #[serde(default)]
    late_pickup_escalation_minutes: Option<i32>,
    #[serde(default)]
    late_delivery_escalation_minutes: Option<i32>,
    #[serde(default)]
    document_turnaround_sla_hours: Option<i32>,
    #[serde(default)]
    tender_response_sla_minutes: Option<i32>,
    #[serde(default)]
    after_hours_handling: Option<String>,
    #[serde(default)]
    tracking_integration_enabled: bool,
    #[serde(default)]
    tasks_integration_enabled: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerTenderRulesRecord {
    #[serde(default)]
    id: Option<String>,
    customer_id: String,
    #[serde(default)]
    manual_tender_enabled: bool,
    #[serde(default)]
    edi_tender_enabled: bool,
    #[serde(default)]
    auto_accept_enabled: bool,
    #[serde(default)]
    auto_accept_rules: Option<String>,
    #[serde(default)]
    reject_rules: Option<String>,
    #[serde(default)]
    required_reference_types: Vec<String>,
    #[serde(default)]
    appointment_requirements: Option<String>,
    #[serde(default)]
    tender_timeout_sla_minutes: Option<i32>,
    #[serde(default)]
    tender_failure_queue: Option<String>,
    #[serde(default)]
    edi_tenders_integration_enabled: bool,
    #[serde(default)]
    loads_integration_enabled: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerContractRecord {
    id: String,
    customer_id: String,
    #[serde(default)]
    contract_number: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    effective_date: Option<String>,
    #[serde(default)]
    expiration_date: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    lane_count: i64,
    #[serde(default)]
    approval_state: Option<String>,
    #[serde(default)]
    document_links: Vec<String>,
    #[serde(default)]
    expired: bool,
    #[serde(default)]
    expiring_soon: bool,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerTaskRecord {
    id: String,
    customer_id: String,
    title: String,
    status: String,
    task_type: String,
    #[serde(default)]
    queue: Option<String>,
    #[serde(default)]
    assigned_user_id: Option<String>,
    #[serde(default)]
    due_at: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerOnboardingChecklistTemplateRecord {
    id: String,
    customer_id: String,
    template_name: String,
    #[serde(default)]
    customer_type: Option<String>,
    #[serde(default)]
    segment_key: Option<String>,
    #[serde(default)]
    active: bool,
    created_at: String,
    updated_at: String,
    #[serde(default)]
    items: Vec<CustomerOnboardingChecklistItemRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerOnboardingChecklistItemRecord {
    id: String,
    template_id: String,
    item_key: String,
    title: String,
    task_type: String,
    #[serde(default)]
    queue: Option<String>,
    #[serde(default)]
    owner_user_id: Option<String>,
    #[serde(default)]
    due_offset_days: Option<i32>,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    sort_order: i32,
    #[serde(default)]
    created_task_id: Option<String>,
    #[serde(default)]
    completed_at: Option<String>,
    #[serde(default)]
    completed_by_user_id: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerCommunicationTemplateRecord {
    id: String,
    customer_id: String,
    template_key: String,
    template_name: String,
    template_type: String,
    channel: String,
    #[serde(default)]
    subject_template: Option<String>,
    #[serde(default)]
    body_template: Option<String>,
    #[serde(default)]
    merge_fields: Vec<String>,
    #[serde(default)]
    restricted_merge_fields: Vec<String>,
    approval_status: String,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    approved_by_user_id: Option<String>,
    #[serde(default)]
    approved_at: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    restricted_content_redacted: bool,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerNotificationConsentRecord {
    id: String,
    customer_id: String,
    #[serde(default)]
    contact_id: Option<String>,
    #[serde(default)]
    communication_preference_id: Option<String>,
    notification_channel: String,
    consent_state: String,
    #[serde(default)]
    consent_source: Option<String>,
    #[serde(default)]
    consented_at: Option<String>,
    #[serde(default)]
    revoked_at: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerSecurityIncidentRecord {
    id: String,
    customer_id: String,
    incident_key: String,
    title: String,
    #[serde(default)]
    owner_user_id: Option<String>,
    severity: String,
    #[serde(default)]
    affected_systems: Vec<String>,
    status: String,
    #[serde(default)]
    resolution: Option<String>,
    #[serde(default)]
    details: Option<String>,
    #[serde(default)]
    portal_user_ids: Vec<String>,
    #[serde(default)]
    api_subscription_ids: Vec<String>,
    #[serde(default)]
    audit_event_ids: Vec<String>,
    #[serde(default)]
    task_ids: Vec<String>,
    #[serde(default)]
    opened_at: Option<String>,
    #[serde(default)]
    resolved_at: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    details_restricted: bool,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerPortalImpersonationSessionRecord {
    id: String,
    customer_id: String,
    target_portal_user_id: String,
    target_portal_user_email: String,
    actor_user_id: String,
    reason: String,
    state: String,
    #[serde(default)]
    mutation_allowed: bool,
    started_at: String,
    #[serde(default)]
    ended_at: Option<String>,
    #[serde(default)]
    ended_by_user_id: Option<String>,
    #[serde(default)]
    end_reason: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerApiSubscriptionRecord {
    id: String,
    customer_id: String,
    endpoint: String,
    #[serde(default)]
    event_types: Vec<String>,
    status: String,
    #[serde(default)]
    owner_user_id: Option<String>,
    #[serde(default)]
    last_delivery_state: Option<String>,
    #[serde(default)]
    last_delivery_at: Option<String>,
    #[serde(default)]
    secret_ref: Option<String>,
    #[serde(default)]
    endpoint_redacted: bool,
    #[serde(default)]
    secret_ref_redacted: bool,
    #[serde(default)]
    notes: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerWebhookDeliveryRecord {
    id: String,
    customer_id: String,
    #[serde(default)]
    subscription_id: Option<String>,
    event_type: String,
    delivery_status: String,
    attempt_number: i32,
    #[serde(default)]
    response_code: Option<i32>,
    retry_count: i32,
    #[serde(default)]
    failure_reason: Option<String>,
    #[serde(default)]
    task_id: Option<String>,
    #[serde(default)]
    payload_redacted: bool,
    #[serde(default)]
    next_retry_at: Option<String>,
    #[serde(default)]
    delivered_at: Option<String>,
    #[serde(default)]
    suppressed_at: Option<String>,
    #[serde(default)]
    suppression_reason: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerReferenceValidationPatternRecord {
    id: String,
    customer_id: String,
    reference_name: String,
    #[serde(default)]
    regex_pattern: Option<String>,
    #[serde(default)]
    min_length: Option<i32>,
    #[serde(default)]
    max_length: Option<i32>,
    #[serde(default)]
    unique_per_load: bool,
    #[serde(default)]
    required_for_new_load: bool,
    #[serde(default)]
    required_for_tender_intake: bool,
    #[serde(default)]
    operator_error_message: Option<String>,
    #[serde(default)]
    effective_start_date: Option<String>,
    #[serde(default)]
    effective_end_date: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CustomerFacilityAppointmentSchedulingRecord {
    #[serde(default)]
    id: Option<String>,
    customer_id: String,
    scheduling_provider: String,
    #[serde(default)]
    credentials_reference: Option<String>,
    #[serde(default)]
    scheduling_rules: serde_json::Value,
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    links_to_loads: bool,
    #[serde(default)]
    links_to_tracking: bool,
    #[serde(default)]
    last_failure_reason: Option<String>,
    #[serde(default)]
    last_failure_at: Option<String>,
    #[serde(default)]
    credentials_redacted: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CustomerDataRetentionPolicyRecord {
    #[serde(default)]
    id: Option<String>,
    customer_id: String,
    #[serde(default)]
    retention_rules: serde_json::Value,
    #[serde(default)]
    legal_hold_override: bool,
    #[serde(default)]
    purge_policy: serde_json::Value,
    #[serde(default)]
    purge_eligible_after: serde_json::Value,
    #[serde(default)]
    purge_blocked_reason: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CustomerPurgeWorkflowRecord {
    #[serde(default)]
    id: Option<String>,
    customer_id: String,
    decision_state: String,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    confirmed: bool,
    #[serde(default)]
    retention_eligible: bool,
    #[serde(default)]
    legal_hold_active: bool,
    #[serde(default)]
    active_operational_references: serde_json::Value,
    #[serde(default)]
    affected_records: serde_json::Value,
    #[serde(default)]
    blockers: serde_json::Value,
    #[serde(default)]
    decided_by_user_id: Option<String>,
    #[serde(default)]
    decided_at: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerOffboardingWorkflowResponse {
    #[serde(default)]
    workflow: CustomerOffboardingWorkflowRecord,
    #[serde(default)]
    blockers: Vec<CustomerOffboardingBlocker>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerOffboardingWorkflowRecord {
    #[serde(default)]
    id: Option<String>,
    customer_id: String,
    state: String,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    owner_user_id: Option<String>,
    #[serde(default)]
    effective_date: Option<String>,
    #[serde(default)]
    open_load_review_completed: bool,
    #[serde(default)]
    open_invoice_review_completed: bool,
    #[serde(default)]
    document_retention_review_completed: bool,
    #[serde(default)]
    portal_access_removed: bool,
    #[serde(default)]
    completed_at: Option<String>,
    #[serde(default)]
    completed_by_user_id: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerOffboardingBlocker {
    code: String,
    label: String,
    #[serde(default)]
    count: i64,
    review_field: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerTaskSummary {
    #[serde(default)]
    total: i64,
    #[serde(default)]
    open: i64,
    #[serde(default)]
    overdue: i64,
    #[serde(default)]
    next_due_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerRiskSummary {
    #[serde(default)]
    flags: Vec<String>,
    #[serde(default)]
    risk_flags: Option<String>,
    #[serde(default)]
    blocked: bool,
    #[serde(default)]
    credit_hold: bool,
    #[serde(default)]
    missing_setup: bool,
    #[serde(default)]
    missing_documents: bool,
    #[serde(default)]
    overdue_tasks: i64,
    #[serde(default)]
    expired_contracts: i64,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct CustomerActivityRecord {
    id: String,
    route: String,
    operation: String,
    #[serde(default)]
    activity_type: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerFieldChangeHistoryRecord {
    id: String,
    customer_id: String,
    field_name: String,
    #[serde(default)]
    previous_value: Option<String>,
    #[serde(default)]
    new_value: Option<String>,
    #[serde(default)]
    value_redacted: bool,
    #[serde(default)]
    actor_email: Option<String>,
    changed_at: String,
    route: String,
    operation: String,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    idempotency_key: Option<String>,
    created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct CustomerApiError {
    error: String,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    validation_error: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
}

#[component]
pub fn CustomersPage() -> impl IntoView {
    let customers = create_rw_signal(Vec::<CustomerRow>::new());
    let state = create_rw_signal(CustomerShellState::Loading);
    let query = use_query_map();
    let navigate = use_navigate();
    let filters = create_memo(move |_| customer_filters_from_query(&query.get().to_query_string()));
    let permissions = create_rw_signal(Vec::<String>::new());

    create_effect(move |_| {
        let route = customer_api_route_from_filters(&filters.get());
        state.set(CustomerShellState::Loading);
        customers.set(Vec::new());

        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    state.try_set(CustomerShellState::PermissionDenied);
                }
                Ok(response) if response.ok() => {
                    match response.json::<CustomerListResponse>().await {
                        Ok(payload) if payload.customers.is_empty() => {
                            customers.try_set(payload.customers);
                            state.try_set(CustomerShellState::Empty);
                        }
                        Ok(payload) => {
                            customers.try_set(payload.customers);
                            state.try_set(CustomerShellState::Ready);
                        }
                        Err(_) => {
                            state.try_set(CustomerShellState::Error(
                                "Customers unavailable.".to_string(),
                            ));
                        }
                    }
                }
                Ok(_) | Err(_) => {
                    state.try_set(CustomerShellState::Error(
                        "Customers unavailable.".to_string(),
                    ));
                }
            }
        });
    });

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get("/api/auth/session").send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<CustomerSessionResponse>().await {
                        permissions.try_set(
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

    let selected_customer = move || {
        let current_filters = filters.get();
        let visible = customer_filtered_sorted_rows(&customers.get(), &current_filters);

        current_filters
            .selected_id
            .is_empty()
            .then(|| visible.first().cloned())
            .flatten()
            .or_else(|| {
                visible
                    .iter()
                    .find(|customer| customer.id == current_filters.selected_id)
                    .cloned()
            })
            .or_else(|| visible.first().cloned())
    };

    view! {
        <section class="feature-page enterprise-route-shell phase5-route-aligned phase5-network-route">
            <header class="feature-header enterprise-command-header">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>"Customers"</h1>
                </div>
                <button
                    class="primary-action"
                    type="button"
                    disabled=move || !customer_can_create(&permissions.get())
                    title=move || customer_permission_title(customer_can_create(&permissions.get()), "Create customers")
                >
                    "New Customer"
                </button>
            </header>

            <section class="feature-layout">
                <section class="work-area">
                    <nav class="queue-tabs" aria-label="Customer work queues">
                        {TABS.iter().map(|tab| view! {
                            <button
                                class:active=move || customer_tab_active(tab, &filters.get())
                                type="button"
                                aria-pressed=move || customer_tab_active(tab, &filters.get()).to_string()
                                on:click={
                                    let navigate = navigate.clone();
                                    move |_| {
                                        navigate(&customer_tab_url(tab), Default::default());
                                    }
                                }
                            >
                                {*tab}
                            </button>
                        }).collect_view()}
                    </nav>
                    <div class="grid-header">
                        <h2>{move || customer_queue_title(&filters.get())}</h2>
                        <div class="grid-tools">
                            <button
                                type="button"
                                on:click={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |_| {
                                        let current = query.get_untracked().to_query_string();
                                        let next_refresh = if customer_query_value(&current, "refresh") == "1" {
                                            "2"
                                        } else {
                                            "1"
                                        };
                                        let url = if current.trim().is_empty() {
                                            format!("/customers?refresh={next_refresh}")
                                        } else {
                                            customer_filter_url_with(&current, "refresh", next_refresh)
                                        };
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                "Refresh"
                            </button>
                            <button
                                type="button"
                                disabled=move || !customer_can_export(&permissions.get())
                                title=move || customer_permission_title(customer_can_export(&permissions.get()), "Export customers")
                            >
                                "Export"
                            </button>
                        </div>
                    </div>
                    <div class="filter-bar" aria-label="Customer filters">
                        <label>
                            <span>"Search"</span>
                            <input
                                type="search"
                                placeholder="Name, DBA, contact, city, state, external ID"
                                prop:value=move || filters.get().q
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "q", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            />
                        </label>
                        <label>
                            <span>"Status"</span>
                            <select
                                prop:value=move || filters.get().status
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "status", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {STATUS_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Credit"</span>
                            <select
                                prop:value=move || filters.get().credit_status
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "credit_status", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {CREDIT_STATUS_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Setup state"</span>
                            <select
                                prop:value=move || filters.get().setup_state
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "setup_state", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {SETUP_STATE_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Setup"</span>
                            <select
                                prop:value=move || if filters.get().missing_setup { "yes".to_string() } else { String::new() }
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "missing_setup", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                <option value="">"Any setup"</option>
                                <option value="yes">"Missing setup"</option>
                            </select>
                        </label>
                        <label>
                            <span>"Open loads"</span>
                            <select
                                prop:value=move || if filters.get().open_loads { "yes".to_string() } else { String::new() }
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "open_loads", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {BOOLEAN_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Tenders"</span>
                            <select
                                prop:value=move || if filters.get().tenders { "yes".to_string() } else { String::new() }
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "tenders", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {BOOLEAN_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"EDI/API state"</span>
                            <select
                                prop:value=move || filters.get().edi_state
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "edi_state", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {EDI_STATE_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"EDI/API"</span>
                            <select
                                prop:value=move || if filters.get().edi_enabled { "yes".to_string() } else { String::new() }
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "edi_enabled", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {BOOLEAN_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Document state"</span>
                            <select
                                prop:value=move || filters.get().document_state
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "document_state", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {DOCUMENT_STATE_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Docs"</span>
                            <select
                                prop:value=move || if filters.get().documents_missing { "yes".to_string() } else { String::new() }
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "documents_missing", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {BOOLEAN_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Risk"</span>
                            <select
                                prop:value=move || filters.get().risk_state
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "risk_state", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {RISK_STATE_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Segment"</span>
                            <select
                                prop:value=move || filters.get().segment
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "segment", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {CUSTOMER_SEGMENT_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"View"</span>
                            <select
                                prop:value=move || filters.get().saved_view
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "saved_view", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {CUSTOMER_SAVED_VIEW_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Owner"</span>
                            <input
                                type="search"
                                placeholder="Account owner"
                                prop:value=move || filters.get().owner
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "owner", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            />
                        </label>
                        <label>
                            <span>"Region"</span>
                            <input
                                type="search"
                                placeholder="Region"
                                prop:value=move || filters.get().region
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "region", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            />
                        </label>
                        <label>
                            <span>"Type"</span>
                            <input
                                type="search"
                                placeholder="Customer type"
                                prop:value=move || filters.get().customer_type
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "customer_type", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            />
                        </label>
                        <button
                            type="button"
                            on:click={
                                let navigate = navigate.clone();
                                let query = query.clone();
                                move |_| {
                                    let url = customer_filters_clear_url(&query.get_untracked().to_query_string());
                                    navigate(&url, Default::default());
                                }
                            }
                        >
                            "Clear"
                        </button>
                    </div>
                    <div class="filter-bar" aria-label="Customer sorting and pagination">
                        <label>
                            <span>"Sort"</span>
                            <select
                                prop:value=move || filters.get().sort
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "sort", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {SORT_OPTIONS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Rows"</span>
                            <select
                                prop:value=move || filters.get().limit.to_string()
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "limit", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {PAGE_LIMITS.iter().map(|limit| view! { <option value=limit.to_string()>{limit.to_string()}</option> }).collect_view()}
                            </select>
                        </label>
                        <button
                            type="button"
                            disabled=move || filters.get().cursor == 0
                            on:click={
                                let navigate = navigate.clone();
                                let query = query.clone();
                                move |_| {
                                    let current = filters.get_untracked();
                                    let cursor = customer_previous_cursor(&current);
                                    let url = customer_pagination_url(&query.get_untracked().to_query_string(), cursor);
                                    navigate(&url, Default::default());
                                }
                            }
                        >
                            "Previous"
                        </button>
                        <span>{move || {
                            let current = filters.get();
                            let total = customer_filtered_sorted_rows(&customers.get(), &current).len();
                            customer_pagination_label(current.cursor, current.limit, total)
                        }}</span>
                        <button
                            type="button"
                            disabled=move || {
                                let current = filters.get();
                                customer_filtered_sorted_rows(&customers.get(), &current).len() <= current.cursor + current.limit
                            }
                            on:click={
                                let navigate = navigate.clone();
                                let query = query.clone();
                                move |_| {
                                    let current = filters.get_untracked();
                                    let cursor = customer_next_cursor(&current);
                                    let url = customer_pagination_url(&query.get_untracked().to_query_string(), cursor);
                                    navigate(&url, Default::default());
                                }
                            }
                        >
                            "Next"
                        </button>
                    </div>
                    <div class="table-wrap">
                        <table aria-label="Customers directory" role="grid">
                            <thead>
                                <tr>
                                    {COLUMNS.iter().map(|column| view! { <th scope="col">{*column}</th> }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let selected_id = query.with(|query| query.get("selected_id").cloned());
                                    let visible = customer_visible_rows(&customers.get(), &filters.get());
                                    customer_table_body(customer_visible_state(state.get(), visible.len()), visible, selected_id)
                                }}
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector">
                    {move || customer_profile_inspector(selected_customer(), permissions.get())}
                </aside>
            </section>
        </section>
    }
}

#[component]
pub fn CustomerDetailPage() -> impl IntoView {
    let navigate = use_navigate();
    let params = use_params_map();
    let query = use_query_map();
    let customer_id = create_memo(move |_| {
        params
            .get()
            .get("customer_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });
    let detail = create_rw_signal(None::<CustomerDetail>);
    let detail_response = create_rw_signal(None::<CustomerDetailResponse>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let permissions = create_rw_signal(Vec::<String>::new());
    let restore_status = create_rw_signal(None::<String>);
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        let id = customer_id.get();
        loading.set(true);
        error.set(None);
        detail.set(None);
        detail_response.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(&format!("/api/customers/{id}")).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<CustomerDetailResponse>().await {
                        Ok(record) => {
                            detail.set(Some(record.customer.clone()));
                            detail_response.set(Some(record));
                        }
                        Err(_) => error.set(Some("Customer unavailable".to_string())),
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        let message = match response.json::<CustomerApiError>().await {
                            Ok(payload) => {
                                customer_operator_error_message(status, "Customer", &payload)
                            }
                            Err(_) => detail_error_message(status, "Customer"),
                        };
                        error.set(Some(message));
                    }
                }
                Err(_) => error.set(Some("Customer unavailable".to_string())),
            }

            loading.set(false);
        });
    });

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get("/api/auth/session").send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<CustomerSessionResponse>().await {
                        permissions.try_set(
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

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>{move || detail.get().map(|record| record.name).unwrap_or_else(|| "Customer".to_string())}</h1>
                </div>
                <div class="grid-tools">
                    <button
                        type="button"
                        disabled=move || {
                            detail
                                .get()
                                .as_ref()
                                .map(|record| !customer_can_restore(record, &permissions.get()))
                                .unwrap_or(true)
                        }
                        title=move || {
                            detail
                                .get()
                                .as_ref()
                                .map(|record| customer_restore_title(record, &permissions.get()))
                                .unwrap_or_default()
                        }
                        on:click=move |_| {
                            let Some(customer) = detail.get_untracked() else {
                                return;
                            };
                            let id = customer.id.clone();
                            let detail = detail;
                            let detail_response = detail_response;
                            let restore_status = restore_status;
                            spawn_local(async move {
                                restore_status.set(Some("Restoring customer".to_string()));
                                match restore_customer_from_detail(&id).await {
                                    Ok(restored) => {
                                        detail.set(Some(restored.clone()));
                                        if let Some(mut response) = detail_response.get_untracked() {
                                            response.customer = restored;
                                            detail_response.set(Some(response));
                                        }
                                        restore_status.set(Some("Customer restored to inactive".to_string()));
                                    }
                                    Err(message) => restore_status.set(Some(message)),
                                }
                            });
                        }
                    >
                        "Restore"
                    </button>
                    <button
                        class="primary-action"
                        type="button"
                        disabled=move || detail.get().is_some_and(|record| record.load_creation_blocked)
                        title=move || detail.get().map(customer_new_load_title).unwrap_or_default()
                    >
                        {move || detail.get().map(customer_new_load_label).unwrap_or_else(|| "New Load".to_string())}
                    </button>
                </div>
            </header>
            {customer_detail_tabs_view()}
            <section class="work-area detail-shell">
                {move || restore_status.get().map(|message| view! {
                    <div class="search-alert">{message}</div>
                })}
                <div class="grid-header">
                    <h2>"Customer Overview"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                {move || detail_panel(
                    loading.get(),
                    error.get(),
                    detail.get().map(|record| vec![
                        ("Status".to_string(), record.status),
                        ("Status reason".to_string(), optional_value(record.status_reason)),
                        ("New Load".to_string(), customer_new_load_state(record.load_creation_blocked)),
                        ("External Ref".to_string(), optional_value(record.external_ref)),
                        ("Email".to_string(), optional_value(record.email)),
                        ("Phone".to_string(), optional_value(record.phone)),
                        ("Updated".to_string(), compact_date(&record.updated_at)),
                        ("ID".to_string(), record.id),
                    ]),
                )}
                {move || customer_detail_sections_view(
                    loading.get(),
                    error.get(),
                    detail_response.get(),
                    customer_lane_history_filter_from_query(&query.get().to_query_string()),
                )}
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

fn customer_operator_error_message(status: u16, label: &str, payload: &CustomerApiError) -> String {
    let base = payload
        .validation_error
        .as_deref()
        .map(customer_validation_error_label)
        .or_else(|| {
            payload
                .code
                .as_deref()
                .or(Some(payload.error.as_str()))
                .map(customer_validation_error_label)
        })
        .filter(|message| *message != "Customer validation failed")
        .map(str::to_string)
        .or_else(|| {
            payload
                .message
                .as_deref()
                .map(str::trim)
                .filter(|message| customer_operator_error_text_safe(message))
                .map(str::to_string)
        })
        .unwrap_or_else(|| detail_error_message(status, label));

    payload
        .correlation_id
        .as_deref()
        .map(str::trim)
        .filter(|correlation_id| customer_correlation_id_safe(correlation_id))
        .map(|correlation_id| format!("{base} (ref {correlation_id})"))
        .unwrap_or(base)
}

fn customer_validation_error_label(code: &str) -> &'static str {
    match customer_validation_error_category(code) {
        "missing_customer_name" => "Customer name is required",
        "invalid_customer_status" => "Customer status is invalid",
        "duplicate_customer_name" => "Customer already exists",
        "invalid_customer_contact" => "Customer contact is invalid",
        "invalid_customer_address" => "Customer address is invalid",
        "invalid_customer_billing_rule" => "Customer billing rule is invalid",
        "invalid_customer_service_rule" => "Customer service rule is invalid",
        "invalid_customer_document_requirement" => "Customer document requirement is invalid",
        "invalid_customer_tender_rule" => "Customer tender rule is invalid",
        "invalid_customer_contract" => "Customer contract is invalid",
        "invalid_customer_portal_user_email" => "Customer portal email is invalid",
        "duplicate_customer_portal_user_email" => "Customer portal email is duplicated",
        "invalid_customer_portal_user_status" => "Customer portal status is invalid",
        "too_many_customer_portal_users" => "Too many customer portal users",
        "missing_customer_portal_impersonation_reason" => "Portal impersonation reason is required",
        "missing_customer_portal_impersonation_target_user" => {
            "Portal impersonation target user is required"
        }
        "customer_portal_impersonation_permission_denied" => {
            "Portal impersonation permission required"
        }
        "customer_portal_impersonation_mutation_not_allowed" => {
            "Portal impersonation mutation is not allowed"
        }
        "missing_customer_communication_contact" => "Communication contact is required",
        "duplicate_customer_communication_contact" => "Communication contact is duplicated",
        "invalid_customer_communication_channel" => "Communication channel is invalid",
        "invalid_customer_quiet_hours" => "Communication quiet hours are invalid",
        "invalid_customer_communication_rule" => "Communication rule is invalid",
        "too_many_customer_communication_preferences" => "Too many communication preferences",
        "missing_customer_communication_template_name" => "Communication template name is required",
        "missing_customer_communication_template_body" => "Communication template body is required",
        "invalid_customer_communication_template_type" => "Communication template type is invalid",
        "customer_communication_template_approval_required" => {
            "Communication template approval is required before activation"
        }
        "customer_communication_template_restricted_field_forbidden" => {
            "Restricted merge field permission required"
        }
        "duplicate_customer_communication_template_key" => {
            "Communication template key is duplicated"
        }
        "too_many_customer_communication_templates" => "Too many communication templates",
        "customer_notification_consent_missing" => {
            "Notification consent is required before sending"
        }
        "customer_notification_consent_revoked" => {
            "Notification consent was revoked; prevent sending"
        }
        "customer_notification_consent_required" => "Notification consent controls are required",
        "customer_notification_consents_query_failed" => "Notification consents unavailable",
        "customer_notification_consents_update_failed" => {
            "Notification consents could not be saved"
        }
        "customer_notification_consents_audit_failed" => {
            "Notification consent audit could not be saved"
        }
        "missing_customer_notification_consent_contact" => {
            "Notification consent must link to a contact or communication preference"
        }
        "invalid_customer_notification_consent_channel" => {
            "Notification consent channel is invalid"
        }
        "invalid_customer_notification_consent_state" => "Notification consent state is invalid",
        "duplicate_customer_notification_consent" => "Notification consent is duplicated",
        "too_many_customer_notification_consents" => "Too many notification consents",
        "customer_security_incidents_query_failed" => "Security incidents unavailable",
        "customer_security_incidents_update_failed" => "Security incidents could not be saved",
        "customer_security_incidents_audit_failed" => "Security incident audit could not be saved",
        "customer_security_incident_detail_forbidden" => {
            "Security incident details require permission"
        }
        "missing_customer_security_incident_title" => "Security incident title is required",
        "invalid_customer_security_incident_severity" => "Security incident severity is invalid",
        "invalid_customer_security_incident_status" => "Security incident status is invalid",
        "duplicate_customer_security_incident_key" => "Security incident key is duplicated",
        "too_many_customer_security_incidents" => "Too many security incidents",
        "missing_customer_api_subscription_endpoint" => "API subscription endpoint is required",
        "invalid_customer_api_subscription_event_type" => "API subscription event type is invalid",
        "invalid_customer_api_subscription_status" => "API subscription status is invalid",
        "duplicate_customer_api_subscription_endpoint" => "API subscription endpoint is duplicated",
        "customer_api_subscription_secret_forbidden" => {
            "API subscription secret must use an approved secret reference"
        }
        "customer_api_subscription_secret_redacted" => "API subscription secret is redacted",
        "too_many_customer_api_subscriptions" => "Too many API subscriptions",
        "customer_api_subscriptions_update_failed" => "API subscriptions update failed",
        "customer_webhook_delivery_retry_failed" => "Webhook delivery retry failed",
        "customer_webhook_delivery_suppression_failed" => "Webhook delivery suppression failed",
        "customer_webhook_delivery_audit_failed" => "Webhook delivery audit failed",
        "missing_customer_webhook_delivery_reason" => "Webhook delivery action reason is required",
        "customer_webhook_delivery_payload_redacted" => "Webhook delivery payload is redacted",
        "customer_reference_validation_patterns_update_failed" => {
            "Reference validation patterns update failed"
        }
        "customer_reference_validation_patterns_audit_failed" => {
            "Reference validation patterns audit failed"
        }
        "missing_customer_reference_name" => "Reference name is required",
        "invalid_customer_reference_regex_pattern" => "Reference regex pattern is invalid",
        "invalid_customer_reference_length_rule" => "Reference length rule is invalid",
        "duplicate_customer_reference_name" => "Reference name is duplicated",
        "invalid_customer_reference_effective_date_range" => {
            "Reference effective date range is invalid"
        }
        "too_many_customer_reference_validation_patterns" => {
            "Too many reference validation patterns"
        }
        "customer_reference_validation_failed" => "Customer reference validation failed",
        "customer_facility_appointment_scheduling_update_failed" => {
            "Facility appointment scheduling update failed"
        }
        "customer_facility_appointment_scheduling_audit_failed" => {
            "Facility appointment scheduling audit failed"
        }
        "missing_customer_facility_scheduling_provider" => {
            "Facility scheduling provider is required"
        }
        "invalid_customer_facility_scheduling_credentials_reference" => {
            "Facility scheduling credentials reference is invalid"
        }
        "invalid_customer_facility_scheduling_rules" => "Facility scheduling rules are invalid",
        "customer_facility_scheduling_credentials_redacted" => {
            "Facility scheduling credentials are redacted"
        }
        "customer_holiday_calendar_import_preview_failed" => {
            "Holiday calendar import preview failed"
        }
        "customer_holiday_calendar_import_failed" => "Holiday calendar import failed",
        "customer_holiday_calendar_import_audit_failed" => "Holiday calendar import audit failed",
        "missing_customer_holiday_calendar_import_timezone" => {
            "Holiday calendar import timezone is required"
        }
        "invalid_customer_holiday_calendar_import_timezone" => {
            "Holiday calendar import timezone is invalid"
        }
        "invalid_customer_holiday_calendar_import_date" => {
            "Holiday calendar import date is invalid"
        }
        "duplicate_customer_holiday_calendar_import_date" => {
            "Holiday calendar import has duplicate dates"
        }
        "customer_holiday_calendar_timezone_conflict" => {
            "Holiday calendar import has timezone conflicts"
        }
        "customer_holiday_calendar_inactive" => {
            "Holiday calendar import includes inactive calendars"
        }
        "customer_holiday_calendar_location_not_found" => {
            "Holiday calendar import location is unavailable"
        }
        "too_many_customer_holiday_calendar_import_rows" => "Too many holiday calendar import rows",
        "missing_customer_compliance_requirement" => "Compliance requirement is required",
        "duplicate_customer_compliance_requirement" => "Compliance requirement is duplicated",
        "invalid_customer_compliance_record_type" => "Compliance record type is invalid",
        "invalid_customer_compliance_status" => "Compliance status is invalid",
        "invalid_customer_compliance_date_range" => "Compliance date range is invalid",
        "too_many_customer_compliance_records" => "Too many compliance records",
        "invalid_customer_scorecard_period" => "Scorecard period is invalid",
        "invalid_customer_scorecard_count" => "Scorecard counts are invalid",
        "invalid_customer_scorecard_revenue" => "Scorecard revenue is invalid",
        "customer_scorecard_financial_forbidden" => "Scorecard financial permission required",
        "missing_customer_claim_number" => "Claim number is required",
        "duplicate_customer_claim_number" => "Claim number is duplicated",
        "invalid_customer_claim_status" => "Claim status is invalid",
        "invalid_customer_claim_amount" => "Claim amount is invalid",
        "too_many_customer_claims" => "Too many customer claims",
        "customer_claim_financial_forbidden" => "Claim financial permission required",
        "missing_customer_invoice_dispute_number" => "Invoice dispute number is required",
        "duplicate_customer_invoice_dispute_number" => "Invoice dispute number is duplicated",
        "missing_customer_invoice_dispute_reason" => "Invoice dispute reason is required",
        "invalid_customer_invoice_dispute_status" => "Invoice dispute status is invalid",
        "invalid_customer_invoice_dispute_amount" => "Invoice dispute amount is invalid",
        "too_many_customer_invoice_disputes" => "Too many invoice disputes",
        "too_many_customer_invoice_dispute_documents" => "Too many invoice dispute documents",
        "customer_invoice_dispute_financial_forbidden" => {
            "Invoice dispute financial permission required"
        }
        "missing_customer_service_failure_number" => "Service failure number is required",
        "duplicate_customer_service_failure_number" => "Service failure number is duplicated",
        "missing_customer_service_failure_type" => "Service failure type is required",
        "invalid_customer_service_failure_status" => "Service failure status is invalid",
        "invalid_customer_service_failure_resolution_date" => {
            "Service failure resolution date is invalid"
        }
        "too_many_customer_service_failures" => "Too many service failures",
        "missing_customer_automation_rule_key" => "Automation rule key is required",
        "duplicate_customer_automation_rule_key" => "Automation rule key is duplicated",
        "invalid_customer_automation_rule_type" => "Automation rule type is invalid",
        "missing_customer_automation_condition" => "Automation condition is required",
        "missing_customer_automation_action" => "Automation action is required",
        "invalid_customer_automation_priority" => "Automation priority is invalid",
        "invalid_customer_automation_escalation" => "Automation escalation is invalid",
        "customer_automation_dry_run_required" => "Automation dry run is required",
        "too_many_customer_automation_rules" => "Too many automation rules",
        "missing_customer_approval_type" => "Approval type is required",
        "invalid_customer_approval_type" => "Approval type is invalid",
        "missing_customer_approval_summary" => "Approval change summary is required",
        "missing_customer_approval_route" => "Approval route is required",
        "invalid_customer_approval_decision" => "Approval decision is invalid",
        "missing_customer_approval_reason" => "Approval reason is required",
        "customer_approval_required" => "Customer approval is required",
        "customer_approval_already_decided" => "Approval is already decided",
        "missing_customer_external_identifier_type" => "External identifier type is required",
        "duplicate_customer_external_identifier_type" => "External identifier type is duplicated",
        "invalid_customer_external_identifier_type" => "External identifier type is invalid",
        "missing_customer_external_identifier_value" => "External identifier value is required",
        "too_many_customer_external_identifiers" => "Too many external identifiers",
        "customer_external_identifier_forbidden" => "External identifier permission required",
        "customer_privacy_classification_forbidden" => "Privacy classification permission required",
        "customer_privacy_classification_query_failed" => "Privacy classification unavailable",
        "customer_export_redaction_control_failed" => "Customer export redaction controls failed",
        "missing_customer_bulk_action_type" => "Bulk action type is required",
        "invalid_customer_bulk_action_type" => "Bulk action type is invalid",
        "missing_customer_bulk_action_customers" => "Select customers before bulk action",
        "too_many_customer_bulk_action_customers" => "Too many customers selected for bulk action",
        "missing_customer_bulk_action_preview_token" => "Bulk action preview token is required",
        "customer_bulk_action_preview_required" => "Preview the bulk action before execution",
        "customer_bulk_action_conflict" => "Bulk action has conflicting customer states",
        "missing_customer_sla_calendar_scope" => "SLA calendar scope is required",
        "invalid_customer_sla_calendar_scope" => "SLA calendar scope is invalid",
        "missing_customer_sla_calendar_timezone" => "SLA calendar timezone is required",
        "invalid_customer_sla_calendar_timezone" => "SLA calendar timezone is invalid",
        "invalid_customer_sla_business_hours" => "SLA business hours are invalid",
        "invalid_customer_sla_weekend_days" => "SLA weekend days are invalid",
        "invalid_customer_sla_holiday_dates" => "SLA holiday dates are invalid",
        "invalid_customer_sla_quiet_hours" => "SLA quiet hours are invalid",
        "invalid_customer_sla_emergency_contact_window" => {
            "SLA emergency contact window is invalid"
        }
        "invalid_customer_sla_calendar_inheritance" => "SLA calendar inheritance is invalid",
        "customer_sla_calendar_location_not_found" => "SLA calendar location is unavailable",
        "too_many_customer_sla_calendars" => "Too many SLA calendars",
        "customer_permission_denied" => "Customer permission required",
        "customer_cross_company_forbidden" => "Customer is outside your company",
        _ => "Customer validation failed",
    }
}

fn customer_validation_error_category(code: &str) -> &str {
    match code {
        "missing_customer_legal_name" => "missing_customer_name",
        "duplicate_customer" => "duplicate_customer_name",
        "customer_contact_sensitive_forbidden"
        | "customer_credit_fields_forbidden"
        | "customer_rate_fields_forbidden"
        | "customer_location_precise_coordinates_forbidden"
        | "customer_note_customer_facing_forbidden"
        | "customer_note_sensitive_forbidden"
        | "forbidden" => "customer_permission_denied",
        code if code.contains("contact") => "invalid_customer_contact",
        code if code.contains("address") || code.contains("location") => "invalid_customer_address",
        code if code.contains("invoice_dispute") => code,
        code if code.contains("billing") || code.contains("invoice") => {
            "invalid_customer_billing_rule"
        }
        code if code.contains("service_failure") => code,
        code if code.contains("automation") => code,
        code if code.contains("approval") => code,
        code if code.contains("governance") => code,
        code if code.contains("external_identifier") => code,
        code if code.contains("privacy_classification") => code,
        code if code.contains("export_redaction") => code,
        code if code.contains("bulk_action") => code,
        code if code.contains("sla_calendar") || code.contains("sla_") => code,
        code if code.contains("document_requirement") => "invalid_customer_document_requirement",
        code if code.contains("service")
            || code.contains("check_call")
            || code.contains("customer_update_sla")
            || code.contains("tracking_visibility")
            || code.contains("late_pickup")
            || code.contains("late_delivery")
            || code.contains("document_turnaround") =>
        {
            "invalid_customer_service_rule"
        }
        code if code.contains("tender") => "invalid_customer_tender_rule",
        code if code.contains("scorecard") => code,
        code if code.contains("claim") => code,
        code if code.contains("contract") || code.contains("rate") => "invalid_customer_contract",
        code => code,
    }
}

fn customer_operator_error_text_safe(message: &str) -> bool {
    let normalized = message.to_ascii_lowercase();
    !message.is_empty()
        && message.len() <= 120
        && ![
            "secret",
            "password",
            "credential",
            "stack",
            "trace",
            "sqlx",
            "postgres",
            "connection string",
        ]
        .iter()
        .any(|blocked| normalized.contains(blocked))
}

fn customer_correlation_id_safe(correlation_id: &str) -> bool {
    !correlation_id.is_empty()
        && correlation_id.len() <= 80
        && correlation_id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
}

fn optional_value(value: Option<String>) -> String {
    value
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn optional_trimmed_string(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn temperature_range_value(min: Option<String>, max: Option<String>) -> String {
    match (
        min.and_then(|value| optional_trimmed_string(&value)),
        max.and_then(|value| optional_trimmed_string(&value)),
    ) {
        (Some(min), Some(max)) => format!("{min} to {max} F"),
        (Some(min), None) => format!("Min {min} F"),
        (None, Some(max)) => format!("Max {max} F"),
        (None, None) => "-".to_string(),
    }
}

fn customer_new_load_state(blocked: bool) -> String {
    if blocked {
        "Blocked".to_string()
    } else {
        "Allowed".to_string()
    }
}

fn customer_sandbox_badge_label(sandbox_record: bool, sandbox_reason: Option<&str>) -> String {
    if sandbox_record {
        let reason = sandbox_reason
            .and_then(optional_trimmed_string)
            .unwrap_or_else(|| "no reason provided".to_string());
        format!("Sandbox test customer - hidden from default production views - {reason}")
    } else {
        "Production customer".to_string()
    }
}

fn customer_new_load_label(customer: CustomerDetail) -> String {
    if customer.load_creation_blocked {
        "New Load blocked".to_string()
    } else if customer.status == "credit_hold" {
        "New Load - credit hold".to_string()
    } else {
        "New Load".to_string()
    }
}

fn customer_new_load_title(customer: CustomerDetail) -> String {
    if customer.load_creation_blocked {
        customer
            .status_reason
            .map(|reason| format!("Blocked: {reason}"))
            .unwrap_or_else(|| "Blocked customer".to_string())
    } else if customer.status == "credit_hold" {
        customer
            .status_reason
            .map(|reason| format!("Credit hold: {reason}"))
            .unwrap_or_else(|| "Credit hold".to_string())
    } else {
        String::new()
    }
}

fn customer_is_archived_status(status: &str) -> bool {
    normalize_filter_value(status) == "archived"
}

fn customer_can_restore(customer: &CustomerDetail, permissions: &[String]) -> bool {
    customer_is_archived_status(&customer.status)
        && customer_permission_allowed(permissions, CUSTOMER_ADMIN_PERMISSION)
}

fn customer_restore_title(customer: &CustomerDetail, permissions: &[String]) -> String {
    if !customer_is_archived_status(&customer.status) {
        "Only archived customers can be restored".to_string()
    } else if !customer_permission_allowed(permissions, CUSTOMER_ADMIN_PERMISSION) {
        "Customer admin permission required".to_string()
    } else {
        "Restore customer to inactive".to_string()
    }
}

async fn restore_customer_from_detail(id: &str) -> Result<CustomerDetail, String> {
    let (csrf, idempotency) = customer_mutation_headers(&customer_restore_idempotency_key(id));
    let request = CustomerArchiveRequest {
        reason: "Restore from customer archive view".to_string(),
    };
    let url = format!("/api/customers/{}/restore", id);
    let request = Request::patch(&url)
        .header(csrf.0, csrf.1)
        .header(idempotency.0, &idempotency.1)
        .json(&request)
        .map_err(|_| "Customer restore request could not be prepared".to_string())?;

    match request.send().await {
        Ok(response) if response.ok() => response
            .json::<CustomerArchiveResponse>()
            .await
            .map(|payload| {
                let _policy = payload.policy;
                payload.customer
            })
            .map_err(|_| "Customer restore response was unreadable".to_string()),
        Ok(response) => {
            let status = response.status();
            let message = response
                .json::<CustomerApiError>()
                .await
                .ok()
                .map(|payload| {
                    customer_operator_error_message(status, "Customer restore", &payload)
                })
                .unwrap_or_else(|| detail_error_message(status, "Customer restore"));
            Err(message)
        }
        Err(_) => Err("Customer restore unavailable".to_string()),
    }
}

fn customer_restore_idempotency_key(customer_id: &str) -> String {
    let timestamp = js_sys::Date::now() as i64;
    let safe_id = normalize_filter_value(customer_id)
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect::<String>();
    format!("customer-restore-{safe_id}-{timestamp}")
}

fn compact_date(value: &str) -> String {
    value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .replace('T', " ")
        .replace('Z', "")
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
        view! {
            <dl class="inspector-list">
                {rows.into_iter().map(|(label, value)| view! {
                    <div><dt>{label}</dt><dd>{value}</dd></div>
                }).collect_view()}
            </dl>
        }
        .into_view()
    } else {
        view! { <div class="preview-message">"No record"</div> }.into_view()
    }
}

fn customer_detail_tabs_view() -> View {
    view! {
        <nav class="detail-subnav" aria-label="Customer sections">
            {CUSTOMER_DETAIL_TABS.iter().map(|(id, label)| view! {
                <a href=format!("#{id}")>{*label}</a>
            }).collect_view()}
        </nav>
    }
    .into_view()
}

fn customer_detail_sections_view(
    loading: bool,
    error: Option<String>,
    detail: Option<CustomerDetailResponse>,
    lane_history_filter: CustomerLaneHistoryFilter,
) -> View {
    if loading || error.is_some() || detail.is_none() {
        return view! { <div class="preview-message" aria-hidden="true"></div> }.into_view();
    }

    let detail = detail.unwrap();
    let sections = customer_detail_section_rows(&detail);
    let account_health = customer_account_health_table_rows(&detail.account_health);
    let churn_risk = customer_churn_risk_table_rows(&detail.churn_risk);
    let contacts = customer_contact_table_rows(&detail.contacts);
    let locations = customer_location_table_rows(&detail.locations);
    let hierarchy = customer_hierarchy_table_rows(&detail.hierarchy);
    let portal_access = customer_portal_access_table_rows(&detail.portal_access);
    let portal_impersonation =
        customer_portal_impersonation_table_rows(&detail.portal_impersonation_sessions);
    let api_subscriptions = customer_api_subscriptions_table_rows(&detail.api_subscriptions);
    let webhook_deliveries = customer_webhook_deliveries_table_rows(&detail.webhook_deliveries);
    let reference_validation_patterns =
        customer_reference_validation_patterns_table_rows(&detail.reference_validation_patterns);
    let facility_scheduling = customer_facility_appointment_scheduling_table_rows(
        &detail.facility_appointment_scheduling,
    );
    let data_retention_policy =
        customer_data_retention_policy_table_rows(&detail.data_retention_policy);
    let purge_workflow = customer_purge_workflow_table_rows(&detail.purge_workflow);
    let communication =
        customer_communication_preferences_table_rows(&detail.communication_preferences);
    let communication_templates =
        customer_communication_template_table_rows(&detail.communication_templates);
    let notification_consents =
        customer_notification_consent_table_rows(&detail.notification_consents);
    let security_incidents = customer_security_incident_table_rows(&detail.security_incidents);
    let compliance = customer_compliance_record_table_rows(&detail.compliance_records);
    let carrier_insurance =
        customer_carrier_insurance_requirement_table_rows(&detail.carrier_insurance_requirements);
    let carrier_compliance =
        customer_carrier_compliance_requirement_table_rows(&detail.carrier_compliance_requirements);
    let margin_policy = customer_margin_policy_table_rows(&detail.margin_policy);
    let lane_profitability = customer_lane_profitability_table_rows(&detail.lane_profitability);
    let lane_history = customer_lane_history_table_rows(&detail.lane_history, lane_history_filter);
    let lane_preferences = customer_lane_preferences_table_rows(&detail.lane_preferences);
    let carrier_preferences = customer_carrier_preferences_table_rows(&detail.carrier_preferences);
    let blocked_carriers = customer_blocked_carrier_table_rows(&detail.blocked_carriers);
    let commodity_profile = customer_commodity_profile_table_rows(&detail.commodity_profile);
    let restricted_commodities =
        customer_restricted_commodity_table_rows(&detail.restricted_commodities);
    let change_approval_matrix =
        customer_change_approval_matrix_table_rows(&detail.change_approval_matrix);
    let operational_playbook =
        customer_operational_playbook_table_rows(detail.operational_playbook.as_ref());
    let knowledge_base_attachments =
        customer_knowledge_base_attachment_table_rows(&detail.knowledge_base_attachments);
    let stale_data_reviews = customer_stale_data_review_table_rows(&detail.stale_data_reviews);
    let data_ownership_labels =
        customer_data_ownership_label_table_rows(&detail.data_ownership_labels);
    let claims = customer_claim_table_rows(&detail.claims);
    let invoice_disputes = customer_invoice_dispute_table_rows(&detail.invoice_disputes);
    let service_failures = customer_service_failure_table_rows(&detail.service_failures);
    let notification_audit = customer_notification_audit_table_rows(&detail.notification_audit);
    let automation = customer_automation_rule_table_rows(&detail.automation_rules);
    let approvals = customer_approval_workflow_table_rows(&detail.approval_workflows);
    let relationship_roles = customer_relationship_role_table_rows(&detail.relationship_roles);
    let segments = customer_segment_table_rows(&detail.segments);
    let external_identifiers =
        customer_external_identifier_table_rows(&detail.external_identifiers);
    let privacy = customer_privacy_classification_table_rows(&detail.privacy_classifications);
    let sla_calendars = customer_sla_calendar_table_rows(&detail.sla_calendars);
    let holiday_calendar_import =
        customer_holiday_calendar_import_table_rows(&detail.holiday_calendar_import);
    let contracts = customer_contract_table_rows(&detail.contracts);
    let tasks = customer_task_table_rows(&detail.tasks);
    let onboarding_checklist =
        customer_onboarding_checklist_template_table_rows(&detail.onboarding_checklist_templates);
    let offboarding = customer_offboarding_workflow_table_rows(&detail.offboarding_workflow);
    let field_change_history =
        customer_field_change_history_table_rows(&detail.field_change_history);
    let activity = customer_activity_table_rows(&detail.activity);
    let audit_events = customer_activity_table_rows(&detail.audit_events);
    let data_quality = customer_data_quality_table_rows(&detail.data_quality_issues);

    view! {
        <section class="detail-sections" aria-label="Customer inspector sections">
            {customer_performance_dashboard_view(&detail)}
            {sections.into_iter().map(|section| view! {
                <section id=section.id class="detail-section">
                    <div class="grid-header">
                        <h3>{section.label}</h3>
                    </div>
                    <dl class="inspector-list">
                        {section.rows.into_iter().map(|(label, value)| view! {
                            <div><dt>{label}</dt><dd>{value}</dd></div>
                        }).collect_view()}
                    </dl>
                </section>
            }).collect_view()}
            {customer_detail_records_table("account-health", "Account Health", &["Factor", "Status", "Impact", "Source"], account_health)}
            {customer_detail_records_table("churn-risk", "Churn Risk", &["Reason", "Severity", "Impact", "Source"], churn_risk)}
            {customer_detail_records_table("contacts", "Contacts", &["Name", "Role", "Email", "Phone"], contacts)}
            {customer_detail_records_table("locations", "Locations", &["Facility", "Type", "City", "Status"], locations)}
            {customer_detail_records_table("hierarchy", "Hierarchy", &["Relationship", "Customer", "Label", "Status"], hierarchy)}
            {customer_detail_records_table("portal-access", "Portal Access", &["User", "Status", "Visible Records", "Notes"], portal_access)}
            {customer_detail_records_table("portal-impersonation", "Portal Impersonation", &["Target User", "State", "Actor / Time", "Controls"], portal_impersonation)}
            {customer_detail_records_table("api-subscriptions", "API Subscriptions", &["Endpoint", "Event Types", "Status", "Delivery"], api_subscriptions)}
            {customer_detail_records_table("webhook-deliveries", "Webhook Deliveries", &["Attempt", "Status", "Failure / Task", "Controls"], webhook_deliveries)}
            {customer_detail_records_table("reference-validation", "Reference Validation", &["Reference", "Rules", "Applies To", "Dates"], reference_validation_patterns)}
            {customer_detail_records_table("facility-scheduling", "Facility Scheduling", &["Provider", "State", "Links", "Failures"], facility_scheduling)}
            {customer_detail_records_table("data-retention", "Data Retention", &["Category", "Retention", "Legal Hold", "Purge"], data_retention_policy)}
            {customer_detail_records_table("purge-workflow", "Purge Workflow", &["Decision", "Eligibility", "References", "Affected"], purge_workflow)}
            {customer_detail_records_table("communication", "Communication", &["Contact", "Channel", "Rules", "Restrictions"], communication)}
            {customer_detail_records_table("communication-templates", "Communication Templates", &["Template", "Use", "Approval", "Merge Fields"], communication_templates)}
            {customer_detail_records_table("notification-consents", "Notification Consents", &["Channel", "Consent", "Links", "Controls"], notification_consents)}
            {customer_detail_records_table("security-incidents", "Security Incidents", &["Incident", "Status", "Links", "Details"], security_incidents)}
            {customer_detail_records_table("compliance", "Compliance", &["Requirement", "Status", "Document", "Controls"], compliance)}
            {customer_detail_records_table("carrier-insurance", "Carrier Insurance", &["Coverage", "Minimum", "Assignment", "Notes"], carrier_insurance)}
            {customer_detail_records_table("carrier-compliance", "Carrier Compliance", &["Requirement", "Links", "Assignment", "Override"], carrier_compliance)}
            {customer_detail_records_table("margin-policy", "Margin Policy", &["Policy", "Approval", "Workflow", "Notes"], margin_policy)}
            {customer_detail_records_table("lane-profitability", "Lane Profitability", &["Lane", "Volume", "Financials", "Links"], lane_profitability)}
            {customer_lane_history_section_view(lane_history_filter, lane_history)}
            {customer_detail_records_table("lane-preferences", "Lane Preferences", &["Preferred", "Restricted", "Workflow", "Conflicts"], lane_preferences)}
            {customer_detail_records_table("carrier-preferences", "Carrier Preferences", &["Preferred", "Backup", "Notes", "Assignment"], carrier_preferences)}
            {customer_detail_records_table("blocked-carriers", "Blocked Carriers", &["Carrier", "Policy", "Dates", "Override"], blocked_carriers)}
            {customer_detail_records_table("commodity-profile", "Commodity Profile", &["Commodities", "Handling", "Risk", "Links"], commodity_profile)}
            {customer_detail_records_table("restricted-commodities", "Restricted Commodities", &["Commodity", "New Load", "Approval", "Override"], restricted_commodities)}
            {customer_detail_records_table("change-approval-matrix", "Approval Matrix", &["Change", "Scope", "Owner", "Controls"], change_approval_matrix)}
            {customer_detail_records_table("operational-playbook", "Playbook", &["Dispatch", "Escalation", "Processes", "Sensitive"], operational_playbook)}
            {customer_detail_records_table("knowledge-base-attachments", "Knowledge Base", &["Attachment", "Documents", "Access", "Notes"], knowledge_base_attachments)}
            {customer_detail_records_table("stale-data-reviews", "Stale Reviews", &["Section", "Owner", "Review", "Schedule"], stale_data_reviews)}
            {customer_detail_records_table("data-ownership-labels", "Ownership", &["Section", "Owner", "Routing", "Audit"], data_ownership_labels)}
            {customer_detail_records_table("claims", "Claims", &["Claim", "Status", "Links", "Financials", "Resolution"], claims)}
            {customer_detail_records_table("invoice-disputes", "Invoice Disputes", &["Dispute", "Status", "Required Docs", "Financials", "Resolution"], invoice_disputes)}
            {customer_detail_records_table("service-failures", "Service Failures", &["Failure", "Status", "Links", "Root Cause", "Resolution"], service_failures)}
            {customer_detail_records_table("notification-audit", "Notification Audit", &["Channel", "Delivery", "Message", "Links", "Changed"], notification_audit)}
            {customer_detail_records_table("automation", "Automation", &["Rule", "Type", "State", "Action", "Evidence"], automation)}
            {customer_detail_records_table("approvals", "Approvals", &["Type", "Status", "Change", "Decision", "Route"], approvals)}
            {customer_detail_records_table("relationship-roles", "Roles", &["Role", "Owner", "Routing", "Notes"], relationship_roles)}
            {customer_detail_records_table("segments", "Segments", &["Segment", "Rules", "Saved View", "Notes"], segments)}
            {customer_detail_records_table("external-identifiers", "Identifiers", &["Type", "Value", "Label", "Access"], external_identifiers)}
            {customer_detail_records_table("privacy", "Privacy", &["Field", "Class", "Surfaces", "Redaction"], privacy)}
            {customer_detail_records_table("sla-calendars", "SLA Calendars", &["Scope", "Timezone", "Applies To", "Inheritance", "Notes"], sla_calendars)}
            {customer_detail_records_table("holiday-import", "Holiday Import", &["State", "Accepted", "Rejected", "Controls"], holiday_calendar_import)}
            {customer_detail_records_table("contracts", "Contracts", &["Contract", "Status", "Expiration", "Owner"], contracts)}
            {customer_detail_records_table("change-history", "Change History", &["Field", "Previous", "New", "Actor / Time", "Route / Reason"], field_change_history)}
            {customer_detail_records_table("activity", "Activity", &["When", "Operation", "Route", "Summary"], activity)}
            {customer_detail_records_table("audit", "Audit", &["When", "Operation", "Route", "Summary"], audit_events)}
            {customer_detail_records_table("onboarding-checklist", "Onboarding Checklist", &["Template", "Item", "Owner / Due", "State"], onboarding_checklist)}
            {customer_detail_records_table("offboarding", "Offboarding", &["State", "Owner / Date", "Reviews", "Blockers"], offboarding)}
            {customer_detail_records_table("tasks", "Tasks", &["Task", "Status", "Type", "Due"], tasks)}
            {customer_detail_records_table("data-quality", "Data Quality", &["Issue", "Owner", "Severity", "Section", "Correction"], data_quality)}
        </section>
    }
    .into_view()
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CustomerDetailSectionRows {
    id: &'static str,
    label: &'static str,
    rows: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CustomerPerformanceDashboardMetric {
    key: &'static str,
    label: &'static str,
    value: String,
    source_href: &'static str,
    source_label: &'static str,
    restricted: bool,
}

fn customer_detail_section_rows(detail: &CustomerDetailResponse) -> Vec<CustomerDetailSectionRows> {
    vec![
        CustomerDetailSectionRows {
            id: "profile",
            label: "Profile",
            rows: vec![
                ("Legal name".to_string(), detail.customer.name.clone()),
                ("Status".to_string(), detail.customer.status.clone()),
                (
                    "Status reason".to_string(),
                    optional_value(detail.customer.status_reason.clone()),
                ),
                (
                    "Sandbox".to_string(),
                    customer_sandbox_badge_label(
                        detail.customer.sandbox_record,
                        detail.customer.sandbox_reason.as_deref(),
                    ),
                ),
                (
                    "External Ref".to_string(),
                    optional_value(detail.customer.external_ref.clone()),
                ),
                (
                    "Email".to_string(),
                    optional_value(detail.customer.email.clone()),
                ),
                (
                    "Phone".to_string(),
                    optional_value(detail.customer.phone.clone()),
                ),
            ],
        },
        CustomerDetailSectionRows {
            id: "account-health-summary",
            label: "Account Health",
            rows: vec![
                (
                    "Health".to_string(),
                    customer_account_health_status_label(&detail.account_health),
                ),
                ("Score".to_string(), detail.account_health.score.to_string()),
                (
                    "Summary".to_string(),
                    optional_value(Some(detail.account_health.summary.clone())),
                ),
                (
                    "Factors".to_string(),
                    detail.account_health.factors.len().to_string(),
                ),
            ],
        },
        CustomerDetailSectionRows {
            id: "churn-risk-summary",
            label: "Churn Risk",
            rows: vec![
                (
                    "Risk".to_string(),
                    customer_churn_risk_state_label(&detail.churn_risk),
                ),
                ("Score".to_string(), detail.churn_risk.score.to_string()),
                (
                    "At-risk reason".to_string(),
                    optional_value(detail.churn_risk.at_risk_reason.clone()),
                ),
                (
                    "Account owner tasks".to_string(),
                    detail.churn_risk.account_owner_task_ids.len().to_string(),
                ),
            ],
        },
        CustomerDetailSectionRows {
            id: "scorecard",
            label: "Scorecard",
            rows: vec![
                (
                    "On-time pickup".to_string(),
                    scorecard_percentage_value(detail.scorecard.on_time_pickup_pct.clone()),
                ),
                (
                    "On-time delivery".to_string(),
                    scorecard_percentage_value(detail.scorecard.on_time_delivery_pct.clone()),
                ),
                (
                    "Tender acceptance".to_string(),
                    scorecard_percentage_value(detail.scorecard.tender_acceptance_pct.clone()),
                ),
                (
                    "Claim rate".to_string(),
                    scorecard_percentage_value(detail.scorecard.claim_rate_pct.clone()),
                ),
                (
                    "Billing disputes".to_string(),
                    scorecard_percentage_value(detail.scorecard.billing_dispute_rate_pct.clone()),
                ),
                (
                    "Margin".to_string(),
                    customer_scorecard_margin_value(&detail.scorecard),
                ),
                (
                    "Shipment volume".to_string(),
                    detail.scorecard.shipment_volume.to_string(),
                ),
                (
                    "Service SLA".to_string(),
                    scorecard_percentage_value(detail.scorecard.service_sla_pct.clone()),
                ),
                (
                    "Period".to_string(),
                    customer_scorecard_period_value(&detail.scorecard),
                ),
            ],
        },
        CustomerDetailSectionRows {
            id: "billing",
            label: "Billing",
            rows: vec![
                (
                    "Payment terms".to_string(),
                    optional_value(detail.billing_rules.payment_terms.clone()),
                ),
                (
                    "Invoice delivery".to_string(),
                    optional_value(detail.billing_rules.invoice_delivery_method.clone()),
                ),
                (
                    "Billing contact".to_string(),
                    optional_value(detail.billing_rules.billing_contact.clone()),
                ),
                (
                    "PO required".to_string(),
                    yes_no(detail.billing_rules.po_reference_required),
                ),
            ],
        },
        CustomerDetailSectionRows {
            id: "master-data-governance",
            label: "Governance",
            rows: vec![
                (
                    "Source of truth".to_string(),
                    detail.master_data_governance.source_of_truth.clone(),
                ),
                (
                    "Data steward".to_string(),
                    detail.master_data_governance.data_steward.clone(),
                ),
                (
                    "Accountable owner".to_string(),
                    detail.master_data_governance.accountable_owner.clone(),
                ),
                (
                    "Governed fields".to_string(),
                    list_or_dash(&detail.master_data_governance.governed_fields),
                ),
                (
                    "Approval required".to_string(),
                    yes_no(detail.master_data_governance.approval_required),
                ),
                (
                    "Approval workflow".to_string(),
                    optional_value(detail.master_data_governance.approval_workflow_id.clone()),
                ),
                (
                    "Last decision".to_string(),
                    customer_governance_last_decision(&detail.master_data_governance),
                ),
            ],
        },
        CustomerDetailSectionRows {
            id: "load-defaults",
            label: "Load Defaults",
            rows: vec![
                (
                    "Mode".to_string(),
                    optional_value(detail.load_defaults.default_mode.clone()),
                ),
                (
                    "Equipment".to_string(),
                    optional_value(detail.load_defaults.default_equipment_type.clone()),
                ),
                (
                    "Commodity".to_string(),
                    optional_value(detail.load_defaults.default_commodity.clone()),
                ),
                (
                    "Temperature".to_string(),
                    temperature_range_value(
                        detail.load_defaults.temperature_min_f.clone(),
                        detail.load_defaults.temperature_max_f.clone(),
                    ),
                ),
                (
                    "References".to_string(),
                    list_or_dash(&detail.load_defaults.reference_requirements),
                ),
                (
                    "Insurance".to_string(),
                    optional_value(detail.load_defaults.insurance_requirements.clone()),
                ),
                (
                    "Instructions".to_string(),
                    optional_value(detail.load_defaults.special_instructions.clone()),
                ),
                (
                    "Override approval".to_string(),
                    yes_no(detail.load_defaults.override_permission_required),
                ),
            ],
        },
        CustomerDetailSectionRows {
            id: "documents",
            label: "Documents",
            rows: vec![
                (
                    "Required".to_string(),
                    list_or_dash(&detail.document_requirements.required_document_types),
                ),
                (
                    "Custom".to_string(),
                    list_or_dash(&detail.document_requirements.custom_document_requirements),
                ),
                (
                    "Closeout blocking".to_string(),
                    yes_no(detail.document_requirements.closeout_blocking),
                ),
            ],
        },
        CustomerDetailSectionRows {
            id: "service",
            label: "Service",
            rows: vec![
                (
                    "Check call minutes".to_string(),
                    optional_i32(detail.service_rules.check_call_frequency_minutes),
                ),
                (
                    "Update SLA minutes".to_string(),
                    optional_i32(detail.service_rules.customer_update_sla_minutes),
                ),
                (
                    "Tracking visibility".to_string(),
                    yes_no(detail.service_rules.tracking_visibility_required),
                ),
            ],
        },
        CustomerDetailSectionRows {
            id: "tenders",
            label: "Tenders",
            rows: vec![
                (
                    "Manual tender".to_string(),
                    yes_no(detail.tender_rules.manual_tender_enabled),
                ),
                (
                    "EDI tender".to_string(),
                    yes_no(detail.tender_rules.edi_tender_enabled),
                ),
                (
                    "Required refs".to_string(),
                    list_or_dash(&detail.tender_rules.required_reference_types),
                ),
            ],
        },
        CustomerDetailSectionRows {
            id: "risk",
            label: "Risk",
            rows: vec![
                (
                    "Flags".to_string(),
                    list_or_dash(&detail.risk_summary.flags),
                ),
                ("Blocked".to_string(), yes_no(detail.risk_summary.blocked)),
                (
                    "Overdue tasks".to_string(),
                    detail.risk_summary.overdue_tasks.to_string(),
                ),
                (
                    "Expired contracts".to_string(),
                    detail.risk_summary.expired_contracts.to_string(),
                ),
                (
                    "Data quality".to_string(),
                    customer_data_quality_summary(&detail.data_quality_issues),
                ),
            ],
        },
    ]
}

fn customer_performance_dashboard_view(detail: &CustomerDetailResponse) -> View {
    let metrics = customer_performance_dashboard_metrics(detail);
    view! {
        <section id="performance-dashboard" class="detail-section performance-dashboard compact-dashboard" aria-label="Customer performance dashboard">
            <div class="grid-header">
                <h3>"Performance Dashboard"</h3>
            </div>
            <div class="metric-grid compact-metrics">
                {metrics.into_iter().map(|metric| view! {
                    <a
                        class=if metric.restricted { "metric-card restricted" } else { "metric-card" }
                        href=metric.source_href
                        data-metric=metric.key
                        title=format!("Open {}", metric.source_label)
                    >
                        <span class="metric-label">{metric.label}</span>
                        <strong>{metric.value}</strong>
                        <small>{metric.source_label}</small>
                    </a>
                }).collect_view()}
            </div>
        </section>
    }
    .into_view()
}

fn customer_performance_dashboard_metrics(
    detail: &CustomerDetailResponse,
) -> Vec<CustomerPerformanceDashboardMetric> {
    vec![
        CustomerPerformanceDashboardMetric {
            key: "volume",
            label: "Volume",
            value: detail.scorecard.shipment_volume.to_string(),
            source_href: "#scorecard",
            source_label: "Scorecard",
            restricted: false,
        },
        CustomerPerformanceDashboardMetric {
            key: "revenue",
            label: "Revenue",
            value: customer_scorecard_revenue_value(&detail.scorecard),
            source_href: "#scorecard",
            source_label: "Scorecard",
            restricted: detail.scorecard.financial_restricted,
        },
        CustomerPerformanceDashboardMetric {
            key: "margin",
            label: "Margin",
            value: customer_scorecard_margin_value(&detail.scorecard),
            source_href: "#scorecard",
            source_label: "Scorecard",
            restricted: detail.scorecard.financial_restricted,
        },
        CustomerPerformanceDashboardMetric {
            key: "service-level",
            label: "Service Level",
            value: scorecard_percentage_value(detail.scorecard.service_sla_pct.clone()),
            source_href: "#service-failures",
            source_label: "Service Failures",
            restricted: false,
        },
        CustomerPerformanceDashboardMetric {
            key: "open-issues",
            label: "Open Issues",
            value: customer_performance_open_issues(detail).to_string(),
            source_href: "#risk",
            source_label: "Risk",
            restricted: false,
        },
        CustomerPerformanceDashboardMetric {
            key: "open-tasks",
            label: "Open Tasks",
            value: detail.task_summary.open.to_string(),
            source_href: "#tasks",
            source_label: "Tasks",
            restricted: false,
        },
        CustomerPerformanceDashboardMetric {
            key: "disputes",
            label: "Disputes",
            value: customer_open_invoice_dispute_count(&detail.invoice_disputes).to_string(),
            source_href: "#invoice-disputes",
            source_label: "Invoice Disputes",
            restricted: false,
        },
        CustomerPerformanceDashboardMetric {
            key: "claims",
            label: "Claims",
            value: customer_open_claim_count(&detail.claims).to_string(),
            source_href: "#claims",
            source_label: "Claims",
            restricted: false,
        },
        CustomerPerformanceDashboardMetric {
            key: "tender-performance",
            label: "Tender Performance",
            value: scorecard_percentage_value(detail.scorecard.tender_acceptance_pct.clone()),
            source_href: "#tenders",
            source_label: "Tenders",
            restricted: false,
        },
        CustomerPerformanceDashboardMetric {
            key: "document-compliance",
            label: "Document Compliance",
            value: customer_document_compliance_value(detail),
            source_href: "#documents",
            source_label: "Documents",
            restricted: false,
        },
    ]
}

fn customer_performance_open_issues(detail: &CustomerDetailResponse) -> i64 {
    customer_open_claim_count(&detail.claims)
        + customer_open_invoice_dispute_count(&detail.invoice_disputes)
        + customer_open_service_failure_count(&detail.service_failures)
        + detail.data_quality_issues.len() as i64
        + detail.risk_summary.flags.len() as i64
}

fn customer_open_claim_count(claims: &[CustomerClaimRecord]) -> i64 {
    claims
        .iter()
        .filter(|claim| !customer_terminal_status(&claim.status))
        .count() as i64
}

fn customer_open_invoice_dispute_count(disputes: &[CustomerInvoiceDisputeRecord]) -> i64 {
    disputes
        .iter()
        .filter(|dispute| !customer_terminal_status(&dispute.status))
        .count() as i64
}

fn customer_open_service_failure_count(failures: &[CustomerServiceFailureRecord]) -> i64 {
    failures
        .iter()
        .filter(|failure| !customer_terminal_status(&failure.status))
        .count() as i64
}

fn customer_terminal_status(status: &str) -> bool {
    matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "closed" | "resolved" | "paid" | "denied" | "cancelled" | "canceled"
    )
}

fn customer_document_compliance_value(detail: &CustomerDetailResponse) -> String {
    let missing_compliance = detail
        .compliance_records
        .iter()
        .filter(|record| record.missing_required)
        .count();
    let missing = missing_compliance;
    if missing > 0 {
        format!("{missing} missing")
    } else {
        "Compliant".to_string()
    }
}

fn scorecard_percentage_value(value: Option<String>) -> String {
    let Some(value) = value.filter(|value| !value.trim().is_empty()) else {
        return "-".to_string();
    };
    format!("{value}%")
}

fn customer_scorecard_margin_value(scorecard: &CustomerScorecardRecord) -> String {
    if scorecard.financial_restricted {
        return "Restricted".to_string();
    }
    scorecard_percentage_value(scorecard.margin_pct.clone())
}

fn customer_scorecard_revenue_value(scorecard: &CustomerScorecardRecord) -> String {
    if scorecard.financial_restricted {
        return "Restricted".to_string();
    }
    optional_value(scorecard.revenue_amount.clone())
}

fn customer_scorecard_period_value(scorecard: &CustomerScorecardRecord) -> String {
    match (&scorecard.period_start, &scorecard.period_end) {
        (Some(start), Some(end)) if !start.is_empty() && !end.is_empty() => {
            format!("{start} to {end}")
        }
        (Some(start), _) if !start.is_empty() => format!("From {start}"),
        (_, Some(end)) if !end.is_empty() => format!("Through {end}"),
        _ => "-".to_string(),
    }
}

fn customer_account_health_table_rows(health: &CustomerAccountHealthRecord) -> Vec<Vec<String>> {
    health
        .factors
        .iter()
        .map(|factor| {
            vec![
                customer_account_health_factor_label(factor),
                factor.status.replace('_', " "),
                customer_account_health_impact_label(factor.score_impact),
                customer_account_health_source_label(factor),
            ]
        })
        .collect()
}

fn customer_account_health_status_label(health: &CustomerAccountHealthRecord) -> String {
    format!(
        "{} ({})",
        match health.health_state.as_str() {
            "healthy" => "Healthy",
            "watch" => "Watch",
            "at_risk" => "At risk",
            "critical" => "Critical",
            _ => "Unknown",
        },
        health.score
    )
}

fn customer_account_health_factor_label(factor: &CustomerAccountHealthFactorRecord) -> String {
    let mut label = factor.label.clone();
    if !factor.evidence.is_empty() {
        label.push_str(": ");
        label.push_str(&factor.evidence);
    }
    label
}

fn customer_account_health_impact_label(score_impact: i32) -> String {
    if score_impact > 0 {
        format!("+{score_impact}")
    } else {
        score_impact.to_string()
    }
}

fn customer_account_health_source_label(factor: &CustomerAccountHealthFactorRecord) -> String {
    let record_count = factor.source_record_ids.len();
    if record_count > 0 {
        format!("{} ({} source records)", factor.source_href, record_count)
    } else {
        format!("{} (source records)", factor.source_href)
    }
}

fn customer_churn_risk_table_rows(churn_risk: &CustomerChurnRiskRecord) -> Vec<Vec<String>> {
    churn_risk
        .reasons
        .iter()
        .map(|reason| {
            vec![
                customer_churn_risk_reason_label(reason),
                reason.severity.clone(),
                customer_account_health_impact_label(reason.score_impact),
                customer_churn_risk_source_label(reason),
            ]
        })
        .collect()
}

fn customer_churn_risk_state_label(churn_risk: &CustomerChurnRiskRecord) -> String {
    let state = match churn_risk.risk_state.as_str() {
        "stable" => "Stable",
        "watch" => "Watch",
        "at_risk" => "At risk",
        "critical" => "Critical",
        _ => "Unknown",
    };
    if churn_risk.at_risk {
        format!("{state} ({})", churn_risk.score)
    } else {
        format!("{state} ({})", churn_risk.score)
    }
}

fn customer_churn_risk_reason_label(reason: &CustomerChurnRiskReasonRecord) -> String {
    let mut label = reason.label.clone();
    if !reason.evidence.is_empty() {
        label.push_str(": ");
        label.push_str(&reason.evidence);
    }
    label
}

fn customer_churn_risk_source_label(reason: &CustomerChurnRiskReasonRecord) -> String {
    let record_count = reason.source_record_ids.len();
    if record_count > 0 {
        format!("{} ({} source records)", reason.source_href, record_count)
    } else {
        format!("{} (source records)", reason.source_href)
    }
}

fn customer_detail_records_table(
    id: &'static str,
    label: &'static str,
    headers: &'static [&'static str],
    rows: Vec<Vec<String>>,
) -> View {
    view! {
        <section id=id class="detail-section">
            <div class="grid-header">
                <h3>{label}</h3>
            </div>
            <table class="data-grid compact-grid">
                <thead>
                    <tr>{headers.iter().map(|header| view! { <th>{*header}</th> }).collect_view()}</tr>
                </thead>
                <tbody>
                    {if rows.is_empty() {
                        view! { <tr><td colspan=headers.len().to_string()>"No records"</td></tr> }.into_view()
                    } else {
                        rows.into_iter().map(|row| view! {
                            <tr>{row.into_iter().map(|cell| view! { <td>{cell}</td> }).collect_view()}</tr>
                        }).collect_view().into_view()
                    }}
                </tbody>
            </table>
        </section>
    }
    .into_view()
}

fn customer_contact_table_rows(contacts: &[CustomerContactRecord]) -> Vec<Vec<String>> {
    contacts
        .iter()
        .map(|contact| {
            vec![
                contact.name.clone(),
                optional_value(contact.role.clone()),
                optional_value(contact.email.clone()),
                optional_value(contact.phone.clone()),
            ]
        })
        .collect()
}

fn customer_location_table_rows(locations: &[CustomerLocationRecord]) -> Vec<Vec<String>> {
    locations
        .iter()
        .map(|location| {
            vec![
                location.facility_name.clone(),
                location.location_type.clone(),
                optional_value(location.city.clone()),
                optional_value(location.status.clone()),
            ]
        })
        .collect()
}

fn customer_hierarchy_table_rows(hierarchy: &CustomerHierarchyResponse) -> Vec<Vec<String>> {
    customer_hierarchy_records(hierarchy)
        .into_iter()
        .map(|relationship| {
            vec![
                customer_hierarchy_relationship_label(&relationship.relationship_type),
                relationship.related_customer_name.clone(),
                optional_value(relationship.relationship_label.clone()),
                if relationship.active {
                    "Active"
                } else {
                    "Inactive"
                }
                .to_string(),
            ]
        })
        .collect()
}

fn customer_hierarchy_records(
    hierarchy: &CustomerHierarchyResponse,
) -> Vec<&CustomerHierarchyRecord> {
    hierarchy
        .parent_accounts
        .iter()
        .chain(hierarchy.child_accounts.iter())
        .chain(hierarchy.divisions.iter())
        .chain(hierarchy.bill_to_customers.iter())
        .chain(hierarchy.shipper_relationships.iter())
        .collect()
}

fn customer_hierarchy_relationship_label(relationship_type: &str) -> String {
    match relationship_type {
        "parent_account" => "Parent account",
        "child_account" => "Child account",
        "division" => "Division",
        "bill_to" => "Bill-to customer",
        "shipper" => "Shipper relationship",
        _ => "Relationship",
    }
    .to_string()
}

fn customer_hierarchy_would_create_cycle(
    existing_edges: &[CustomerHierarchyValidationEdge],
    candidate: &CustomerHierarchyValidationEdge,
) -> bool {
    let mut edges = existing_edges
        .iter()
        .filter_map(customer_hierarchy_parent_edge)
        .collect::<Vec<_>>();
    if let Some(edge) = customer_hierarchy_parent_edge(candidate) {
        edges.push(edge);
    }

    edges
        .iter()
        .any(|(child, parent)| customer_hierarchy_reaches(parent, child, &edges))
}

fn customer_hierarchy_parent_edge(
    edge: &CustomerHierarchyValidationEdge,
) -> Option<(String, String)> {
    match edge.relationship_type.as_str() {
        "parent_account" => Some((edge.customer_id.clone(), edge.related_customer_id.clone())),
        "child_account" => Some((edge.related_customer_id.clone(), edge.customer_id.clone())),
        "division" => Some((edge.related_customer_id.clone(), edge.customer_id.clone())),
        _ => None,
    }
}

fn customer_hierarchy_reaches(start: &str, target: &str, edges: &[(String, String)]) -> bool {
    let mut stack = vec![start.to_string()];
    let mut seen = Vec::<String>::new();
    while let Some(current) = stack.pop() {
        if current == target {
            return true;
        }
        if seen.contains(&current) {
            continue;
        }
        seen.push(current.clone());
        for (_, parent) in edges.iter().filter(|(child, _)| child == &current) {
            stack.push(parent.clone());
        }
    }
    false
}

fn customer_portal_access_table_rows(users: &[CustomerPortalUserRecord]) -> Vec<Vec<String>> {
    users
        .iter()
        .map(|user| {
            vec![
                optional_value(
                    user.display_name
                        .clone()
                        .or_else(|| Some(user.email.clone())),
                ),
                user.status.clone(),
                customer_portal_visible_records(user),
                optional_value(user.notes.clone()),
            ]
        })
        .collect()
}

fn customer_portal_visible_records(user: &CustomerPortalUserRecord) -> String {
    let mut records = Vec::new();
    if user.visible_loads {
        records.push("loads");
    }
    if user.visible_documents {
        records.push("documents");
    }
    if user.visible_invoices {
        records.push("invoices");
    }
    if user.visible_tenders {
        records.push("tenders");
    }
    if user.visible_tracking {
        records.push("tracking");
    }
    if records.is_empty() {
        "-".to_string()
    } else {
        records.join(", ")
    }
}

fn customer_portal_impersonation_table_rows(
    sessions: &[CustomerPortalImpersonationSessionRecord],
) -> Vec<Vec<String>> {
    sessions
        .iter()
        .map(|session| {
            vec![
                session.target_portal_user_email.clone(),
                customer_portal_impersonation_state_label(session),
                customer_portal_impersonation_actor_time(session),
                customer_portal_impersonation_controls(session),
            ]
        })
        .collect()
}

fn customer_portal_impersonation_state_label(
    session: &CustomerPortalImpersonationSessionRecord,
) -> String {
    let mut parts = vec![session.state.clone()];
    if let Some(ended_at) = session.ended_at.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("ended {}", compact_date(ended_at)));
    }
    parts.push(format!("reason {}", session.reason));
    parts.join(" | ")
}

fn customer_portal_impersonation_actor_time(
    session: &CustomerPortalImpersonationSessionRecord,
) -> String {
    format!(
        "{} / {}",
        session.actor_user_id,
        compact_date(&session.started_at)
    )
}

fn customer_portal_impersonation_controls(
    session: &CustomerPortalImpersonationSessionRecord,
) -> String {
    let mut parts = Vec::new();
    if session.mutation_allowed {
        parts.push("mutation allowed".to_string());
    } else {
        parts.push("read only".to_string());
    }
    if let Some(correlation_id) = session
        .correlation_id
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("correlation {correlation_id}"));
    }
    parts.join(", ")
}

fn customer_api_subscriptions_table_rows(
    subscriptions: &[CustomerApiSubscriptionRecord],
) -> Vec<Vec<String>> {
    subscriptions
        .iter()
        .map(|subscription| {
            vec![
                customer_api_subscription_endpoint_label(subscription),
                subscription.event_types.join(", "),
                customer_api_subscription_state_label(subscription),
                customer_api_subscription_delivery_label(subscription),
            ]
        })
        .collect()
}

fn customer_api_subscription_endpoint_label(
    subscription: &CustomerApiSubscriptionRecord,
) -> String {
    let mut parts = vec![subscription.endpoint.clone()];
    if subscription.endpoint_redacted {
        parts.push("endpoint_redacted".to_string());
    }
    if subscription.secret_ref_redacted || subscription.secret_ref.is_some() {
        parts.push("secret_ref_redacted".to_string());
    }
    parts.join(" | ")
}

fn customer_api_subscription_state_label(subscription: &CustomerApiSubscriptionRecord) -> String {
    let mut parts = vec![subscription.status.clone()];
    if let Some(owner) = subscription
        .owner_user_id
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("owner {owner}"));
    }
    parts.join(" | ")
}

fn customer_api_subscription_delivery_label(
    subscription: &CustomerApiSubscriptionRecord,
) -> String {
    let mut parts = Vec::new();
    parts.push(
        subscription
            .last_delivery_state
            .clone()
            .unwrap_or_else(|| "never_sent".to_string()),
    );
    if let Some(last_delivery_at) = subscription
        .last_delivery_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(compact_date(last_delivery_at));
    }
    if let Some(notes) = subscription
        .notes
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(notes.clone());
    }
    parts.join(" | ")
}

fn customer_webhook_deliveries_table_rows(
    deliveries: &[CustomerWebhookDeliveryRecord],
) -> Vec<Vec<String>> {
    deliveries
        .iter()
        .map(|delivery| {
            vec![
                format!(
                    "{} attempt {} retry count {}",
                    delivery.event_type, delivery.attempt_number, delivery.retry_count
                ),
                customer_webhook_delivery_state_label(delivery),
                customer_webhook_delivery_failure_label(delivery),
                customer_webhook_delivery_controls_label(delivery),
            ]
        })
        .collect()
}

fn customer_webhook_delivery_state_label(delivery: &CustomerWebhookDeliveryRecord) -> String {
    let mut parts = vec![delivery.delivery_status.clone()];
    if let Some(response_code) = delivery.response_code {
        parts.push(format!("response code {response_code}"));
    }
    if let Some(delivered_at) = delivery
        .delivered_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("delivered {}", compact_date(delivered_at)));
    }
    if let Some(suppressed_at) = delivery
        .suppressed_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("suppressed {}", compact_date(suppressed_at)));
    }
    parts.join(" | ")
}

fn customer_webhook_delivery_failure_label(delivery: &CustomerWebhookDeliveryRecord) -> String {
    let mut parts = Vec::new();
    if let Some(reason) = delivery
        .failure_reason
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("failure reason {reason}"));
    }
    if let Some(task_id) = delivery.task_id.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("task {task_id}"));
    } else if delivery.delivery_status == "failed" {
        parts.push("Link failed deliveries to Tasks".to_string());
    }
    if parts.is_empty() {
        "-".to_string()
    } else {
        parts.join(" | ")
    }
}

fn customer_webhook_delivery_controls_label(delivery: &CustomerWebhookDeliveryRecord) -> String {
    let mut parts = vec!["retry".to_string(), "suppression".to_string()];
    if delivery.payload_redacted {
        parts.push("payload_redacted".to_string());
        parts.push("Redact payloads unless permissioned".to_string());
    }
    if let Some(next_retry_at) = delivery
        .next_retry_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("next retry {}", compact_date(next_retry_at)));
    }
    if let Some(reason) = delivery
        .suppression_reason
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("suppression reason {reason}"));
    }
    parts.join(" | ")
}

fn customer_reference_validation_patterns_table_rows(
    patterns: &[CustomerReferenceValidationPatternRecord],
) -> Vec<Vec<String>> {
    patterns
        .iter()
        .map(|pattern| {
            vec![
                pattern.reference_name.clone(),
                customer_reference_validation_pattern_rule_label(pattern),
                customer_reference_validation_pattern_surface_label(pattern),
                customer_reference_validation_pattern_date_label(pattern),
            ]
        })
        .collect()
}

fn customer_reference_validation_pattern_rule_label(
    pattern: &CustomerReferenceValidationPatternRecord,
) -> String {
    let mut parts = Vec::new();
    if let Some(regex_pattern) = pattern
        .regex_pattern
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("regex patterns {regex_pattern}"));
    }
    match (pattern.min_length, pattern.max_length) {
        (Some(min), Some(max)) => parts.push(format!("length rules {min}-{max}")),
        (Some(min), None) => parts.push(format!("min length {min}")),
        (None, Some(max)) => parts.push(format!("max length {max}")),
        (None, None) => {}
    }
    if pattern.unique_per_load {
        parts.push("uniqueness rules".to_string());
    }
    if parts.is_empty() {
        "-".to_string()
    } else {
        parts.join(" | ")
    }
}

fn customer_reference_validation_pattern_surface_label(
    pattern: &CustomerReferenceValidationPatternRecord,
) -> String {
    let mut parts = Vec::new();
    if pattern.required_for_new_load {
        parts.push("New Load");
    }
    if pattern.required_for_tender_intake {
        parts.push("tender intake");
    }
    if let Some(message) = pattern
        .operator_error_message
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(message.as_str());
    } else {
        parts.push("operator-facing validation errors");
    }
    parts.join(" | ")
}

fn customer_reference_validation_pattern_date_label(
    pattern: &CustomerReferenceValidationPatternRecord,
) -> String {
    let mut parts = Vec::new();
    if let Some(start) = pattern
        .effective_start_date
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("effective dates start {}", compact_date(start)));
    }
    if let Some(end) = pattern
        .effective_end_date
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("end {}", compact_date(end)));
    }
    if let Some(notes) = pattern.notes.as_ref().filter(|value| !value.is_empty()) {
        parts.push(notes.clone());
    }
    if parts.is_empty() {
        "-".to_string()
    } else {
        parts.join(" | ")
    }
}

fn customer_facility_appointment_scheduling_table_rows(
    scheduling: &CustomerFacilityAppointmentSchedulingRecord,
) -> Vec<Vec<String>> {
    vec![vec![
        customer_facility_appointment_scheduling_provider_label(scheduling),
        customer_facility_appointment_scheduling_state_label(scheduling),
        customer_facility_appointment_scheduling_links_label(scheduling),
        customer_facility_appointment_scheduling_failure_label(scheduling),
    ]]
}

fn customer_facility_appointment_scheduling_provider_label(
    scheduling: &CustomerFacilityAppointmentSchedulingRecord,
) -> String {
    let mut parts = vec![if scheduling.scheduling_provider.is_empty() {
        "none".to_string()
    } else {
        scheduling.scheduling_provider.replace('_', " ")
    }];
    if scheduling.credentials_redacted || scheduling.credentials_reference.is_some() {
        parts.push("customer_facility_scheduling_credentials_redacted".to_string());
    }
    parts.push(format!(
        "scheduling rules {}",
        scheduling
            .scheduling_rules
            .as_object()
            .map(|rules| rules.len())
            .unwrap_or(0)
    ));
    parts.join(" | ")
}

fn customer_facility_appointment_scheduling_state_label(
    scheduling: &CustomerFacilityAppointmentSchedulingRecord,
) -> String {
    if scheduling.enabled {
        "enabled state active".to_string()
    } else {
        "enabled state disabled".to_string()
    }
}

fn customer_facility_appointment_scheduling_links_label(
    scheduling: &CustomerFacilityAppointmentSchedulingRecord,
) -> String {
    let mut parts = Vec::new();
    if scheduling.links_to_loads {
        parts.push("Loads");
    }
    if scheduling.links_to_tracking {
        parts.push("Tracking");
    }
    if parts.is_empty() {
        "-".to_string()
    } else {
        parts.join(" | ")
    }
}

fn customer_facility_appointment_scheduling_failure_label(
    scheduling: &CustomerFacilityAppointmentSchedulingRecord,
) -> String {
    let mut parts = Vec::new();
    if let Some(reason) = scheduling
        .last_failure_reason
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("scheduling failures {reason}"));
    } else {
        parts.push("scheduling failures none".to_string());
    }
    if scheduling.credentials_redacted {
        parts.push("without exposing credentials".to_string());
    }
    if let Some(notes) = scheduling.notes.as_ref().filter(|value| !value.is_empty()) {
        parts.push(notes.clone());
    }
    parts.join(" | ")
}

fn customer_communication_preferences_table_rows(
    preferences: &[CustomerCommunicationPreferenceRecord],
) -> Vec<Vec<String>> {
    preferences
        .iter()
        .map(|preference| {
            vec![
                preference.contact_label.clone(),
                preference.preferred_channel.clone(),
                list_or_dash(&preference.notification_rules),
                customer_communication_restrictions(preference),
            ]
        })
        .collect()
}

fn customer_communication_restrictions(
    preference: &CustomerCommunicationPreferenceRecord,
) -> String {
    let mut restrictions = Vec::new();
    if let (Some(start), Some(end)) = (
        preference.quiet_hours_start.as_deref(),
        preference.quiet_hours_end.as_deref(),
    ) {
        restrictions.push(format!("quiet {start}-{end}"));
    }
    if preference.inactive {
        restrictions.push("inactive".to_string());
    }
    if preference.do_not_contact {
        restrictions.push("do not contact".to_string());
    }
    if !preference.tracking_updates_enabled {
        restrictions.push("tracking off".to_string());
    }
    if !preference.task_notifications_enabled {
        restrictions.push("tasks off".to_string());
    }
    if restrictions.is_empty() {
        "-".to_string()
    } else {
        restrictions.join(", ")
    }
}

fn customer_communication_template_table_rows(
    templates: &[CustomerCommunicationTemplateRecord],
) -> Vec<Vec<String>> {
    templates
        .iter()
        .map(|template| {
            vec![
                template.template_name.clone(),
                customer_communication_template_use(template),
                customer_communication_template_approval_label(template),
                customer_communication_template_merge_fields(template),
            ]
        })
        .collect()
}

fn customer_communication_template_use(template: &CustomerCommunicationTemplateRecord) -> String {
    format!(
        "{} / {}",
        template.template_type.replace('_', " "),
        template.channel
    )
}

fn customer_communication_template_approval_label(
    template: &CustomerCommunicationTemplateRecord,
) -> String {
    let mut parts = vec![template.approval_status.replace('_', " ")];
    if template.active {
        parts.push("active".to_string());
    }
    if let Some(approved_at) = template
        .approved_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("approved {}", compact_date(approved_at)));
    }
    parts.join(", ")
}

fn customer_communication_template_merge_fields(
    template: &CustomerCommunicationTemplateRecord,
) -> String {
    if template.restricted_content_redacted {
        return "restricted merge fields redacted".to_string();
    }
    let mut parts = Vec::new();
    if !template.merge_fields.is_empty() {
        parts.push(format!("fields {}", template.merge_fields.join(", ")));
    }
    if !template.restricted_merge_fields.is_empty() {
        parts.push(format!(
            "restricted {}",
            template.restricted_merge_fields.join(", ")
        ));
    }
    if parts.is_empty() {
        "-".to_string()
    } else {
        parts.join(" | ")
    }
}

fn customer_notification_consent_table_rows(
    notification_consents: &[CustomerNotificationConsentRecord],
) -> Vec<Vec<String>> {
    notification_consents
        .iter()
        .map(|consent| {
            vec![
                customer_notification_consent_channel_label(&consent.notification_channel),
                customer_notification_consent_state_label(consent),
                customer_notification_consent_links_label(consent),
                customer_notification_consent_controls_label(consent),
            ]
        })
        .collect()
}

fn customer_notification_consent_channel_label(channel: &str) -> String {
    match channel {
        "email" => "email".to_string(),
        "sms" => "SMS".to_string(),
        "portal" => "portal".to_string(),
        "edi" => "EDI".to_string(),
        "automated" => "automated notifications".to_string(),
        other => other.replace('_', " "),
    }
}

fn customer_notification_consent_state_label(
    consent: &CustomerNotificationConsentRecord,
) -> String {
    let mut parts = vec![consent.consent_state.replace('_', " ")];
    if let Some(source) = consent
        .consent_source
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("source {source}"));
    }
    if let Some(consented_at) = consent
        .consented_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("consented {}", compact_date(consented_at)));
    }
    if let Some(revoked_at) = consent
        .revoked_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("revoked {}", compact_date(revoked_at)));
    }
    parts.join(", ")
}

fn customer_notification_consent_links_label(
    consent: &CustomerNotificationConsentRecord,
) -> String {
    let mut links = Vec::new();
    if let Some(contact_id) = consent
        .contact_id
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        links.push(format!("contact {contact_id}"));
    }
    if let Some(preference_id) = consent
        .communication_preference_id
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        links.push(format!("communication preferences {preference_id}"));
    }
    if links.is_empty() {
        "-".to_string()
    } else {
        links.join(" | ")
    }
}

fn customer_notification_consent_controls_label(
    consent: &CustomerNotificationConsentRecord,
) -> String {
    let mut controls = Vec::new();
    match consent.consent_state.as_str() {
        "granted" | "not_required" => controls.push("sending allowed".to_string()),
        "revoked" => controls.push("prevent sending: revoked".to_string()),
        _ => controls.push("prevent sending: consent missing or pending".to_string()),
    }
    if let Some(notes) = consent.notes.as_ref().filter(|value| !value.is_empty()) {
        controls.push(notes.clone());
    }
    controls.join(" | ")
}

fn customer_security_incident_table_rows(
    incidents: &[CustomerSecurityIncidentRecord],
) -> Vec<Vec<String>> {
    incidents
        .iter()
        .map(|incident| {
            vec![
                customer_security_incident_summary_label(incident),
                customer_security_incident_status_label(incident),
                customer_security_incident_links_label(incident),
                customer_security_incident_details_label(incident),
            ]
        })
        .collect()
}

fn customer_security_incident_summary_label(incident: &CustomerSecurityIncidentRecord) -> String {
    let mut parts = vec![incident.title.clone()];
    parts.push(format!("key {}", incident.incident_key));
    if let Some(owner) = incident
        .owner_user_id
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("owner {owner}"));
    }
    parts.push(format!("severity {}", incident.severity));
    parts.join(", ")
}

fn customer_security_incident_status_label(incident: &CustomerSecurityIncidentRecord) -> String {
    let mut parts = vec![incident.status.clone()];
    if let Some(opened_at) = incident
        .opened_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("opened {}", compact_date(opened_at)));
    }
    if let Some(resolved_at) = incident
        .resolved_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("resolved {}", compact_date(resolved_at)));
    }
    parts.join(", ")
}

fn customer_security_incident_links_label(incident: &CustomerSecurityIncidentRecord) -> String {
    let mut links = Vec::new();
    if !incident.portal_user_ids.is_empty() {
        links.push(format!("portal users {}", incident.portal_user_ids.len()));
    }
    if !incident.api_subscription_ids.is_empty() {
        links.push(format!(
            "API subscriptions {}",
            incident.api_subscription_ids.len()
        ));
    }
    if !incident.audit_event_ids.is_empty() {
        links.push(format!("audit events {}", incident.audit_event_ids.len()));
    }
    if !incident.task_ids.is_empty() {
        links.push(format!("tasks {}", incident.task_ids.len()));
    }
    if links.is_empty() {
        "-".to_string()
    } else {
        links.join(" | ")
    }
}

fn customer_security_incident_details_label(incident: &CustomerSecurityIncidentRecord) -> String {
    if incident.details_restricted {
        return "permission-gated incident details".to_string();
    }
    let mut details = Vec::new();
    if !incident.affected_systems.is_empty() {
        details.push(format!(
            "affected systems {}",
            incident.affected_systems.join(", ")
        ));
    }
    if let Some(resolution) = incident
        .resolution
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        details.push(format!("resolution {resolution}"));
    }
    if let Some(detail) = incident.details.as_ref().filter(|value| !value.is_empty()) {
        details.push(detail.clone());
    }
    if let Some(notes) = incident.notes.as_ref().filter(|value| !value.is_empty()) {
        details.push(notes.clone());
    }
    if details.is_empty() {
        "-".to_string()
    } else {
        details.join(" | ")
    }
}

fn customer_sla_calendar_table_rows(calendars: &[CustomerSlaCalendarRecord]) -> Vec<Vec<String>> {
    calendars
        .iter()
        .map(|calendar| {
            vec![
                customer_sla_calendar_scope(calendar),
                calendar.timezone.clone(),
                customer_sla_calendar_applications(calendar),
                customer_sla_calendar_inheritance(calendar),
                optional_value(calendar.notes.clone()),
            ]
        })
        .collect()
}

fn customer_sla_calendar_scope(calendar: &CustomerSlaCalendarRecord) -> String {
    match calendar.location_id.as_deref() {
        Some(location_id) if !location_id.trim().is_empty() => {
            format!("{} location", calendar.calendar_scope)
        }
        _ => calendar.calendar_scope.clone(),
    }
}

fn customer_sla_calendar_applications(calendar: &CustomerSlaCalendarRecord) -> String {
    let mut applications = Vec::new();
    if calendar.applies_to_tracking_sla {
        applications.push("Tracking");
    }
    if calendar.applies_to_task_sla {
        applications.push("Tasks");
    }
    if calendar.applies_to_tender_sla {
        applications.push("Tenders");
    }
    if applications.is_empty() {
        "-".to_string()
    } else {
        applications.join(", ")
    }
}

fn customer_sla_calendar_inheritance(calendar: &CustomerSlaCalendarRecord) -> String {
    if calendar.inherits_from_customer {
        "Inherited".to_string()
    } else {
        "Direct".to_string()
    }
}

fn customer_holiday_calendar_import_table_rows(
    preview: &CustomerHolidayCalendarImportPreview,
) -> Vec<Vec<String>> {
    vec![vec![
        customer_holiday_calendar_import_state_label(preview),
        format!(
            "customer and location holidays: {} customer | {} location",
            preview.customer_holiday_count, preview.location_holiday_count
        ),
        customer_holiday_calendar_import_rejection_label(preview),
        customer_holiday_calendar_import_controls_label(preview),
    ]]
}

fn customer_holiday_calendar_import_state_label(
    preview: &CustomerHolidayCalendarImportPreview,
) -> String {
    if preview.validation_only {
        "holiday_calendar_import preview".to_string()
    } else if preview.rejected_holidays.is_empty() {
        "holiday_calendar_import ready".to_string()
    } else {
        "holiday_calendar_import blocked".to_string()
    }
}

fn customer_holiday_calendar_import_rejection_label(
    preview: &CustomerHolidayCalendarImportPreview,
) -> String {
    let mut parts = Vec::new();
    if !preview.duplicate_dates.is_empty() {
        parts.push(format!("duplicate dates {}", preview.duplicate_dates.len()));
    }
    if !preview.timezone_conflicts.is_empty() {
        parts.push(format!(
            "timezone conflicts {}",
            preview.timezone_conflicts.len()
        ));
    }
    if !preview.inactive_calendars.is_empty() {
        parts.push(format!(
            "inactive calendars {}",
            preview.inactive_calendars.len()
        ));
    }
    let invalid_dates = preview
        .rejected_holidays
        .iter()
        .filter(|row| row.reason == "invalid_customer_holiday_calendar_import_date")
        .count();
    if invalid_dates > 0 {
        parts.push(format!("invalid dates {invalid_dates}"));
    }
    if parts.is_empty() {
        "-".to_string()
    } else {
        parts.join(" | ")
    }
}

fn customer_holiday_calendar_import_controls_label(
    preview: &CustomerHolidayCalendarImportPreview,
) -> String {
    let mut parts = Vec::new();
    parts.push("Preview changes before import".to_string());
    parts.push("Audit imported calendar changes".to_string());
    if let Some(timezone) = preview.timezone.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("timezone {timezone}"));
    }
    if preview.applies_to_customer_calendar {
        parts.push("customer calendar".to_string());
    }
    if preview.applies_to_location_calendars {
        parts.push("location calendars".to_string());
    }
    parts.join(" | ")
}

fn customer_data_retention_policy_table_rows(
    policy: &CustomerDataRetentionPolicyRecord,
) -> Vec<Vec<String>> {
    customer_data_retention_policy_categories()
        .iter()
        .map(|category| {
            vec![
                category.replace('_', " "),
                customer_data_retention_period_label(policy, category),
                customer_data_retention_policy_state_label(policy, category),
                customer_data_retention_purge_label(policy, category),
            ]
        })
        .collect()
}

fn customer_data_retention_policy_categories() -> [&'static str; 8] {
    [
        "profile",
        "contacts",
        "locations",
        "documents",
        "notes",
        "audit",
        "api_events",
        "portal_users",
    ]
}

fn customer_data_retention_period_label(
    policy: &CustomerDataRetentionPolicyRecord,
    category: &str,
) -> String {
    let days = policy
        .retention_rules
        .get(category)
        .and_then(|rule| rule.get("retention_period_days"))
        .and_then(serde_json::Value::as_i64)
        .unwrap_or(0);
    if days > 0 {
        format!("retention_period_days {days}")
    } else {
        "retention_period_days -".to_string()
    }
}

fn customer_data_retention_policy_state_label(
    policy: &CustomerDataRetentionPolicyRecord,
    category: &str,
) -> String {
    let category_hold = policy
        .retention_rules
        .get(category)
        .and_then(|rule| rule.get("legal_hold_override"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    if policy.legal_hold_override || category_hold {
        "legal_hold_override active | legal hold overrides enforced".to_string()
    } else {
        "legal_hold_override inactive".to_string()
    }
}

fn customer_data_retention_purge_label(
    policy: &CustomerDataRetentionPolicyRecord,
    category: &str,
) -> String {
    let purge_rule = policy.purge_eligible_after.get(category).or_else(|| {
        policy
            .purge_policy
            .get("purge_eligibility")
            .and_then(|eligibility| eligibility.get(category))
    });
    let mut parts = vec!["purge eligibility".to_string()];
    if let Some(after) = purge_rule
        .and_then(|rule| rule.get("purge_eligible_after"))
        .and_then(serde_json::Value::as_i64)
    {
        parts.push(format!("purge_eligible_after {after}"));
    }
    if let Some(reason) = purge_rule
        .and_then(|rule| rule.get("purge_blocked_reason"))
        .and_then(serde_json::Value::as_str)
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("purge_blocked_reason {reason}"));
    } else if let Some(reason) = policy
        .purge_blocked_reason
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("purge_blocked_reason {reason}"));
    } else {
        parts.push("purge_blocked_reason none".to_string());
    }
    if let Some(notes) = policy.notes.as_ref().filter(|value| !value.is_empty()) {
        parts.push(notes.clone());
    }
    parts.join(" | ")
}

fn customer_purge_workflow_table_rows(workflow: &CustomerPurgeWorkflowRecord) -> Vec<Vec<String>> {
    vec![vec![
        customer_purge_workflow_state_label(workflow),
        customer_purge_workflow_eligibility_label(workflow),
        customer_purge_workflow_references_label(workflow),
        customer_purge_workflow_affected_records_label(workflow),
    ]]
}

fn customer_purge_workflow_state_label(workflow: &CustomerPurgeWorkflowRecord) -> String {
    let mut parts = vec![if workflow.decision_state.is_empty() {
        "not_previewed".to_string()
    } else {
        workflow.decision_state.replace('_', " ")
    }];
    if workflow.confirmed {
        parts.push("confirmed".to_string());
    }
    if let Some(reason) = workflow.reason.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("purge decisions {reason}"));
    } else {
        parts.push("purge decisions pending".to_string());
    }
    parts.join(" | ")
}

fn customer_purge_workflow_eligibility_label(workflow: &CustomerPurgeWorkflowRecord) -> String {
    let mut parts = vec![format!(
        "retention eligibility {}",
        yes_no(workflow.retention_eligible)
    )];
    parts.push(format!("legal hold {}", yes_no(workflow.legal_hold_active)));
    if let Some(blockers) = workflow.blockers.as_array() {
        parts.push(format!("blockers {}", blockers.len()));
    }
    parts.join(" | ")
}

fn customer_purge_workflow_references_label(workflow: &CustomerPurgeWorkflowRecord) -> String {
    let count = workflow
        .active_operational_references
        .get("active operational references")
        .and_then(serde_json::Value::as_i64)
        .unwrap_or(0);
    format!("active operational references {count}")
}

fn customer_purge_workflow_affected_records_label(
    workflow: &CustomerPurgeWorkflowRecord,
) -> String {
    let affected = &workflow.affected_records;
    let fields = [
        "profile",
        "contacts",
        "locations",
        "documents",
        "notes",
        "audit",
        "api_events",
        "portal_users",
    ];
    let summary = fields
        .iter()
        .map(|field| {
            format!(
                "{field} {}",
                affected
                    .get(*field)
                    .and_then(serde_json::Value::as_i64)
                    .unwrap_or(0)
            )
        })
        .collect::<Vec<_>>()
        .join(" | ");
    format!("affected records before purge | {summary}")
}

fn customer_compliance_record_table_rows(records: &[CustomerComplianceRecord]) -> Vec<Vec<String>> {
    records
        .iter()
        .map(|record| {
            vec![
                record.requirement_label.clone(),
                customer_compliance_status_label(record),
                optional_value(record.document_name.clone()),
                customer_compliance_controls(record),
            ]
        })
        .collect()
}

fn customer_compliance_status_label(record: &CustomerComplianceRecord) -> String {
    if record.legal_hold {
        "legal hold".to_string()
    } else if record.missing_required {
        "missing".to_string()
    } else {
        record.status.clone()
    }
}

fn customer_compliance_controls(record: &CustomerComplianceRecord) -> String {
    let mut controls = Vec::new();
    if let Some(expiration) = record.expiration_date.as_deref() {
        controls.push(format!("expires {expiration}"));
    }
    if record.legal_hold {
        controls.push("legal hold".to_string());
    }
    if let Some(retention) = record.data_retention_requirement.as_deref() {
        controls.push(format!("retention {retention}"));
    }
    if let Some(insurance) = record.insurance_requirement.as_deref() {
        controls.push(format!("insurance {insurance}"));
    }
    if controls.is_empty() {
        "-".to_string()
    } else {
        controls.join(", ")
    }
}

fn customer_carrier_insurance_requirement_table_rows(
    requirements: &[CustomerCarrierInsuranceRequirementRecord],
) -> Vec<Vec<String>> {
    requirements
        .iter()
        .map(|requirement| {
            vec![
                customer_carrier_insurance_coverage_label(requirement),
                customer_carrier_insurance_minimum(requirement),
                customer_carrier_insurance_assignment(requirement),
                optional_value(
                    requirement
                        .blocker_message
                        .clone()
                        .or_else(|| requirement.notes.clone()),
                ),
            ]
        })
        .collect()
}

fn customer_carrier_insurance_coverage_label(
    requirement: &CustomerCarrierInsuranceRequirementRecord,
) -> String {
    match requirement.coverage_type.as_str() {
        "auto_liability" => "Auto liability".to_string(),
        "cargo" => "Cargo".to_string(),
        "general_liability" => "General liability".to_string(),
        "trailer_interchange" => "Trailer interchange".to_string(),
        "workers_comp" => "Workers comp".to_string(),
        "hazmat" => "Hazmat".to_string(),
        "custom" => "Custom".to_string(),
        value => value.replace('_', " "),
    }
}

fn customer_carrier_insurance_minimum(
    requirement: &CustomerCarrierInsuranceRequirementRecord,
) -> String {
    requirement
        .minimum_coverage_amount
        .as_ref()
        .filter(|value| !value.is_empty())
        .map(|amount| format!("{} {}", requirement.currency, amount))
        .unwrap_or_else(|| "Required".to_string())
}

fn customer_carrier_insurance_assignment(
    requirement: &CustomerCarrierInsuranceRequirementRecord,
) -> String {
    let mut parts = Vec::new();
    if requirement.required {
        parts.push("required".to_string());
    } else {
        parts.push("optional".to_string());
    }
    if requirement.validate_before_assignment {
        parts.push("blocks assignment".to_string());
    }
    if let Some(effective) = requirement.effective_date.as_deref() {
        parts.push(format!("from {effective}"));
    }
    if let Some(expiration) = requirement.expiration_date.as_deref() {
        parts.push(format!("until {expiration}"));
    }
    parts.join(", ")
}

fn customer_carrier_compliance_requirement_table_rows(
    requirements: &[CustomerCarrierComplianceRequirementRecord],
) -> Vec<Vec<String>> {
    requirements
        .iter()
        .map(|requirement| {
            vec![
                customer_carrier_compliance_requirement_label(requirement),
                customer_carrier_compliance_links(requirement),
                customer_carrier_compliance_assignment(requirement),
                customer_carrier_compliance_override(requirement),
            ]
        })
        .collect()
}

fn customer_carrier_compliance_requirement_label(
    requirement: &CustomerCarrierComplianceRequirementRecord,
) -> String {
    format!(
        "{} - {}",
        requirement.requirement_type.replace('_', " "),
        requirement.requirement_label
    )
}

fn customer_carrier_compliance_links(
    requirement: &CustomerCarrierComplianceRequirementRecord,
) -> String {
    let mut links = Vec::new();
    if requirement.carrier_id.is_some() {
        links.push("Carrier".to_string());
    }
    if requirement.document_id.is_some() {
        links.push("Document".to_string());
    }
    if let Some(equipment) = requirement
        .equipment_type
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        links.push(format!("equipment {equipment}"));
    }
    if let Some(certification) = requirement
        .certification_type
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        links.push(format!("cert {certification}"));
    }
    if links.is_empty() {
        "-".to_string()
    } else {
        links.join(", ")
    }
}

fn customer_carrier_compliance_assignment(
    requirement: &CustomerCarrierComplianceRequirementRecord,
) -> String {
    let mut parts = Vec::new();
    if requirement.required {
        parts.push("required".to_string());
    } else {
        parts.push("optional".to_string());
    }
    if requirement.block_assignment {
        parts.push("blocks assignment".to_string());
    }
    if let Some(effective) = requirement.effective_date.as_deref() {
        parts.push(format!("from {effective}"));
    }
    if let Some(expiration) = requirement.expiration_date.as_deref() {
        parts.push(format!("until {expiration}"));
    }
    parts.join(", ")
}

fn customer_carrier_compliance_override(
    requirement: &CustomerCarrierComplianceRequirementRecord,
) -> String {
    if requirement.override_allowed {
        optional_value(requirement.override_reason.clone())
    } else {
        optional_value(
            requirement
                .blocker_message
                .clone()
                .or_else(|| requirement.notes.clone()),
        )
    }
}

fn customer_claim_table_rows(claims: &[CustomerClaimRecord]) -> Vec<Vec<String>> {
    claims
        .iter()
        .map(|claim| {
            vec![
                claim.claim_number.clone(),
                customer_claim_status_label(claim),
                customer_claim_links(claim),
                customer_claim_financials(claim),
                customer_claim_resolution_summary(claim),
            ]
        })
        .collect()
}

fn customer_claim_status_label(claim: &CustomerClaimRecord) -> String {
    let mut parts = vec![claim.status.replace('_', " ")];
    if let Some(due_date) = claim.due_date.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("due {due_date}"));
    }
    if let Some(owner) = claim.owner.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("owner {owner}"));
    }
    parts.join(" | ")
}

fn customer_claim_links(claim: &CustomerClaimRecord) -> String {
    let mut links = Vec::new();
    if claim.load_id.is_some() {
        links.push("Load".to_string());
    }
    if claim.document_id.is_some() {
        links.push("Document".to_string());
    }
    if claim.invoice_id.is_some() {
        links.push("Invoice".to_string());
    }
    if claim.task_id.is_some() {
        links.push("Task".to_string());
    }
    list_or_dash(&links)
}

fn customer_claim_financials(claim: &CustomerClaimRecord) -> String {
    if claim.financial_restricted {
        return "Restricted".to_string();
    }
    optional_value(claim.amount.clone())
}

fn customer_claim_resolution_summary(claim: &CustomerClaimRecord) -> String {
    let mut parts = Vec::new();
    if let Some(cause) = claim.cause.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("Cause: {cause}"));
    }
    if let Some(resolution) = claim.resolution.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("Resolution: {resolution}"));
    }
    list_or_dash(&parts)
}

fn customer_invoice_dispute_table_rows(
    disputes: &[CustomerInvoiceDisputeRecord],
) -> Vec<Vec<String>> {
    disputes
        .iter()
        .map(|dispute| {
            vec![
                dispute.dispute_number.clone(),
                customer_invoice_dispute_status_label(dispute),
                list_or_dash(&dispute.required_document_types),
                customer_invoice_dispute_financials(dispute),
                customer_invoice_dispute_resolution_summary(dispute),
            ]
        })
        .collect()
}

fn customer_invoice_dispute_status_label(dispute: &CustomerInvoiceDisputeRecord) -> String {
    let mut parts = vec![dispute.status.replace('_', " ")];
    if let Some(due_date) = dispute.due_date.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("due {due_date}"));
    }
    if let Some(owner) = dispute.owner.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("owner {owner}"));
    }
    parts.join(" | ")
}

fn customer_invoice_dispute_financials(dispute: &CustomerInvoiceDisputeRecord) -> String {
    if dispute.financial_restricted {
        return "Restricted".to_string();
    }
    optional_value(dispute.amount.clone())
}

fn customer_invoice_dispute_resolution_summary(dispute: &CustomerInvoiceDisputeRecord) -> String {
    let mut parts = vec![format!("Reason: {}", dispute.dispute_reason)];
    if dispute.invoice_id.is_some() {
        parts.push("Invoice linked".to_string());
    }
    if dispute.task_id.is_some() {
        parts.push("Task linked".to_string());
    }
    if let Some(resolution) = dispute
        .resolution
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("Resolution: {resolution}"));
    }
    list_or_dash(&parts)
}

fn customer_service_failure_table_rows(
    failures: &[CustomerServiceFailureRecord],
) -> Vec<Vec<String>> {
    failures
        .iter()
        .map(|failure| {
            vec![
                failure.failure_number.clone(),
                customer_service_failure_status_label(failure),
                customer_service_failure_links(failure),
                optional_value(failure.root_cause.clone()),
                customer_service_failure_resolution_summary(failure),
            ]
        })
        .collect()
}

fn customer_service_failure_status_label(failure: &CustomerServiceFailureRecord) -> String {
    let mut parts = vec![failure.status.replace('_', " ")];
    if let Some(occurred_at) = failure
        .occurred_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("occurred {occurred_at}"));
    }
    if let Some(owner) = failure.owner.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("owner {owner}"));
    }
    parts.join(" | ")
}

fn customer_service_failure_links(failure: &CustomerServiceFailureRecord) -> String {
    let mut links = Vec::new();
    if failure.load_id.is_some() {
        links.push("Load".to_string());
    }
    if failure.task_id.is_some() {
        links.push("Task".to_string());
    }
    if failure.scorecard_id.is_some() {
        links.push("Scorecard".to_string());
    }
    list_or_dash(&links)
}

fn customer_service_failure_resolution_summary(failure: &CustomerServiceFailureRecord) -> String {
    let mut parts = Vec::new();
    if let Some(resolution) = failure
        .resolution
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("Resolution: {resolution}"));
    }
    if let Some(note) = failure
        .customer_facing_note
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("Customer: {note}"));
    }
    if failure
        .internal_note
        .as_ref()
        .is_some_and(|value| !value.is_empty())
    {
        parts.push("Internal note".to_string());
    }
    list_or_dash(&parts)
}

fn customer_notification_audit_table_rows(
    notifications: &[CustomerNotificationAuditRecord],
) -> Vec<Vec<String>> {
    notifications
        .iter()
        .map(|notification| {
            vec![
                customer_notification_channel_label(notification),
                customer_notification_delivery_summary(notification),
                customer_notification_message_summary(notification),
                customer_notification_links(notification),
                customer_notification_state_change_summary(notification),
            ]
        })
        .collect()
}

fn customer_notification_channel_label(notification: &CustomerNotificationAuditRecord) -> String {
    let mut parts = vec![notification.channel.replace('_', " ")];
    parts.push(notification.notification_type.replace('_', " "));
    if let Some(recipient) = notification
        .recipient_label
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("to {recipient}"));
    }
    parts.join(" | ")
}

fn customer_notification_delivery_summary(
    notification: &CustomerNotificationAuditRecord,
) -> String {
    let mut parts = vec![notification.delivery_state.replace('_', " ")];
    if let Some(reason) = notification
        .delivery_state_reason
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(reason.clone());
    }
    if let Some(provider_id) = notification
        .provider_message_id
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("provider {provider_id}"));
    }
    parts.join(" | ")
}

fn customer_notification_message_summary(notification: &CustomerNotificationAuditRecord) -> String {
    if notification.message_content_redacted {
        return "Restricted".to_string();
    }
    let mut parts = Vec::new();
    if let Some(subject) = notification
        .message_subject
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("Subject: {subject}"));
    }
    if let Some(content) = notification
        .message_content
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("Content: {content}"));
    }
    list_or_dash(&parts)
}

fn customer_notification_links(notification: &CustomerNotificationAuditRecord) -> String {
    let mut links = Vec::new();
    if notification.load_id.is_some() {
        links.push("Load".to_string());
    }
    if notification.tender_id.is_some() {
        links.push("Tender".to_string());
    }
    if notification.document_id.is_some() {
        links.push("Document".to_string());
    }
    if notification.invoice_id.is_some() {
        links.push("Invoice".to_string());
    }
    if notification.task_id.is_some() {
        links.push("Task".to_string());
    }
    if notification.automation_rule_id.is_some() {
        links.push("Automation".to_string());
    }
    list_or_dash(&links)
}

fn customer_notification_state_change_summary(
    notification: &CustomerNotificationAuditRecord,
) -> String {
    let mut parts = vec![compact_date(&notification.state_changed_at)];
    if let Some(actor) = notification
        .state_changed_by
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("by {actor}"));
    }
    if let Some(correlation_id) = notification
        .correlation_id
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("correlation {correlation_id}"));
    }
    parts.join(" | ")
}

fn customer_margin_policy_table_rows(policy: &CustomerMarginPolicyRecord) -> Vec<Vec<String>> {
    vec![vec![
        customer_margin_policy_limits(policy),
        customer_margin_policy_approval(policy),
        customer_margin_policy_workflow(policy),
        optional_value(policy.notes.clone()),
    ]]
}

fn customer_margin_policy_limits(policy: &CustomerMarginPolicyRecord) -> String {
    if policy.financial_restricted {
        return "Restricted".to_string();
    }
    let mut parts = Vec::new();
    if let Some(margin) = policy
        .minimum_margin_pct
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("minimum {margin}%"));
    }
    if let Some(threshold) = policy
        .approval_threshold_amount
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("threshold {threshold}"));
    }
    if let Some(effective) = policy
        .effective_date
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("effective {}", compact_date(effective)));
    }
    if let Some(expiration) = policy
        .expiration_date
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("expires {}", compact_date(expiration)));
    }
    list_or_dash(&parts)
}

fn customer_margin_policy_approval(policy: &CustomerMarginPolicyRecord) -> String {
    if policy.financial_restricted {
        return "Restricted".to_string();
    }
    policy
        .exception_approver
        .clone()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn customer_margin_policy_workflow(policy: &CustomerMarginPolicyRecord) -> String {
    let mut parts = Vec::new();
    if policy.new_load_enforcement {
        parts.push("New Load".to_string());
    }
    if policy.pricing_workflow_required {
        parts.push("pricing approval".to_string());
    }
    if let Some(queue) = policy
        .pricing_review_queue
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("queue {queue}"));
    }
    list_or_dash(&parts)
}

fn customer_lane_profitability_table_rows(
    lanes: &[CustomerLaneProfitabilityRecord],
) -> Vec<Vec<String>> {
    lanes
        .iter()
        .map(|lane| {
            vec![
                customer_lane_profitability_lane_label(lane),
                format!("volume {}", lane.volume),
                customer_lane_profitability_financial_label(lane),
                customer_lane_profitability_links_label(lane),
            ]
        })
        .collect()
}

fn customer_lane_profitability_lane_label(lane: &CustomerLaneProfitabilityRecord) -> String {
    let origin = lane.origin.as_deref().filter(|value| !value.is_empty());
    let destination = lane
        .destination
        .as_deref()
        .filter(|value| !value.is_empty());
    match (origin, destination) {
        (Some(origin), Some(destination)) => format!("{origin} to {destination}"),
        _ => lane.lane_key.clone(),
    }
}

fn customer_lane_profitability_financial_label(lane: &CustomerLaneProfitabilityRecord) -> String {
    if lane.financial_restricted {
        return "redact financial fields".to_string();
    }

    let mut parts = Vec::new();
    if let Some(value) = lane
        .average_margin
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("average margin {value}"));
    }
    if let Some(value) = lane
        .accessorial_impact
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("accessorial impact {value}"));
    }
    if let Some(value) = lane
        .claims_impact
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("claims impact {value}"));
    }
    if let Some(value) = lane
        .dispute_impact
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("dispute impact {value}"));
    }
    list_or_dash(&parts)
}

fn customer_lane_profitability_links_label(lane: &CustomerLaneProfitabilityRecord) -> String {
    let mut links = Vec::new();
    if !lane.pricing_workflow_href.is_empty() {
        links.push(format!("pricing workflow {}", lane.pricing_workflow_href));
    }
    if !lane.contract_href.is_empty() {
        links.push(format!("contract {}", lane.contract_href));
    }
    list_or_dash(&links)
}

fn customer_lane_preferences_table_rows(
    preferences: &CustomerLanePreferencesRecord,
) -> Vec<Vec<String>> {
    vec![vec![
        customer_lane_preferences_preferred_label(preferences),
        customer_lane_preferences_restricted_label(preferences),
        customer_lane_preferences_workflow_label(preferences),
        customer_lane_preferences_conflict_label(preferences),
    ]]
}

fn customer_lane_preferences_preferred_label(
    preferences: &CustomerLanePreferencesRecord,
) -> String {
    let mut parts = Vec::new();
    if !preferences.preferred_lanes.is_empty() {
        parts.push(format!(
            "preferred lanes {}",
            preferences.preferred_lanes.join(", ")
        ));
    }
    if !preferences.preferred_equipment.is_empty() {
        parts.push(format!(
            "preferred equipment {}",
            preferences.preferred_equipment.join(", ")
        ));
    }
    list_or_dash(&parts)
}

fn customer_lane_preferences_restricted_label(
    preferences: &CustomerLanePreferencesRecord,
) -> String {
    let mut parts = Vec::new();
    if !preferences.restricted_lanes.is_empty() {
        parts.push(format!(
            "restricted lanes {}",
            preferences.restricted_lanes.join(", ")
        ));
    }
    if let Some(value) = preferences
        .service_expectations
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("service expectations {value}"));
    }
    if let Some(value) = preferences
        .special_instructions
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("special instructions {value}"));
    }
    list_or_dash(&parts)
}

fn customer_lane_preferences_workflow_label(preferences: &CustomerLanePreferencesRecord) -> String {
    let mut parts = Vec::new();
    if preferences.apply_to_new_load {
        parts.push("New Load".to_string());
    }
    if preferences.apply_to_tender {
        parts.push("Tender".to_string());
    }
    list_or_dash(&parts)
}

fn customer_lane_preferences_conflict_label(preferences: &CustomerLanePreferencesRecord) -> String {
    let mut parts = preferences.new_load_conflict_summary.clone();
    parts.extend(preferences.tender_conflict_summary.clone());
    list_or_dash(&parts)
}

fn customer_carrier_preferences_table_rows(
    preferences: &CustomerCarrierPreferencesRecord,
) -> Vec<Vec<String>> {
    vec![vec![
        customer_carrier_preferences_preferred_label(preferences),
        customer_carrier_preferences_backup_label(preferences),
        customer_carrier_preferences_notes_label(preferences),
        customer_carrier_preferences_assignment_label(preferences),
    ]]
}

fn customer_carrier_preferences_preferred_label(
    preferences: &CustomerCarrierPreferencesRecord,
) -> String {
    let mut parts = Vec::new();
    if !preferences.preferred_carrier_ids.is_empty() {
        parts.push(format!(
            "preferred carriers {}",
            preferences.preferred_carrier_ids.join(", ")
        ));
    }
    if let Some(value) = preferences
        .preferred_carrier_notes
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("preferred carrier notes {value}"));
    }
    list_or_dash(&parts)
}

fn customer_carrier_preferences_backup_label(
    preferences: &CustomerCarrierPreferencesRecord,
) -> String {
    let mut parts = Vec::new();
    if !preferences.backup_carrier_ids.is_empty() {
        parts.push(format!(
            "backup carriers {}",
            preferences.backup_carrier_ids.join(", ")
        ));
    }
    if let Some(value) = preferences
        .backup_carrier_notes
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("backup carrier notes {value}"));
    }
    list_or_dash(&parts)
}

fn customer_carrier_preferences_notes_label(
    preferences: &CustomerCarrierPreferencesRecord,
) -> String {
    let mut parts = Vec::new();
    if let Some(value) = preferences
        .preferred_carrier_notes
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("customer-specific carrier notes {value}"));
    }
    if let Some(value) = preferences
        .backup_carrier_notes
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("customer-specific backup notes {value}"));
    }
    if preferences.sensitive_notes_restricted {
        parts.push("sensitive carrier notes restricted".to_string());
    } else if let Some(value) = preferences
        .sensitive_carrier_notes
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("sensitive carrier notes {value}"));
    }
    list_or_dash(&parts)
}

fn customer_carrier_preferences_assignment_label(
    preferences: &CustomerCarrierPreferencesRecord,
) -> String {
    let mut parts = Vec::new();
    if preferences.apply_to_assignment {
        parts.push("assignment enabled".to_string());
    }
    if let Some(value) = preferences
        .assignment_instructions
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("assignment instructions {value}"));
    }
    parts.extend(preferences.assignment_conflict_summary.clone());
    list_or_dash(&parts)
}

fn customer_blocked_carrier_table_rows(
    blocked_carriers: &[CustomerBlockedCarrierRecord],
) -> Vec<Vec<String>> {
    blocked_carriers
        .iter()
        .map(|blocked| {
            vec![
                customer_blocked_carrier_identity_label(blocked),
                customer_blocked_carrier_policy_label(blocked),
                customer_blocked_carrier_dates_label(blocked),
                customer_blocked_carrier_override_label(blocked),
            ]
        })
        .collect()
}

fn customer_blocked_carrier_identity_label(blocked: &CustomerBlockedCarrierRecord) -> String {
    if blocked.carrier_id.is_empty() {
        "-".to_string()
    } else {
        format!("blocked carriers {}", blocked.carrier_id)
    }
}

fn customer_blocked_carrier_policy_label(blocked: &CustomerBlockedCarrierRecord) -> String {
    let mut parts = Vec::new();
    if !blocked.block_reason.is_empty() {
        parts.push(format!("reason {}", blocked.block_reason));
    }
    if blocked.assignment_blocked {
        parts.push("assignment blocked".to_string());
    }
    if let Some(value) = blocked.notes.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("notes {value}"));
    }
    list_or_dash(&parts)
}

fn customer_blocked_carrier_dates_label(blocked: &CustomerBlockedCarrierRecord) -> String {
    let mut parts = Vec::new();
    if !blocked.effective_date.is_empty() {
        parts.push(format!("effective date {}", blocked.effective_date));
    }
    if let Some(value) = blocked
        .expiration_date
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("expiration date {value}"));
    }
    list_or_dash(&parts)
}

fn customer_blocked_carrier_override_label(blocked: &CustomerBlockedCarrierRecord) -> String {
    let mut parts = Vec::new();
    parts.push(format!("approver {}", blocked.approver_user_id));
    if blocked.override_allowed {
        parts.push("override allowed".to_string());
        if let Some(value) = blocked
            .override_reason
            .as_ref()
            .filter(|value| !value.is_empty())
        {
            parts.push(format!("override reason {value}"));
        }
    } else {
        parts.push("override not allowed".to_string());
    }
    list_or_dash(&parts)
}

fn customer_commodity_profile_table_rows(
    profile: &CustomerCommodityProfileRecord,
) -> Vec<Vec<String>> {
    vec![vec![
        customer_commodity_profile_commodities_label(profile),
        customer_commodity_profile_handling_label(profile),
        customer_commodity_profile_risk_label(profile),
        customer_commodity_profile_links_label(profile),
    ]]
}

fn customer_commodity_profile_commodities_label(
    profile: &CustomerCommodityProfileRecord,
) -> String {
    let mut parts = Vec::new();
    if !profile.common_commodities.is_empty() {
        parts.push(format!(
            "common commodities {}",
            profile.common_commodities.join(", ")
        ));
    }
    parts.extend(
        profile
            .new_load_default_summary
            .iter()
            .map(|default| format!("New Load defaults {default}")),
    );
    list_or_dash(&parts)
}

fn customer_commodity_profile_handling_label(profile: &CustomerCommodityProfileRecord) -> String {
    let mut parts = Vec::new();
    if !profile.handling_requirements.is_empty() {
        parts.push(format!(
            "handling requirements {}",
            profile.handling_requirements.join(", ")
        ));
    }
    if profile.temperature_min_f.is_some() || profile.temperature_max_f.is_some() {
        parts.push(format!(
            "temperature requirements {} to {}",
            profile.temperature_min_f.as_deref().unwrap_or("-"),
            profile.temperature_max_f.as_deref().unwrap_or("-")
        ));
    }
    if let Some(value) = profile
        .packaging_notes
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("packaging notes {value}"));
    }
    list_or_dash(&parts)
}

fn customer_commodity_profile_risk_label(profile: &CustomerCommodityProfileRecord) -> String {
    let mut parts = Vec::new();
    if profile.hazmat_required {
        parts.push("hazmat required".to_string());
    } else {
        parts.push("hazmat not required".to_string());
    }
    if profile.high_value_risk {
        parts.push("value risk high".to_string());
    } else {
        parts.push("value risk standard".to_string());
    }
    list_or_dash(&parts)
}

fn customer_commodity_profile_links_label(profile: &CustomerCommodityProfileRecord) -> String {
    let mut parts = Vec::new();
    if !profile.carrier_compliance_links.is_empty() {
        parts.push(format!(
            "carrier compliance {}",
            profile.carrier_compliance_links.join(", ")
        ));
    }
    if !profile.document_requirement_links.is_empty() {
        parts.push(format!(
            "document requirements {}",
            profile.document_requirement_links.join(", ")
        ));
    }
    list_or_dash(&parts)
}

fn customer_restricted_commodity_table_rows(
    rules: &[CustomerRestrictedCommodityRecord],
) -> Vec<Vec<String>> {
    rules
        .iter()
        .map(|rule| {
            vec![
                customer_restricted_commodity_name_label(rule),
                customer_restricted_commodity_new_load_label(rule),
                customer_restricted_commodity_approval_label(rule),
                customer_restricted_commodity_override_label(rule),
            ]
        })
        .collect()
}

fn customer_restricted_commodity_name_label(rule: &CustomerRestrictedCommodityRecord) -> String {
    let mut parts = Vec::new();
    if !rule.commodity_name.is_empty() {
        parts.push(format!("prohibited commodities {}", rule.commodity_name));
    }
    if !rule.handling_rule.is_empty() {
        parts.push(format!(
            "restricted commodity handling rules {}",
            rule.handling_rule
        ));
    }
    if let Some(value) = rule.notes.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("notes {value}"));
    }
    list_or_dash(&parts)
}

fn customer_restricted_commodity_new_load_label(
    rule: &CustomerRestrictedCommodityRecord,
) -> String {
    let mut parts = Vec::new();
    if rule.active {
        parts.push("active".to_string());
    }
    if !rule.new_load_decision.is_empty() {
        parts.push(format!("New Load {}", rule.new_load_decision));
    }
    if let Some(value) = rule
        .effective_date
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("effective {value}"));
    }
    if let Some(value) = rule
        .expiration_date
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("expires {value}"));
    }
    list_or_dash(&parts)
}

fn customer_restricted_commodity_approval_label(
    rule: &CustomerRestrictedCommodityRecord,
) -> String {
    let mut parts = Vec::new();
    if rule.approval_required {
        parts.push("approval required".to_string());
    }
    if let Some(value) = rule
        .approver_role
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("approver {value}"));
    }
    list_or_dash(&parts)
}

fn customer_restricted_commodity_override_label(
    rule: &CustomerRestrictedCommodityRecord,
) -> String {
    let mut parts = Vec::new();
    if rule.override_allowed {
        parts.push("override allowed".to_string());
        if rule.override_reason_required {
            parts.push("override reason required".to_string());
        }
    } else {
        parts.push("override not allowed".to_string());
    }
    list_or_dash(&parts)
}

fn customer_change_approval_matrix_table_rows(
    rules: &[CustomerChangeApprovalMatrixRule],
) -> Vec<Vec<String>> {
    rules
        .iter()
        .map(|rule| {
            vec![
                customer_change_approval_matrix_change_label(rule),
                customer_change_approval_matrix_scope_label(rule),
                customer_change_approval_matrix_owner_label(rule),
                customer_change_approval_matrix_controls_label(rule),
            ]
        })
        .collect()
}

fn customer_change_approval_matrix_change_label(rule: &CustomerChangeApprovalMatrixRule) -> String {
    let mut parts = Vec::new();
    parts.push(format!("change type {}", rule.change_type));
    if rule.active {
        parts.push("active".to_string());
    }
    list_or_dash(&parts)
}

fn customer_change_approval_matrix_scope_label(rule: &CustomerChangeApprovalMatrixRule) -> String {
    list_or_dash(&[
        format!("customer segment {}", rule.customer_segment),
        format!("risk level {}", rule.risk_level),
        format!("field sensitivity {}", rule.field_sensitivity),
    ])
}

fn customer_change_approval_matrix_owner_label(rule: &CustomerChangeApprovalMatrixRule) -> String {
    let mut parts = Vec::new();
    parts.push(format!("approver {}", rule.approver_role));
    if let Some(value) = rule
        .approver_user_id
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("approver user {value}"));
    }
    parts.push(format!("approval queue {}", rule.approval_queue));
    list_or_dash(&parts)
}

fn customer_change_approval_matrix_controls_label(
    rule: &CustomerChangeApprovalMatrixRule,
) -> String {
    let mut parts = Vec::new();
    parts.push("approval requests routed".to_string());
    parts.push("unauthorized approvals prevented".to_string());
    if let Some(value) = rule.notes.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("notes {value}"));
    }
    list_or_dash(&parts)
}

fn customer_operational_playbook_table_rows(
    playbook: Option<&CustomerOperationalPlaybookRecord>,
) -> Vec<Vec<String>> {
    let Some(playbook) = playbook else {
        return Vec::new();
    };
    vec![vec![
        customer_operational_playbook_dispatch_label(playbook),
        customer_operational_playbook_escalation_label(playbook),
        customer_operational_playbook_process_label(playbook),
        customer_operational_playbook_sensitive_label(playbook),
    ]]
}

fn customer_operational_playbook_dispatch_label(
    playbook: &CustomerOperationalPlaybookRecord,
) -> String {
    let mut parts = Vec::new();
    if let Some(value) = playbook
        .dispatch_instructions
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("dispatch instructions {value}"));
    }
    if let Some(value) = playbook
        .facility_quirks
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("facility quirks {value}"));
    }
    list_or_dash(&parts)
}

fn customer_operational_playbook_escalation_label(
    playbook: &CustomerOperationalPlaybookRecord,
) -> String {
    let mut parts = Vec::new();
    if let Some(value) = playbook
        .escalation_rules
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("escalation rules {value}"));
    }
    if let Some(value) = playbook
        .after_hours_process
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("after-hours process {value}"));
    }
    list_or_dash(&parts)
}

fn customer_operational_playbook_process_label(
    playbook: &CustomerOperationalPlaybookRecord,
) -> String {
    let mut parts = Vec::new();
    if let Some(value) = playbook
        .document_process
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("document process {value}"));
    }
    if let Some(value) = playbook
        .billing_process
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("billing process {value}"));
    }
    if let Some(value) = playbook
        .exception_handling
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("exception handling {value}"));
    }
    list_or_dash(&parts)
}

fn customer_operational_playbook_sensitive_label(
    playbook: &CustomerOperationalPlaybookRecord,
) -> String {
    let mut parts = Vec::new();
    if playbook.sensitive_instructions_restricted {
        parts.push("sensitive instructions permission-gated".to_string());
    } else if let Some(value) = playbook
        .sensitive_instructions
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("sensitive instructions {value}"));
    }
    list_or_dash(&parts)
}

fn customer_knowledge_base_attachment_table_rows(
    attachments: &[CustomerKnowledgeBaseAttachmentRecord],
) -> Vec<Vec<String>> {
    attachments
        .iter()
        .map(|attachment| {
            vec![
                customer_knowledge_base_attachment_label(attachment),
                customer_knowledge_base_attachment_document_label(attachment),
                customer_knowledge_base_attachment_access_label(attachment),
                customer_knowledge_base_attachment_notes_label(attachment),
            ]
        })
        .collect()
}

fn customer_knowledge_base_attachment_label(
    attachment: &CustomerKnowledgeBaseAttachmentRecord,
) -> String {
    let mut parts = Vec::new();
    let type_label = match attachment.attachment_type.as_str() {
        "sop" => "SOPs",
        "contract" => "contracts",
        "routing_guide" => "routing guides",
        "onboarding_doc" => "onboarding docs",
        "compliance_doc" => "compliance docs",
        "customer_instruction" => "customer instructions",
        _ => "customer instructions",
    };
    parts.push(type_label.to_string());
    if let Some(value) = attachment.label.as_ref().filter(|value| !value.is_empty()) {
        parts.push(value.clone());
    }
    list_or_dash(&parts)
}

fn customer_knowledge_base_attachment_document_label(
    attachment: &CustomerKnowledgeBaseAttachmentRecord,
) -> String {
    let mut parts = Vec::new();
    parts.push(format!("Documents {}", attachment.document_id));
    if let Some(value) = attachment
        .file_name
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(value.clone());
    }
    if let Some(value) = attachment
        .document_type
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("type {value}"));
    }
    list_or_dash(&parts)
}

fn customer_knowledge_base_attachment_access_label(
    attachment: &CustomerKnowledgeBaseAttachmentRecord,
) -> String {
    let mut parts = Vec::new();
    if attachment.sensitive {
        parts.push("sensitive attachments".to_string());
        if attachment.sensitive_restricted {
            parts.push("permission-gated".to_string());
        }
    } else {
        parts.push("standard access".to_string());
    }
    list_or_dash(&parts)
}

fn customer_knowledge_base_attachment_notes_label(
    attachment: &CustomerKnowledgeBaseAttachmentRecord,
) -> String {
    let mut parts = Vec::new();
    if let Some(value) = attachment.notes.as_ref().filter(|value| !value.is_empty()) {
        parts.push(value.clone());
    }
    if let Some(value) = attachment
        .linked_by_user_id
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("linked by {value}"));
    }
    list_or_dash(&parts)
}

fn customer_stale_data_review_table_rows(
    reviews: &[CustomerStaleDataReviewRecord],
) -> Vec<Vec<String>> {
    reviews
        .iter()
        .map(|review| {
            vec![
                customer_stale_data_review_section_label(review),
                customer_stale_data_review_owner_label(review),
                customer_stale_data_review_status_label(review),
                customer_stale_data_review_schedule_label(review),
            ]
        })
        .collect()
}

fn customer_stale_data_review_section_label(review: &CustomerStaleDataReviewRecord) -> String {
    let label = match review.customer_section.as_str() {
        "profile" => "profile",
        "contacts" => "contacts",
        "billing_rules" => "billing rules",
        "service_rules" => "service rules",
        "locations" => "locations",
        "contracts" => "contracts",
        _ => "profile",
    };
    let mut parts = vec![label.to_string()];
    if review.stale {
        parts.push("stale data".to_string());
    }
    if !review.policy_flags.is_empty() {
        parts.push(list_or_dash(&review.policy_flags));
    }
    list_or_dash(&parts)
}

fn customer_stale_data_review_owner_label(review: &CustomerStaleDataReviewRecord) -> String {
    let mut parts = Vec::new();
    if let Some(value) = review
        .owner_user_id
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("account owner {value}"));
    }
    if let Some(value) = review
        .owner_group
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("account owner group {value}"));
    }
    if !review.route_owner.is_empty() {
        parts.push(review.route_owner.clone());
    }
    list_or_dash(&parts)
}

fn customer_stale_data_review_status_label(review: &CustomerStaleDataReviewRecord) -> String {
    let mut parts = vec![review.review_status.replace('_', " ")];
    if let Some(value) = review
        .completed_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("review completion {value}"));
    }
    if let Some(value) = review
        .completion_notes
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(value.clone());
    }
    list_or_dash(&parts)
}

fn customer_stale_data_review_schedule_label(review: &CustomerStaleDataReviewRecord) -> String {
    let mut parts = Vec::new();
    if let Some(value) = review
        .last_reviewed_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("last reviewed {value}"));
    }
    if !review.next_review_at.is_empty() {
        parts.push(format!("next review date {}", review.next_review_at));
    }
    if let Some(value) = review
        .source_updated_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("source updated {value}"));
    }
    list_or_dash(&parts)
}

fn customer_data_ownership_label_table_rows(
    labels: &[CustomerDataOwnershipLabelRecord],
) -> Vec<Vec<String>> {
    labels
        .iter()
        .map(|label| {
            vec![
                customer_data_ownership_section_label(label),
                customer_data_ownership_owner_label(label),
                customer_data_ownership_routing_label(label),
                customer_data_ownership_audit_label(label),
            ]
        })
        .collect()
}

fn customer_data_ownership_section_label(label: &CustomerDataOwnershipLabelRecord) -> String {
    let section = match label.customer_section.as_str() {
        "profile" => "profile",
        "contacts" => "contacts",
        "billing_rules" => "billing rules",
        "service_rules" => "service rules",
        "locations" => "locations",
        "contracts" => "contracts",
        "documents" => "documents",
        "tenders" => "tenders",
        "claims" => "claims",
        "invoice_disputes" => "invoice disputes",
        "data_quality" => "data quality issues",
        _ => "profile",
    };
    let mut parts = vec![section.to_string(), "ownership labels".to_string()];
    if !label.active {
        parts.push("inactive".to_string());
    }
    list_or_dash(&parts)
}

fn customer_data_ownership_owner_label(label: &CustomerDataOwnershipLabelRecord) -> String {
    let mut parts = Vec::new();
    if !label.accountable_owner_group.is_empty() {
        parts.push(format!(
            "accountable owner group {}",
            label.accountable_owner_group
        ));
    }
    if !label.supporting_owner_groups.is_empty() {
        parts.push(format!(
            "supporting owner groups {}",
            list_or_dash(&label.supporting_owner_groups)
        ));
    }
    if let Some(value) = label
        .escalation_owner_group
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("escalation {value}"));
    }
    list_or_dash(&parts)
}

fn customer_data_ownership_routing_label(label: &CustomerDataOwnershipLabelRecord) -> String {
    let mut parts = Vec::new();
    if let Some(value) = label.task_queue.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("task queue {value}"));
    }
    if let Some(value) = label
        .approval_queue
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("approval queue {value}"));
    }
    if let Some(value) = label
        .data_quality_queue
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("data quality queue {value}"));
    }
    list_or_dash(&parts)
}

fn customer_data_ownership_audit_label(label: &CustomerDataOwnershipLabelRecord) -> String {
    let mut parts = Vec::new();
    if let Some(value) = label
        .audit_owner_group
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("audit {value}"));
    }
    if let Some(value) = label.notes.as_ref().filter(|value| !value.is_empty()) {
        parts.push(value.clone());
    }
    list_or_dash(&parts)
}

fn customer_lane_history_filter_from_query(query: &str) -> CustomerLaneHistoryFilter {
    match customer_query_value(query, "lane_state").as_str() {
        "active" => CustomerLaneHistoryFilter::Active,
        "inactive" => CustomerLaneHistoryFilter::Inactive,
        _ => CustomerLaneHistoryFilter::All,
    }
}

fn customer_lane_history_section_view(
    filter: CustomerLaneHistoryFilter,
    rows: Vec<Vec<String>>,
) -> View {
    view! {
        <section id="lane-history" class="detail-section">
            <div class="grid-header">
                <h3>"Lane History"</h3>
                <div class="grid-tools" aria-label="Lane history filters">
                    <a class:active=move || filter == CustomerLaneHistoryFilter::All href="?lane_state=#lane-history">"All lanes"</a>
                    <a class:active=move || filter == CustomerLaneHistoryFilter::Active href="?lane_state=active#lane-history">"Active lanes"</a>
                    <a class:active=move || filter == CustomerLaneHistoryFilter::Inactive href="?lane_state=inactive#lane-history">"Inactive lanes"</a>
                </div>
            </div>
            <table class="data-grid compact-grid">
                <thead>
                    <tr>
                        <th>"Lane"</th>
                        <th>"Equipment / Mode"</th>
                        <th>"Volume"</th>
                        <th>"Last Shipment"</th>
                        <th>"Service"</th>
                        <th>"Links"</th>
                    </tr>
                </thead>
                <tbody>
                    {if rows.is_empty() {
                        view! { <tr><td colspan="6">"No records"</td></tr> }.into_view()
                    } else {
                        rows.into_iter().map(|row| view! {
                            <tr>{row.into_iter().map(|cell| view! { <td>{cell}</td> }).collect_view()}</tr>
                        }).collect_view().into_view()
                    }}
                </tbody>
            </table>
        </section>
    }
    .into_view()
}

fn customer_lane_history_table_rows(
    lanes: &[CustomerLaneHistoryRecord],
    filter: CustomerLaneHistoryFilter,
) -> Vec<Vec<String>> {
    lanes
        .iter()
        .filter(|lane| match filter {
            CustomerLaneHistoryFilter::All => true,
            CustomerLaneHistoryFilter::Active => lane.active,
            CustomerLaneHistoryFilter::Inactive => !lane.active,
        })
        .map(|lane| {
            vec![
                customer_lane_history_lane_label(lane),
                customer_lane_history_equipment_mode_label(lane),
                format!("volume {}", lane.volume),
                customer_lane_history_last_shipment_label(lane),
                customer_lane_history_service_performance_label(lane),
                customer_lane_history_links_label(lane),
            ]
        })
        .collect()
}

fn customer_lane_history_lane_label(lane: &CustomerLaneHistoryRecord) -> String {
    let origin = lane.origin.as_deref().filter(|value| !value.is_empty());
    let destination = lane
        .destination
        .as_deref()
        .filter(|value| !value.is_empty());
    let state = if lane.active { "active" } else { "inactive" };
    match (origin, destination) {
        (Some(origin), Some(destination)) => format!("{origin} to {destination} ({state})"),
        _ => format!("{} ({state})", lane.lane_key),
    }
}

fn customer_lane_history_equipment_mode_label(lane: &CustomerLaneHistoryRecord) -> String {
    let mut parts = Vec::new();
    if let Some(equipment) = lane.equipment.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("equipment {equipment}"));
    }
    if let Some(mode) = lane.mode.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("mode {mode}"));
    }
    list_or_dash(&parts)
}

fn customer_lane_history_last_shipment_label(lane: &CustomerLaneHistoryRecord) -> String {
    lane.last_shipment_at
        .as_deref()
        .filter(|value| !value.is_empty())
        .map(|value| format!("last shipment {}", compact_date(value)))
        .unwrap_or_else(|| "-".to_string())
}

fn customer_lane_history_service_performance_label(lane: &CustomerLaneHistoryRecord) -> String {
    lane.service_performance
        .as_deref()
        .filter(|value| !value.is_empty())
        .map(|value| format!("service performance {value}%"))
        .unwrap_or_else(|| "service performance -".to_string())
}

fn customer_lane_history_links_label(lane: &CustomerLaneHistoryRecord) -> String {
    let mut links = Vec::new();
    if !lane.loads_href.is_empty() {
        links.push(format!("Loads {}", lane.loads_href));
    }
    if !lane.contracts_href.is_empty() {
        links.push(format!("Contracts {}", lane.contracts_href));
    }
    list_or_dash(&links)
}

fn customer_automation_rule_table_rows(rules: &[CustomerAutomationRuleRecord]) -> Vec<Vec<String>> {
    rules
        .iter()
        .map(|rule| {
            vec![
                rule.rule_key.clone(),
                rule.rule_type.replace('_', " "),
                customer_automation_rule_state(rule),
                customer_automation_rule_action(rule),
                customer_automation_rule_evidence(rule),
            ]
        })
        .collect()
}

fn customer_automation_rule_state(rule: &CustomerAutomationRuleRecord) -> String {
    let mut state = Vec::new();
    state.push(if rule.enabled { "enabled" } else { "disabled" }.to_string());
    if rule.dry_run_required && !rule.dry_run_passed {
        state.push("dry run required".to_string());
    } else if rule.dry_run_passed {
        state.push("dry run passed".to_string());
    }
    state.push(format!("priority {}", rule.priority));
    state.join(" | ")
}

fn customer_automation_rule_action(rule: &CustomerAutomationRuleRecord) -> String {
    let mut parts = vec![rule.action_summary.clone()];
    if let Some(task_type) = rule.task_type.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("task {task_type}"));
    }
    if let Some(minutes) = rule.escalation_minutes {
        parts.push(format!("escalate {minutes}m"));
    }
    list_or_dash(&parts)
}

fn customer_automation_rule_evidence(rule: &CustomerAutomationRuleRecord) -> String {
    let mut evidence = vec![format!("When {}", rule.condition_summary)];
    if !rule.document_types.is_empty() {
        evidence.push(format!("docs {}", list_or_dash(&rule.document_types)));
    }
    if !rule.notification_channels.is_empty() {
        evidence.push(format!(
            "notify {}",
            list_or_dash(&rule.notification_channels)
        ));
    }
    if let Some(last_dry_run_at) = rule
        .last_dry_run_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        evidence.push(format!("dry run {last_dry_run_at}"));
    }
    list_or_dash(&evidence)
}

fn customer_approval_workflow_table_rows(
    approvals: &[CustomerApprovalWorkflowRecord],
) -> Vec<Vec<String>> {
    approvals
        .iter()
        .map(|approval| {
            vec![
                approval.approval_type.replace('_', " "),
                customer_approval_workflow_status(approval),
                approval.requested_change_summary.clone(),
                customer_approval_workflow_decision(approval),
                approval.effective_route.clone(),
            ]
        })
        .collect()
}

fn customer_relationship_role_table_rows(
    roles: &[CustomerRelationshipRoleRecord],
) -> Vec<Vec<String>> {
    roles
        .iter()
        .map(|role| {
            vec![
                customer_relationship_role_label(&role.role_type),
                customer_relationship_role_owner(role),
                customer_relationship_role_routing(role),
                optional_value(role.notes.clone()),
            ]
        })
        .collect()
}

fn customer_relationship_role_label(role_type: &str) -> String {
    match role_type {
        "broker_rep" => "Broker rep",
        "sales_rep" => "Sales rep",
        "operations_owner" => "Operations owner",
        "billing_owner" => "Billing owner",
        "escalation_owner" => "Escalation owner",
        "executive_sponsor" => "Executive sponsor",
        _ => role_type,
    }
    .to_string()
}

fn customer_relationship_role_owner(role: &CustomerRelationshipRoleRecord) -> String {
    role.owner_name
        .clone()
        .or_else(|| role.owner_email.clone())
        .or_else(|| {
            role.owner_queue
                .as_ref()
                .map(|queue| format!("Queue {queue}"))
        })
        .or_else(|| role.owner_user_id.clone())
        .unwrap_or_else(|| "-".to_string())
}

fn customer_relationship_role_routing(role: &CustomerRelationshipRoleRecord) -> String {
    let mut parts = Vec::new();
    if role.routes_tasks {
        parts.push("routes tasks".to_string());
    }
    if role.escalation_owner {
        parts.push("escalations".to_string());
    }
    if let Some(queue) = role.owner_queue.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("queue {queue}"));
    }
    list_or_dash(&parts)
}

fn customer_segment_table_rows(segments: &[CustomerSegmentRecord]) -> Vec<Vec<String>> {
    segments
        .iter()
        .map(|segment| {
            vec![
                customer_segment_label(segment),
                customer_segment_rule_summary(segment),
                optional_value(segment.saved_view_key.clone()),
                optional_value(segment.notes.clone()),
            ]
        })
        .collect()
}

fn customer_segment_label(segment: &CustomerSegmentRecord) -> String {
    if segment.segment_type == "custom" {
        return segment
            .custom_segment_name
            .clone()
            .unwrap_or_else(|| segment.segment_label.clone());
    }
    match segment.segment_type.as_str() {
        "strategic" => "Strategic",
        "transactional" => "Transactional",
        "high_touch" => "High touch",
        "enterprise" => "Enterprise",
        "inactive" => "Inactive",
        "at_risk" => "At risk",
        _ => segment.segment_label.as_str(),
    }
    .to_string()
}

fn customer_segment_rule_summary(segment: &CustomerSegmentRecord) -> String {
    let mut parts = Vec::new();
    if !segment.service_rule_ids.is_empty() {
        parts.push(format!("service {}", segment.service_rule_ids.len()));
    }
    if !segment.automation_rule_ids.is_empty() {
        parts.push(format!("automation {}", segment.automation_rule_ids.len()));
    }
    list_or_dash(&parts)
}

fn customer_approval_workflow_status(approval: &CustomerApprovalWorkflowRecord) -> String {
    let mut parts = vec![approval.status.clone()];
    if let Some(requested_by) = approval
        .requested_by
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("requested by {requested_by}"));
    }
    if !approval.requested_at.is_empty() {
        parts.push(format!(
            "requested {}",
            compact_date(&approval.requested_at)
        ));
    }
    list_or_dash(&parts)
}

fn customer_approval_workflow_decision(approval: &CustomerApprovalWorkflowRecord) -> String {
    let mut parts = Vec::new();
    if let Some(approver) = approval.approver.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("approver {approver}"));
    }
    if let Some(approved_at) = approval
        .approved_at
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("decided {}", compact_date(approved_at)));
    }
    if let Some(reason) = approval.reason.as_ref().filter(|value| !value.is_empty()) {
        parts.push(format!("reason {reason}"));
    }
    if let Some(notes) = approval
        .rejection_notes
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("rejection {notes}"));
    }
    list_or_dash(&parts)
}

fn customer_external_identifier_table_rows(
    identifiers: &[CustomerExternalIdentifierRecord],
) -> Vec<Vec<String>> {
    identifiers
        .iter()
        .map(|identifier| {
            vec![
                identifier.identifier_type.replace('_', " "),
                identifier.identifier_value.clone(),
                optional_value(identifier.display_label.clone()),
                customer_external_identifier_access(identifier),
            ]
        })
        .collect()
}

fn customer_external_identifier_access(identifier: &CustomerExternalIdentifierRecord) -> String {
    let mut parts = Vec::new();
    parts.push(
        if identifier.restricted {
            "restricted"
        } else {
            "standard"
        }
        .to_string(),
    );
    if let Some(notes) = identifier.notes.as_ref().filter(|value| !value.is_empty()) {
        parts.push(notes.clone());
    }
    list_or_dash(&parts)
}

fn customer_privacy_classification_table_rows(
    classifications: &[CustomerPrivacyClassificationRecord],
) -> Vec<Vec<String>> {
    classifications
        .iter()
        .map(|classification| {
            vec![
                classification.field_name.replace('_', " "),
                classification.classification.replace('_', " "),
                list_or_dash(&classification.applies_to),
                customer_privacy_classification_redaction(classification),
            ]
        })
        .collect()
}

fn customer_privacy_classification_redaction(
    classification: &CustomerPrivacyClassificationRecord,
) -> String {
    let mut parts = Vec::new();
    if let Some(permission) = classification
        .redaction_permission
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("permission {permission}"));
    }
    if classification.audit_redacted {
        parts.push("audit".to_string());
    }
    if classification.search_redacted {
        parts.push("search".to_string());
    }
    if classification.export_redacted {
        parts.push("export".to_string());
    }
    if !classification.redacted_placeholder.is_empty() {
        parts.push(classification.redacted_placeholder.clone());
    }
    list_or_dash(&parts)
}

fn customer_contract_table_rows(contracts: &[CustomerContractRecord]) -> Vec<Vec<String>> {
    contracts
        .iter()
        .map(|contract| {
            vec![
                optional_value(contract.contract_number.clone()),
                optional_value(contract.status.clone()),
                optional_value(contract.expiration_date.clone()),
                optional_value(contract.owner.clone()),
            ]
        })
        .collect()
}

fn customer_task_table_rows(tasks: &[CustomerTaskRecord]) -> Vec<Vec<String>> {
    tasks
        .iter()
        .map(|task| {
            vec![
                task.title.clone(),
                task.status.clone(),
                task.task_type.clone(),
                optional_value(task.due_at.clone()),
            ]
        })
        .collect()
}

fn customer_onboarding_checklist_template_table_rows(
    templates: &[CustomerOnboardingChecklistTemplateRecord],
) -> Vec<Vec<String>> {
    templates
        .iter()
        .flat_map(|template| {
            if template.items.is_empty() {
                vec![vec![
                    customer_onboarding_checklist_template_label(template),
                    "-".to_string(),
                    "-".to_string(),
                    customer_onboarding_checklist_template_state(template),
                ]]
            } else {
                template
                    .items
                    .iter()
                    .map(|item| {
                        vec![
                            customer_onboarding_checklist_template_label(template),
                            customer_onboarding_checklist_item_label(item),
                            customer_onboarding_checklist_item_owner_due(item),
                            customer_onboarding_checklist_item_state(item),
                        ]
                    })
                    .collect::<Vec<_>>()
            }
        })
        .collect()
}

fn customer_onboarding_checklist_template_label(
    template: &CustomerOnboardingChecklistTemplateRecord,
) -> String {
    let mut parts = vec![template.template_name.clone()];
    if let Some(customer_type) = template
        .customer_type
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("type {customer_type}"));
    }
    if let Some(segment) = template
        .segment_key
        .as_ref()
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("segment {segment}"));
    }
    parts.join(", ")
}

fn customer_onboarding_checklist_template_state(
    template: &CustomerOnboardingChecklistTemplateRecord,
) -> String {
    if template.active {
        "active".to_string()
    } else {
        "inactive".to_string()
    }
}

fn customer_onboarding_checklist_item_label(
    item: &CustomerOnboardingChecklistItemRecord,
) -> String {
    let required = if item.required {
        "required"
    } else {
        "optional"
    };
    format!("{} ({})", item.title, required)
}

fn customer_onboarding_checklist_item_owner_due(
    item: &CustomerOnboardingChecklistItemRecord,
) -> String {
    let owner = optional_value(item.owner_user_id.clone());
    let due = item
        .due_offset_days
        .map(|days| format!("due offset {days}d"))
        .unwrap_or_else(|| "no offset".to_string());
    format!("{owner} / {due}")
}

fn customer_onboarding_checklist_item_state(
    item: &CustomerOnboardingChecklistItemRecord,
) -> String {
    if item.completed_at.is_some() {
        format!(
            "completed by {}",
            optional_value(item.completed_by_user_id.clone())
        )
    } else if item.created_task_id.is_some() {
        "task created".to_string()
    } else {
        "not applied".to_string()
    }
}

fn customer_offboarding_workflow_table_rows(
    response: &CustomerOffboardingWorkflowResponse,
) -> Vec<Vec<String>> {
    let workflow = &response.workflow;
    vec![vec![
        customer_offboarding_state_label(workflow),
        customer_offboarding_owner_date(workflow),
        customer_offboarding_reviews(workflow),
        customer_offboarding_blocker_label(&response.blockers),
    ]]
}

fn customer_offboarding_state_label(workflow: &CustomerOffboardingWorkflowRecord) -> String {
    let mut parts = vec![workflow.state.replace('_', " ")];
    if let Some(reason) = workflow.reason.as_ref().filter(|value| !value.is_empty()) {
        parts.push(reason.clone());
    }
    if workflow.completed_at.is_some() {
        parts.push("historical records preserved".to_string());
    }
    parts.join(" | ")
}

fn customer_offboarding_owner_date(workflow: &CustomerOffboardingWorkflowRecord) -> String {
    let owner = optional_value(workflow.owner_user_id.clone());
    let effective = workflow
        .effective_date
        .clone()
        .map(|date| format!("effective {date}"))
        .unwrap_or_else(|| "no effective date".to_string());
    format!("{owner} / {effective}")
}

fn customer_offboarding_reviews(workflow: &CustomerOffboardingWorkflowRecord) -> String {
    let mut reviews = Vec::new();
    if workflow.open_load_review_completed {
        reviews.push("open load review");
    }
    if workflow.open_invoice_review_completed {
        reviews.push("open invoice review");
    }
    if workflow.document_retention_review_completed {
        reviews.push("document retention review");
    }
    if workflow.portal_access_removed {
        reviews.push("portal access removal");
    }
    if reviews.is_empty() {
        "-".to_string()
    } else {
        reviews.join(", ")
    }
}

fn customer_offboarding_blocker_label(blockers: &[CustomerOffboardingBlocker]) -> String {
    if blockers.is_empty() {
        "clear".to_string()
    } else {
        blockers
            .iter()
            .map(|blocker| {
                if blocker.count > 1 {
                    format!("{} ({})", blocker.label, blocker.count)
                } else {
                    blocker.label.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn customer_field_change_history_table_rows(
    changes: &[CustomerFieldChangeHistoryRecord],
) -> Vec<Vec<String>> {
    changes
        .iter()
        .map(|change| {
            let previous =
                customer_change_history_value(change.previous_value.clone(), change.value_redacted);
            let new =
                customer_change_history_value(change.new_value.clone(), change.value_redacted);
            vec![
                change.field_name.replace('_', " "),
                previous,
                new,
                format!(
                    "{} / {}",
                    optional_value(change.actor_email.clone()),
                    change.changed_at
                ),
                format!(
                    "{} / {}",
                    change.route,
                    optional_value(change.reason.clone())
                ),
            ]
        })
        .collect()
}

fn customer_change_history_value(value: Option<String>, redacted: bool) -> String {
    if redacted {
        "Restricted".to_string()
    } else {
        optional_value(value)
    }
}

fn customer_activity_table_rows(activity: &[CustomerActivityRecord]) -> Vec<Vec<String>> {
    activity
        .iter()
        .map(|event| {
            vec![
                optional_value(event.created_at.clone()),
                event.operation.clone(),
                event.route.clone(),
                optional_value(event.summary.clone()),
            ]
        })
        .collect()
}

fn customer_data_quality_table_rows(issues: &[CustomerDataQualityIssue]) -> Vec<Vec<String>> {
    issues
        .iter()
        .map(|issue| {
            vec![
                issue.label.clone(),
                optional_or(Some(issue.owner.clone()), "Unassigned"),
                issue.severity.clone(),
                issue.section.clone(),
                optional_or(Some(issue.correction_link.clone()), "-"),
            ]
        })
        .collect()
}

fn list_or_dash(values: &[String]) -> String {
    if values.is_empty() {
        "-".to_string()
    } else {
        values.join(", ")
    }
}

fn customer_governance_last_decision(governance: &CustomerMasterDataGovernanceRecord) -> String {
    match (
        governance.last_decision_state.as_deref(),
        governance.last_decision_by.as_deref(),
        governance.last_decision_at.as_deref(),
    ) {
        (Some(state), Some(actor), Some(at)) => format!("{state} by {actor} at {at}"),
        (Some(state), Some(actor), None) => format!("{state} by {actor}"),
        (Some(state), None, Some(at)) => format!("{state} at {at}"),
        (Some(state), None, None) => state.to_string(),
        _ => "-".to_string(),
    }
}

fn optional_i32(value: Option<i32>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string())
}

fn yes_no(value: bool) -> String {
    if value {
        "Yes".to_string()
    } else {
        "No".to_string()
    }
}

fn customer_profile_inspector(customer: Option<CustomerRow>, permissions: Vec<String>) -> View {
    if let Some(customer) = customer {
        let rows = customer_profile_rows(&customer, &permissions);
        let links = customer_profile_links(&customer);
        view! {
            <div class="inspector-header">
                <p class="eyebrow">"Inspector"</p>
                <h2>{customer.name.clone()}</h2>
            </div>
            <dl class="inspector-list">
                {rows.into_iter().map(|(label, value)| view! {
                    <div>
                        <dt>{label}</dt>
                        <dd>{value}</dd>
                    </div>
                }).collect_view()}
            </dl>
            <nav class="detail-subnav" aria-label="Customer related records">
                {links.into_iter().map(|(label, href)| view! {
                    <a href=href>{label}</a>
                }).collect_view()}
            </nav>
        }
        .into_view()
    } else {
        view! {
            <div class="inspector-header">
                <p class="eyebrow">"Inspector"</p>
                <h2>"No selection"</h2>
            </div>
            <dl class="inspector-list">
                {customer_profile_empty_rows().into_iter().map(|label| view! {
                    <div>
                        <dt>{label}</dt>
                        <dd>"-"</dd>
                    </div>
                }).collect_view()}
            </dl>
        }
        .into_view()
    }
}

fn customer_tab_active(tab: &str, filters: &CustomerFilters) -> bool {
    match tab {
        "Onboarding" => filters.status == "onboarding" || filters.missing_setup,
        "Archive" => filters.status == "archived",
        "Customers" => {
            filters.status != "onboarding" && filters.status != "archived" && !filters.missing_setup
        }
        _ => false,
    }
}

fn customer_tab_url(tab: &str) -> String {
    match tab {
        "Onboarding" => "/customers?status=onboarding&missing_setup=yes".to_string(),
        "Archive" => "/customers?status=archived".to_string(),
        _ => "/customers".to_string(),
    }
}

fn customer_queue_title(filters: &CustomerFilters) -> String {
    if customer_tab_active("Onboarding", filters) {
        "Customer Onboarding".to_string()
    } else if customer_tab_active("Archive", filters) {
        "Customer Archive".to_string()
    } else {
        "Customers".to_string()
    }
}

fn customer_profile_empty_rows() -> Vec<&'static str> {
    vec![
        "Legal name",
        "DBA",
        "Status",
        "Status reason",
        "New Load",
        "Owner",
        "Type",
        "Primary",
        "Billing",
        "Billing address",
        "Shipping defaults",
        "Payment terms",
        "Credit status",
        "Credit limit",
        "AR balance",
        "Setup",
        "Setup blockers",
        "Data quality",
        "Risk flags",
    ]
}

fn customer_profile_rows(customer: &CustomerRow, permissions: &[String]) -> Vec<(String, String)> {
    vec![
        (
            "Legal name".to_string(),
            optional_or(customer.legal_name.clone(), &customer.name),
        ),
        ("DBA".to_string(), optional_value(customer.dba_name.clone())),
        ("Status".to_string(), customer.status.clone()),
        (
            "Status reason".to_string(),
            optional_value(customer.status_reason.clone()),
        ),
        (
            "New Load".to_string(),
            customer_new_load_state(customer.load_creation_blocked),
        ),
        (
            "Sandbox".to_string(),
            customer_sandbox_badge_label(
                customer.sandbox_record,
                customer.sandbox_reason.as_deref(),
            ),
        ),
        (
            "Owner".to_string(),
            optional_value(customer.account_owner.clone()),
        ),
        (
            "Type".to_string(),
            optional_value(customer.customer_type.clone()),
        ),
        ("Primary".to_string(), customer_primary_contact(customer)),
        (
            "Billing".to_string(),
            optional_value(customer.billing_contact.clone()),
        ),
        (
            "Billing address".to_string(),
            customer_billing_value(customer.billing_address.clone(), permissions),
        ),
        (
            "Shipping defaults".to_string(),
            optional_value(customer.shipping_defaults.clone()),
        ),
        (
            "Payment terms".to_string(),
            customer_billing_value(customer.payment_terms.clone(), permissions),
        ),
        (
            "Credit status".to_string(),
            customer_credit_value(customer.credit_status.clone(), permissions),
        ),
        (
            "Credit limit".to_string(),
            customer_credit_value(customer.credit_limit.clone(), permissions),
        ),
        (
            "AR balance".to_string(),
            customer_credit_value(customer.ar_balance.clone(), permissions),
        ),
        ("Setup".to_string(), customer_setup_completeness(customer)),
        (
            "Setup blockers".to_string(),
            customer_setup_blocker_summary(customer),
        ),
        (
            "Data quality".to_string(),
            customer_data_quality_summary(&customer.data_quality_issues),
        ),
        (
            "Risk flags".to_string(),
            optional_value(customer.risk_flags.clone()),
        ),
    ]
}

fn customer_profile_links(customer: &CustomerRow) -> Vec<(String, String)> {
    let mut links = vec![
        (
            "Loads".to_string(),
            format!("/loads?customer={}", customer_url_component(&customer.name)),
        ),
        (
            "Tenders".to_string(),
            format!("/edi?customer={}", customer_url_component(&customer.name)),
        ),
        (
            "Documents".to_string(),
            format!(
                "/documents?customer={}",
                customer_url_component(&customer.name)
            ),
        ),
        (
            "Invoices".to_string(),
            format!(
                "/accounting?customer={}",
                customer_url_component(&customer.name)
            ),
        ),
        (
            "Tasks".to_string(),
            format!("/tasks?related_type=customer&related={}", customer.id),
        ),
        (
            "Audit".to_string(),
            format!("/audit?entity_type=customer&entity_id={}", customer.id),
        ),
    ];
    links.extend(customer_setup_blocker_links(customer));
    links.extend(customer_data_quality_links(&customer.data_quality_issues));
    links
}

fn customer_setup_completeness(customer: &CustomerRow) -> String {
    if !customer.setup_blockers.is_empty() {
        return "Incomplete".to_string();
    }

    customer
        .setup_completeness
        .clone()
        .or_else(|| match customer.missing_setup {
            Some(true) => Some("Incomplete".to_string()),
            Some(false) => Some("Complete".to_string()),
            None => None,
        })
        .unwrap_or_else(|| "-".to_string())
}

fn customer_setup_blocker_summary(customer: &CustomerRow) -> String {
    let labels = customer
        .setup_blockers
        .iter()
        .filter(|blocker| blocker.blocks_production)
        .map(|blocker| blocker.label.trim())
        .filter(|label| !label.is_empty())
        .collect::<Vec<_>>();

    if labels.is_empty() {
        "-".to_string()
    } else {
        labels.join(", ")
    }
}

fn customer_setup_blocker_links(customer: &CustomerRow) -> Vec<(String, String)> {
    customer
        .setup_blockers
        .iter()
        .filter(|blocker| blocker.blocks_production)
        .map(|blocker| {
            let label = if blocker.section.trim().is_empty() {
                blocker.label.clone()
            } else {
                format!("Fix {}", blocker.section)
            };
            (label, blocker.link.clone())
        })
        .collect()
}

fn customer_data_quality_links(issues: &[CustomerDataQualityIssue]) -> Vec<(String, String)> {
    issues
        .iter()
        .filter(|issue| !issue.correction_link.trim().is_empty())
        .map(|issue| {
            (
                format!(
                    "Fix {}",
                    optional_or(Some(issue.section.clone()), &issue.label)
                ),
                issue.correction_link.clone(),
            )
        })
        .collect()
}

fn customer_data_quality_summary(issues: &[CustomerDataQualityIssue]) -> String {
    if issues.is_empty() {
        return "-".to_string();
    }

    let blocking = issues
        .iter()
        .filter(|issue| issue.blocks_production)
        .count();
    if blocking > 0 {
        format!("{blocking} blocking / {} total", issues.len())
    } else {
        format!("{} total", issues.len())
    }
}

fn customer_billing_value(value: Option<String>, permissions: &[String]) -> String {
    if customer_can_view_billing(permissions) {
        optional_value(value)
    } else {
        "Restricted".to_string()
    }
}

fn customer_credit_value(value: Option<String>, permissions: &[String]) -> String {
    if customer_can_view_credit(permissions) {
        optional_value(value)
    } else {
        "Restricted".to_string()
    }
}

fn customer_can_view_billing(permissions: &[String]) -> bool {
    customer_permission_allowed(permissions, CUSTOMER_BILLING_PERMISSION)
}

fn customer_can_view_credit(permissions: &[String]) -> bool {
    customer_permission_allowed(permissions, CUSTOMER_CREDIT_PERMISSION)
        || customer_permission_allowed(permissions, "customers.credit")
}

fn customer_can_create(permissions: &[String]) -> bool {
    customer_permission_allowed(permissions, CUSTOMER_CREATE_PERMISSION)
}

fn customer_can_export(permissions: &[String]) -> bool {
    customer_permission_allowed(permissions, CUSTOMER_EXPORT_PERMISSION)
}

fn customer_permission_allowed(permissions: &[String], required: &str) -> bool {
    permissions.iter().any(|permission| {
        let permission = permission.trim();
        permission.eq_ignore_ascii_case(required)
            || permission.eq_ignore_ascii_case(CUSTOMER_ADMIN_PERMISSION)
            || permission.eq_ignore_ascii_case(CUSTOMER_SEARCH_ADMIN_PERMISSION)
    })
}

fn customer_permission_title(allowed: bool, label: &str) -> String {
    if allowed {
        label.to_string()
    } else {
        format!("{label} permission required")
    }
}

fn optional_or(value: Option<String>, fallback: &str) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

fn customer_url_component(value: &str) -> String {
    urlencoding::encode(value).into_owned()
}

fn customer_table_body(
    state: CustomerShellState,
    customers: Vec<CustomerRow>,
    selected_id: Option<String>,
) -> View {
    match state {
        CustomerShellState::Loading => customer_state_row("Loading customers"),
        CustomerShellState::Empty => customer_state_row("No customers returned."),
        CustomerShellState::PermissionDenied => customer_state_row("Access denied."),
        CustomerShellState::Error(message) => customer_state_row(&message),
        CustomerShellState::Ready => customers
            .into_iter()
            .map(|customer| {
                let cells = customer_directory_cells(&customer);
                let href = customer_selected_url(&customer.id);
                let is_selected = selected_id.as_deref() == Some(customer.id.as_str());
                view! {
                    <tr
                        class:active-row=is_selected
                        aria-selected=is_selected.to_string()
                        aria-label=format!("Customer {}", customer.name)
                        tabindex="0"
                        data-customer-id=customer.id
                    >
                        {cells.into_iter().enumerate().map(|(index, value)| {
                            if index == 0 {
                                view! { <td><a class="table-link" href=href.clone()>{value}</a></td> }.into_view()
                            } else {
                                view! { <td>{value}</td> }.into_view()
                            }
                        }).collect_view()}
                    </tr>
                }
            })
            .collect_view(),
    }
}

fn customer_state_row(message: &str) -> View {
    view! {
        <tr>
            <td colspan=COLUMNS.len().to_string() class="empty-row">{message.to_string()}</td>
        </tr>
    }
    .into_view()
}

fn customer_directory_cells(customer: &CustomerRow) -> Vec<String> {
    vec![
        customer.name.clone(),
        customer.status.clone(),
        customer_primary_contact(customer),
        optional_value(customer.billing_contact.clone()),
        optional_number(customer.open_loads),
        optional_number(customer.open_task_count),
        optional_number(customer.active_tenders),
        optional_value(customer.ar_balance.clone()),
        optional_value(customer.credit_status.clone()),
        optional_value(customer.service_level.clone()),
        optional_value(customer.last_shipment.clone()),
        optional_value(customer.account_owner.clone()),
        optional_value(customer.missing_documents.clone()),
        optional_value(customer.edi_api_status.clone()),
        optional_value(customer.risk_flags.clone()),
    ]
}

fn customer_primary_contact(customer: &CustomerRow) -> String {
    optional_value(
        customer
            .primary_contact
            .clone()
            .or_else(|| customer.email.clone())
            .or_else(|| customer.phone.clone()),
    )
}

fn optional_number(value: Option<i64>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string())
}

fn customer_selected_url(id: &str) -> String {
    format!("/customers?selected_id={}", urlencoding::encode(id))
}

fn customer_visible_state(state: CustomerShellState, visible_count: usize) -> CustomerShellState {
    match state {
        CustomerShellState::Ready if visible_count == 0 => CustomerShellState::Empty,
        other => other,
    }
}

fn customer_visible_rows(customers: &[CustomerRow], filters: &CustomerFilters) -> Vec<CustomerRow> {
    customer_filtered_sorted_rows(customers, filters)
        .into_iter()
        .skip(filters.cursor)
        .take(filters.limit)
        .collect()
}

fn customer_filtered_sorted_rows(
    customers: &[CustomerRow],
    filters: &CustomerFilters,
) -> Vec<CustomerRow> {
    let mut rows = customers
        .iter()
        .filter(|customer| customer_matches_filters(customer, filters))
        .cloned()
        .collect::<Vec<_>>();
    customer_sort_rows(&mut rows, &filters.sort);
    rows
}

fn customer_sort_rows(rows: &mut [CustomerRow], sort: &str) {
    let descending = sort.ends_with("_desc");
    rows.sort_by(|left, right| {
        let ordering = customer_sort_value(left, sort).cmp(&customer_sort_value(right, sort));
        let ordering = if descending {
            ordering.reverse()
        } else {
            ordering
        };

        ordering
            .then_with(|| customer_sort_text(&left.name).cmp(&customer_sort_text(&right.name)))
            .then_with(|| left.id.cmp(&right.id))
    });
}

fn customer_sort_value(row: &CustomerRow, sort: &str) -> String {
    match sort.trim_end_matches("_asc").trim_end_matches("_desc") {
        "status" => customer_sort_text(&row.status),
        "owner" => customer_sort_optional(&row.account_owner),
        "open_loads" => format!("{:020}", row.open_loads.unwrap_or_default().max(0)),
        "ar_balance" => format!(
            "{:020}",
            customer_money_cents(row.ar_balance.as_deref()).max(0)
        ),
        "credit_status" => customer_sort_optional(&row.credit_status),
        "last_shipment" => customer_sort_optional(&row.last_shipment),
        "updated" => customer_sort_optional(&row.updated_at),
        _ => customer_sort_text(&row.name),
    }
}

fn customer_sort_text(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

fn customer_sort_optional(value: &Option<String>) -> String {
    value.as_deref().map(customer_sort_text).unwrap_or_default()
}

fn customer_money_cents(value: Option<&str>) -> i64 {
    let Some(value) = value else {
        return 0;
    };
    let normalized = value.trim().replace([',', '$'], "");
    let Some((dollars, cents)) = normalized.split_once('.') else {
        return normalized.parse::<i64>().unwrap_or_default() * 100;
    };
    let dollars = dollars.parse::<i64>().unwrap_or_default();
    let cents = cents
        .chars()
        .take(2)
        .collect::<String>()
        .parse::<i64>()
        .unwrap_or_default();
    dollars * 100 + cents
}

fn customer_matches_filters(customer: &CustomerRow, filters: &CustomerFilters) -> bool {
    if !customer_matches_search(customer, &filters.q) {
        return false;
    }
    if filters.status.is_empty() && customer_is_archived_status(&customer.status) {
        return false;
    }
    if !filters.status.is_empty() && normalize_filter_value(&customer.status) != filters.status {
        return false;
    }
    if !text_filter_matches(customer.credit_status.as_deref(), &filters.credit_status) {
        return false;
    }
    if !customer_matches_setup_state(customer, &filters.setup_state) {
        return false;
    }
    if !text_filter_matches(customer.edi_api_status.as_deref(), &filters.edi_state) {
        return false;
    }
    if !customer_matches_document_state(customer, &filters.document_state) {
        return false;
    }
    if !customer_matches_risk_state(customer, &filters.risk_state) {
        return false;
    }
    if filters.missing_setup && customer.missing_setup != Some(true) {
        return false;
    }
    if filters.open_loads && customer.open_loads.unwrap_or_default() <= 0 {
        return false;
    }
    if filters.tenders && customer.active_tenders.unwrap_or_default() <= 0 {
        return false;
    }
    if filters.edi_enabled && !customer_has_enabled_edi_or_api(customer) {
        return false;
    }
    if filters.documents_missing && !customer_has_missing_documents(customer) {
        return false;
    }
    if !text_filter_matches(customer.account_owner.as_deref(), &filters.owner) {
        return false;
    }
    if !text_filter_matches(customer.region.as_deref(), &filters.region) {
        return false;
    }
    if !text_filter_matches(customer.customer_type.as_deref(), &filters.customer_type) {
        return false;
    }

    true
}

fn customer_matches_search(customer: &CustomerRow, query: &str) -> bool {
    let query = normalize_filter_value(query);
    if query.is_empty() {
        return true;
    }

    [
        Some(customer.name.as_str()),
        customer.legal_name.as_deref(),
        customer.dba_name.as_deref(),
        customer.primary_contact.as_deref(),
        customer.billing_contact.as_deref(),
        customer.email.as_deref(),
        customer.phone.as_deref(),
        customer.external_ref.as_deref(),
        customer.region.as_deref(),
        customer.sandbox_reason.as_deref(),
        Some(if customer.sandbox_record {
            "sandbox test customer production views"
        } else {
            "production customer"
        }),
    ]
    .into_iter()
    .flatten()
    .any(|value| normalize_filter_value(value).contains(&query))
}

fn customer_matches_setup_state(customer: &CustomerRow, setup_state: &str) -> bool {
    let setup_state = normalize_filter_value(setup_state);
    if setup_state.is_empty() {
        return true;
    }
    let current = customer
        .setup_completeness
        .as_deref()
        .map(normalize_filter_value)
        .unwrap_or_default();
    match setup_state.as_str() {
        "complete" => matches!(
            current.as_str(),
            "complete" | "completed" | "ready" | "100%"
        ),
        "incomplete" => customer.missing_setup == Some(true) || !current.is_empty(),
        "blocked" => customer.load_creation_blocked,
        _ => current == setup_state,
    }
}

fn customer_matches_document_state(customer: &CustomerRow, document_state: &str) -> bool {
    let document_state = normalize_filter_value(document_state);
    if document_state.is_empty() {
        return true;
    }
    match document_state.as_str() {
        "missing" | "blocked" => customer_has_missing_documents(customer),
        "ready" => !customer_has_missing_documents(customer),
        _ => text_filter_matches(customer.missing_documents.as_deref(), &document_state),
    }
}

fn customer_matches_risk_state(customer: &CustomerRow, risk_state: &str) -> bool {
    let risk_state = normalize_filter_value(risk_state);
    if risk_state.is_empty() {
        return true;
    }
    let has_risk = customer
        .risk_flags
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty() && *value != "-")
        .is_some();
    match risk_state.as_str() {
        "clear" => !has_risk,
        "at_risk" => has_risk,
        "blocked" => {
            customer.load_creation_blocked || normalize_filter_value(&customer.status) == "blocked"
        }
        _ => text_filter_matches(customer.risk_flags.as_deref(), &risk_state),
    }
}

fn customer_has_enabled_edi_or_api(customer: &CustomerRow) -> bool {
    customer
        .edi_api_status
        .as_deref()
        .map(normalize_filter_value)
        .map(|value| {
            value.contains("edi_enabled")
                || value.contains("api_enabled")
                || value == "enabled"
                || value == "active"
        })
        .unwrap_or(false)
}

fn customer_has_missing_documents(customer: &CustomerRow) -> bool {
    customer
        .missing_documents
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            let normalized = normalize_filter_value(value);
            normalized != "-" && normalized != "none" && normalized != "no"
        })
        .unwrap_or(false)
}

fn text_filter_matches(value: Option<&str>, filter: &str) -> bool {
    let filter = filter.trim();
    if filter.is_empty() {
        return true;
    }

    value
        .map(normalize_filter_value)
        .map(|value| value.contains(&normalize_filter_value(filter)))
        .unwrap_or(false)
}

fn customer_filters_from_query(query: &str) -> CustomerFilters {
    CustomerFilters {
        q: customer_filter_text(&customer_query_value(query, "q")),
        status: normalize_customer_status_filter(&customer_query_value(query, "status")),
        credit_status: customer_filter_token(
            &customer_query_value(query, "credit_status"),
            CREDIT_STATUS_FILTERS,
        ),
        setup_state: customer_filter_token(
            &customer_query_value(query, "setup_state"),
            SETUP_STATE_FILTERS,
        ),
        edi_state: customer_filter_token(
            &customer_query_value(query, "edi_state"),
            EDI_STATE_FILTERS,
        ),
        document_state: customer_filter_token(
            &customer_query_value(query, "document_state"),
            DOCUMENT_STATE_FILTERS,
        ),
        risk_state: customer_filter_token(
            &customer_query_value(query, "risk_state"),
            RISK_STATE_FILTERS,
        ),
        segment: customer_filter_token(
            &customer_query_value(query, "segment"),
            CUSTOMER_SEGMENT_FILTERS,
        ),
        saved_view: customer_filter_token(
            &customer_query_value(query, "saved_view"),
            CUSTOMER_SAVED_VIEW_FILTERS,
        ),
        missing_setup: customer_bool_filter(&customer_query_value(query, "missing_setup")),
        open_loads: customer_bool_filter(&customer_query_value(query, "open_loads")),
        tenders: customer_bool_filter(&customer_query_value(query, "tenders")),
        edi_enabled: customer_bool_filter(&customer_query_value(query, "edi_enabled")),
        documents_missing: customer_bool_filter(&customer_query_value(query, "documents_missing")),
        owner: customer_filter_text(&customer_query_value(query, "owner")),
        region: customer_filter_text(&customer_query_value(query, "region")),
        customer_type: customer_filter_text(&customer_query_value(query, "customer_type")),
        selected_id: customer_filter_text(&customer_query_value(query, "selected_id")),
        sort: customer_sort_token(&customer_query_value(query, "sort")),
        limit: customer_page_limit(&customer_query_value(query, "limit")),
        cursor: customer_cursor(&customer_query_value(query, "cursor")),
    }
}

fn customer_filter_url_with(query: &str, key: &str, value: &str) -> String {
    let value = customer_filter_text(value);
    let mut params = query
        .split('&')
        .filter_map(|part| {
            let (param_key, param_value) = part.split_once('=').unwrap_or((part, ""));
            let param_key = param_key.trim();
            if param_key.is_empty()
                || param_key == key
                || !matches!(
                    param_key,
                    "q" | "refresh"
                        | "credit_status"
                        | "setup_state"
                        | "edi_state"
                        | "document_state"
                        | "risk_state"
                        | "segment"
                        | "saved_view"
                        | "status"
                        | "missing_setup"
                        | "open_loads"
                        | "tenders"
                        | "edi_enabled"
                        | "documents_missing"
                        | "owner"
                        | "region"
                        | "customer_type"
                        | "selected_id"
                        | "sort"
                        | "limit"
                        | "cursor"
                )
                || (key != "cursor" && param_key == "cursor")
                || param_value.trim().is_empty()
            {
                None
            } else {
                Some(format!("{param_key}={param_value}"))
            }
        })
        .collect::<Vec<_>>();

    let appended = match key {
        "q" => value,
        "status" => normalize_customer_status_filter(&value),
        "credit_status" => customer_filter_token(&value, CREDIT_STATUS_FILTERS),
        "setup_state" => customer_filter_token(&value, SETUP_STATE_FILTERS),
        "edi_state" => customer_filter_token(&value, EDI_STATE_FILTERS),
        "document_state" => customer_filter_token(&value, DOCUMENT_STATE_FILTERS),
        "risk_state" => customer_filter_token(&value, RISK_STATE_FILTERS),
        "segment" => customer_filter_token(&value, CUSTOMER_SEGMENT_FILTERS),
        "saved_view" => customer_filter_token(&value, CUSTOMER_SAVED_VIEW_FILTERS),
        "missing_setup" | "open_loads" | "tenders" | "edi_enabled" | "documents_missing" => {
            if customer_bool_filter(&value) {
                "yes".to_string()
            } else {
                String::new()
            }
        }
        "owner" | "region" | "customer_type" | "selected_id" => value,
        "sort" => customer_sort_token(&value),
        "limit" => customer_page_limit(&value).to_string(),
        "cursor" => customer_cursor(&value).to_string(),
        "refresh" => customer_refresh_token(&value),
        _ => String::new(),
    };
    if !appended.is_empty()
        && !matches!(
            (key, appended.as_str()),
            ("sort", "name_asc") | ("limit", "25") | ("cursor", "0")
        )
    {
        params.push(format!("{key}={}", urlencoding::encode(&appended)));
    }

    if params.is_empty() {
        "/customers".to_string()
    } else {
        format!("/customers?{}", params.join("&"))
    }
}

fn customer_filters_clear_url(query: &str) -> String {
    let mut filters = customer_filters_from_query(query);
    filters.q.clear();
    filters.status.clear();
    filters.credit_status.clear();
    filters.setup_state.clear();
    filters.edi_state.clear();
    filters.document_state.clear();
    filters.risk_state.clear();
    filters.segment.clear();
    filters.saved_view.clear();
    filters.missing_setup = false;
    filters.open_loads = false;
    filters.tenders = false;
    filters.edi_enabled = false;
    filters.documents_missing = false;
    filters.owner.clear();
    filters.region.clear();
    filters.customer_type.clear();
    filters.cursor = 0;
    customer_filters_url(&filters)
}

fn customer_filters_url(filters: &CustomerFilters) -> String {
    let mut params = Vec::new();
    customer_push_query_param(&mut params, "q", &filters.q);
    customer_push_query_param(&mut params, "status", &filters.status);
    customer_push_query_param(&mut params, "credit_status", &filters.credit_status);
    customer_push_query_param(&mut params, "setup_state", &filters.setup_state);
    customer_push_query_param(&mut params, "edi_state", &filters.edi_state);
    customer_push_query_param(&mut params, "document_state", &filters.document_state);
    customer_push_query_param(&mut params, "risk_state", &filters.risk_state);
    customer_push_query_param(&mut params, "segment", &filters.segment);
    customer_push_query_param(&mut params, "saved_view", &filters.saved_view);
    customer_push_bool_param(&mut params, "missing_setup", filters.missing_setup);
    customer_push_bool_param(&mut params, "open_loads", filters.open_loads);
    customer_push_bool_param(&mut params, "tenders", filters.tenders);
    customer_push_bool_param(&mut params, "edi_enabled", filters.edi_enabled);
    customer_push_bool_param(&mut params, "documents_missing", filters.documents_missing);
    customer_push_query_param(&mut params, "owner", &filters.owner);
    customer_push_query_param(&mut params, "region", &filters.region);
    customer_push_query_param(&mut params, "customer_type", &filters.customer_type);
    customer_push_query_param(&mut params, "selected_id", &filters.selected_id);
    if filters.sort != customer_default_sort() {
        customer_push_query_param(&mut params, "sort", &filters.sort);
    }
    if filters.limit != 25 {
        customer_push_query_param(&mut params, "limit", &filters.limit.to_string());
    }
    if filters.cursor > 0 {
        customer_push_query_param(&mut params, "cursor", &filters.cursor.to_string());
    }

    if params.is_empty() {
        "/customers".to_string()
    } else {
        format!("/customers?{}", params.join("&"))
    }
}

fn customer_api_route_from_filters(filters: &CustomerFilters) -> String {
    let mut params = Vec::new();
    customer_push_query_param(&mut params, "q", &filters.q);
    customer_push_query_param(&mut params, "status", &filters.status);
    customer_push_query_param(&mut params, "owner", &filters.owner);
    customer_push_query_param(&mut params, "credit_status", &filters.credit_status);
    customer_push_query_param(&mut params, "setup_state", &filters.setup_state);
    customer_push_query_param(&mut params, "edi_state", &filters.edi_state);
    customer_push_query_param(&mut params, "document_state", &filters.document_state);
    customer_push_query_param(&mut params, "risk_state", &filters.risk_state);
    customer_push_query_param(&mut params, "segment", &filters.segment);
    customer_push_query_param(&mut params, "saved_view", &filters.saved_view);
    if filters.sort != customer_default_sort() {
        customer_push_query_param(&mut params, "sort", &filters.sort);
    }
    customer_push_query_param(&mut params, "limit", &filters.limit.to_string());

    format!("/api/customers?{}", params.join("&"))
}

fn customer_push_query_param(params: &mut Vec<String>, key: &str, value: &str) {
    let value = value.trim();
    if !value.is_empty() {
        params.push(format!("{key}={}", urlencoding::encode(value)));
    }
}

fn customer_push_bool_param(params: &mut Vec<String>, key: &str, enabled: bool) {
    if enabled {
        params.push(format!("{key}=yes"));
    }
}

fn customer_query_value(query: &str, key: &str) -> String {
    query
        .split('&')
        .filter_map(|part| part.split_once('='))
        .find(|(candidate, _)| *candidate == key)
        .and_then(|(_, value)| {
            urlencoding::decode(value)
                .ok()
                .map(|value| value.into_owned())
        })
        .unwrap_or_default()
}

fn customer_filter_text(value: &str) -> String {
    value.trim().replace('+', " ")
}

fn customer_filter_token(value: &str, options: &[(&str, &str)]) -> String {
    let value = normalize_filter_value(value);
    if options.iter().any(|(token, _)| *token == value) {
        value
    } else {
        String::new()
    }
}

fn customer_refresh_token(value: &str) -> String {
    match value.trim() {
        "1" => "1".to_string(),
        "2" => "2".to_string(),
        _ => String::new(),
    }
}

fn customer_bool_filter(value: &str) -> bool {
    matches!(
        normalize_filter_value(value).as_str(),
        "yes" | "true" | "1" | "enabled" | "active"
    )
}

fn customer_default_sort() -> &'static str {
    "name_asc"
}

fn customer_sort_token(value: &str) -> String {
    let value = value.trim();
    if SORT_OPTIONS.iter().any(|(token, _)| *token == value) {
        value.to_string()
    } else {
        customer_default_sort().to_string()
    }
}

fn customer_page_limit(value: &str) -> usize {
    value
        .parse::<usize>()
        .ok()
        .filter(|value| PAGE_LIMITS.contains(value))
        .unwrap_or(25)
}

fn customer_cursor(value: &str) -> usize {
    value.parse::<usize>().unwrap_or_default().min(10_000)
}

fn customer_next_cursor(filters: &CustomerFilters) -> usize {
    filters.cursor.saturating_add(filters.limit).min(10_000)
}

fn customer_previous_cursor(filters: &CustomerFilters) -> usize {
    filters.cursor.saturating_sub(filters.limit)
}

fn customer_pagination_url(query: &str, cursor: usize) -> String {
    customer_filter_url_with(query, "cursor", &cursor.to_string())
}

fn customer_pagination_label(cursor: usize, limit: usize, total: usize) -> String {
    if total == 0 {
        "0-0".to_string()
    } else {
        format!("{}-{}", cursor + 1, (cursor + limit).min(total))
    }
}

fn normalize_customer_status_filter(value: &str) -> String {
    match normalize_filter_value(value).as_str() {
        "active" => "active".to_string(),
        "inactive" => "inactive".to_string(),
        "onboarding" => "onboarding".to_string(),
        "blocked" => "blocked".to_string(),
        "credit_hold" => "credit_hold".to_string(),
        "archived" | "archive" => "archived".to_string(),
        _ => String::new(),
    }
}

fn normalize_filter_value(value: &str) -> String {
    value.trim().to_ascii_lowercase().replace([' ', '-'], "_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn customers_shell_uses_real_route_and_no_demo_empty_copy() {
        let source = include_str!("customers.rs");

        assert_eq!(CUSTOMER_LIST_ROUTE, "/api/customers?limit=25");
        assert!(source.contains("No customers returned."));
        assert!(!source.contains(&["De", "mo"].concat()));
        assert!(!source.contains(&["Sam", "ple"].concat()));
    }

    #[test]
    fn customers_shell_covers_required_states() {
        let source = include_str!("customers.rs");

        assert!(source.contains("CustomerShellState::Loading"));
        assert!(source.contains("CustomerShellState::Empty"));
        assert!(source.contains("CustomerShellState::Error"));
        assert!(source.contains("CustomerShellState::PermissionDenied"));
    }

    #[test]
    fn customer_permissions_gate_frontend_controls_and_sensitive_values() {
        let source = include_str!("customers.rs");

        for required in [
            "CUSTOMER_CREATE_PERMISSION",
            "CUSTOMER_EXPORT_PERMISSION",
            "CUSTOMER_BILLING_PERMISSION",
            "CUSTOMER_CREDIT_PERMISSION",
            "CUSTOMER_ADMIN_PERMISSION",
            "customer_can_create",
            "customer_can_export",
            "customer_permission_allowed",
            "customer_permission_title",
            "disabled=move || !customer_can_create",
            "disabled=move || !customer_can_export",
        ] {
            assert!(
                source.contains(required),
                "missing frontend customer permission contract {required}"
            );
        }

        assert!(customer_can_create(&[
            CUSTOMER_CREATE_PERMISSION.to_string()
        ]));
        assert!(customer_can_export(&[
            CUSTOMER_EXPORT_PERMISSION.to_string()
        ]));
        assert!(customer_can_view_billing(&[
            CUSTOMER_BILLING_PERMISSION.to_string()
        ]));
        assert!(customer_can_view_credit(&[
            CUSTOMER_CREDIT_PERMISSION.to_string()
        ]));
        assert!(customer_can_export(
            &[CUSTOMER_ADMIN_PERMISSION.to_string()]
        ));
        assert!(customer_can_create(&[
            CUSTOMER_SEARCH_ADMIN_PERMISSION.to_string()
        ]));
        assert!(!customer_can_export(&[]));
        assert_eq!(
            customer_permission_title(false, "Export customers"),
            "Export customers permission required"
        );
    }

    #[test]
    fn customer_frontend_command_bar_contract_covers_backend_filters_url_state_and_permissions() {
        let source = include_str!("customers.rs");

        for required in [
            "\"Search\"",
            "\"Status\"",
            "\"Owner\"",
            "\"Credit\"",
            "\"Setup state\"",
            "\"EDI/API state\"",
            "\"Document state\"",
            "\"Risk\"",
            "\"Sort\"",
            "\"Refresh\"",
            "\"Export\"",
            "\"New Customer\"",
            "customer_api_route_from_filters",
            "customer_filter_url_with",
            "disabled=move || !customer_can_export",
            "disabled=move || !customer_can_create",
        ] {
            assert!(
                source.contains(required),
                "missing frontend command bar contract {required}"
            );
        }

        let filters = customer_filters_from_query(
            "q=Acme&status=active&owner=Ops&credit_status=hold&setup_state=incomplete&edi_state=failing&document_state=missing&risk_state=at_risk&sort=updated_desc&limit=50",
        );
        assert_eq!(filters.q, "Acme");
        assert_eq!(filters.status, "active");
        assert_eq!(filters.owner, "Ops");
        assert_eq!(filters.credit_status, "hold");
        assert_eq!(filters.setup_state, "incomplete");
        assert_eq!(filters.edi_state, "failing");
        assert_eq!(filters.document_state, "missing");
        assert_eq!(filters.risk_state, "at_risk");
        assert_eq!(
            customer_api_route_from_filters(&filters),
            "/api/customers?q=Acme&status=active&owner=Ops&credit_status=hold&setup_state=incomplete&edi_state=failing&document_state=missing&risk_state=at_risk&sort=updated_desc&limit=50"
        );
        assert_eq!(
            customer_filter_url_with("q=Acme&status=active&refresh=1", "refresh", "2"),
            "/customers?q=Acme&status=active&refresh=2"
        );
    }

    #[test]
    fn customer_inspector_tabs_contract_covers_required_sections_dense_rendering_and_anchor_scroll()
    {
        let source = include_str!("customers.rs");

        for required in [
            "CUSTOMER_DETAIL_TABS",
            "customer_detail_tabs_view",
            "customer_detail_sections_view",
            "customer_detail_section_rows",
            "customer_performance_dashboard_view",
            "customer_performance_dashboard_metrics",
            "CustomerPerformanceDashboardMetric",
            "customer_detail_records_table",
            "performance-dashboard",
            "account_health: CustomerAccountHealthRecord",
            "customer_account_health_table_rows",
            "customer_account_health_status_label",
            "customer_account_health_factor_label",
            "credit state",
            "service SLA",
            "tender performance",
            "claims",
            "disputes",
            "missing setup",
            "communication failures",
            "volume trend",
            "source_href",
            "Account Health",
            "churn_risk: CustomerChurnRiskRecord",
            "customer_churn_risk_table_rows",
            "customer_churn_risk_state_label",
            "customer_churn_risk_reason_label",
            "declining volume",
            "poor service",
            "failed tenders",
            "account inactivity",
            "account owner tasks",
            "Churn Risk",
            "compact-dashboard",
            "metric-card",
            "notification_consents: Vec<CustomerNotificationConsentRecord>",
            "customer_notification_consent_table_rows",
            "customer_notification_consent_state_label",
            "Notification Consents",
            "customer_notification_consents_update_failed",
            "prevent sending",
            "security_incidents: Vec<CustomerSecurityIncidentRecord>",
            "customer_security_incident_table_rows",
            "customer_security_incident_details_label",
            "Security Incidents",
            "customer_security_incidents_update_failed",
            "permission-gated",
            "notification_audit: Vec<CustomerNotificationAuditRecord>",
            "customer_notification_audit_table_rows",
            "message_content_redacted",
            "GET /api/customers/:id/notifications",
            "field_change_history: Vec<CustomerFieldChangeHistoryRecord>",
            "customer_field_change_history_table_rows",
            "GET /api/customers/:id/change-history",
            "relationship_roles: Vec<CustomerRelationshipRoleRecord>",
            "customer_relationship_role_table_rows",
            "GET /api/customers/:id/relationship-roles",
            "detail-sections",
            "detail-section",
            "inspector-list",
            "compact-grid",
            "activity: Vec<CustomerActivityRecord>",
            "audit_events: Vec<CustomerActivityRecord>",
        ] {
            assert!(
                source.contains(required),
                "missing customer inspector tab contract {required}"
            );
        }

        assert_eq!(
            CUSTOMER_DETAIL_TABS
                .iter()
                .map(|(_, label)| *label)
                .collect::<Vec<_>>(),
            vec![
                "Profile",
                "Performance Dashboard",
                "Account Health",
                "Churn Risk",
                "Contacts",
                "Locations",
                "Hierarchy",
                "Portal Access",
                "Portal Impersonation",
                "API Subscriptions",
                "Webhook Deliveries",
                "Reference Validation",
                "Communication",
                "Communication Templates",
                "Notification Consents",
                "Security Incidents",
                "Compliance",
                "Carrier Insurance",
                "Carrier Compliance",
                "Scorecard",
                "Margin Policy",
                "Lane Profitability",
                "Lane History",
                "Lane Preferences",
                "Carrier Preferences",
                "Blocked Carriers",
                "Commodity Profile",
                "Restricted Commodities",
                "Approval Matrix",
                "Playbook",
                "Knowledge Base",
                "Stale Reviews",
                "Ownership",
                "Claims",
                "Invoice Disputes",
                "Service Failures",
                "Notification Audit",
                "Automation",
                "Approvals",
                "Governance",
                "Change History",
                "Roles",
                "Segments",
                "Identifiers",
                "Privacy",
                "Billing",
                "Load Defaults",
                "Onboarding Checklist",
                "Offboarding",
                "SLA Calendars",
                "Holiday Import",
                "Data Retention",
                "Purge Workflow",
                "Documents",
                "Service",
                "Tenders",
                "Contracts",
                "Activity",
                "Audit"
            ]
        );

        let detail = CustomerDetailResponse {
            customer: CustomerDetail {
                id: "customer-1".to_string(),
                name: "Acme Foods".to_string(),
                status: "active".to_string(),
                created_at: "2026-05-23T01:00:00Z".to_string(),
                updated_at: "2026-05-23T01:00:00Z".to_string(),
                ..CustomerDetail::default()
            },
            contacts: vec![CustomerContactRecord {
                name: "Maria Ops".to_string(),
                role: Some("Ops".to_string()),
                email: Some("ops@acme.test".to_string()),
                phone: Some("555-0101".to_string()),
                ..CustomerContactRecord::default()
            }],
            locations: vec![CustomerLocationRecord {
                facility_name: "Dock 1".to_string(),
                location_type: "shipper".to_string(),
                city: Some("Dallas".to_string()),
                status: Some("active".to_string()),
                ..CustomerLocationRecord::default()
            }],
            portal_access: vec![CustomerPortalUserRecord {
                id: "portal-1".to_string(),
                customer_id: "customer-1".to_string(),
                email: "portal@acme.test".to_string(),
                display_name: Some("Portal Ops".to_string()),
                status: "active".to_string(),
                visible_loads: true,
                visible_documents: true,
                visible_invoices: false,
                visible_tenders: true,
                visible_tracking: true,
                notes: Some("Customer admin".to_string()),
                created_at: "2026-06-04T01:00:00Z".to_string(),
                updated_at: "2026-06-04T01:00:00Z".to_string(),
            }],
            communication_preferences: vec![CustomerCommunicationPreferenceRecord {
                id: "pref-1".to_string(),
                customer_id: "customer-1".to_string(),
                contact_id: Some("contact-1".to_string()),
                contact_label: "Maria Ops".to_string(),
                preferred_channel: "email".to_string(),
                notification_rules: vec![
                    "tracking_update".to_string(),
                    "task_notification".to_string(),
                ],
                quiet_hours_start: Some("18:00".to_string()),
                quiet_hours_end: Some("07:00".to_string()),
                timezone: Some("America/Chicago".to_string()),
                escalation_path: Some("Escalate to manager".to_string()),
                after_hours_behavior: Some("Portal only".to_string()),
                tracking_updates_enabled: true,
                task_notifications_enabled: true,
                inactive: false,
                do_not_contact: false,
                notes: None,
                created_at: "2026-06-04T01:00:00Z".to_string(),
                updated_at: "2026-06-04T01:00:00Z".to_string(),
            }],
            compliance_records: vec![CustomerComplianceRecord {
                id: "compliance-1".to_string(),
                customer_id: "customer-1".to_string(),
                document_id: Some("document-1".to_string()),
                record_type: "insurance".to_string(),
                status: "expired".to_string(),
                document_name: Some("insurance.pdf".to_string()),
                requirement_label: "Cargo insurance".to_string(),
                effective_date: Some("2026-01-01".to_string()),
                expiration_date: Some("2026-05-31".to_string()),
                owner: Some("Compliance".to_string()),
                insurance_requirement: Some("$250k cargo".to_string()),
                data_retention_requirement: Some("retain 7 years".to_string()),
                legal_hold: false,
                missing_required: false,
                notes: None,
                created_at: "2026-06-04T01:00:00Z".to_string(),
                updated_at: "2026-06-04T01:00:00Z".to_string(),
            }],
            scorecard: CustomerScorecardRecord {
                id: "scorecard-1".to_string(),
                customer_id: "customer-1".to_string(),
                period_start: Some("2026-05-01".to_string()),
                period_end: Some("2026-05-31".to_string()),
                on_time_pickup_pct: Some("80".to_string()),
                on_time_delivery_pct: Some("90".to_string()),
                tender_acceptance_pct: Some("70".to_string()),
                claim_rate_pct: Some("5".to_string()),
                billing_dispute_rate_pct: Some("20".to_string()),
                margin_pct: Some("25".to_string()),
                revenue_amount: Some("100000.00".to_string()),
                shipment_volume: 20,
                service_sla_pct: Some("90".to_string()),
                financial_restricted: false,
                created_at: "2026-06-04T01:00:00Z".to_string(),
                updated_at: "2026-06-04T01:00:00Z".to_string(),
                ..CustomerScorecardRecord::default()
            },
            claims: vec![CustomerClaimRecord {
                id: "claim-1".to_string(),
                customer_id: "customer-1".to_string(),
                load_id: Some("load-1".to_string()),
                document_id: Some("document-1".to_string()),
                invoice_id: Some("invoice-1".to_string()),
                task_id: Some("task-1".to_string()),
                claim_number: "CLM-100".to_string(),
                status: "carrier_review".to_string(),
                owner: Some("Claims".to_string()),
                amount: Some("1250.00".to_string()),
                due_date: Some("2026-06-15".to_string()),
                cause: Some("Shortage".to_string()),
                resolution: Some("Pending carrier packet".to_string()),
                financial_restricted: false,
                created_at: "2026-06-04T01:00:00Z".to_string(),
                updated_at: "2026-06-04T01:00:00Z".to_string(),
                ..CustomerClaimRecord::default()
            }],
            invoice_disputes: vec![CustomerInvoiceDisputeRecord {
                id: "dispute-1".to_string(),
                customer_id: "customer-1".to_string(),
                invoice_id: Some("invoice-1".to_string()),
                task_id: Some("task-2".to_string()),
                dispute_number: "DSP-100".to_string(),
                dispute_reason: "Missing POD".to_string(),
                owner: Some("Billing".to_string()),
                amount: Some("450.00".to_string()),
                status: "waiting_documents".to_string(),
                due_date: Some("2026-06-20".to_string()),
                required_document_types: vec!["POD".to_string(), "Invoice".to_string()],
                resolution: Some("Awaiting revised packet".to_string()),
                financial_restricted: false,
                created_at: "2026-06-04T01:00:00Z".to_string(),
                updated_at: "2026-06-04T01:00:00Z".to_string(),
                ..CustomerInvoiceDisputeRecord::default()
            }],
            service_failures: vec![CustomerServiceFailureRecord {
                id: "failure-1".to_string(),
                customer_id: "customer-1".to_string(),
                load_id: Some("load-1".to_string()),
                task_id: Some("task-3".to_string()),
                scorecard_id: Some("scorecard-1".to_string()),
                failure_number: "SF-100".to_string(),
                failure_type: "Late pickup".to_string(),
                status: "corrective_action".to_string(),
                root_cause: Some("Carrier missed appointment".to_string()),
                owner: Some("Service".to_string()),
                resolution: Some("Escalated carrier review".to_string()),
                occurred_at: Some("2026-06-04T10:00:00Z".to_string()),
                resolved_at: None,
                customer_facing_note: Some("We are reviewing the delay.".to_string()),
                internal_note: Some("Do not share carrier coaching notes.".to_string()),
                created_at: "2026-06-04T01:00:00Z".to_string(),
                updated_at: "2026-06-04T01:00:00Z".to_string(),
            }],
            notification_audit: vec![CustomerNotificationAuditRecord {
                id: "notification-1".to_string(),
                customer_id: "customer-1".to_string(),
                channel: "email".to_string(),
                notification_type: "tracking_update".to_string(),
                recipient_label: Some("ops@acme.test".to_string()),
                message_subject: Some("ETA update".to_string()),
                message_content: None,
                message_content_redacted: true,
                delivery_state: "delivered".to_string(),
                delivery_state_reason: Some("provider accepted".to_string()),
                state_changed_at: "2026-06-04T11:00:00Z".to_string(),
                state_changed_by: Some("system".to_string()),
                load_id: Some("load-1".to_string()),
                tender_id: Some("tender-1".to_string()),
                document_id: Some("document-1".to_string()),
                invoice_id: Some("invoice-1".to_string()),
                task_id: Some("task-1".to_string()),
                automation_rule_id: Some("automation-1".to_string()),
                provider_message_id: Some("provider-1".to_string()),
                correlation_id: Some("corr-1".to_string()),
                created_at: "2026-06-04T10:00:00Z".to_string(),
                updated_at: "2026-06-04T11:00:00Z".to_string(),
            }],
            automation_rules: vec![CustomerAutomationRuleRecord {
                id: "automation-1".to_string(),
                customer_id: "customer-1".to_string(),
                rule_key: "late-pickup-task".to_string(),
                rule_type: "auto_task".to_string(),
                enabled: true,
                dry_run_required: true,
                dry_run_passed: true,
                condition_summary: "Late pickup service failure".to_string(),
                action_summary: "Create service recovery task".to_string(),
                priority: 25,
                escalation_minutes: Some(30),
                task_type: Some("service_recovery".to_string()),
                document_types: vec!["pod".to_string()],
                notification_channels: vec!["email".to_string()],
                last_dry_run_at: Some("2026-06-04T09:00:00Z".to_string()),
                notes: Some("Customer-specific recovery rule".to_string()),
                created_at: "2026-06-04T01:00:00Z".to_string(),
                updated_at: "2026-06-04T01:00:00Z".to_string(),
            }],
            approval_workflows: vec![CustomerApprovalWorkflowRecord {
                id: "approval-1".to_string(),
                customer_id: "customer-1".to_string(),
                approval_type: "archive".to_string(),
                status: "approved".to_string(),
                requested_change_summary: "Archive inactive duplicate customer".to_string(),
                effective_route: "PATCH /api/customers/:id/archive".to_string(),
                requested_by: Some("ops@saber.test".to_string()),
                approver: Some("finance@saber.test".to_string()),
                requested_at: "2026-06-04T08:00:00Z".to_string(),
                approved_at: Some("2026-06-04T09:00:00Z".to_string()),
                reason: Some("Duplicate cleanup approved".to_string()),
                rejection_notes: None,
                created_at: "2026-06-04T08:00:00Z".to_string(),
                updated_at: "2026-06-04T09:00:00Z".to_string(),
            }],
            master_data_governance: CustomerMasterDataGovernanceRecord {
                id: "governance-1".to_string(),
                customer_id: "customer-1".to_string(),
                source_of_truth: "ERP master account".to_string(),
                data_steward: "customer-data@saber.test".to_string(),
                accountable_owner: "Account owner".to_string(),
                governed_fields: vec![
                    "legal_name".to_string(),
                    "external_ref".to_string(),
                    "account_owner".to_string(),
                ],
                approval_required: true,
                approval_workflow_id: Some("approval-1".to_string()),
                last_decision_state: Some("approved".to_string()),
                last_decision_at: Some("2026-06-04T09:00:00Z".to_string()),
                last_decision_by: Some("finance@saber.test".to_string()),
                last_decision_reason: Some("Master data change approved".to_string()),
                created_at: "2026-06-04T08:00:00Z".to_string(),
                updated_at: "2026-06-04T09:00:00Z".to_string(),
            },
            relationship_roles: vec![CustomerRelationshipRoleRecord {
                id: "role-1".to_string(),
                customer_id: "customer-1".to_string(),
                role_type: "operations_owner".to_string(),
                owner_user_id: None,
                owner_email: Some("ops-owner@saber.test".to_string()),
                owner_name: Some("Ops Owner".to_string()),
                owner_queue: Some("customer_ops".to_string()),
                routes_tasks: true,
                escalation_owner: true,
                notes: Some("Owns service follow-up".to_string()),
                created_at: "2026-06-04T08:00:00Z".to_string(),
                updated_at: "2026-06-04T09:00:00Z".to_string(),
            }],
            external_identifiers: vec![CustomerExternalIdentifierRecord {
                id: "identifier-1".to_string(),
                customer_id: "customer-1".to_string(),
                identifier_type: "accounting_system".to_string(),
                identifier_value: "ERP-100".to_string(),
                display_label: Some("Accounting".to_string()),
                restricted: true,
                notes: Some("Primary ERP account".to_string()),
                created_at: "2026-06-04T08:00:00Z".to_string(),
                updated_at: "2026-06-04T09:00:00Z".to_string(),
            }],
            privacy_classifications: vec![CustomerPrivacyClassificationRecord {
                field_name: "credit_limit".to_string(),
                classification: "financial".to_string(),
                applies_to: vec![
                    "list".to_string(),
                    "detail".to_string(),
                    "export".to_string(),
                    "audit".to_string(),
                ],
                redaction_permission: Some("customers.credit".to_string()),
                redacted_placeholder: "[redacted]".to_string(),
                audit_redacted: true,
                search_redacted: true,
                export_redacted: true,
            }],
            load_defaults: CustomerLoadDefaultsRecord {
                default_mode: Some("truckload".to_string()),
                default_equipment_type: Some("Reefer".to_string()),
                default_commodity: Some("Frozen food".to_string()),
                temperature_min_f: Some("-10".to_string()),
                temperature_max_f: Some("34".to_string()),
                reference_requirements: vec!["po".to_string(), "bol".to_string()],
                insurance_requirements: Some("$250k cargo".to_string()),
                special_instructions: Some("Food-grade trailer".to_string()),
                override_permission_required: true,
                ..CustomerLoadDefaultsRecord::default()
            },
            contracts: vec![CustomerContractRecord {
                contract_number: Some("C-100".to_string()),
                status: Some("active".to_string()),
                expiration_date: Some("2026-12-31".to_string()),
                owner: Some("Ops".to_string()),
                ..CustomerContractRecord::default()
            }],
            field_change_history: vec![CustomerFieldChangeHistoryRecord {
                id: "change-1".to_string(),
                customer_id: "customer-1".to_string(),
                field_name: "credit_limit".to_string(),
                previous_value: None,
                new_value: None,
                value_redacted: true,
                actor_email: Some("ops@saber.test".to_string()),
                changed_at: "2026-06-04T10:00:00Z".to_string(),
                route: "PATCH /api/customers/:id".to_string(),
                operation: "customer_update".to_string(),
                reason: Some("credit review".to_string()),
                correlation_id: Some("corr-1".to_string()),
                idempotency_key: Some("idem-1".to_string()),
                created_at: "2026-06-04T10:00:00Z".to_string(),
            }],
            activity: Vec::new(),
            audit_events: Vec::new(),
            ..CustomerDetailResponse::default()
        };

        let sections = customer_detail_section_rows(&detail);
        assert!(sections.iter().any(|section| section.id == "profile"));
        assert!(sections.iter().any(|section| section.id == "billing"));
        let change_history = customer_field_change_history_table_rows(&detail.field_change_history);
        assert_eq!(change_history.len(), 1);
        assert_eq!(change_history[0][0], "credit limit");
        assert_eq!(change_history[0][1], "Restricted");
        assert_eq!(change_history[0][2], "Restricted");
        assert!(change_history[0][3].contains("ops@saber.test"));
        assert!(change_history[0][4].contains("credit review"));
        let role_rows = customer_relationship_role_table_rows(&detail.relationship_roles);
        assert_eq!(role_rows.len(), 1);
        assert_eq!(role_rows[0][0], "Operations owner");
        assert_eq!(role_rows[0][1], "Ops Owner");
        assert!(role_rows[0][2].contains("routes tasks"));
        assert!(role_rows[0][2].contains("escalations"));
        let governance = sections
            .iter()
            .find(|section| section.id == "master-data-governance")
            .expect("master data governance section");
        assert!(governance
            .rows
            .iter()
            .any(|(label, value)| { label == "Source of truth" && value == "ERP master account" }));
        assert!(governance.rows.iter().any(|(label, value)| {
            label == "Data steward" && value == "customer-data@saber.test"
        }));
        assert!(governance
            .rows
            .iter()
            .any(|(label, value)| { label == "Accountable owner" && value == "Account owner" }));
        assert!(governance
            .rows
            .iter()
            .any(|(label, value)| { label == "Governed fields" && value.contains("legal_name") }));
        assert!(governance
            .rows
            .iter()
            .any(|(label, value)| { label == "Approval required" && value == "Yes" }));
        let scorecard = sections
            .iter()
            .find(|section| section.id == "scorecard")
            .expect("scorecard section");
        assert!(scorecard
            .rows
            .iter()
            .any(|(label, value)| label == "On-time pickup" && value == "80%"));
        assert!(scorecard
            .rows
            .iter()
            .any(|(label, value)| label == "Margin" && value == "25%"));
        assert_eq!(
            customer_scorecard_revenue_value(&detail.scorecard),
            "100000.00"
        );
        assert!(scorecard
            .rows
            .iter()
            .any(|(label, value)| label == "Shipment volume" && value == "20"));
        let dashboard = customer_performance_dashboard_metrics(&detail);
        assert_eq!(dashboard.len(), 10);
        for required in [
            ("volume", "20", "#scorecard"),
            ("revenue", "100000.00", "#scorecard"),
            ("margin", "25%", "#scorecard"),
            ("service-level", "90%", "#service-failures"),
            ("open-issues", "3", "#risk"),
            ("open-tasks", "0", "#tasks"),
            ("disputes", "1", "#invoice-disputes"),
            ("claims", "1", "#claims"),
            ("tender-performance", "70%", "#tenders"),
            ("document-compliance", "Compliant", "#documents"),
        ] {
            assert!(
                dashboard.iter().any(|metric| {
                    metric.key == required.0
                        && metric.value == required.1
                        && metric.source_href == required.2
                }),
                "missing performance dashboard metric {:?}",
                required
            );
        }
        let restricted_scorecard = CustomerScorecardRecord {
            financial_restricted: true,
            revenue_amount: Some("100000.00".to_string()),
            margin_pct: Some("25".to_string()),
            ..detail.scorecard.clone()
        };
        assert_eq!(
            customer_scorecard_revenue_value(&restricted_scorecard),
            "Restricted"
        );
        assert_eq!(
            customer_scorecard_margin_value(&restricted_scorecard),
            "Restricted"
        );
        assert_eq!(customer_claim_table_rows(&detail.claims)[0][0], "CLM-100");
        assert_eq!(
            customer_claim_table_rows(&detail.claims)[0][2],
            "Load, Document, Invoice, Task"
        );
        assert_eq!(customer_claim_table_rows(&detail.claims)[0][3], "1250.00");
        assert_eq!(
            customer_invoice_dispute_table_rows(&detail.invoice_disputes)[0][0],
            "DSP-100"
        );
        assert_eq!(
            customer_invoice_dispute_table_rows(&detail.invoice_disputes)[0][2],
            "POD, Invoice"
        );
        assert_eq!(
            customer_invoice_dispute_table_rows(&detail.invoice_disputes)[0][3],
            "450.00"
        );
        assert_eq!(
            customer_service_failure_table_rows(&detail.service_failures)[0][0],
            "SF-100"
        );
        assert_eq!(
            customer_service_failure_table_rows(&detail.service_failures)[0][2],
            "Load, Task, Scorecard"
        );
        assert!(
            customer_service_failure_table_rows(&detail.service_failures)[0][4]
                .contains("Internal note")
        );
        assert_eq!(
            customer_notification_audit_table_rows(&detail.notification_audit)[0][0],
            "email | tracking update | to ops@acme.test"
        );
        assert!(
            customer_notification_audit_table_rows(&detail.notification_audit)[0][1]
                .contains("delivered")
        );
        assert_eq!(
            customer_notification_audit_table_rows(&detail.notification_audit)[0][2],
            "Restricted"
        );
        assert_eq!(
            customer_notification_audit_table_rows(&detail.notification_audit)[0][3],
            "Load, Tender, Document, Invoice, Task, Automation"
        );
        assert!(
            customer_notification_audit_table_rows(&detail.notification_audit)[0][4]
                .contains("corr-1")
        );
        assert_eq!(
            customer_automation_rule_table_rows(&detail.automation_rules)[0][0],
            "late-pickup-task"
        );
        assert!(
            customer_automation_rule_table_rows(&detail.automation_rules)[0][2]
                .contains("dry run passed")
        );
        assert!(
            customer_automation_rule_table_rows(&detail.automation_rules)[0][4]
                .contains("docs pod")
        );
        assert_eq!(
            customer_approval_workflow_table_rows(&detail.approval_workflows)[0][0],
            "archive"
        );
        assert!(
            customer_approval_workflow_table_rows(&detail.approval_workflows)[0][1]
                .contains("approved")
        );
        assert!(
            customer_approval_workflow_table_rows(&detail.approval_workflows)[0][3]
                .contains("finance@saber.test")
        );
        assert_eq!(
            customer_external_identifier_table_rows(&detail.external_identifiers)[0][0],
            "accounting system"
        );
        assert_eq!(
            customer_external_identifier_table_rows(&detail.external_identifiers)[0][1],
            "ERP-100"
        );
        assert!(
            customer_external_identifier_table_rows(&detail.external_identifiers)[0][3]
                .contains("restricted")
        );
        assert_eq!(
            customer_privacy_classification_table_rows(&detail.privacy_classifications)[0][0],
            "credit limit"
        );
        assert_eq!(
            customer_privacy_classification_table_rows(&detail.privacy_classifications)[0][1],
            "financial"
        );
        assert!(
            customer_privacy_classification_table_rows(&detail.privacy_classifications)[0][3]
                .contains("audit")
        );
        let load_defaults = sections
            .iter()
            .find(|section| section.id == "load-defaults")
            .expect("load defaults section");
        assert!(load_defaults
            .rows
            .iter()
            .any(|(label, value)| label == "Equipment" && value == "Reefer"));
        assert!(load_defaults
            .rows
            .iter()
            .any(|(label, value)| label == "Temperature" && value == "-10 to 34 F"));
        assert_eq!(
            customer_contact_table_rows(&detail.contacts)[0][0],
            "Maria Ops"
        );
        assert_eq!(
            customer_location_table_rows(&detail.locations)[0][2],
            "Dallas"
        );
        assert_eq!(
            customer_portal_access_table_rows(&detail.portal_access)[0][0],
            "Portal Ops"
        );
        assert_eq!(
            customer_portal_access_table_rows(&detail.portal_access)[0][2],
            "loads, documents, tenders, tracking"
        );
        assert_eq!(
            customer_communication_preferences_table_rows(&detail.communication_preferences)[0][0],
            "Maria Ops"
        );
        assert_eq!(
            customer_communication_preferences_table_rows(&detail.communication_preferences)[0][2],
            "tracking_update, task_notification"
        );
        assert_eq!(
            customer_compliance_record_table_rows(&detail.compliance_records)[0][0],
            "Cargo insurance"
        );
        assert!(
            customer_compliance_record_table_rows(&detail.compliance_records)[0][3]
                .contains("insurance $250k cargo")
        );
        assert_eq!(
            customer_contract_table_rows(&detail.contracts)[0][0],
            "C-100"
        );
        assert!(customer_activity_table_rows(&detail.activity).is_empty());
        assert!(source.contains("href=format!(\"#{id}\")"));
    }

    #[test]
    fn customer_browser_support_contract_covers_scroll_forms_modals_filters_exports_mobile_and_unsupported_browsers(
    ) {
        let source = include_str!("customers.rs");
        let checks = customer_browser_support_checks();
        let workflows = checks
            .iter()
            .map(|check| check.workflow)
            .collect::<Vec<_>>();

        for required in [
            "table_scrolling",
            "inspector_scrolling",
            "forms",
            "modals",
            "filters",
            "exports",
            "mobile_usability",
            "overlap_prevention",
            "unsupported_browser_behavior",
        ] {
            assert!(
                workflows.contains(&required),
                "missing customer browser support workflow {required}"
            );
            assert!(
                source.contains(required),
                "missing customer browser support source token {required}"
            );
        }

        for required in [
            "CustomerBrowserSupportCheck",
            "customer_browser_support_checks",
            "CustomerBrowserSupportReleaseBlocker",
            "customer_browser_support_release_blockers",
            "Chrome stable",
            "Edge stable",
            "Firefox ESR",
            "Safari current",
            "iOS Safari current",
            "Android Chrome stable",
            "table-wrap",
            "inspector",
            "detail-sections",
            "filter-bar",
            "Export",
            "customer_mutation_headers",
            "customer_can_export",
            "unsupported_browser_behavior",
            "overlap_prevention",
        ] {
            assert!(
                source.contains(required),
                "missing customer browser support contract {required}"
            );
        }

        let blockers = customer_browser_support_release_blockers();
        for check in checks {
            assert_eq!(check.supported_browsers, CUSTOMER_SUPPORTED_BROWSERS);
            assert!(!check.desktop_expectation.trim().is_empty());
            assert!(!check.mobile_expectation.trim().is_empty());
            assert!(!check.unsupported_browser_behavior.trim().is_empty());
            assert!(!check.overlap_prevention.trim().is_empty());
            assert!(check.release_blocker);
            assert!(
                blockers.iter().any(|blocker| {
                    blocker.workflow == check.workflow
                        && !blocker.owner.trim().is_empty()
                        && !blocker.condition.trim().is_empty()
                        && !blocker.response.trim().is_empty()
                }),
                "missing release blocker for {}",
                check.workflow
            );
        }

        assert!(CUSTOMER_SUPPORTED_BROWSERS.contains(&"Chrome stable"));
        assert!(CUSTOMER_SUPPORTED_BROWSERS.contains(&"Edge stable"));
        assert!(CUSTOMER_SUPPORTED_BROWSERS.contains(&"Firefox ESR"));
        assert!(CUSTOMER_SUPPORTED_BROWSERS.contains(&"Safari current"));
    }

    #[test]
    fn customer_accessibility_contract_targets_wcag_aa_keyboard_focus_labels_and_screen_reader_errors(
    ) {
        let source = include_str!("customers.rs");
        let checks = customer_accessibility_checks();
        let check_keys = checks
            .iter()
            .map(|check| check.check_key)
            .collect::<Vec<_>>();

        for required in [
            "wcag_aa",
            "keyboard_table_navigation",
            "keyboard_filter_navigation",
            "keyboard_inspector_tabs",
            "keyboard_forms",
            "keyboard_modals",
            "visible_focus_states",
            "screen_reader_labels",
            "screen_reader_errors",
        ] {
            assert!(
                check_keys.contains(&required),
                "missing customer accessibility check {required}"
            );
            assert!(
                source.contains(required),
                "missing customer accessibility source token {required}"
            );
        }

        for required in [
            "CustomerAccessibilityCheck",
            "customer_accessibility_checks",
            "CustomerAccessibilityReleaseBlocker",
            "customer_accessibility_release_blockers",
            "WCAG 2.2 AA",
            "aria-label=\"Customers directory\"",
            "role=\"grid\"",
            "scope=\"col\"",
            "tabindex=\"0\"",
            "aria-selected",
            "aria-label=\"Customer filters\"",
            "aria-label=\"Customer sorting and pagination\"",
            "aria-label=\"Customer sections\"",
            "aria-label=\"Customer inspector sections\"",
            "customer_operator_error_message",
            "customer_validation_error_label",
            "customer_permission_title",
        ] {
            assert!(
                source.contains(required),
                "missing customer accessibility contract {required}"
            );
        }

        let blockers = customer_accessibility_release_blockers();
        for check in checks {
            assert_eq!(check.wcag_target, "WCAG 2.2 AA");
            assert!(!check.surface.trim().is_empty());
            assert!(!check.keyboard_expectation.trim().is_empty());
            assert!(!check.focus_expectation.trim().is_empty());
            assert!(!check.screen_reader_expectation.trim().is_empty());
            assert!(check.release_blocker);
            assert!(
                blockers.iter().any(|blocker| {
                    blocker.check_key == check.check_key
                        && !blocker.owner.trim().is_empty()
                        && !blocker.condition.trim().is_empty()
                        && !blocker.response.trim().is_empty()
                }),
                "missing accessibility release blocker for {}",
                check.check_key
            );
        }
    }

    #[test]
    fn customer_production_runbook_contract_covers_failures_diagnosis_fix_paths_and_smoke_checks() {
        let source = include_str!("customers.rs");
        let sections = customer_production_runbook_sections();
        let incident_keys = sections
            .iter()
            .map(|section| section.incident_key)
            .collect::<Vec<_>>();

        for required in [
            "customer_route_failures",
            "import_failures",
            "export_failures",
            "duplicate_merge_issues",
            "credit_hold_issues",
            "edi_api_profile_issues",
        ] {
            assert!(
                incident_keys.contains(&required),
                "missing customer production runbook incident {required}"
            );
            assert!(
                source.contains(required),
                "missing customer production runbook source token {required}"
            );
        }

        for required in [
            "CustomerProductionRunbookSection",
            "customer_production_runbook_sections",
            "diagnosis_steps",
            "rollback_or_forward_fix_steps",
            "smoke_checks",
            "GET /api/customers",
            "GET /api/customers/:id",
            "POST /api/customers/import/validate",
            "GET /api/customers/export",
            "POST /api/customers/merge",
            "GET /api/customers/:id/edi-api-profile",
            "PUT /api/customers/:id/edi-api-profile",
        ] {
            assert!(
                source.contains(required),
                "missing customer production runbook contract {required}"
            );
        }

        for section in sections {
            assert!(!section.title.trim().is_empty());
            assert!(!section.owner.trim().is_empty());
            assert!(!section.diagnosis_steps.is_empty());
            assert!(!section.rollback_or_forward_fix_steps.is_empty());
            assert!(!section.smoke_checks.is_empty());
            assert!(section
                .diagnosis_steps
                .iter()
                .all(|step| !step.trim().is_empty()));
            assert!(section
                .rollback_or_forward_fix_steps
                .iter()
                .all(|step| !step.trim().is_empty()));
            assert!(section
                .smoke_checks
                .iter()
                .all(|step| !step.trim().is_empty()));
        }
    }

    #[test]
    fn customer_post_deploy_smoke_contract_verifies_session_list_detail_contacts_locations_and_permissioned_fields(
    ) {
        let source = include_str!("customers.rs");
        let checks = customer_post_deploy_smoke_checks();
        let check_keys = checks
            .iter()
            .map(|check| check.check_key)
            .collect::<Vec<_>>();

        for required in [
            "authenticated_session",
            "customer_list",
            "customer_detail",
            "contacts_and_locations",
            "permission_gated_billing_and_credit_fields",
        ] {
            assert!(
                check_keys.contains(&required),
                "missing customer post-deploy smoke check {required}"
            );
            assert!(
                source.contains(required),
                "missing customer post-deploy smoke source token {required}"
            );
        }

        for required in [
            "CustomerPostDeploySmokeCheck",
            "customer_post_deploy_smoke_checks",
            "GET /api/auth/session",
            "GET /api/customers",
            "GET /api/customers/:id",
            "GET /api/customers/:id/contacts",
            "GET /api/customers/:id/locations",
            "contacts",
            "locations",
            "billing",
            "credit",
            "redacted",
            "release_blocker",
        ] {
            assert!(
                source.contains(required),
                "missing customer post-deploy smoke contract {required}"
            );
        }

        for check in checks {
            assert!(!check.route.trim().is_empty());
            assert!(!check.owner.trim().is_empty());
            assert!(!check.expectation.trim().is_empty());
            assert!(!check.evidence.trim().is_empty());
            assert!(check.release_blocker);
        }
    }

    #[test]
    fn customer_disaster_recovery_validation_contract_covers_restore_routes_tenant_isolation_redaction_gaps_and_signoff(
    ) {
        let source = include_str!("customers.rs");
        let checks = customer_disaster_recovery_validation_checks();
        let check_keys = checks
            .iter()
            .map(|check| check.check_key)
            .collect::<Vec<_>>();

        for required in [
            "customer_list_after_restore",
            "customer_detail_sections_after_restore",
            "customer_import_export_after_restore",
            "customer_audit_after_restore",
            "customer_recovery_signoff",
        ] {
            assert!(
                check_keys.contains(&required),
                "missing customer disaster recovery check {required}"
            );
            assert!(
                source.contains(required),
                "missing customer disaster recovery source token {required}"
            );
        }

        for required in [
            "CustomerDisasterRecoveryValidationCheck",
            "customer_disaster_recovery_validation_checks",
            "GET /api/customers",
            "GET /api/customers/:id",
            "GET /api/customers/:id/contacts",
            "GET /api/customers/:id/locations",
            "GET /api/customers/:id/billing-rules",
            "GET /api/customers/:id/documents/requirements",
            "GET /api/customers/:id/service-rules",
            "GET /api/customers/:id/tender-rules",
            "GET /api/customers/:id/contracts",
            "GET /api/customers/:id/notes",
            "GET /api/customers/:id/activity",
            "POST /api/customers/import/validate",
            "POST /api/customers/import",
            "GET /api/customers/export",
            "tenant isolation checklist",
            "redaction checklist",
            "recovery gaps",
            "backup id",
            "RTO/RPO",
            "signoff_role",
            "production_blocker",
        ] {
            assert!(
                source.contains(required),
                "missing customer disaster recovery contract {required}"
            );
        }

        for check in checks {
            assert!(!check.route_or_data_class.trim().is_empty());
            assert!(!check.owner.trim().is_empty());
            assert!(!check.validation_evidence.trim().is_empty());
            assert!(check.tenant_isolation_evidence.contains("company"));
            assert!(check
                .redaction_evidence
                .to_ascii_lowercase()
                .contains("redact"));
            assert!(check.gap_disposition.to_ascii_lowercase().contains("owner"));
            assert!(!check.signoff_role.trim().is_empty());
            assert!(check.production_blocker);
        }
    }

    #[test]
    fn customer_release_blocker_contract_covers_required_blockers_checklist_and_signoff() {
        let source = include_str!("customers.rs");
        let blockers = customer_release_blockers();
        let blocker_keys = blockers
            .iter()
            .map(|blocker| blocker.blocker_key)
            .collect::<Vec<_>>();

        for required in [
            "failed_tests",
            "missing_route_docs",
            "broken_auth",
            "tenant_isolation_failure",
            "unsafe_migrations",
            "demo_data",
            "missing_audit",
            "broken_permissions",
            "broken_export_redaction",
            "failed_smoke_checks",
        ] {
            assert!(
                blocker_keys.contains(&required),
                "missing customer release blocker {required}"
            );
            assert!(
                source.contains(required),
                "missing customer release blocker source token {required}"
            );
        }

        for required in [
            "CustomerReleaseBlocker",
            "customer_release_blockers",
            "apiroutes.md",
            "GET /api/auth/session",
            "scripts/customers-post-deploy-smoke.ps1",
            "CSRF",
            "idempotency",
            "tenant",
            "redaction",
            "audit",
            "signoff_role",
        ] {
            assert!(
                source.contains(required),
                "missing customer release blocker contract {required}"
            );
        }

        for blocker in blockers {
            assert!(!blocker.owner.trim().is_empty());
            assert!(!blocker.condition.trim().is_empty());
            assert!(!blocker.required_evidence.trim().is_empty());
            assert!(!blocker.signoff_role.trim().is_empty());
        }
    }

    #[test]
    fn customer_legacy_migration_plan_contract_maps_validates_reports_and_recovers() {
        let source = include_str!("customers.rs");
        let mappings = customer_legacy_migration_field_mappings();
        let validations = customer_legacy_migration_validation_rules();
        let rollback_steps = customer_legacy_migration_rollback_steps();

        for required in [
            "legacy_customer_id",
            "customer_name",
            "primary_contact_name/email/phone",
            "billing_terms/contact/address",
            "facility_name/address/timezone",
            "service_level/check_call/document_turnaround",
            "tender_method/response_sla/references",
            "required_documents",
        ] {
            assert!(
                mappings
                    .iter()
                    .any(|mapping| mapping.legacy_field == required),
                "missing legacy mapping {required}"
            );
            assert!(
                source.contains(required),
                "missing mapping token {required}"
            );
        }

        for required in [
            "duplicate_customers",
            "missing_contacts",
            "missing_locations",
            "invalid_billing_rules",
            "invalid_external_ids",
        ] {
            assert!(
                validations.iter().any(|rule| rule.rule_key == required),
                "missing validation rule {required}"
            );
            assert!(
                source.contains(required),
                "missing validation token {required}"
            );
        }

        for required in [
            "validation_only_first",
            "stop_writes",
            "rollback",
            "forward_fix",
        ] {
            assert!(
                rollback_steps.iter().any(|step| step.step_key == required),
                "missing rollback step {required}"
            );
            assert!(
                source.contains(required),
                "missing rollback token {required}"
            );
        }

        for required in [
            "CustomerLegacyMigrationFieldMapping",
            "CustomerLegacyMigrationValidationRule",
            "CustomerLegacyMigrationRollbackStep",
            "customer_legacy_migration_field_mappings",
            "customer_legacy_migration_validation_rules",
            "customer_legacy_migration_rollback_steps",
            "migration_run_id",
            "created_count=0",
            "duplicate_customer_candidates",
            "missing_contact_rows",
            "missing_location_rows",
            "invalid_billing_rule_rows",
            "invalid_external_id_rows",
        ] {
            assert!(
                source.contains(required),
                "missing customer legacy migration contract {required}"
            );
        }

        assert!(validations.iter().all(|rule| rule.production_blocker));
        assert!(mappings
            .iter()
            .all(|mapping| !mapping.target_table.trim().is_empty()));
        assert!(rollback_steps
            .iter()
            .all(|step| !step.evidence.trim().is_empty()));
    }

    #[test]
    fn customer_route_documentation_contract_covers_browser_and_api_routes() {
        let source = include_str!("customers.rs");
        let entries = customer_route_documentation_entries();
        let routes = entries.iter().map(|entry| entry.route).collect::<Vec<_>>();

        for required in [
            "/customers",
            "/customers?selected_id={customer_id}",
            "/customers?status=archived",
            "GET /api/customers",
            "GET /api/customers/:id",
            "POST /api/customers",
            "PATCH /api/customers/:id",
            "GET /api/customers/:id/contacts",
            "POST /api/customers/:id/contacts",
            "PATCH /api/customers/:id/contacts/:contact_id",
            "GET /api/customers/:id/locations",
            "POST /api/customers/:id/locations",
            "PATCH /api/customers/:id/locations/:location_id",
            "GET /api/customers/:id/billing-rules",
            "PUT /api/customers/:id/billing-rules",
            "GET /api/customers/:id/load-defaults",
            "PUT /api/customers/:id/load-defaults",
            "GET /api/customers/:id/sla-calendars",
            "PUT /api/customers/:id/sla-calendars",
            "GET /api/customers/:id/portal-access",
            "PUT /api/customers/:id/portal-access",
            "GET /api/customers/:id/communication-preferences",
            "PUT /api/customers/:id/communication-preferences",
            "GET /api/customers/:id/compliance-records",
            "PUT /api/customers/:id/compliance-records",
            "GET /api/customers/:id/scorecard",
            "PUT /api/customers/:id/scorecard",
            "GET /api/customers/:id/claims",
            "PUT /api/customers/:id/claims",
            "GET /api/customers/:id/invoice-disputes",
            "PUT /api/customers/:id/invoice-disputes",
            "GET /api/customers/:id/service-failures",
            "PUT /api/customers/:id/service-failures",
            "GET /api/customers/:id/automation-rules",
            "POST /api/customers/:id/automation-rules/dry-run",
            "PUT /api/customers/:id/automation-rules",
            "GET /api/customers/:id/approval-workflows",
            "POST /api/customers/:id/approval-workflows",
            "PATCH /api/customers/:id/approval-workflows/:approval_id",
            "GET /api/customers/:id/master-data-governance",
            "PUT /api/customers/:id/master-data-governance",
            "GET /api/customers/:id/relationship-roles",
            "PUT /api/customers/:id/relationship-roles",
            "GET /api/customers/:id/external-identifiers",
            "PUT /api/customers/:id/external-identifiers",
            "GET /api/customers/:id/privacy-classification",
            "GET /api/customers/:id/documents/requirements",
            "PUT /api/customers/:id/documents/requirements",
            "GET /api/customers/:id/service-rules",
            "PUT /api/customers/:id/service-rules",
            "GET /api/customers/:id/tender-rules",
            "PUT /api/customers/:id/tender-rules",
            "GET /api/customers/:id/edi-api-profile",
            "PUT /api/customers/:id/edi-api-profile",
            "GET /api/customers/:id/contracts",
            "GET /api/customers/:id/rate-agreements",
            "PUT /api/customers/:id/rate-agreements",
            "GET /api/customers/:id/activity",
            "PATCH /api/customers/:id/archive",
            "PATCH /api/customers/:id/restore",
            "GET /api/customers/duplicates",
            "POST /api/customers/duplicates/reviews",
            "GET /api/customers/merge/preview",
            "POST /api/customers/merge",
            "POST /api/customers/import/validate",
            "POST /api/customers/import",
            "GET /api/customers/export",
            "POST /api/customers/bulk-actions/preview",
            "POST /api/customers/bulk-actions/execute",
            "GET /api/customers/onboarding",
            "PATCH /api/customers/:id/onboarding",
            "GET /api/customers/:id/loads",
            "GET /api/customers/:id/tenders",
            "GET /api/customers/:id/documents",
            "GET /api/customers/:id/invoices",
            "GET /api/customers/:id/notifications",
            "GET /api/customers/:id/change-history",
            "GET /api/customers/:id/notes",
            "POST /api/customers/:id/notes",
            "PATCH /api/customers/:id/notes/:note_id",
            "GET /api/customers/:id/tasks",
            "POST /api/customers/:id/tasks",
        ] {
            assert!(
                routes.contains(&required),
                "missing customer route documentation entry {required}"
            );
            assert!(
                source.contains(required),
                "missing customer route documentation source token {required}"
            );
        }

        for required in [
            "CustomerRouteDocumentationEntry",
            "customer_route_documentation_entries",
            "request_fields",
            "response_fields",
            "permissions",
            "stable_errors",
            "audit_requirement",
            "dependencies",
            "apiroutes.md",
            "docs/customers-route-documentation.md",
        ] {
            assert!(
                source.contains(required),
                "missing customer route documentation contract {required}"
            );
        }

        for entry in entries {
            assert!(!entry.route.trim().is_empty());
            assert!(["browser", "api"].contains(&entry.route_kind));
            assert!(!entry.request_fields.trim().is_empty());
            assert!(!entry.response_fields.trim().is_empty());
            assert!(!entry.permissions.trim().is_empty());
            assert!(!entry.stable_errors.trim().is_empty());
            assert!(!entry.audit_requirement.trim().is_empty());
            assert!(!entry.dependencies.trim().is_empty());
        }
    }

    #[test]
    fn customer_bulk_action_controls_require_preview_execute_conflict_and_audit() {
        let source = include_str!("customers.rs");
        let controls = customer_bulk_action_controls();
        let action_types = controls
            .iter()
            .map(|control| control.action_type)
            .collect::<Vec<_>>();

        for required in [
            "owner_assignment",
            "status_update",
            "archive",
            "export",
            "service_rule_update",
            "document_requirement_update",
        ] {
            assert!(
                action_types.contains(&required),
                "missing bulk action {required}"
            );
            assert!(
                source.contains(required),
                "missing bulk action token {required}"
            );
        }

        for required in [
            "CustomerBulkActionControl",
            "customer_bulk_action_controls",
            "POST /api/customers/bulk-actions/preview",
            "POST /api/customers/bulk-actions/execute",
            "preview_required",
            "conflict_policy",
            "audit every affected customer id",
            "missing_customer_bulk_action_preview_token",
            "customer_bulk_action_preview_required",
            "customer_bulk_action_conflict",
        ] {
            assert!(
                source.contains(required),
                "missing customer bulk action frontend contract {required}"
            );
        }

        for control in controls {
            assert_eq!(
                control.preview_route,
                "POST /api/customers/bulk-actions/preview"
            );
            assert_eq!(
                control.execute_route,
                "POST /api/customers/bulk-actions/execute"
            );
            assert!(control.preview_required);
            assert!(!control.required_permission.trim().is_empty());
            assert!(!control.conflict_policy.trim().is_empty());
            assert!(!control.audit_requirement.trim().is_empty());
        }
    }

    #[test]
    fn customer_acceptance_criteria_contract_covers_required_done_areas() {
        let source = include_str!("customers.rs");
        let criteria = customer_acceptance_criteria();
        let areas = criteria
            .iter()
            .map(|criterion| criterion.area)
            .collect::<Vec<_>>();

        for required in [
            "directory",
            "profile",
            "contacts",
            "locations",
            "billing",
            "documents",
            "service rules",
            "tender rules",
            "contracts",
            "audit",
            "permissions",
            "import",
            "export",
            "monitoring",
        ] {
            assert!(
                areas.contains(&required),
                "missing customer acceptance criterion {required}"
            );
            assert!(
                source.contains(required),
                "missing customer acceptance criteria source token {required}"
            );
        }

        for required in [
            "CustomerAcceptanceCriterion",
            "customer_acceptance_criteria",
            "done_criteria",
            "measurable_evidence",
            "linked_tests",
            "production_review",
            "GET /api/customers",
            "GET /api/customers/:id",
            "POST /api/customers/import/validate",
            "GET /api/customers/export",
            "search_audit_log",
            "redacted_fields",
            "production release",
        ] {
            assert!(
                source.contains(required),
                "missing customer acceptance criteria contract {required}"
            );
        }

        for criterion in criteria {
            assert!(!criterion.area.trim().is_empty());
            assert!(!criterion.done_criteria.trim().is_empty());
            assert!(!criterion.measurable_evidence.trim().is_empty());
            assert!(!criterion.linked_tests.trim().is_empty());
            assert!(!criterion.production_review.trim().is_empty());
            assert!(
                criterion
                    .production_review
                    .contains("before production release"),
                "acceptance criterion {} must require review before production release",
                criterion.area
            );
        }
    }

    #[test]
    fn customer_frontend_api_types_deserialize_backend_envelopes_with_default_arrays() {
        let list: CustomerListResponse = serde_json::from_value(serde_json::json!({
            "customers": [{
                "id": "customer-1",
                "name": "Acme Foods",
                "status": "active"
            }],
            "next_cursor": "customer-2",
            "limit": 25,
            "sort": "name_asc",
            "contract_version": "customers.v1",
            "contract": {
                "name": "customers.v1",
                "supported_fields": ["customers", "customer", "contract_version", "contract"],
                "deprecated_fields": ["risk_flags"],
                "backward_compatibility": ["older supported clients may omit contract_version", "preserve backward compatibility"]
            }
        }))
        .unwrap();
        assert_eq!(list.customers.len(), 1);
        assert_eq!(list.customers[0].setup_blockers.len(), 0);
        assert_eq!(list.next_cursor.as_deref(), Some("customer-2"));
        assert_eq!(list.limit, Some(25));
        assert_eq!(list.sort.as_deref(), Some("name_asc"));
        assert_eq!(list.contract_version.as_deref(), Some("customers.v1"));
        assert!(list
            .contract
            .as_ref()
            .unwrap()
            .deprecated_fields
            .contains(&"risk_flags".to_string()));

        let detail: CustomerDetailResponse = serde_json::from_value(serde_json::json!({
            "customer": {
                "id": "customer-1",
                "name": "Acme Foods",
                "status": "active",
                "external_ref": null,
                "email": null,
                "phone": null,
                "created_at": "2026-05-23T01:00:00Z",
                "updated_at": "2026-05-23T01:00:00Z"
            },
            "billing_rules": {
                "customer_id": "customer-1",
                "payment_terms": null
            },
            "document_requirements": {
                "customer_id": "customer-1"
            },
            "service_rules": {
                "customer_id": "customer-1"
            },
            "tender_rules": {
                "customer_id": "customer-1"
            },
            "task_summary": {
                "open": 2
            },
            "risk_summary": {
                "risk_flags": null,
                "flags": ["Missing setup"]
            },
            "data_quality_issues": [{
                "code": "missing_billing_contact",
                "label": "Missing billing contact",
                "severity": "high",
                "owner": "ops@saber.test",
                "section": "Billing",
                "correction_link": "/customers/customer-1#billing",
                "blocks_production": true
            }]
        }))
        .unwrap();

        assert_eq!(detail.customer.name, "Acme Foods");
        assert!(detail.customer.external_ref.is_none());
        assert!(detail.contacts.is_empty());
        assert!(detail.locations.is_empty());
        assert!(detail.contracts.is_empty());
        assert!(detail.tasks.is_empty());
        assert!(detail
            .document_requirements
            .required_document_types
            .is_empty());
        assert!(detail
            .document_requirements
            .custom_document_requirements
            .is_empty());
        assert!(detail.tender_rules.required_reference_types.is_empty());
        assert_eq!(detail.task_summary.open, 2);
        assert_eq!(detail.risk_summary.flags, vec!["Missing setup".to_string()]);
        assert!(detail.risk_summary.risk_flags.is_none());
        assert_eq!(detail.data_quality_issues.len(), 1);
        assert_eq!(
            detail.data_quality_issues[0].code,
            "missing_billing_contact"
        );
        assert_eq!(
            customer_detail_contract_version(detail.contract_version.as_deref()),
            "customers.v1"
        );
    }

    #[test]
    fn customer_frontend_api_type_contract_covers_required_sections_and_errors() {
        let source = include_str!("customers.rs");

        for required in [
            "struct CustomerListResponse",
            "struct CustomerDetailResponse",
            "CUSTOMER_API_CONTRACT_VERSION",
            "customers.v1",
            "CustomerApiContractMetadata",
            "contract_version",
            "contract",
            "customer_detail_contract_version",
            "older supported clients may omit contract_version",
            "preserve backward compatibility",
            "struct CustomerContactRecord",
            "struct CustomerLocationRecord",
            "struct CustomerHierarchyResponse",
            "struct CustomerHierarchyRecord",
            "struct CustomerBillingRulesRecord",
            "struct CustomerDocumentRequirementsRecord",
            "struct CustomerServiceRulesRecord",
            "struct CustomerTenderRulesRecord",
            "struct CustomerContractRecord",
            "struct CustomerActivityRecord",
            "struct CustomerApiError",
            "struct CustomerDataQualityIssue",
            "contacts: Vec<CustomerContactRecord>",
            "locations: Vec<CustomerLocationRecord>",
            "hierarchy: CustomerHierarchyResponse",
            "required_document_types: Vec<String>",
            "contracts: Vec<CustomerContractRecord>",
            "data_quality_issues: Vec<CustomerDataQualityIssue>",
            "next_cursor: Option<String>",
            "response.json::<CustomerDetailResponse>()",
        ] {
            assert!(
                source.contains(required),
                "missing frontend customer API type contract {required}"
            );
        }
    }

    #[test]
    fn customer_hierarchy_inspector_rows_and_validation_prevent_circular_relationships() {
        let source = include_str!("customers.rs");
        let hierarchy = CustomerHierarchyResponse {
            parent_accounts: vec![CustomerHierarchyRecord {
                id: "rel-parent".to_string(),
                customer_id: "child".to_string(),
                related_customer_id: "parent".to_string(),
                related_customer_name: "Parent Foods".to_string(),
                relationship_type: "parent_account".to_string(),
                relationship_label: Some("Enterprise parent".to_string()),
                active: true,
                created_at: "2026-06-04T01:00:00Z".to_string(),
                updated_at: "2026-06-04T01:00:00Z".to_string(),
            }],
            child_accounts: vec![CustomerHierarchyRecord {
                id: "rel-child".to_string(),
                customer_id: "parent".to_string(),
                related_customer_id: "child".to_string(),
                related_customer_name: "Child Foods".to_string(),
                relationship_type: "child_account".to_string(),
                relationship_label: None,
                active: true,
                created_at: "2026-06-04T01:00:00Z".to_string(),
                updated_at: "2026-06-04T01:00:00Z".to_string(),
            }],
            divisions: vec![CustomerHierarchyRecord {
                id: "rel-division".to_string(),
                customer_id: "parent".to_string(),
                related_customer_id: "division".to_string(),
                related_customer_name: "North Division".to_string(),
                relationship_type: "division".to_string(),
                relationship_label: Some("North".to_string()),
                active: true,
                created_at: "2026-06-04T01:00:00Z".to_string(),
                updated_at: "2026-06-04T01:00:00Z".to_string(),
            }],
            bill_to_customers: vec![CustomerHierarchyRecord {
                id: "rel-bill-to".to_string(),
                customer_id: "child".to_string(),
                related_customer_id: "bill-to".to_string(),
                related_customer_name: "Bill To Foods".to_string(),
                relationship_type: "bill_to".to_string(),
                relationship_label: None,
                active: true,
                created_at: "2026-06-04T01:00:00Z".to_string(),
                updated_at: "2026-06-04T01:00:00Z".to_string(),
            }],
            shipper_relationships: vec![CustomerHierarchyRecord {
                id: "rel-shipper".to_string(),
                customer_id: "child".to_string(),
                related_customer_id: "shipper".to_string(),
                related_customer_name: "Shipper Foods".to_string(),
                relationship_type: "shipper".to_string(),
                relationship_label: None,
                active: true,
                created_at: "2026-06-04T01:00:00Z".to_string(),
                updated_at: "2026-06-04T01:00:00Z".to_string(),
            }],
        };

        let rows = customer_hierarchy_table_rows(&hierarchy);
        assert_eq!(rows.len(), 5);
        assert!(rows.iter().any(|row| row[0] == "Parent account"));
        assert!(rows.iter().any(|row| row[0] == "Child account"));
        assert!(rows.iter().any(|row| row[0] == "Division"));
        assert!(rows.iter().any(|row| row[0] == "Bill-to customer"));
        assert!(rows.iter().any(|row| row[0] == "Shipper relationship"));

        let existing_edges = vec![
            CustomerHierarchyValidationEdge {
                customer_id: "division".to_string(),
                related_customer_id: "child".to_string(),
                relationship_type: "parent_account".to_string(),
            },
            CustomerHierarchyValidationEdge {
                customer_id: "child".to_string(),
                related_customer_id: "parent".to_string(),
                relationship_type: "parent_account".to_string(),
            },
        ];
        let circular_candidate = CustomerHierarchyValidationEdge {
            customer_id: "parent".to_string(),
            related_customer_id: "division".to_string(),
            relationship_type: "parent_account".to_string(),
        };
        let bill_to_candidate = CustomerHierarchyValidationEdge {
            customer_id: "parent".to_string(),
            related_customer_id: "division".to_string(),
            relationship_type: "bill_to".to_string(),
        };

        assert!(customer_hierarchy_would_create_cycle(
            &existing_edges,
            &circular_candidate
        ));
        assert!(!customer_hierarchy_would_create_cycle(
            &existing_edges,
            &bill_to_candidate
        ));

        for required in [
            "CustomerHierarchyResponse",
            "CustomerHierarchyRecord",
            "CustomerHierarchyValidationEdge",
            "customer_hierarchy_table_rows",
            "customer_hierarchy_would_create_cycle",
            "parent_account",
            "child_account",
            "division",
            "bill_to",
            "shipper",
            "Hierarchy",
        ] {
            assert!(
                source.contains(required),
                "missing customer hierarchy frontend contract {required}"
            );
        }
    }

    #[test]
    fn customer_directory_cells_map_shell_columns() {
        let customer = CustomerRow {
            id: "customer-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "active".to_string(),
            external_ref: Some("ACME".to_string()),
            email: Some("ops@acme.test".to_string()),
            phone: None,
            ..CustomerRow::default()
        };

        let cells = customer_directory_cells(&customer);

        assert_eq!(cells.len(), COLUMNS.len());
        assert_eq!(cells[0], "Acme Foods");
        assert_eq!(cells[1], "active");
        assert_eq!(cells[2], "ops@acme.test");
        assert_eq!(cells[3], "-");
    }

    #[test]
    fn customer_directory_columns_cover_required_operational_fields() {
        assert_eq!(
            COLUMNS,
            &[
                "Customer",
                "Status",
                "Primary contact",
                "Billing contact",
                "Open loads",
                "Open tasks",
                "Active tenders",
                "AR balance",
                "Credit status",
                "Service level",
                "Last shipment",
                "Account owner",
                "Missing documents",
                "EDI/API",
                "Risk flags",
            ]
        );
    }

    #[test]
    fn customer_onboarding_tab_drives_onboarding_view_and_blocker_links() {
        let source = include_str!("customers.rs");
        let filters = customer_filters_from_query("status=onboarding&missing_setup=yes");

        assert!(TABS.contains(&"Onboarding"));
        assert!(customer_tab_active("Onboarding", &filters));
        assert!(!customer_tab_active("Customers", &filters));
        assert_eq!(
            customer_tab_url("Onboarding"),
            "/customers?status=onboarding&missing_setup=yes"
        );
        assert_eq!(customer_queue_title(&filters), "Customer Onboarding");

        for required in [
            "CustomerSetupBlocker",
            "setup_blockers",
            "customer_setup_blocker_summary",
            "customer_setup_blocker_links",
            "Fix Service",
            "Fix Tender",
            "Customer Onboarding",
            "status=onboarding&missing_setup=yes",
        ] {
            assert!(
                source.contains(required),
                "missing customer onboarding frontend contract {required}"
            );
        }
    }

    #[test]
    fn customer_archive_view_exposes_archived_only_restore_workflow_contract() {
        let source = include_str!("customers.rs");
        let archived_filters = customer_filters_from_query("status=archived");
        let default_filters = customer_filters_from_query("");
        let archived = CustomerRow {
            id: "customer-archive-1".to_string(),
            name: "Acme Archive".to_string(),
            status: "archived".to_string(),
            load_creation_blocked: true,
            ..CustomerRow::default()
        };
        let active = CustomerRow {
            id: "customer-active-1".to_string(),
            name: "Acme Active".to_string(),
            status: "active".to_string(),
            load_creation_blocked: false,
            ..CustomerRow::default()
        };
        let archived_detail = CustomerDetail {
            id: archived.id.clone(),
            name: archived.name.clone(),
            status: archived.status.clone(),
            load_creation_blocked: true,
            created_at: "2026-06-04T01:00:00Z".to_string(),
            updated_at: "2026-06-04T01:00:00Z".to_string(),
            ..CustomerDetail::default()
        };

        assert!(STATUS_FILTERS.contains(&("archived", "Archived")));
        assert!(TABS.contains(&"Archive"));
        assert!(customer_tab_active("Archive", &archived_filters));
        assert_eq!(customer_tab_url("Archive"), "/customers?status=archived");
        assert_eq!(customer_queue_title(&archived_filters), "Customer Archive");
        assert_eq!(
            customer_api_route_from_filters(&archived_filters),
            "/api/customers?status=archived&limit=25"
        );
        assert!(!customer_matches_filters(&archived, &default_filters));
        assert!(customer_matches_filters(&archived, &archived_filters));
        assert!(customer_matches_filters(&active, &default_filters));
        assert_eq!(normalize_customer_status_filter("archive"), "archived");
        assert_eq!(
            customer_new_load_state(archived.load_creation_blocked),
            "Blocked"
        );
        assert!(customer_can_restore(
            &archived_detail,
            &[CUSTOMER_ADMIN_PERMISSION.to_string()]
        ));
        assert!(!customer_can_restore(&archived_detail, &[]));
        assert_eq!(
            customer_restore_title(&archived_detail, &[]),
            "Customer admin permission required"
        );
        assert!(customer_profile_links(&archived).contains(&(
            "Loads".to_string(),
            "/loads?customer=Acme%20Archive".to_string()
        )));

        for required in [
            "CustomerArchiveResponse",
            "CustomerArchiveRequest",
            "fn customer_is_archived_status",
            "fn customer_can_restore",
            "restore_customer_from_detail",
            "PATCH /api/customers/:id/restore",
            "/api/customers/{}/restore",
            "Restore from customer archive view",
            "customer_mutation_headers",
            "CUSTOMER_ADMIN_PERMISSION",
        ] {
            assert!(
                source.contains(required),
                "missing customer archive frontend contract {required}"
            );
        }
    }

    #[test]
    fn customer_directory_cells_map_required_operational_fields() {
        let customer = CustomerRow {
            id: "customer-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "credit_hold".to_string(),
            external_ref: None,
            email: None,
            phone: None,
            primary_contact: Some("Maria Ops".to_string()),
            billing_contact: Some("Nina AR".to_string()),
            open_loads: Some(7),
            open_task_count: Some(3),
            active_tenders: Some(2),
            ar_balance: Some("$12,400.50".to_string()),
            credit_status: Some("Hold".to_string()),
            service_level: Some("Gold".to_string()),
            last_shipment: Some("2026-05-29".to_string()),
            account_owner: Some("ops@saber.test".to_string()),
            missing_documents: Some("POD, W-9".to_string()),
            edi_api_status: Some("EDI enabled".to_string()),
            risk_flags: Some("Credit hold".to_string()),
            ..CustomerRow::default()
        };

        let cells = customer_directory_cells(&customer);

        assert_eq!(cells.len(), COLUMNS.len());
        assert_eq!(cells[2], "Maria Ops");
        assert_eq!(cells[3], "Nina AR");
        assert_eq!(cells[4], "7");
        assert_eq!(cells[5], "3");
        assert_eq!(cells[6], "2");
        assert_eq!(cells[7], "$12,400.50");
        assert_eq!(cells[8], "Hold");
        assert_eq!(cells[9], "Gold");
        assert_eq!(cells[10], "2026-05-29");
        assert_eq!(cells[11], "ops@saber.test");
        assert_eq!(cells[12], "POD, W-9");
        assert_eq!(cells[13], "EDI enabled");
        assert_eq!(cells[14], "Credit hold");
    }

    #[test]
    fn customer_selected_url_preserves_selected_state() {
        assert_eq!(
            customer_selected_url("customer 1"),
            "/customers?selected_id=customer%201"
        );
    }

    #[test]
    fn customer_filters_round_trip_required_route_state() {
        let filters = customer_filters_from_query(
            "status=credit_hold&missing_setup=yes&open_loads=yes&tenders=yes&edi_enabled=yes&documents_missing=yes&owner=Ops&region=Midwest&customer_type=enterprise&selected_id=c1",
        );

        assert_eq!(filters.status, "credit_hold");
        assert!(filters.missing_setup);
        assert!(filters.open_loads);
        assert!(filters.tenders);
        assert!(filters.edi_enabled);
        assert!(filters.documents_missing);
        assert_eq!(filters.owner, "Ops");
        assert_eq!(filters.region, "Midwest");
        assert_eq!(filters.customer_type, "enterprise");
        assert_eq!(filters.selected_id, "c1");
    }

    #[test]
    fn customer_filter_url_updates_one_filter_without_resetting_others() {
        assert_eq!(
            customer_filter_url_with(
                "status=active&owner=Ops&region=West&selected_id=c1",
                "owner",
                "Risk"
            ),
            "/customers?status=active&region=West&selected_id=c1&owner=Risk"
        );
        assert_eq!(
            customer_filter_url_with(
                "status=active&owner=Ops&region=West&selected_id=c1",
                "status",
                ""
            ),
            "/customers?owner=Ops&region=West&selected_id=c1"
        );
    }

    #[test]
    fn customer_filters_match_required_fields() {
        let customer = CustomerRow {
            id: "customer-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "credit_hold".to_string(),
            open_loads: Some(4),
            active_tenders: Some(1),
            edi_api_status: Some("EDI enabled".to_string()),
            missing_documents: Some("POD".to_string()),
            account_owner: Some("Ops Team".to_string()),
            region: Some("West".to_string()),
            customer_type: Some("Enterprise".to_string()),
            missing_setup: Some(true),
            ..CustomerRow::default()
        };

        assert!(customer_matches_filters(
            &customer,
            &customer_filters_from_query(
                "status=credit_hold&missing_setup=yes&open_loads=yes&tenders=yes&edi_enabled=yes&documents_missing=yes&owner=ops&region=west&customer_type=enterprise"
            )
        ));
        assert!(!customer_matches_filters(
            &customer,
            &customer_filters_from_query("owner=billing")
        ));
    }

    #[test]
    fn customer_sort_rows_supports_stable_required_keys() {
        let mut rows = vec![
            CustomerRow {
                id: "2".to_string(),
                name: "Beta Foods".to_string(),
                status: "active".to_string(),
                account_owner: Some("z@saber.test".to_string()),
                open_loads: Some(1),
                ar_balance: Some("$300.00".to_string()),
                credit_status: Some("Clear".to_string()),
                last_shipment: Some("2026-05-25".to_string()),
                updated_at: Some("2026-05-25T10:00:00Z".to_string()),
                ..CustomerRow::default()
            },
            CustomerRow {
                id: "1".to_string(),
                name: "Acme Foods".to_string(),
                status: "credit_hold".to_string(),
                account_owner: Some("a@saber.test".to_string()),
                open_loads: Some(9),
                ar_balance: Some("$12,400.50".to_string()),
                credit_status: Some("Hold".to_string()),
                last_shipment: Some("2026-05-27".to_string()),
                updated_at: Some("2026-05-27T10:00:00Z".to_string()),
                ..CustomerRow::default()
            },
        ];

        customer_sort_rows(&mut rows, "open_loads_desc");
        assert_eq!(rows[0].id, "1");
        customer_sort_rows(&mut rows, "ar_balance_desc");
        assert_eq!(rows[0].id, "1");
        customer_sort_rows(&mut rows, "owner_desc");
        assert_eq!(rows[0].id, "2");
        customer_sort_rows(&mut rows, "last_shipment_desc");
        assert_eq!(rows[0].id, "1");
        customer_sort_rows(&mut rows, "updated_desc");
        assert_eq!(rows[0].id, "1");
        customer_sort_rows(&mut rows, "credit_status_asc");
        assert_eq!(rows[0].id, "2");
        customer_sort_rows(&mut rows, "status_desc");
        assert_eq!(rows[0].id, "1");
        customer_sort_rows(&mut rows, "name_asc");
        assert_eq!(rows[0].id, "1");
    }

    #[test]
    fn customer_pagination_bounds_cursor_and_preserves_selection() {
        let filters =
            customer_filters_from_query("sort=updated_desc&limit=50&cursor=75&selected_id=c1");

        assert_eq!(filters.sort, "updated_desc");
        assert_eq!(filters.limit, 50);
        assert_eq!(filters.cursor, 75);
        assert_eq!(filters.selected_id, "c1");
        assert_eq!(customer_previous_cursor(&filters), 25);
        assert_eq!(customer_next_cursor(&filters), 125);
        assert_eq!(
            customer_pagination_url(
                "status=active&selected_id=c1&cursor=75&sort=updated_desc&limit=50",
                125
            ),
            "/customers?status=active&selected_id=c1&sort=updated_desc&limit=50&cursor=125"
        );
    }

    #[test]
    fn customer_visible_rows_sort_then_page_with_bounded_limit() {
        let rows = vec![
            CustomerRow {
                id: "1".to_string(),
                name: "Acme Foods".to_string(),
                open_loads: Some(9),
                ..CustomerRow::default()
            },
            CustomerRow {
                id: "2".to_string(),
                name: "Beta Foods".to_string(),
                open_loads: Some(1),
                ..CustomerRow::default()
            },
            CustomerRow {
                id: "3".to_string(),
                name: "Core Foods".to_string(),
                open_loads: Some(4),
                ..CustomerRow::default()
            },
        ];
        let filters = customer_filters_from_query("sort=open_loads_desc&limit=25&cursor=1");

        let visible = customer_visible_rows(&rows, &filters);

        assert_eq!(
            visible
                .iter()
                .map(|row| row.id.as_str())
                .collect::<Vec<_>>(),
            vec!["3", "2"]
        );
        assert_eq!(customer_page_limit("999"), 25);
        assert_eq!(customer_page_limit("100"), 100);
        assert_eq!(customer_cursor("50000"), 10_000);
    }

    #[test]
    fn customer_profile_rows_gate_sensitive_fields_and_include_profile() {
        let customer = CustomerRow {
            id: "customer-1".to_string(),
            name: "Acme Foods".to_string(),
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: Some("Acme Cold".to_string()),
            status: "active".to_string(),
            status_reason: Some("Good standing".to_string()),
            load_creation_blocked: false,
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: Some("Enterprise".to_string()),
            primary_contact: Some("Maria Ops".to_string()),
            billing_contact: Some("Nina AR".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: Some("Reefer, 53 ft".to_string()),
            payment_terms: Some("Net 30".to_string()),
            credit_status: Some("Clear".to_string()),
            credit_limit: Some("$100,000".to_string()),
            ar_balance: Some("$12,400.50".to_string()),
            setup_completeness: Some("92%".to_string()),
            risk_flags: Some("Credit hold, Missing documents".to_string()),
            setup_blockers: vec![
                CustomerSetupBlocker {
                    key: "billing".to_string(),
                    label: "Complete billing setup".to_string(),
                    section: "Billing".to_string(),
                    link: "/customers/customer-1#billing".to_string(),
                    blocks_production: true,
                },
                CustomerSetupBlocker {
                    key: "documents".to_string(),
                    label: "Upload required customer documents".to_string(),
                    section: "Documents".to_string(),
                    link: "/customers/customer-1#documents".to_string(),
                    blocks_production: true,
                },
            ],
            ..CustomerRow::default()
        };

        let restricted = customer_profile_rows(&customer, &[]);
        assert!(restricted.contains(&("Legal name".to_string(), "Acme Foods LLC".to_string())));
        assert!(restricted.contains(&("DBA".to_string(), "Acme Cold".to_string())));
        assert!(restricted.contains(&("Status reason".to_string(), "Good standing".to_string())));
        assert!(restricted.contains(&("New Load".to_string(), "Allowed".to_string())));
        assert!(restricted.contains(&("Billing address".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Payment terms".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Credit status".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Credit limit".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("AR balance".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Setup".to_string(), "Incomplete".to_string())));
        assert!(restricted.contains(&(
            "Setup blockers".to_string(),
            "Complete billing setup, Upload required customer documents".to_string()
        )));
        assert!(restricted.contains(&(
            "Risk flags".to_string(),
            "Credit hold, Missing documents".to_string()
        )));

        let permitted = customer_profile_rows(
            &customer,
            &[
                "customers.billing".to_string(),
                "customers.credit".to_string(),
            ],
        );
        assert!(permitted.contains(&("Billing address".to_string(), "100 Billing Way".to_string())));
        assert!(permitted.contains(&("Payment terms".to_string(), "Net 30".to_string())));
        assert!(permitted.contains(&("Credit status".to_string(), "Clear".to_string())));
        assert!(permitted.contains(&("Credit limit".to_string(), "$100,000".to_string())));
        assert!(permitted.contains(&("AR balance".to_string(), "$12,400.50".to_string())));
    }

    #[test]
    fn customer_setup_blockers_render_summary_and_correction_links() {
        let customer = CustomerRow {
            id: "customer-1".to_string(),
            name: "Acme Foods".to_string(),
            setup_completeness: Some("100%".to_string()),
            setup_blockers: vec![
                CustomerSetupBlocker {
                    key: "service".to_string(),
                    label: "Configure service rules".to_string(),
                    section: "Service".to_string(),
                    link: "/customers/customer-1#service".to_string(),
                    blocks_production: true,
                },
                CustomerSetupBlocker {
                    key: "tender".to_string(),
                    label: "Configure tender rules".to_string(),
                    section: "Tender".to_string(),
                    link: "/customers/customer-1#tender".to_string(),
                    blocks_production: true,
                },
            ],
            ..CustomerRow::default()
        };

        assert_eq!(customer_setup_completeness(&customer), "Incomplete");
        assert_eq!(
            customer_setup_blocker_summary(&customer),
            "Configure service rules, Configure tender rules"
        );
        assert_eq!(
            customer_setup_blocker_links(&customer),
            vec![
                (
                    "Fix Service".to_string(),
                    "/customers/customer-1#service".to_string()
                ),
                (
                    "Fix Tender".to_string(),
                    "/customers/customer-1#tender".to_string()
                )
            ]
        );
        assert!(customer_profile_links(&customer).contains(&(
            "Fix Tender".to_string(),
            "/customers/customer-1#tender".to_string()
        )));
    }

    #[test]
    fn customer_data_quality_frontend_contract_lists_issues_and_links_corrections() {
        let source = include_str!("customers.rs");
        let issues = vec![
            CustomerDataQualityIssue {
                code: "missing_billing_contact".to_string(),
                label: "Missing billing contact".to_string(),
                severity: "high".to_string(),
                owner: "ops@saber.test".to_string(),
                section: "Billing".to_string(),
                correction_link: "/customers/customer-1#billing".to_string(),
                blocks_production: true,
            },
            CustomerDataQualityIssue {
                code: "duplicate_name".to_string(),
                label: "Duplicate customer name".to_string(),
                severity: "medium".to_string(),
                owner: "ops@saber.test".to_string(),
                section: "Profile".to_string(),
                correction_link: "/customers/duplicates?primary_id=customer-1".to_string(),
                blocks_production: false,
            },
        ];
        let customer = CustomerRow {
            id: "customer-1".to_string(),
            name: "Acme Foods".to_string(),
            data_quality_issues: issues.clone(),
            ..CustomerRow::default()
        };

        assert!(source.contains("Data Quality"));
        assert!(source.contains("customer_data_quality_table_rows"));
        assert!(source.contains("data_quality_issues"));
        assert_eq!(
            customer_data_quality_summary(&issues),
            "1 blocking / 2 total"
        );
        assert_eq!(
            customer_data_quality_table_rows(&issues)[0][0],
            "Missing billing contact"
        );
        assert!(customer_profile_rows(&customer, &[]).contains(&(
            "Data quality".to_string(),
            "1 blocking / 2 total".to_string()
        )));
        assert!(customer_profile_links(&customer).contains(&(
            "Fix Billing".to_string(),
            "/customers/customer-1#billing".to_string()
        )));
        assert!(customer_data_quality_links(&issues).contains(&(
            "Fix Profile".to_string(),
            "/customers/duplicates?primary_id=customer-1".to_string()
        )));
    }

    #[test]
    fn customer_status_controls_surface_credit_hold_and_blocked_new_load_state() {
        let source = include_str!("customers.rs");
        let blocked = CustomerDetail {
            id: "customer-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "blocked".to_string(),
            external_ref: None,
            email: None,
            phone: None,
            status_reason: Some("Do not ship".to_string()),
            load_creation_blocked: true,
            sandbox_record: false,
            sandbox_reason: None,
            created_at: "2026-05-23T01:00:00Z".to_string(),
            updated_at: "2026-05-23T01:00:00Z".to_string(),
        };
        let credit_hold = CustomerDetail {
            status: "credit_hold".to_string(),
            status_reason: Some("Past due balance".to_string()),
            load_creation_blocked: false,
            ..blocked.clone()
        };

        assert_eq!(customer_new_load_label(blocked.clone()), "New Load blocked");
        assert_eq!(customer_new_load_title(blocked), "Blocked: Do not ship");
        assert_eq!(
            customer_new_load_label(credit_hold.clone()),
            "New Load - credit hold"
        );
        assert_eq!(
            customer_new_load_title(credit_hold),
            "Credit hold: Past due balance"
        );
        assert!(source.contains(
            "disabled=move || detail.get().is_some_and(|record| record.load_creation_blocked)"
        ));
        assert!(source.contains("Status reason"));
        assert!(source.contains("customer_new_load_state"));
    }

    #[test]
    fn customer_profile_links_cover_related_workflows() {
        let customer = CustomerRow {
            id: "customer-123".to_string(),
            name: "Acme Foods".to_string(),
            ..CustomerRow::default()
        };

        let links = customer_profile_links(&customer);

        assert!(links.contains(&(
            "Loads".to_string(),
            "/loads?customer=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Tenders".to_string(),
            "/edi?customer=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Documents".to_string(),
            "/documents?customer=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Invoices".to_string(),
            "/accounting?customer=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Tasks".to_string(),
            "/tasks?related_type=customer&related=customer-123".to_string()
        )));
        assert!(links.contains(&(
            "Audit".to_string(),
            "/audit?entity_type=customer&entity_id=customer-123".to_string()
        )));
    }

    #[test]
    fn customer_detail_error_message_handles_not_found() {
        assert_eq!(detail_error_message(404, "Customer"), "Customer not found");
        assert_eq!(
            detail_error_message(500, "Customer"),
            "Customer unavailable"
        );
    }

    #[test]
    fn customer_operator_error_message_uses_safe_backend_message_and_reference() {
        let payload = CustomerApiError {
            error: "customer_query_failed".to_string(),
            code: Some("customer_query_failed".to_string()),
            message: Some("Customer unavailable".to_string()),
            validation_error: None,
            correlation_id: Some("2b7c2f07-2c3b-410d-bd54-f4a9bb6b3baf".to_string()),
        };

        assert_eq!(
            customer_operator_error_message(500, "Customer", &payload),
            "Customer unavailable (ref 2b7c2f07-2c3b-410d-bd54-f4a9bb6b3baf)"
        );
    }

    #[test]
    fn customer_operator_error_message_filters_unsafe_backend_text() {
        let payload = CustomerApiError {
            error: "customer_error".to_string(),
            code: Some("customer_error".to_string()),
            message: Some("stack trace includes secret password".to_string()),
            validation_error: None,
            correlation_id: Some("unsafe/ref".to_string()),
        };

        assert_eq!(
            customer_operator_error_message(404, "Customer", &payload),
            "Customer not found"
        );
    }

    #[test]
    fn customer_mutation_headers_include_csrf_and_idempotency_contract() {
        let source = include_str!("customers.rs");
        let (csrf, idempotency) = customer_mutation_headers("customer-idem-1");

        assert_eq!(csrf, ("x-sabertms-csrf", "customers.v1"));
        assert_eq!(
            idempotency,
            ("idempotency-key", "customer-idem-1".to_string())
        );
        assert!(source.contains("const CUSTOMER_CSRF_HEADER"));
        assert!(source.contains("customer_mutation_headers"));
    }

    #[test]
    fn customer_validation_errors_match_backend_contract() {
        for required in [
            "missing_customer_name",
            "invalid_customer_status",
            "duplicate_customer_name",
            "invalid_customer_contact",
            "invalid_customer_address",
            "invalid_customer_billing_rule",
            "invalid_customer_service_rule",
            "invalid_customer_tender_rule",
            "invalid_customer_contract",
            "customer_permission_denied",
            "customer_cross_company_forbidden",
        ] {
            assert!(
                CUSTOMER_VALIDATION_ERROR_CODES.contains(&required),
                "missing frontend customer validation code {required}"
            );
            assert_ne!(
                customer_validation_error_label(required),
                "Customer validation failed"
            );
        }

        assert_eq!(
            customer_validation_error_category("missing_customer_legal_name"),
            "missing_customer_name"
        );
        assert_eq!(
            customer_validation_error_category("invalid_customer_contact_email"),
            "invalid_customer_contact"
        );
        assert_eq!(
            customer_validation_error_category("invalid_customer_location_latitude"),
            "invalid_customer_address"
        );
        assert_eq!(
            customer_validation_error_category("invalid_customer_invoice_delivery_method"),
            "invalid_customer_billing_rule"
        );
        assert_eq!(
            customer_validation_error_category("invalid_customer_check_call_frequency"),
            "invalid_customer_service_rule"
        );
        assert_eq!(
            customer_validation_error_category("invalid_customer_tender_reference_type"),
            "invalid_customer_tender_rule"
        );
        assert_eq!(
            customer_validation_error_category("invalid_customer_contract_lane"),
            "invalid_customer_contract"
        );
        assert_eq!(
            customer_validation_error_label("customer_permission_denied"),
            "Customer permission required"
        );
    }
}
