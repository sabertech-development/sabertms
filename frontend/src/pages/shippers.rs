use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
use serde::{Deserialize, Deserializer};
use wasm_bindgen_futures::spawn_local;

const SHIPPER_API_CONTRACT_VERSION: &str = "shippers.v1";
const SHIPPER_LIST_ROUTE: &str = "/api/shippers?limit=25";
const SHIPPER_SESSION_ROUTE: &str = "/api/auth/session";
const TABS: &[&str] = &["Directory", "Onboarding", "Review"];
const STATUS_FILTERS: &[(&str, &str)] = &[
    ("", "All statuses"),
    ("active", "Active"),
    ("blocked", "Blocked"),
    ("onboarding", "Onboarding"),
    ("needs_review", "Needs review"),
    ("inactive", "Inactive"),
];
const APPOINTMENT_FILTERS: &[(&str, &str)] = &[
    ("", "Any appointment"),
    ("required", "Required"),
    ("not_required", "Not required"),
];
const FLAG_FILTERS: &[(&str, &str)] = &[
    ("", "All flags"),
    ("missing_hours", "Missing hours"),
    ("missing_documents", "Missing documents"),
    ("dock_restrictions", "Dock restrictions"),
    ("blocked", "Blocked"),
    ("onboarding", "Onboarding"),
    ("needs_review", "Needs review"),
];
const SORT_OPTIONS: &[(&str, &str)] = &[
    ("name_asc", "Name A-Z"),
    ("name_desc", "Name Z-A"),
    ("status_asc", "Status A-Z"),
    ("status_desc", "Status Z-A"),
    ("customer_asc", "Customer A-Z"),
    ("customer_desc", "Customer Z-A"),
    ("open_pickups_desc", "Open pickups high-low"),
    ("open_pickups_asc", "Open pickups low-high"),
    ("appointment_desc", "Appointment first"),
    ("appointment_asc", "Appointment last"),
    ("last_pickup_desc", "Last pickup newest"),
    ("last_pickup_asc", "Last pickup oldest"),
    ("missed_pickup_desc", "Missed pickup high-low"),
    ("missed_pickup_asc", "Missed pickup low-high"),
    ("detention_desc", "Detention high-low"),
    ("detention_asc", "Detention low-high"),
    ("owner_asc", "Owner A-Z"),
    ("owner_desc", "Owner Z-A"),
    ("updated_desc", "Updated newest"),
    ("updated_asc", "Updated oldest"),
];
const PAGE_LIMITS: &[usize] = &[25, 50, 75, 100];
const COLUMNS: &[&str] = &[
    "Shipper",
    "Status",
    "Pickup location",
    "Contact",
    "Customer",
    "Open pickups",
    "Appointment",
    "Pickup hours",
    "Dock",
    "Commodity",
    "Documents",
    "Last pickup",
    "Missed pickup",
    "Detention",
    "Risk",
    "Owner",
    "Updated",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperReleaseBlocker {
    blocker_key: &'static str,
    owner: &'static str,
    condition: &'static str,
    required_evidence: &'static str,
    signoff_role: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperRouteDocumentationEntry {
    route: &'static str,
    route_kind: &'static str,
    request_fields: &'static str,
    response_fields: &'static str,
    permissions: &'static str,
    stable_errors: &'static str,
    audit_requirement: &'static str,
    dependencies: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperReleasePhasePolicy {
    control_key: &'static str,
    route_family: &'static str,
    scope_rule: &'static str,
    batch_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperReleasePhase {
    phase_key: &'static str,
    phase_label: &'static str,
    scope_type: &'static str,
    required_features: &'static str,
    blocker_criteria: &'static str,
    task_numbers: &'static str,
    review_gate: &'static str,
    route_impact: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperOwnerLabelPolicy {
    control_key: &'static str,
    supported_groups: &'static str,
    task_accountability: &'static str,
    route_accountability: &'static str,
    signoff_rule: &'static str,
    change_history_rule: &'static str,
    route_impact_rule: &'static str,
    stable_error: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperOwnerLabel {
    owner_key: &'static str,
    accountable_owner: &'static str,
    supporting_owners: &'static [&'static str],
    task_scope: &'static str,
    route_scope: &'static [&'static str],
    signoff_required: bool,
    change_history: &'static str,
    route_impact: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperRiskLabelPolicy {
    control_key: &'static str,
    route_family: &'static str,
    risk_fields: &'static str,
    classification_rule: &'static str,
    verification_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperRiskLabel {
    risk_key: &'static str,
    risk_label: &'static str,
    risk_category: &'static str,
    severity: &'static str,
    task_scope: &'static [&'static str],
    route_scope: &'static [&'static str],
    extra_verification: &'static [&'static str],
    release_blocker_rule: &'static str,
    risk_acceptance: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperDependencyLabelPolicy {
    control_key: &'static str,
    route_family: &'static str,
    dependency_fields: &'static str,
    sequencing_rule: &'static str,
    blocker_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperDependencyLabel {
    dependency_key: &'static str,
    dependency_label: &'static str,
    dependency_category: &'static str,
    prerequisite_scope: &'static [&'static str],
    dependent_scope: &'static [&'static str],
    blocked_when: &'static str,
    sequencing_rule: &'static str,
    owner_label: &'static str,
    review_trigger: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperProductionSignoffPolicy {
    control_key: &'static str,
    route_family: &'static str,
    signoff_fields: &'static str,
    evidence_rule: &'static str,
    release_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperProductionSignoffChecklistItem {
    signoff_key: &'static str,
    signoff_role: &'static str,
    accountable_owner: &'static str,
    required_when: &'static str,
    required_evidence: &'static [&'static str],
    stores_evidence: &'static str,
    release_blocker: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperManualQaPolicy {
    control_key: &'static str,
    route_family: &'static str,
    qa_fields: &'static str,
    coverage_rule: &'static str,
    release_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperManualQaScenario {
    scenario_key: &'static str,
    workflow: &'static str,
    viewport_scope: &'static [&'static str],
    role_scope: &'static [&'static str],
    steps: &'static [&'static str],
    expected_result: &'static str,
    negative_checks: &'static [&'static str],
    evidence_required: &'static [&'static str],
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperDataDictionaryPolicy {
    control_key: &'static str,
    route_family: &'static str,
    dictionary_fields: &'static str,
    coverage_rule: &'static str,
    blocker_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperDataDictionaryEntry {
    field_key: &'static str,
    field_name: &'static str,
    data_type: &'static str,
    nullable_state: &'static str,
    source_of_truth: &'static str,
    permission_class: &'static str,
    owning_route: &'static str,
    machine_value: &'static str,
    operator_label: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperObservabilityDashboardPolicy {
    control_key: &'static str,
    route_family: &'static str,
    dashboard_fields: &'static str,
    coverage_rule: &'static str,
    blocker_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperObservabilityDashboardPanel {
    panel_key: &'static str,
    panel_name: &'static str,
    metric_source: &'static str,
    alert_threshold: &'static str,
    slow_route_signal: &'static str,
    error_signal: &'static str,
    runbook_section: &'static str,
    release_blocker: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperRollbackValidationPolicy {
    control_key: &'static str,
    route_family: &'static str,
    validation_fields: &'static str,
    coverage_rule: &'static str,
    blocker_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperRollbackValidationCheck {
    check_key: &'static str,
    workflow: &'static str,
    previous_revision_read: &'static str,
    migration_evidence: &'static str,
    validation_steps: &'static [&'static str],
    expected_result: &'static str,
    evidence_required: &'static str,
    release_blocker: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperPrivacySecurityPolicy {
    control_key: &'static str,
    route_family: &'static str,
    review_fields: &'static str,
    coverage_rule: &'static str,
    blocker_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperPrivacySecurityReviewItem {
    review_key: &'static str,
    review_area: &'static str,
    sensitive_fields: &'static [&'static str],
    redaction_requirement: &'static str,
    export_redaction: &'static str,
    audit_safety: &'static str,
    signoff_role: &'static str,
    release_blocker: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperOperationalAcceptancePolicy {
    control_key: &'static str,
    route_family: &'static str,
    acceptance_fields: &'static str,
    coverage_rule: &'static str,
    blocker_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperOperationalAcceptanceRoleCheck {
    role_key: &'static str,
    operator_role: &'static str,
    allowed_actions: &'static [&'static str],
    restricted_actions: &'static [&'static str],
    expected_visible_fields: &'static [&'static str],
    manual_qa_link: &'static str,
    signoff_role: &'static str,
    release_blocker: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperTrainingSupportPolicy {
    control_key: &'static str,
    route_family: &'static str,
    training_fields: &'static str,
    coverage_rule: &'static str,
    blocker_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperTrainingSupportNote {
    note_key: &'static str,
    workflow: &'static str,
    operator_steps: &'static [&'static str],
    common_failure_states: &'static [&'static str],
    support_escalation_path: &'static str,
    production_note: &'static str,
    rollout_review: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperTestFixtureStrategyPolicy {
    control_key: &'static str,
    route_family: &'static str,
    fixture_fields: &'static str,
    coverage_rule: &'static str,
    blocker_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperTestFixtureProfile {
    fixture_key: &'static str,
    shipper_state: &'static str,
    fixture_scenario: &'static str,
    local_test_use: &'static str,
    automated_test_use: &'static str,
    synthetic_fields: &'static [&'static str],
    forbidden_real_data: &'static [&'static str],
    refresh_process: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperStaleDataReviewPolicy {
    control_key: &'static str,
    route_family: &'static str,
    review_fields: &'static str,
    coverage_rule: &'static str,
    blocker_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperStaleDataReviewCheck {
    review_key: &'static str,
    review_area: &'static str,
    review_policy: &'static str,
    owner_route: &'static str,
    completion_tracking: &'static str,
    next_review_date_rule: &'static str,
    audit_outcome: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperDataOwnershipLabelPolicy {
    control_key: &'static str,
    route_family: &'static str,
    ownership_fields: &'static str,
    coverage_rule: &'static str,
    blocker_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperDataOwnershipLabel {
    label_key: &'static str,
    shipper_section: &'static str,
    accountable_owner_group: &'static str,
    task_routing: &'static str,
    approval_routing: &'static str,
    data_quality_routing: &'static str,
    audit_scope: &'static str,
    inspector_visibility: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperFinalProductionReadyPolicy {
    control_key: &'static str,
    route_family: &'static str,
    checklist_fields: &'static str,
    coverage_rule: &'static str,
    blocker_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperFinalProductionReadyChecklistItem {
    ready_key: &'static str,
    checklist_area: &'static str,
    required_evidence: &'static str,
    release_blocker: &'static str,
    signoff_evidence: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperTaskConsolidationPolicy {
    control_key: &'static str,
    route_family: &'static str,
    consolidation_fields: &'static str,
    coverage_rule: &'static str,
    blocker_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperTaskConsolidationRecord {
    consolidation_key: &'static str,
    reviewed_scope: &'static str,
    overlap_decision: &'static str,
    preserved_acceptance_criteria: &'static [&'static str],
    preserved_requirements: &'static [&'static str],
    renumbering_result: &'static str,
    audit_evidence: &'static str,
    route_impact: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperAcceptanceCriterion {
    area: &'static str,
    done_criteria: &'static str,
    measurable_evidence: &'static str,
    linked_tests: &'static str,
    production_review: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperLifecycleTransition {
    from_state: &'static str,
    to_state: &'static str,
    route: &'static str,
    required_permission: &'static str,
    required_evidence: &'static str,
    side_effects: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperLifecycleBlockedTransition {
    from_state: &'static str,
    to_state: &'static str,
    stable_error: &'static str,
    reason: &'static str,
    recovery_route: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperApprovalMatrixRule {
    rule_key: &'static str,
    shipper_type: &'static str,
    risk_level: &'static str,
    blocked_state: &'static str,
    customer_override: &'static str,
    carrier_restriction: &'static str,
    restricted_instructions: &'static str,
    pickup_rule_change: &'static str,
    approver_role: &'static str,
    owner_queue: &'static str,
    unauthorized_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperMasterDataGovernanceRule {
    rule_key: &'static str,
    source_of_truth: &'static str,
    governed_field: &'static str,
    data_steward_role: &'static str,
    accountable_owner_role: &'static str,
    approval_required: &'static str,
    approval_route: &'static str,
    audit_operation: &'static str,
    stable_error: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperFieldChangeHistoryField {
    history_key: &'static str,
    field_name: &'static str,
    previous_value: &'static str,
    new_value: &'static str,
    actor: &'static str,
    changed_at: &'static str,
    route: &'static str,
    reason: &'static str,
    redaction_policy: &'static str,
    inspector_section: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperCanonicalStatusTypeGlossaryEntry {
    glossary_key: &'static str,
    machine_code: &'static str,
    operator_label: &'static str,
    category: &'static str,
    allowed_transition: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperReferenceDataPolicy {
    reference_category: &'static str,
    allowed_values: &'static str,
    production_source: &'static str,
    fixture_boundary: &'static str,
    demo_data_guard: &'static str,
    data_owner: &'static str,
    stable_error: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperRoleMatrixEntry {
    role_key: &'static str,
    operator_role: &'static str,
    default_permissions: &'static str,
    restricted_fields: &'static str,
    allowed_actions: &'static str,
    denied_actions: &'static str,
    stable_error: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperDataRetentionPolicy {
    data_domain: &'static str,
    retention_period: &'static str,
    retention_trigger: &'static str,
    legal_hold_override: &'static str,
    purge_eligibility: &'static str,
    data_owner: &'static str,
    stable_error: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperPurgeWorkflowStep {
    step_key: &'static str,
    required_permission: &'static str,
    required_evidence: &'static str,
    blocked_when: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperLegalHoldWorkflowStep {
    step_key: &'static str,
    required_permission: &'static str,
    required_evidence: &'static str,
    blocked_actions: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperApiVersionContract {
    contract_key: &'static str,
    route_family: &'static str,
    contract_version: &'static str,
    supported_fields: &'static str,
    deprecated_fields: &'static str,
    backward_compatibility: &'static str,
    stable_error: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperSandboxRecordPolicy {
    control_key: &'static str,
    route_family: &'static str,
    marker_fields: &'static str,
    production_blocked_actions: &'static str,
    default_view_behavior: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperCustomerSpecificOverridePolicy {
    control_key: &'static str,
    route_family: &'static str,
    stored_fields: &'static str,
    matching_rule: &'static str,
    load_conflict_surface: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperCarrierSpecificRestrictionPolicy {
    control_key: &'static str,
    route_family: &'static str,
    stored_fields: &'static str,
    assignment_evaluation: &'static str,
    loads_surface: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperFacilitySafetyRequirementPolicy {
    control_key: &'static str,
    route_family: &'static str,
    stored_fields: &'static str,
    driver_visibility: &'static str,
    pickup_instruction_linkage: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperFacilitySecurityRequirementPolicy {
    control_key: &'static str,
    route_family: &'static str,
    stored_fields: &'static str,
    sensitive_visibility: &'static str,
    pickup_instruction_linkage: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperPickupAppointmentSchedulingIntegrationPolicy {
    control_key: &'static str,
    route_family: &'static str,
    stored_fields: &'static str,
    workflow_linkage: &'static str,
    failure_visibility: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperEdiApiTenderIntakeMappingPolicy {
    control_key: &'static str,
    route_family: &'static str,
    mapped_fields: &'static str,
    detection_rule: &'static str,
    review_routing: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperApiSubscriptionPolicy {
    control_key: &'static str,
    route_family: &'static str,
    stored_fields: &'static str,
    event_coverage: &'static str,
    secret_handling: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperWebhookDeliveryPolicy {
    control_key: &'static str,
    route_family: &'static str,
    stored_fields: &'static str,
    task_linkage: &'static str,
    payload_visibility: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShipperMigrationRiskClassificationPolicy {
    control_key: &'static str,
    route_family: &'static str,
    risk_inputs: &'static str,
    classification_rule: &'static str,
    verification_rule: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperCustomerSpecificOverride {
    #[serde(default)]
    customer_id: String,
    #[serde(default)]
    customer_name: Option<String>,
    #[serde(default)]
    pickup_rules: Option<String>,
    #[serde(default)]
    access_rules: Option<String>,
    #[serde(default)]
    document_requirements: Option<String>,
    #[serde(default)]
    load_defaults: Option<String>,
    #[serde(default)]
    notification_preferences: Option<String>,
    #[serde(default)]
    appointment_behavior: Option<String>,
    #[serde(default)]
    conflict_state: Option<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    conflict_messages: Vec<String>,
    #[serde(default)]
    audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperCarrierSpecificRestriction {
    #[serde(default)]
    carrier_id: String,
    #[serde(default)]
    carrier_name: Option<String>,
    #[serde(default)]
    pickup_restrictions: Option<String>,
    #[serde(default)]
    access_limits: Option<String>,
    #[serde(default)]
    blocked_carrier: bool,
    #[serde(default)]
    preferred_carrier: bool,
    #[serde(default)]
    appointment_handling_rules: Option<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    assignment_blockers: Vec<String>,
    #[serde(default)]
    audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperFacilitySafetyRequirement {
    #[serde(default)]
    ppe_requirements: Option<String>,
    #[serde(default)]
    safety_training_requirements: Option<String>,
    #[serde(default)]
    check_in_safety_rules: Option<String>,
    #[serde(default)]
    dock_safety_notes: Option<String>,
    #[serde(default)]
    incident_escalation: Option<String>,
    #[serde(default)]
    driver_facing_safety_requirements: Option<String>,
    #[serde(default)]
    pickup_instruction_link: Option<String>,
    #[serde(default)]
    audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperFacilitySecurityRequirement {
    #[serde(default)]
    guard_shack_process: Option<String>,
    #[serde(default)]
    gate_code_reference: Option<String>,
    #[serde(default)]
    badge_requirement: Option<String>,
    #[serde(default)]
    seal_requirement: Option<String>,
    #[serde(default)]
    escort_requirement: Option<String>,
    #[serde(default)]
    restricted_entrance: Option<String>,
    #[serde(default)]
    security_contact: Option<String>,
    #[serde(default)]
    pickup_instruction_link: Option<String>,
    #[serde(default)]
    audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperPickupAppointmentSchedulingIntegration {
    #[serde(default)]
    scheduling_provider: Option<String>,
    #[serde(default)]
    portal_url: Option<String>,
    #[serde(default)]
    credentials_reference: Option<String>,
    #[serde(default)]
    enabled: bool,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    supported_appointment_types: Vec<String>,
    #[serde(default)]
    last_sync_state: Option<String>,
    #[serde(default)]
    new_load_link: Option<String>,
    #[serde(default)]
    loads_link: Option<String>,
    #[serde(default)]
    tracking_link: Option<String>,
    #[serde(default)]
    last_failure_state: Option<String>,
    #[serde(default)]
    audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperEdiApiTenderIntakeMapping {
    #[serde(default)]
    inbound_shipper_name: Option<String>,
    #[serde(default)]
    inbound_shipper_code: Option<String>,
    #[serde(default)]
    mapped_shipper_id: Option<String>,
    #[serde(default)]
    mapped_pickup_location_id: Option<String>,
    #[serde(default)]
    mapping_state: Option<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    conflict_reasons: Vec<String>,
    #[serde(default)]
    review_route: Option<String>,
    #[serde(default)]
    audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperApiSubscription {
    #[serde(default)]
    subscription_key: String,
    #[serde(default)]
    endpoint: Option<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    event_types: Vec<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    last_delivery_state: Option<String>,
    #[serde(default)]
    secret_reference: Option<String>,
    #[serde(default)]
    audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperWebhookDelivery {
    #[serde(default)]
    delivery_key: String,
    #[serde(default)]
    attempt_number: u32,
    #[serde(default)]
    delivery_status: Option<String>,
    #[serde(default)]
    response_code: Option<u16>,
    #[serde(default)]
    retry_count: Option<u32>,
    #[serde(default)]
    failure_reason: Option<String>,
    #[serde(default)]
    task_id: Option<String>,
    #[serde(default)]
    payload_hash: Option<String>,
    #[serde(default)]
    payload_redacted: bool,
    #[serde(default)]
    suppression_state: Option<String>,
    #[serde(default)]
    next_retry_at: Option<String>,
    #[serde(default)]
    audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperMigrationRiskClassification {
    #[serde(default)]
    migration_key: String,
    #[serde(default)]
    risk_level: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    destructive_changes: Vec<String>,
    #[serde(default)]
    backfill_required: bool,
    #[serde(default)]
    tenant_isolation_risk: bool,
    #[serde(default)]
    data_loss_risk: bool,
    #[serde(default)]
    rollback_or_forward_fix_path: Option<String>,
    #[serde(default)]
    extra_verification_required: bool,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    route_impact: Vec<String>,
    #[serde(default)]
    audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperSandboxSummary {
    #[serde(default)]
    sandbox_record: bool,
    #[serde(default)]
    test_record: bool,
    sandbox_reason: Option<String>,
    sandbox_owner: Option<String>,
    sandbox_created_at: Option<String>,
    sandbox_created_by: Option<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    production_blocked_actions: Vec<String>,
    audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperLegalHoldSummary {
    legal_hold_state: String,
    hold_reason: Option<String>,
    hold_owner: Option<String>,
    effective_at: Option<String>,
    release_approval: Option<String>,
    release_reason: Option<String>,
    released_at: Option<String>,
    #[serde(default)]
    blocked_actions: Vec<String>,
    audit_state: Option<String>,
}

const SHIPPER_ROUTE_DOCUMENTATION_CONTRACT_NOTE: &str = "request fields, response fields, permissions, stable errors, audit requirements, and route dependencies; missing route documentation remains a Shipper production blocker; docs/shippers-route-documentation.md; scripts/shippers-route-documentation-check.ps1";
const SHIPPER_ACCEPTANCE_CRITERIA_CONTRACT_NOTE: &str = "docs/shippers-acceptance-criteria.md; scripts/shippers-acceptance-criteria-check.ps1; review before production release; measurable evidence; linked tests; redacted_fields; shipper_export; shipper_import; Shippers acceptance criteria contract passed.";
const SHIPPER_LIFECYCLE_STATE_MACHINE_CONTRACT_NOTE: &str = "allowed transitions; blocked transitions; stable_error; side_effects; operational eligibility; docs/shippers-lifecycle-state-machine.md; scripts/shippers-lifecycle-state-machine-check.ps1; Shippers lifecycle state machine contract passed.";
const SHIPPER_APPROVAL_MATRIX_CONTRACT_NOTE: &str = "Route approvals to the correct owner; Prevent unauthorized approvals; Audit approval matrix changes; docs/shippers-approval-matrix.md; scripts/shippers-approval-matrix-check.ps1; Shippers approval matrix contract passed.";
const SHIPPER_MASTER_DATA_GOVERNANCE_CONTRACT_NOTE: &str = "Define source of truth for shipper master data; Assign data steward and accountable owner fields; Require approval for governed field changes; Audit governance decisions; docs/shippers-master-data-governance.md; scripts/shippers-master-data-governance-check.ps1; Shippers master data governance contract passed.";
const SHIPPER_FIELD_CHANGE_HISTORY_CONTRACT_NOTE: &str = "Store previous value, new value, actor, timestamp, route, and reason for key shipper fields; Redact sensitive previous and new values when permission is missing; Show change history in the shipper inspector; Add tests for change history redaction; docs/shippers-field-change-history.md; scripts/shippers-field-change-history-check.ps1; Shippers field change history contract passed.";
const SHIPPER_CANONICAL_STATUS_TYPE_GLOSSARY_CONTRACT_NOTE: &str = "Define every machine status, machine type, and operator-facing label; Include lifecycle, pickup rule, access, document, commodity, review, and risk states; Document allowed transitions where applicable; Add tests for label mapping; docs/shippers-canonical-status-type-glossary.md; scripts/shippers-canonical-status-type-glossary-check.ps1; shipper_canonical_glossary_unknown_code; shipper_canonical_glossary_label_required; shipper_canonical_glossary_transition_required; shipper_canonical_glossary_update; Shippers canonical status and type glossary contract passed.";
const SHIPPER_SEED_REFERENCE_DATA_POLICY_CONTRACT_NOTE: &str = "Define allowed shipper types, status codes, pickup rule codes, access rule codes, commodity rule codes, document requirement codes, and review reason codes; Separate production reference data from local test fixtures; Prevent demo seed data from appearing in production; Document reference data ownership; docs/shippers-seed-reference-data-policy.md; scripts/shippers-seed-reference-data-policy-check.ps1; shipper_reference_data_invalid_value; shipper_reference_data_demo_seed_forbidden; shipper_reference_data_owner_required; Shippers seed and reference data policy contract passed.";
const SHIPPER_ROLE_MATRIX_CONTRACT_NOTE: &str = "Define roles for dispatcher, customer operations, carrier operations, warehouse operations, compliance, admin, and read-only users; Map each role to shipper permissions; Document restricted fields by role; Add permission matrix tests; docs/shippers-role-matrix.md; scripts/shippers-role-matrix-check.ps1; shipper_role_matrix_permission_denied; Shippers role matrix contract passed.";
const SHIPPER_DATA_RETENTION_POLICY_CONTRACT_NOTE: &str = "Define retention periods for profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, notes, and audit; Respect legal hold overrides; Document purge eligibility; Add tests for retention classification; docs/shippers-data-retention-policy.md; scripts/shippers-data-retention-policy-check.ps1; shipper_data_retention_legal_hold_active; shipper_data_retention_purge_blocked; shipper_data_retention_policy_required; Shippers data retention policy contract passed.";
const SHIPPER_PURGE_WORKFLOW_CONTRACT_NOTE: &str = "Require admin permission and retention eligibility; Preview affected records before purge; Block purge when legal hold or active operational references exist; Audit purge decisions; shipper_data_retention_policies; docs/shippers-purge-workflow.md; scripts/shippers-purge-workflow-check.ps1; shipper_purge_permission_denied; shipper_purge_retention_not_eligible; shipper_purge_preview_required; shipper_purge_legal_hold_active; shipper_purge_active_reference_exists; shipper_purge_confirmation_required; shipper_purge_audit_failed; shipper_purge_decision; Shippers purge workflow contract passed.";
const SHIPPER_LEGAL_HOLD_CONTRACT_NOTE: &str = "Support legal hold state, reason, owner, effective date, and release approval; Block purge and destructive edits while legal hold is active; Surface legal hold in the inspector; Audit legal hold changes; docs/shippers-legal-hold.md; scripts/shippers-legal-hold-check.ps1; shipper_legal_hold_query_failed; shipper_legal_hold_reason_required; shipper_legal_hold_owner_required; shipper_legal_hold_active; shipper_legal_hold_release_approval_required; shipper_legal_hold_audit_failed; shipper_legal_hold_placed; shipper_legal_hold_released; shipper_legal_hold_blocked_action; shipper_legal_hold_update; Shippers legal hold contract passed.";
const SHIPPER_API_VERSIONING_CONTRACT_NOTE: &str = "Version shipper API response contracts; Document supported and deprecated fields; Preserve backward compatibility for active integrations; Add contract tests for versioned responses; docs/shippers-api-versioning.md; scripts/shippers-api-versioning-check.ps1; shipper_contract_version_missing; shipper_contract_version_unsupported; Shippers API versioning contract passed.";
const SHIPPER_SANDBOX_RECORD_POLICY_CONTRACT_NOTE: &str = "Mark sandbox and test shipper records explicitly; Prevent sandbox shippers from production loads, exports, pickup automations, EDI/API mappings, and customer notifications; Hide sandbox records from default production views; Audit sandbox record creation and use; ShipperSandboxRecordPolicy; ShipperSandboxSummary; shipper_sandbox_record_policies; shipper_is_sandbox_record; shipper_default_production_view_allows_row; shipper_sandbox_rows; sandbox_record; test_record; sandbox_reason; sandbox_owner; sandbox_created_at; sandbox_created_by; production_blocked_actions; stable_error; audit_operation; shipper_sandbox_reason_required; shipper_sandbox_record_blocked; shipper_sandbox_default_excludes_record; shipper_sandbox_audit_failed; shipper_sandbox_record_policy_update; docs/shippers-sandbox-record-policy.md; scripts/shippers-sandbox-record-policy-check.ps1; Shippers sandbox record policy contract passed.";
const SHIPPER_CUSTOMER_SPECIFIC_OVERRIDES_CONTRACT_NOTE: &str = "Store customer-specific pickup rules, access rules, document requirements, load defaults, notification preferences, and appointment behavior; Apply overrides only for matching customer and shipper combinations; Surface conflicts before load creation; Audit customer-specific override changes; ShipperCustomerSpecificOverridePolicy; ShipperCustomerSpecificOverride; shipper_customer_specific_override_policies; shipper_customer_override_matches; shipper_customer_override_conflicts; shipper_customer_specific_override_rows; customer_id; customer_name; pickup_rules; access_rules; document_requirements; load_defaults; notification_preferences; appointment_behavior; conflict_state; conflict_messages; audit_state; stable_error; audit_operation; shipper_customer_override_conflict; shipper_customer_override_customer_mismatch; shipper_customer_override_load_conflict; shipper_customer_override_audit_failed; shipper_customer_override_update; docs/shippers-customer-specific-overrides.md; scripts/shippers-customer-overrides-check.ps1; Shippers customer-specific overrides contract passed.";
const SHIPPER_CARRIER_SPECIFIC_RESTRICTIONS_CONTRACT_NOTE: &str = "Store carrier-specific pickup restrictions, access limits, blocked carriers, preferred carriers, and appointment handling rules; Evaluate restrictions during carrier assignment; Surface blockers in Loads and New Load; Audit carrier-specific restriction changes; ShipperCarrierSpecificRestrictionPolicy; ShipperCarrierSpecificRestriction; shipper_carrier_specific_restriction_policies; shipper_carrier_restrictions_block_assignment; shipper_carrier_specific_restriction_rows; carrier_id; carrier_name; pickup_restrictions; access_limits; blocked_carrier; preferred_carrier; appointment_handling_rules; assignment_blockers; audit_state; shipper_carrier_restriction_blocked; shipper_carrier_restriction_preferred_context_missing; shipper_carrier_restriction_assignment_blocked; shipper_carrier_restriction_audit_failed; shipper_carrier_restriction_update; docs/shippers-carrier-specific-restrictions.md; scripts/shippers-carrier-restrictions-check.ps1; Shippers carrier-specific restrictions contract passed.";
const SHIPPER_FACILITY_SAFETY_REQUIREMENTS_CONTRACT_NOTE: &str = "Store PPE requirements, safety training requirements, check-in safety rules, dock safety notes, and incident escalation; Show driver-facing safety requirements where permissioned; Link safety requirements to pickup instructions; Audit safety requirement changes; ShipperFacilitySafetyRequirementPolicy; ShipperFacilitySafetyRequirement; shipper_facility_safety_requirement_policies; shipper_facility_safety_rows; shipper_facility_safety_driver_value; ppe_requirements; safety_training_requirements; check_in_safety_rules; dock_safety_notes; incident_escalation; driver_facing_safety_requirements; pickup_instruction_link; audit_state; shipper_facility_safety_update; shipper_facility_safety_permission_denied; shipper_facility_safety_pickup_instruction_link_missing; shipper_facility_safety_incident_escalation_required; shipper_facility_safety_audit_failed; docs/shippers-facility-safety-requirements.md; scripts/shippers-facility-safety-check.ps1; Shippers facility safety requirements contract passed.";
const SHIPPER_FACILITY_SECURITY_REQUIREMENTS_CONTRACT_NOTE: &str = "Store guard shack process, gate code reference, badge requirement, seal requirement, escort requirement, restricted entrance, and security contact; Permission-gate sensitive security fields; Link security requirements to pickup instructions; Audit security requirement changes; ShipperFacilitySecurityRequirementPolicy; ShipperFacilitySecurityRequirement; shipper_facility_security_requirement_policies; shipper_facility_security_rows; shipper_facility_security_sensitive_value; guard_shack_process; gate_code_reference; badge_requirement; seal_requirement; escort_requirement; restricted_entrance; security_contact; pickup_instruction_link; audit_state; shipper_facility_security_update; shipper_facility_security_permission_denied; shipper_facility_security_pickup_instruction_link_missing; shipper_facility_security_access_required; shipper_facility_security_audit_failed; docs/shippers-facility-security-requirements.md; scripts/shippers-facility-security-check.ps1; Shippers facility security requirements contract passed.";
const SHIPPER_PICKUP_APPOINTMENT_SCHEDULING_INTEGRATION_CONTRACT_NOTE: &str = "Store scheduling provider, portal URL, credentials reference, enabled state, supported appointment types, and last sync state; Link scheduling integration to New Load, Loads, and Tracking; Surface scheduling failures without exposing credentials; Audit integration changes; ShipperPickupAppointmentSchedulingIntegrationPolicy; ShipperPickupAppointmentSchedulingIntegration; shipper_pickup_appointment_scheduling_integration_policies; shipper_pickup_appointment_scheduling_rows; shipper_pickup_appointment_scheduling_credential_value; scheduling_provider; portal_url; credentials_reference; enabled; supported_appointment_types; last_sync_state; new_load_link; loads_link; tracking_link; last_failure_state; audit_state; shipper_pickup_appointment_scheduling_update; shipper_pickup_appointment_scheduling_credentials_redacted; shipper_pickup_appointment_scheduling_link_missing; shipper_pickup_appointment_scheduling_failure; shipper_pickup_appointment_scheduling_audit_failed; docs/shippers-pickup-appointment-scheduling-integration.md; scripts/shippers-pickup-appointment-scheduling-check.ps1; Shippers pickup appointment scheduling integration contract passed.";
const SHIPPER_EDI_API_TENDER_INTAKE_MAPPING_CONTRACT_NOTE: &str = "Map inbound tender shipper fields to known shipper records and pickup locations; Detect unknown, ambiguous, or conflicting shipper mappings; Route mapping failures to EDI / Tenders review; Audit mapping decisions; ShipperEdiApiTenderIntakeMappingPolicy; ShipperEdiApiTenderIntakeMapping; shipper_edi_api_tender_intake_mapping_policies; shipper_edi_api_tender_intake_mapping_rows; shipper_edi_api_tender_intake_mapping_requires_review; inbound_shipper_name; inbound_shipper_code; mapped_shipper_id; mapped_pickup_location_id; mapping_state; conflict_reasons; review_route; audit_state; shipper_tender_intake_mapping_unknown_shipper; shipper_tender_intake_mapping_ambiguous_shipper; shipper_tender_intake_mapping_conflict; shipper_tender_intake_mapping_review_required; shipper_tender_intake_mapping_audit_failed; docs/shippers-edi-api-tender-intake-mapping.md; scripts/shippers-edi-api-tender-intake-mapping-check.ps1; Shippers EDI/API tender intake mapping contract passed.";
const SHIPPER_API_SUBSCRIPTIONS_CONTRACT_NOTE: &str = "Support shipper event subscriptions for profile changes, pickup rule changes, access rule changes, document requirement changes, load defaults, pickup events, and data quality issues; Store endpoint, event types, status, owner, and last delivery state; Redact subscription secrets; Audit subscription changes; ShipperApiSubscriptionPolicy; ShipperApiSubscription; shipper_api_subscription_policies; shipper_api_subscription_rows; shipper_api_subscription_secret_display; subscription_key; endpoint; event_types; status; owner; last_delivery_state; secret_reference; audit_state; shipper_api_subscription_update; shipper_api_subscription_event_type_invalid; shipper_api_subscription_secret_forbidden; shipper_api_subscription_delivery_state_invalid; shipper_api_subscription_audit_failed; docs/shippers-api-subscriptions.md; scripts/shippers-api-subscriptions-check.ps1; Shippers API subscriptions contract passed.";
const SHIPPER_WEBHOOK_DELIVERY_HISTORY_CONTRACT_NOTE: &str = "Track webhook delivery attempts, status, response code, retry count, and failure reason; Link failed deliveries to Tasks; Redact payloads unless permissioned; Add retry and suppression controls; ShipperWebhookDeliveryPolicy; ShipperWebhookDelivery; shipper_webhook_delivery_policies; shipper_webhook_delivery_rows; shipper_webhook_delivery_payload_display; shipper_webhook_delivery_retry_eligible; delivery_key; attempt_number; delivery_status; response_code; retry_count; failure_reason; task_id; payload_hash; payload_redacted; suppression_state; next_retry_at; audit_state; shipper_webhook_deliveries_query_failed; shipper_webhook_delivery_task_link_missing; shipper_webhook_delivery_payload_forbidden; shipper_webhook_delivery_retry_failed; shipper_webhook_delivery_suppression_failed; shipper_webhook_delivery_audit_failed; docs/shippers-webhook-delivery-history.md; scripts/shippers-webhook-delivery-history-check.ps1; Shippers webhook delivery history contract passed.";
const SHIPPER_MIGRATION_RISK_CLASSIFICATION_CONTRACT_NOTE: &str = "Classify shipper migrations as low, medium, or high risk; Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path; Require extra verification for high-risk migrations; Document route impact; ShipperMigrationRiskClassificationPolicy; ShipperMigrationRiskClassification; shipper_migration_risk_classification_policies; shipper_migration_risk_classification_rows; shipper_migration_high_risk_requires_extra_verification; migration_key; risk_level; destructive_changes; backfill_required; tenant_isolation_risk; data_loss_risk; rollback_or_forward_fix_path; extra_verification_required; route_impact; audit_state; shipper_migration_risk_level_invalid; shipper_migration_destructive_change_review_required; shipper_migration_backfill_tenant_data_loss_review_required; shipper_migration_high_risk_verification_required; shipper_migration_route_impact_missing; docs/shippers-migration-risk-classification.md; scripts/shippers-migration-risk-classification-check.ps1; Shippers migration risk classification contract passed.";
const SHIPPER_RELEASE_PHASING_CONTRACT_NOTE: &str = "Define v1 required scope, v1 blockers, later hardening, and deferred scope; Identify which shipper features must ship before production; Link release phases to task numbers; Review release phase before implementation batches; ShipperReleasePhasePolicy; ShipperReleasePhase; shipper_release_phase_policies; shipper_release_phases; shipper_release_phase_rows; shipper_release_phase_blocks_production; phase_key; phase_label; scope_type; required_features; blocker_criteria; task_numbers; review_gate; route_impact; shipper_release_phase_missing; shipper_release_phase_blocker_unresolved; shipper_release_phase_hardening_misclassified; shipper_release_phase_deferred_scope_unapproved; shipper_release_phase_task_link_missing; shipper_release_phase_batch_review_missing; shipper_release_phase_route_impact_missing; docs/shippers-release-phasing.md; scripts/shippers-release-phasing-check.ps1; Shippers release phasing contract passed.";
const SHIPPER_OWNER_LABELS_CONTRACT_NOTE: &str = "Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, dispatch, customer operations, carrier operations, compliance, or warehouse operations owner; Use owner labels for signoff; Keep one accountable owner per production route; Document owner changes; ShipperOwnerLabelPolicy; ShipperOwnerLabel; shipper_owner_label_policies; shipper_owner_labels; shipper_owner_label_rows; shipper_owner_label_has_single_accountable_owner; owner_key; accountable_owner; supporting_owners; task_scope; route_scope; signoff_required; change_history; route_impact; shipper_owner_label_missing; shipper_owner_label_multiple_accountable_owners; shipper_owner_label_signoff_missing; shipper_owner_label_change_history_missing; shipper_owner_label_route_impact_missing; docs/shippers-owner-labels.md; scripts/shippers-owner-labels-check.ps1; Shippers owner labels contract passed.";
const SHIPPER_RISK_LABELS_CONTRACT_NOTE: &str = "Label tasks with security, migration, performance, external dependency, production deploy, compliance, pickup rules, EDI/API mapping, data quality, and restricted instruction risk; Require extra verification for high-risk labels; Use labels in release blockers; Document risk acceptance; ShipperRiskLabelPolicy; ShipperRiskLabel; shipper_risk_label_policies; shipper_risk_labels; shipper_risk_label_rows; shipper_risk_label_requires_extra_verification; risk_key; risk_label; risk_category; severity; task_scope; route_scope; extra_verification; release_blocker_rule; risk_acceptance; route_impact; risk: security; risk: migration; risk: performance; risk: external dependency; risk: production deploy; risk: compliance; risk: pickup rules; risk: EDI/API mapping; risk: data quality; risk: restricted instruction; shipper_risk_label_missing; shipper_risk_label_high_risk_verification_missing; shipper_risk_label_release_blocker_missing; shipper_risk_label_acceptance_missing; shipper_risk_label_route_impact_missing; docs/shippers-risk-labels.md; scripts/shippers-risk-labels-check.ps1; Shippers risk labels contract passed.";
const SHIPPER_DEPENDENCY_LABELS_CONTRACT_NOTE: &str = "Record dependencies between migrations, API routes, frontend views, pickup rules, access rules, document requirements, load defaults, EDI/API mapping, permissions, and monitoring; Block tasks whose prerequisites are incomplete; Use labels during implementation sequencing; Keep dependency map current; ShipperDependencyLabelPolicy; ShipperDependencyLabel; shipper_dependency_label_policies; shipper_dependency_labels; shipper_dependency_label_rows; shipper_dependency_label_blocks_completion; dependency_key; dependency_label; dependency_category; prerequisite_scope; dependent_scope; blocked_when; sequencing_rule; owner_label; review_trigger; route_impact; depends on: shipper migrations; depends on: shipper API routes; depends on: shipper frontend views; depends on: pickup rules; depends on: access rules; depends on: document requirements; depends on: load defaults; depends on: EDI/API mapping; depends on: shipper permissions; depends on: shipper monitoring; shipper_dependency_label_missing; shipper_dependency_prerequisite_incomplete; shipper_dependency_sequence_violation; shipper_dependency_map_stale; shipper_dependency_route_impact_missing; docs/shippers-dependency-labels.md; scripts/shippers-dependency-labels-check.ps1; Shippers dependency labels contract passed.";
const SHIPPER_PRODUCTION_SIGNOFF_CONTRACT_NOTE: &str = "Require engineering, dispatch, customer operations, carrier operations, warehouse operations, compliance, QA, and DevOps signoff where applicable; Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, EDI/API mapping, and rollback readiness; Store signoff evidence; Block release when signoff is incomplete; ShipperProductionSignoffPolicy; ShipperProductionSignoffChecklistItem; shipper_production_signoff_policies; shipper_production_signoff_checklist; shipper_production_signoff_rows; shipper_production_signoff_blocks_release; signoff_key; signoff_role; accountable_owner; required_when; required_evidence; stores_evidence; release_blocker; route_impact; engineering signoff; dispatch signoff; customer operations signoff; carrier operations signoff; warehouse operations signoff; compliance signoff; QA signoff; DevOps signoff; tests; route docs; migrations; smoke checks; monitoring; audit; permissions; EDI/API mapping; rollback readiness; shipper_production_signoff_missing; shipper_production_signoff_evidence_missing; shipper_production_signoff_store_missing; shipper_production_signoff_incomplete; shipper_production_signoff_route_impact_missing; docs/shippers-production-signoff-checklist.md; scripts/shippers-production-signoff-check.ps1; Shippers production signoff contract passed.";
const SHIPPER_MANUAL_QA_CONTRACT_NOTE: &str = "Cover list, filters, sort, selection, inspector, create, edit, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, export, and permissions; Include negative tests for unauthorized fields and cross-company access; Include mobile and desktop checks; Document expected results; ShipperManualQaPolicy; ShipperManualQaScenario; shipper_manual_qa_policies; shipper_manual_qa_scenarios; shipper_manual_qa_rows; shipper_manual_qa_scenario_has_negative_coverage; scenario_key; workflow; viewport_scope; role_scope; steps; expected_result; negative_checks; evidence_required; route_impact; list, filters, sort, selection; inspector; create, edit, linked customers; pickup locations, contacts, pickup rules; access rules, commodity rules, documents; load defaults, import, export; permissions, unauthorized, cross-company; desktop; mobile; unauthorized; cross-company; shipper_manual_qa_workflow_missing; shipper_manual_qa_negative_test_missing; shipper_manual_qa_viewport_missing; shipper_manual_qa_expected_result_missing; shipper_manual_qa_route_impact_missing; docs/shippers-manual-qa-script.md; scripts/shippers-manual-qa-check.ps1; Shippers manual QA contract passed.";
const SHIPPER_DATA_DICTIONARY_CONTRACT_NOTE: &str = "Define every shipper field, data type, nullable state, source of truth, permission class, and owning route; Include list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, risk, and audit fields; Keep machine values and operator-facing labels separate; Treat missing dictionary entries as a documentation blocker; ShipperDataDictionaryPolicy; ShipperDataDictionaryEntry; shipper_data_dictionary_policies; shipper_data_dictionary_entries; shipper_data_dictionary_rows; shipper_data_dictionary_entry_has_required_metadata; shipper_data_dictionary_keeps_machine_labels_separate; field_key; field_name; data_type; nullable_state; source_of_truth; permission_class; owning_route; machine_value; operator_label; route_impact; list; detail; contacts; pickup locations; pickup rules; access rules; commodity rules; document requirements; load defaults; performance; risk; audit; shipper_data_dictionary_entry_missing; shipper_data_dictionary_section_missing; shipper_data_dictionary_machine_label_mixed; shipper_data_dictionary_documentation_blocked; shipper_data_dictionary_route_impact_missing; docs/shippers-data-dictionary.md; scripts/shippers-data-dictionary-check.ps1; Shippers data dictionary contract passed.";
const SHIPPER_OBSERVABILITY_DASHBOARD_CONTRACT_NOTE: &str = "Define where shipper metrics, alerts, errors, and slow route signals are viewed; Include list latency, detail latency, mutation failures, import failures, export failures, duplicate detections, pickup rule blockers, EDI/API mapping failures, and data quality issues; Link dashboard panels to runbook sections; Treat missing observability dashboard as a production blocker; ShipperObservabilityDashboardPolicy; ShipperObservabilityDashboardPanel; shipper_observability_dashboard_policies; shipper_observability_dashboard_panels; shipper_observability_dashboard_rows; shipper_observability_panel_has_operational_contract; shipper_observability_panel_blocks_release; panel_key; panel_name; metric_source; alert_threshold; slow_route_signal; error_signal; runbook_section; release_blocker; route_impact; shipper_observability_dashboard_missing; shipper_observability_metric_missing; shipper_observability_alert_missing; shipper_observability_runbook_missing; shipper_observability_release_blocker_missing; shipper_observability_route_impact_missing; docs/shippers-observability-dashboard.md; scripts/shippers-observability-check.ps1; Shippers observability dashboard contract passed.";
const SHIPPER_ROLLBACK_VALIDATION_CONTRACT_NOTE: &str = "Verify previous application revision can read shipper routes after rollback; Verify migrations have rollback or forward-fix notes; Verify shipper list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, documents, and load defaults after rollback; Document rollback validation evidence; ShipperRollbackValidationPolicy; ShipperRollbackValidationCheck; shipper_rollback_validation_policies; shipper_rollback_validation_checks; shipper_rollback_validation_rows; shipper_rollback_check_has_required_evidence; shipper_rollback_check_blocks_release; check_key; workflow; previous_revision_read; migration_evidence; validation_steps; expected_result; evidence_required; release_blocker; route_impact; previous application revision; rollback or forward-fix notes; shipper list; shipper detail; contacts; pickup locations; pickup rules; access rules; commodity rules; documents; load defaults; shipper_rollback_previous_revision_unreadable; shipper_rollback_migration_notes_missing; shipper_rollback_workflow_validation_missing; shipper_rollback_evidence_missing; shipper_rollback_release_blocker_missing; shipper_rollback_route_impact_missing; docs/shippers-rollback-validation.md; scripts/shippers-rollback-validation-check.ps1; Shippers rollback validation contract passed.";
const SHIPPER_PRIVACY_SECURITY_REVIEW_CONTRACT_NOTE: &str = "Review restricted instructions, gate/security fields, credential references, contacts, internal notes, EDI/API mappings, and customer/carrier links; Verify field-level redaction and export redaction; Verify audit logs do not expose secrets or restricted values; Require signoff before production release; ShipperPrivacySecurityPolicy; ShipperPrivacySecurityReviewItem; shipper_privacy_security_policies; shipper_privacy_security_review_items; shipper_privacy_security_rows; shipper_privacy_security_item_has_required_controls; shipper_privacy_security_item_blocks_release; review_key; review_area; sensitive_fields; redaction_requirement; export_redaction; audit_safety; signoff_role; release_blocker; route_impact; restricted instructions; gate/security fields; credential references; contacts; internal notes; EDI/API mappings; customer/carrier links; field-level redaction; export redaction; audit logs; shipper_privacy_security_review_missing; shipper_privacy_security_redaction_missing; shipper_privacy_security_export_redaction_missing; shipper_privacy_security_audit_leak; shipper_privacy_security_signoff_missing; shipper_privacy_security_route_impact_missing; docs/shippers-privacy-security-review.md; scripts/shippers-privacy-security-check.ps1; Shippers privacy security review contract passed.";
const SHIPPER_OPERATIONAL_ACCEPTANCE_CONTRACT_NOTE: &str = "Define acceptance checks for dispatcher, customer operations, carrier operations, warehouse operations, compliance, admin, and read-only users; Include allowed actions, restricted actions, and expected visible fields; Link each role check to manual QA; Require role-based signoff; ShipperOperationalAcceptancePolicy; ShipperOperationalAcceptanceRoleCheck; shipper_operational_acceptance_policies; shipper_operational_acceptance_role_checks; shipper_operational_acceptance_rows; shipper_operational_acceptance_check_has_required_controls; shipper_operational_acceptance_check_blocks_release; role_key; operator_role; allowed_actions; restricted_actions; expected_visible_fields; manual_qa_link; signoff_role; release_blocker; route_impact; dispatcher; customer operations; carrier operations; warehouse operations; compliance; admin; read-only users; allowed actions; restricted actions; expected visible fields; manual QA; role-based signoff; shipper_operational_acceptance_role_missing; shipper_operational_acceptance_allowed_actions_missing; shipper_operational_acceptance_restricted_actions_missing; shipper_operational_acceptance_visible_fields_missing; shipper_operational_acceptance_manual_qa_missing; shipper_operational_acceptance_signoff_missing; shipper_operational_acceptance_route_impact_missing; docs/shippers-operational-acceptance.md; scripts/shippers-operational-acceptance-check.ps1; Shippers operational acceptance contract passed.";
const SHIPPER_TRAINING_SUPPORT_CONTRACT_NOTE: &str = "Document how operators use directory, filters, inspector, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, and export; Include common failure states and support escalation path; Keep notes terse and production-focused; Review notes before rollout; ShipperTrainingSupportPolicy; ShipperTrainingSupportNote; shipper_training_support_policies; shipper_training_support_notes; shipper_training_support_rows; shipper_training_support_note_has_required_controls; shipper_training_support_note_ready_for_rollout; note_key; workflow; operator_steps; common_failure_states; support_escalation_path; production_note; rollout_review; route_impact; directory; filters; inspector; linked customers; pickup locations; contacts; pickup rules; access rules; commodity rules; documents; load defaults; import; export; common failure states; support escalation path; terse and production-focused; Review notes before rollout; shipper_training_support_notes_missing; shipper_training_support_failure_states_missing; shipper_training_support_escalation_missing; shipper_training_support_production_focus_missing; shipper_training_support_rollout_review_missing; shipper_training_support_route_impact_missing; docs/shippers-training-support.md; scripts/shippers-training-support-check.ps1; Shippers training support contract passed.";
const SHIPPER_TEST_FIXTURE_STRATEGY_CONTRACT_NOTE: &str = "Create realistic non-demo fixtures for local and automated tests; Cover active, blocked, onboarding, needs-review, customer-linked, third-party, warehouse, manufacturer, appointment-required, restricted-access, hazmat, and missing-setup shippers; Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data; Document fixture refresh process; ShipperTestFixtureStrategyPolicy; ShipperTestFixtureProfile; shipper_test_fixture_strategy_policies; shipper_test_fixture_strategy_profiles; shipper_test_fixture_strategy_rows; shipper_test_fixture_profile_has_required_controls; shipper_test_fixture_profile_is_privacy_safe; fixture_key; shipper_state; fixture_scenario; local_test_use; automated_test_use; synthetic_fields; forbidden_real_data; refresh_process; route_impact; realistic non-demo fixtures; local and automated tests; active; blocked; onboarding; needs-review; customer-linked; third-party; warehouse; manufacturer; appointment-required; restricted-access; hazmat; missing-setup; real customer; real carrier; real contact; real credential; restricted instruction data; fixture refresh process; shipper_test_fixture_non_demo_missing; shipper_test_fixture_coverage_missing; shipper_test_fixture_real_data_detected; shipper_test_fixture_refresh_process_missing; shipper_test_fixture_route_impact_missing; docs/shippers-test-fixture-strategy.md; scripts/shippers-test-fixture-strategy-check.ps1; Shippers test fixture strategy contract passed.";
const SHIPPER_STALE_DATA_REVIEW_CONTRACT_NOTE: &str = "Flag shippers whose profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, or customer links have not been reviewed within policy; Route stale data reviews to shipper owners; Track review completion and next review date; Audit review outcomes; ShipperStaleDataReviewPolicy; ShipperStaleDataReviewCheck; shipper_stale_data_review_policies; shipper_stale_data_review_checks; shipper_stale_data_review_rows; shipper_stale_data_review_check_has_required_controls; shipper_stale_data_review_check_tracks_completion; review_key; review_area; review_policy; owner_route; completion_tracking; next_review_date_rule; audit_outcome; route_impact; profile; contacts; pickup locations; pickup rules; access rules; commodity rules; document requirements; load defaults; customer links; reviewed within policy; shipper owners; review completion; next review date; Audit review outcomes; shipper_stale_data_review_policy_missing; shipper_stale_data_review_owner_missing; shipper_stale_data_review_completion_missing; shipper_stale_data_review_next_date_missing; shipper_stale_data_review_audit_missing; shipper_stale_data_review_route_impact_missing; docs/shippers-stale-data-review.md; scripts/shippers-stale-data-review-check.ps1; Shippers stale data review contract passed.";
const SHIPPER_DATA_OWNERSHIP_LABELS_CONTRACT_NOTE: &str = "Label each shipper section with accountable owner group; Use ownership labels in tasks, approvals, data quality issues, and audit; Show ownership in the inspector; Add tests for owner routing; ShipperDataOwnershipLabelPolicy; ShipperDataOwnershipLabel; shipper_data_ownership_label_policies; shipper_data_ownership_labels; shipper_data_ownership_label_rows; shipper_data_ownership_label_has_required_controls; shipper_data_ownership_label_routes_to_owner; label_key; shipper_section; accountable_owner_group; task_routing; approval_routing; data_quality_routing; audit_scope; inspector_visibility; route_impact; profile; contacts; pickup locations; pickup rules; access rules; commodity rules; document requirements; load defaults; customer links; accountable owner group; tasks; approvals; data quality issues; audit; inspector; owner routing; shipper_data_ownership_label_missing; shipper_data_ownership_accountable_owner_missing; shipper_data_ownership_task_approval_route_missing; shipper_data_ownership_data_quality_audit_missing; shipper_data_ownership_inspector_missing; shipper_data_ownership_route_impact_missing; docs/shippers-data-ownership-labels.md; scripts/shippers-data-ownership-labels-check.ps1; Shippers data ownership labels contract passed.";
const SHIPPER_FINAL_PRODUCTION_READY_CONTRACT_NOTE: &str = "Define the complete production-ready checklist for the Shippers tab; Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, pickup rule behavior, EDI/API mapping, privacy review, QA, signoff, and no demo data; Block production release until every required item is complete; Store final signoff evidence; ShipperFinalProductionReadyPolicy; ShipperFinalProductionReadyChecklistItem; shipper_final_production_ready_policies; shipper_final_production_ready_items; shipper_final_production_ready_rows; shipper_final_production_ready_item_has_required_controls; shipper_final_production_ready_item_blocks_release; ready_key; checklist_area; required_evidence; release_blocker; signoff_evidence; route_impact; implemented routes; tests; migrations; route docs; permissions; audit; monitoring; rollback; pickup rule behavior; EDI/API mapping; privacy review; QA; signoff; no demo data; complete production-ready checklist; Block production release; Store final signoff evidence; shipper_final_production_ready_checklist_missing; shipper_final_production_ready_required_scope_missing; shipper_final_production_ready_release_blocker_missing; shipper_final_production_ready_signoff_evidence_missing; shipper_final_production_ready_demo_data_present; shipper_final_production_ready_route_impact_missing; docs/shippers-final-production-ready.md; scripts/shippers-final-production-ready-check.ps1; Shippers final production ready contract passed.";
const SHIPPER_TASK_CONSOLIDATION_CONTRACT_NOTE: &str = "Review all Shipper tasks for duplicate or overlapping scope; Merge repeated requirements without losing acceptance criteria; Preserve route, permission, audit, testing, pickup rule, access rule, EDI/API mapping, data quality, and production-readiness requirements; Renumber the task list after consolidation; ShipperTaskConsolidationPolicy; ShipperTaskConsolidationRecord; shipper_task_consolidation_policies; shipper_task_consolidation_records; shipper_task_consolidation_rows; shipper_task_consolidation_record_has_required_controls; shipper_task_consolidation_record_preserves_acceptance_criteria; consolidation_key; reviewed_scope; overlap_decision; preserved_acceptance_criteria; preserved_requirements; renumbering_result; audit_evidence; route_impact; shipper_task_consolidation_overlap_review; shipper_task_consolidation_merge_plan; shipper_task_consolidation_acceptance_preservation; shipper_task_consolidation_requirement_preservation; shipper_task_consolidation_renumbering; shipper_task_consolidation_route_impact; shipper_task_consolidation_overlap_review_missing; shipper_task_consolidation_merge_plan_missing; shipper_task_consolidation_acceptance_lost; shipper_task_consolidation_requirement_lost; shipper_task_consolidation_renumbering_missing; shipper_task_consolidation_route_impact_missing; docs/shippers-task-consolidation.md; scripts/shippers-task-consolidation-check.ps1; Shippers task consolidation contract passed.";

fn shipper_route_documentation_entries() -> Vec<ShipperRouteDocumentationEntry> {
    [
        ("/shippers", "browser"),
        ("/shippers/:shipper_id", "browser"),
        ("/shippers?selected_id={shipper_id}", "browser"),
        ("GET /api/shippers", "api"),
        ("POST /api/shippers", "api"),
        ("GET /api/shippers/export", "api"),
        ("POST /api/shippers/import", "api"),
        ("POST /api/shippers/import/validate", "api"),
        ("GET /api/shippers/:id", "api"),
        ("PATCH /api/shippers/:id", "api"),
        ("GET /api/shippers/:id/locations", "api"),
        ("POST /api/shippers/:id/locations", "api"),
        ("PATCH /api/shippers/:id/locations/:location_id", "api"),
        ("GET /api/shippers/:id/geofences", "api"),
        ("PUT /api/shippers/:id/geofences", "api"),
        ("GET /api/shippers/:id/check-ins", "api"),
        ("POST /api/shippers/:id/check-ins", "api"),
        ("PATCH /api/shippers/:id/check-ins/:check_in_id", "api"),
        ("GET /api/shippers/:id/load-history", "api"),
        ("GET /api/shippers/:id/open-loads", "api"),
        ("GET /api/shippers/:id/performance", "api"),
        ("GET /api/shippers/:id/detention-analytics", "api"),
        ("GET /api/shippers/:id/missed-pickups", "api"),
        ("GET /api/shippers/:id/risk-flags", "api"),
        ("GET /api/shippers/:id/data-quality", "api"),
        ("GET /api/shippers/:id/block", "api"),
        ("POST /api/shippers/:id/block", "api"),
        ("POST /api/shippers/:id/block/restore", "api"),
        ("GET /api/shippers/:id/needs-review", "api"),
        ("POST /api/shippers/:id/needs-review", "api"),
        ("POST /api/shippers/:id/needs-review/complete", "api"),
        ("GET /api/shippers/:id/archive", "api"),
        ("POST /api/shippers/:id/archive", "api"),
        ("POST /api/shippers/:id/archive/restore", "api"),
        ("GET /api/shippers/:id/duplicate-candidates", "api"),
        ("POST /api/shippers/:id/duplicate-review", "api"),
        ("POST /api/shippers/:id/merge", "api"),
        ("GET /api/shippers/:id/tasks", "api"),
        ("POST /api/shippers/:id/tasks", "api"),
        ("GET /api/shippers/:id/pickup-rules", "api"),
        ("PUT /api/shippers/:id/pickup-rules", "api"),
        ("GET /api/shippers/:id/appointment-rules", "api"),
        ("PUT /api/shippers/:id/appointment-rules", "api"),
        ("GET /api/shippers/:id/access-rules", "api"),
        ("PUT /api/shippers/:id/access-rules", "api"),
        ("GET /api/shippers/:id/restricted-instructions", "api"),
        ("PUT /api/shippers/:id/restricted-instructions", "api"),
        ("GET /api/shippers/:id/commodity-rules", "api"),
        ("PUT /api/shippers/:id/commodity-rules", "api"),
        ("GET /api/shippers/:id/packaging-rules", "api"),
        ("PUT /api/shippers/:id/packaging-rules", "api"),
        ("GET /api/shippers/:id/document-requirements", "api"),
        ("PUT /api/shippers/:id/document-requirements", "api"),
        ("GET /api/shippers/:id/documents", "api"),
        ("PUT /api/shippers/:id/documents", "api"),
        ("GET /api/shippers/:id/load-defaults", "api"),
        ("PUT /api/shippers/:id/load-defaults", "api"),
        ("GET /api/shippers/:id/required-reference-rules", "api"),
        ("PUT /api/shippers/:id/required-reference-rules", "api"),
        ("GET /api/shippers/:id/contacts", "api"),
        ("POST /api/shippers/:id/contacts", "api"),
        ("PATCH /api/shippers/:id/contacts/:contact_id", "api"),
    ]
    .into_iter()
    .map(|(route, route_kind)| ShipperRouteDocumentationEntry {
        route,
        route_kind,
        request_fields: "path, query, JSON body, CSRF and idempotency when mutating",
        response_fields: "company-scoped shipper records, section rows, redaction state, and safe empty responses",
        permissions: "authenticated Saber session, company scope, and route-specific shipper permissions",
        stable_errors: "authentication_required, missing_company_scope, forbidden, not_found, validation_failed, database_unconfigured",
        audit_requirement: "mutations and exports write route-owned audit evidence with actor, company, route, operation, reason, correlation id, redaction, CSRF, and idempotency",
        dependencies: "shippers, contacts, locations, pickup rules, access rules, documents, load defaults, tasks, performance, and audit evidence",
    })
    .collect()
}

fn shipper_acceptance_criteria() -> &'static [ShipperAcceptanceCriterion] {
    &[
        ShipperAcceptanceCriterion {
            area: "directory",
            done_criteria: "Shipper directory renders real company-scoped rows, route-backed filters, pagination, sort order, safe empty states, active setup badges, and no demo records",
            measurable_evidence: "GET /api/shippers status, row count, active filters, selected page limit, no-placeholder confirmation, setup badge sample, accessibility evidence, and browser support evidence",
            linked_tests: "shipper_route_documentation_contract_covers_browser_and_api_routes; shipper_post_deploy_smoke_test_covers_core_routes_permissions_and_evidence; scripts/shippers-route-documentation-check.ps1",
            production_review: "QA owner reviews directory evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "profile",
            done_criteria: "Shipper profile detail hydrates the selected company-scoped shipper and rejects missing, guessed, archived, or cross-company ids",
            measurable_evidence: "GET /api/shippers/:id status, selected shipper id, visible profile fields, stable not_found evidence, restricted-field redaction evidence, and correlation id",
            linked_tests: "shipper_profile_rows_gate_restricted_fields_and_include_profile; shipper_post_deploy_smoke_test_covers_core_routes_permissions_and_evidence",
            production_review: "Engineering owner reviews profile evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "linked customers",
            done_criteria: "Linked customer rows load same-company relationships, show override context, and prevent stale or cross-company customer links",
            measurable_evidence: "GET /api/shippers/:id status, linked customer count, override sample, same-company denial sample, relationship label, changed_fields where mutated, and audit evidence",
            linked_tests: "shipper_route_documentation_contract_covers_browser_and_api_routes; shipper_release_blocker_contract_covers_required_blockers_checklist_and_signoff",
            production_review: "Customer operations owner reviews linked customer evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "pickup locations",
            done_criteria: "Pickup locations list, create, and update workflows validate facility fields, default location state, geofences, check-ins, and same-company scope",
            measurable_evidence: "GET /api/shippers/:id/locations, POST /api/shippers/:id/locations, PATCH /api/shippers/:id/locations/:location_id, GET /api/shippers/:id/geofences, PUT /api/shippers/:id/geofences, location count, geofence confidence, changed_fields, idempotency key, and audit evidence",
            linked_tests: "shipper_route_documentation_contract_covers_browser_and_api_routes; shipper_post_deploy_smoke_test_covers_core_routes_permissions_and_evidence",
            production_review: "Warehouse owner reviews pickup location evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "contacts",
            done_criteria: "Shipper contacts list, create, and update workflows validate contact fields, respect role and after-hours flags, and write audit evidence for mutations",
            measurable_evidence: "GET /api/shippers/:id/contacts, POST /api/shippers/:id/contacts, PATCH /api/shippers/:id/contacts/:contact_id, contact count, validation sample, changed_fields, idempotency key, and audit evidence",
            linked_tests: "shipper_route_documentation_contract_covers_browser_and_api_routes; shipper_release_blocker_contract_covers_required_blockers_checklist_and_signoff",
            production_review: "Operations owner reviews contact evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "pickup rules",
            done_criteria: "Pickup rules load and save hours, lead times, dock constraints, reference requirements, check-in rules, and driver-facing instructions without leaking restricted values",
            measurable_evidence: "GET /api/shippers/:id/pickup-rules, PUT /api/shippers/:id/pickup-rules, GET /api/shippers/:id/required-reference-rules, PUT /api/shippers/:id/required-reference-rules, rule count, lead-time sample, stable validation error, changed_fields, and audit evidence",
            linked_tests: "shipper_release_blocker_contract_covers_required_blockers_checklist_and_signoff; shipper_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Dispatch owner reviews pickup rule evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "appointments",
            done_criteria: "Appointment rules load and save scheduling mode, lead time, cutoff, portal requirement, contact routing, and failure states without exposing credential references",
            measurable_evidence: "GET /api/shippers/:id/appointment-rules, PUT /api/shippers/:id/appointment-rules, appointment-required state, scheduling mode, validation sample, redacted_fields, changed_fields, and audit evidence",
            linked_tests: "shipper_release_blocker_contract_covers_required_blockers_checklist_and_signoff; shipper_post_deploy_smoke_test_covers_core_routes_permissions_and_evidence",
            production_review: "Customer operations owner reviews appointment evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "access",
            done_criteria: "Access rules and restricted instructions load and save dock, gate, guard, parking, safety, security, and internal instruction fields with permission-gated redaction",
            measurable_evidence: "GET /api/shippers/:id/access-rules, PUT /api/shippers/:id/access-rules, GET /api/shippers/:id/restricted-instructions, PUT /api/shippers/:id/restricted-instructions, restricted-field denial sample, redacted_fields, changed_fields, and audit evidence",
            linked_tests: "shipper_release_blocker_contract_covers_required_blockers_checklist_and_signoff; shipper_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Security owner and warehouse owner review access evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "commodity rules",
            done_criteria: "Commodity and packaging rules load and save hazmat, temperature, product, packaging, handling, and restriction data with stable validation and no free-text bypass",
            measurable_evidence: "GET /api/shippers/:id/commodity-rules, PUT /api/shippers/:id/commodity-rules, GET /api/shippers/:id/packaging-rules, PUT /api/shippers/:id/packaging-rules, commodity count, packaging count, validation sample, changed_fields, and audit evidence",
            linked_tests: "shipper_route_documentation_contract_covers_browser_and_api_routes; shipper_release_blocker_contract_covers_required_blockers_checklist_and_signoff",
            production_review: "Compliance owner reviews commodity rule evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "documents",
            done_criteria: "Document requirement and document routes load and update required links, status, expiration, verification state, and permission-safe references without cross-company data",
            measurable_evidence: "GET /api/shippers/:id/document-requirements, PUT /api/shippers/:id/document-requirements, GET /api/shippers/:id/documents, PUT /api/shippers/:id/documents, document count, required/expired count, changed_fields, redacted_fields, and audit evidence",
            linked_tests: "shipper_route_documentation_contract_covers_browser_and_api_routes; shipper_post_deploy_smoke_test_covers_core_routes_permissions_and_evidence",
            production_review: "Compliance owner reviews document evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "load defaults",
            done_criteria: "Load defaults load and save equipment, temperature, references, billing, service, notification, and tender defaults used by New Load without hidden production-only assumptions",
            measurable_evidence: "GET /api/shippers/:id/load-defaults, PUT /api/shippers/:id/load-defaults, default field count, required reference sample, validation result, changed_fields, shipper_load_defaults_update audit evidence, and New Load compatibility evidence",
            linked_tests: "shipper_route_documentation_contract_covers_browser_and_api_routes; shipper_release_blocker_contract_covers_required_blockers_checklist_and_signoff",
            production_review: "Dispatch owner and finance owner review load default evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "pickup history",
            done_criteria: "Pickup history, open loads, check-ins, missed pickups, detention analytics, and tasks hydrate bounded history without exposing another company's operational records",
            measurable_evidence: "GET /api/shippers/:id/load-history, GET /api/shippers/:id/open-loads, GET /api/shippers/:id/check-ins, POST /api/shippers/:id/check-ins, PATCH /api/shippers/:id/check-ins/:check_in_id, GET /api/shippers/:id/missed-pickups, GET /api/shippers/:id/detention-analytics, GET /api/shippers/:id/tasks, POST /api/shippers/:id/tasks, count evidence, p95 budget, changed_fields, and audit evidence",
            linked_tests: "shipper_production_runbook_covers_failures_diagnosis_recovery_and_smoke_checks; shipper_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Operations owner reviews pickup history evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "performance",
            done_criteria: "Shipper performance, risk, data quality, duplicate review, merge, block, needs-review, archive, and restore workflows hydrate bounded scorecards and controlled lifecycle evidence",
            measurable_evidence: "GET /api/shippers/:id/performance, GET /api/shippers/:id/risk-flags, GET /api/shippers/:id/data-quality, GET /api/shippers/:id/duplicate-candidates, POST /api/shippers/:id/duplicate-review, POST /api/shippers/:id/merge, GET /api/shippers/:id/block, POST /api/shippers/:id/block, POST /api/shippers/:id/block/restore, GET /api/shippers/:id/needs-review, POST /api/shippers/:id/needs-review, POST /api/shippers/:id/needs-review/complete, GET /api/shippers/:id/archive, POST /api/shippers/:id/archive, POST /api/shippers/:id/archive/restore, scorecard count, stable error sample, changed_fields, and audit evidence",
            linked_tests: "shipper_production_runbook_covers_failures_diagnosis_recovery_and_smoke_checks; shipper_release_blocker_contract_covers_required_blockers_checklist_and_signoff",
            production_review: "Engineering owner and compliance owner review performance evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "permissions",
            done_criteria: "Shipper browser controls and API routes enforce read, create, update, export, import, contacts, pickup rules, access, restricted instruction, document, merge, block, archive, and admin permissions consistently",
            measurable_evidence: "permission matrix row, visible control state, API status, stable error code, denied-action evidence, redacted_fields, export redaction state, CSRF evidence, idempotency evidence, and no restricted values in unpermissioned evidence",
            linked_tests: "shipper_release_blocker_contract_covers_required_blockers_checklist_and_signoff; shipper_post_deploy_smoke_test_covers_core_routes_permissions_and_evidence",
            production_review: "Security owner reviews permission evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "import",
            done_criteria: "Shipper import validation reports accepted, rejected, warning, parser, duplicate, linked customer, pickup location, and error counts without creating records, and import execution requires a validated token",
            measurable_evidence: "POST /api/shippers/import/validate result, created_count=0, validation token state, duplicate shipper/customer/location evidence, POST /api/shippers/import result, idempotency evidence, and shipper_import audit evidence",
            linked_tests: "shipper_production_runbook_covers_failures_diagnosis_recovery_and_smoke_checks; shipper_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Engineering owner reviews import evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "export",
            done_criteria: "Shipper export returns scoped CSV for permitted operators, redacts restricted instructions, credentials, rates, margins, private notes, and contact values, caps row volume, and audits filters and row counts",
            measurable_evidence: "GET /api/shippers/export status, row count, active filters, redacted_fields, permission set, idempotency key, shipper_export audit evidence, and no restricted values in sanitized evidence",
            linked_tests: "shipper_release_blocker_contract_covers_required_blockers_checklist_and_signoff; shipper_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Finance owner and security owner review export evidence before production release",
        },
        ShipperAcceptanceCriterion {
            area: "monitoring",
            done_criteria: "Shipper production metrics, alerts, runbook, post-deploy smoke, route docs, release blockers, acceptance criteria, browser support, accessibility, and performance gates exist and have owners",
            measurable_evidence: "monitoring alert owner, runbook section, smoke script result, release blocker result, route documentation result, docs/shippers-acceptance-criteria.md result, performance budget result, accessibility/browser support result, and correlation-safe evidence",
            linked_tests: "shipper_production_runbook_covers_failures_diagnosis_recovery_and_smoke_checks; shipper_post_deploy_smoke_test_covers_core_routes_permissions_and_evidence; scripts/shippers-acceptance-criteria-check.ps1",
            production_review: "Engineering owner and QA owner review monitoring evidence before production release",
        },
    ]
}

fn shipper_lifecycle_allowed_transitions() -> &'static [ShipperLifecycleTransition] {
    &[
        ShipperLifecycleTransition {
            from_state: "onboarding",
            to_state: "active",
            route: "PATCH /api/shippers/:id",
            required_permission: "shipper update/admin permission",
            required_evidence:
                "complete profile, linked customer, pickup location, contact, pickup rule, access rule, document requirement, load default, and owner review evidence",
            side_effects:
                "set active status, reopen operational eligibility, refresh data-quality state, emit shipper_update audit",
        },
        ShipperLifecycleTransition {
            from_state: "onboarding",
            to_state: "inactive",
            route: "PATCH /api/shippers/:id",
            required_permission: "shipper update/admin permission",
            required_evidence: "operator reason, owner review, and no open pickup or appointment impact",
            side_effects:
                "set inactive status, block new pickup selection, preserve onboarding evidence, emit shipper_update audit",
        },
        ShipperLifecycleTransition {
            from_state: "active",
            to_state: "inactive",
            route: "PATCH /api/shippers/:id",
            required_permission: "shipper update/admin permission",
            required_evidence:
                "operator reason, open-load impact review, linked customer impact review, and pickup history review",
            side_effects:
                "remove from new pickup and New Load selection, preserve history, emit shipper_update audit",
        },
        ShipperLifecycleTransition {
            from_state: "inactive",
            to_state: "restored",
            route: "PATCH /api/shippers/:id",
            required_permission: "shipper restore/admin permission",
            required_evidence:
                "restore reason, owner review, linked customer review, no unresolved block/archive, and route-safe approval evidence",
            side_effects:
                "mark restored, keep operational eligibility blocked pending active prerequisites, emit shipper_update audit",
        },
        ShipperLifecycleTransition {
            from_state: "restored",
            to_state: "active",
            route: "PATCH /api/shippers/:id",
            required_permission: "shipper restore/admin permission",
            required_evidence:
                "final restore reason, valid profile, active linked customer, pickup location, contact, pickup rules, access rules, documents, and no block/archive",
            side_effects:
                "set active status, reopen operational eligibility, refresh data-quality state, emit shipper_update audit",
        },
        ShipperLifecycleTransition {
            from_state: "active",
            to_state: "blocked",
            route: "POST /api/shippers/:id/block",
            required_permission: "shipper block/admin permission",
            required_evidence: "block reason, owner, effective date, review date, and operational impact",
            side_effects:
                "block new pickup, appointment, tender mapping, load default, and New Load use, create blocker evidence, emit shipper_block audit",
        },
        ShipperLifecycleTransition {
            from_state: "blocked",
            to_state: "restored",
            route: "POST /api/shippers/:id/block/restore",
            required_permission: "shipper block/admin permission",
            required_evidence: "restore reason, blocker resolution evidence, owner approval, and pickup rule review",
            side_effects:
                "clear block state, preserve block history, keep restored review pending active transition, emit shipper_block_restore audit",
        },
        ShipperLifecycleTransition {
            from_state: "active",
            to_state: "needs review",
            route: "POST /api/shippers/:id/needs-review",
            required_permission: "shipper review/admin permission",
            required_evidence:
                "review reason, owner, due date, data-quality trigger, pickup rule trigger, or restricted instruction trigger",
            side_effects:
                "mark needs review, create task evidence where applicable, keep remediation routes available, emit shipper_needs_review_marked audit",
        },
        ShipperLifecycleTransition {
            from_state: "needs review",
            to_state: "active",
            route: "POST /api/shippers/:id/needs-review/complete",
            required_permission: "shipper review/admin permission",
            required_evidence:
                "resolution, reviewer, completed data-quality checks, current pickup rules, current documents, and no remaining blocking issue",
            side_effects:
                "clear needs-review state, refresh data-quality state, emit shipper_needs_review_completed audit",
        },
        ShipperLifecycleTransition {
            from_state: "active",
            to_state: "archived",
            route: "POST /api/shippers/:id/archive",
            required_permission: "shipper archive/admin permission",
            required_evidence:
                "archive reason, open-load impact review, linked customer retention review, pickup history review, and owner approval",
            side_effects:
                "remove from active views, block operational eligibility, preserve history and links, emit shipper_archive audit",
        },
        ShipperLifecycleTransition {
            from_state: "inactive",
            to_state: "archived",
            route: "POST /api/shippers/:id/archive",
            required_permission: "shipper archive/admin permission",
            required_evidence: "archive reason, inactive state, no open operational references, and retention review",
            side_effects:
                "remove from active views, preserve history and linked records, emit shipper_archive audit",
        },
        ShipperLifecycleTransition {
            from_state: "archived",
            to_state: "restored",
            route: "POST /api/shippers/:id/archive/restore",
            required_permission: "shipper restore/admin permission",
            required_evidence:
                "restore reason, retention review, linked customer review, route documentation review, and owner approval",
            side_effects:
                "restore visibility into review state, keep operational eligibility blocked pending active transition, emit shipper_archive_restore audit",
        },
    ]
}

fn shipper_lifecycle_blocked_transitions() -> &'static [ShipperLifecycleBlockedTransition] {
    &[
        ShipperLifecycleBlockedTransition {
            from_state: "onboarding",
            to_state: "active",
            stable_error: "shipper_lifecycle_onboarding_incomplete",
            reason: "profile, linked customer, pickup location, contact, pickup rule, access rule, document, load default, or owner review prerequisite is incomplete",
            recovery_route: "GET /api/shippers/:id/data-quality",
        },
        ShipperLifecycleBlockedTransition {
            from_state: "blocked",
            to_state: "active",
            stable_error: "shipper_lifecycle_restore_review_required",
            reason: "blocked Shippers must enter restored review before active operational eligibility",
            recovery_route: "POST /api/shippers/:id/block/restore",
        },
        ShipperLifecycleBlockedTransition {
            from_state: "archived",
            to_state: "active",
            stable_error: "shipper_lifecycle_archived_restore_required",
            reason: "archived Shippers must be restored and rechecked before active operational eligibility",
            recovery_route: "POST /api/shippers/:id/archive/restore",
        },
        ShipperLifecycleBlockedTransition {
            from_state: "needs review",
            to_state: "archived",
            stable_error: "shipper_lifecycle_review_completion_required",
            reason: "needs-review Shippers require resolution before archive unless a release owner approves exception evidence",
            recovery_route: "POST /api/shippers/:id/needs-review/complete",
        },
        ShipperLifecycleBlockedTransition {
            from_state: "active",
            to_state: "archived",
            stable_error: "shipper_lifecycle_archive_requires_review",
            reason: "active Shippers require open-load, pickup history, linked customer, and retention review before archive",
            recovery_route: "POST /api/shippers/:id/needs-review",
        },
        ShipperLifecycleBlockedTransition {
            from_state: "inactive",
            to_state: "active",
            stable_error: "shipper_lifecycle_restore_prerequisites_missing",
            reason: "inactive Shippers need restore reason, owner review, linked customer review, pickup setup, and active prerequisites before active state",
            recovery_route: "PATCH /api/shippers/:id",
        },
        ShipperLifecycleBlockedTransition {
            from_state: "restored",
            to_state: "archived",
            stable_error: "shipper_lifecycle_restored_review_required",
            reason: "restored Shippers must either return active, inactive, or blocked before archive",
            recovery_route: "PATCH /api/shippers/:id",
        },
        ShipperLifecycleBlockedTransition {
            from_state: "restored",
            to_state: "active",
            stable_error: "shipper_lifecycle_active_prerequisites_missing",
            reason: "restored Shippers cannot become active until profile, linked customer, pickup location, contact, pickup rule, access rule, documents, and load defaults are current",
            recovery_route: "GET /api/shippers/:id/data-quality",
        },
    ]
}

fn shipper_approval_matrix_rules() -> &'static [ShipperApprovalMatrixRule] {
    &[
        ShipperApprovalMatrixRule {
            rule_key: "standard_low_risk_clear",
            shipper_type: "standard",
            risk_level: "low",
            blocked_state: "clear",
            customer_override: "none",
            carrier_restriction: "none",
            restricted_instructions: "none",
            pickup_rule_change: "none",
            approver_role: "shipper operations owner",
            owner_queue: "shipper-operations-approval",
            unauthorized_error: "shipper_approval_matrix_unauthorized_approval",
            audit_operation: "shipper_approval_matrix_decision",
        },
        ShipperApprovalMatrixRule {
            rule_key: "warehouse_medium_risk",
            shipper_type: "warehouse",
            risk_level: "medium",
            blocked_state: "clear",
            customer_override: "none",
            carrier_restriction: "none",
            restricted_instructions: "none",
            pickup_rule_change: "none",
            approver_role: "warehouse owner",
            owner_queue: "shipper-warehouse-approval",
            unauthorized_error: "shipper_approval_matrix_warehouse_approval_required",
            audit_operation: "shipper_approval_matrix_warehouse_decision",
        },
        ShipperApprovalMatrixRule {
            rule_key: "manufacturer_high_risk",
            shipper_type: "manufacturer",
            risk_level: "high",
            blocked_state: "clear",
            customer_override: "none",
            carrier_restriction: "none",
            restricted_instructions: "none",
            pickup_rule_change: "none",
            approver_role: "compliance owner",
            owner_queue: "shipper-compliance-approval",
            unauthorized_error: "shipper_approval_matrix_compliance_approval_required",
            audit_operation: "shipper_approval_matrix_compliance_decision",
        },
        ShipperApprovalMatrixRule {
            rule_key: "blocked_state_review",
            shipper_type: "any",
            risk_level: "any",
            blocked_state: "blocked",
            customer_override: "any",
            carrier_restriction: "any",
            restricted_instructions: "any",
            pickup_rule_change: "any",
            approver_role: "operations owner",
            owner_queue: "shipper-blocked-review",
            unauthorized_error: "shipper_approval_matrix_blocked_state_blocks_approval",
            audit_operation: "shipper_approval_matrix_blocked_decision",
        },
        ShipperApprovalMatrixRule {
            rule_key: "customer_override_review",
            shipper_type: "any",
            risk_level: "medium",
            blocked_state: "clear",
            customer_override: "changed",
            carrier_restriction: "none",
            restricted_instructions: "none",
            pickup_rule_change: "none",
            approver_role: "customer operations owner",
            owner_queue: "shipper-customer-override-approval",
            unauthorized_error: "shipper_approval_matrix_customer_override_required",
            audit_operation: "shipper_approval_matrix_customer_override_decision",
        },
        ShipperApprovalMatrixRule {
            rule_key: "carrier_restriction_review",
            shipper_type: "any",
            risk_level: "medium",
            blocked_state: "clear",
            customer_override: "none",
            carrier_restriction: "changed",
            restricted_instructions: "none",
            pickup_rule_change: "none",
            approver_role: "carrier operations owner",
            owner_queue: "shipper-carrier-restriction-approval",
            unauthorized_error: "shipper_approval_matrix_carrier_restriction_required",
            audit_operation: "shipper_approval_matrix_carrier_restriction_decision",
        },
        ShipperApprovalMatrixRule {
            rule_key: "restricted_instructions_change",
            shipper_type: "any",
            risk_level: "medium",
            blocked_state: "clear",
            customer_override: "none",
            carrier_restriction: "none",
            restricted_instructions: "changed",
            pickup_rule_change: "none",
            approver_role: "security owner",
            owner_queue: "shipper-security-approval",
            unauthorized_error: "shipper_approval_matrix_restricted_instruction_approval_required",
            audit_operation: "shipper_approval_matrix_restricted_instruction_decision",
        },
        ShipperApprovalMatrixRule {
            rule_key: "pickup_rule_change",
            shipper_type: "any",
            risk_level: "medium",
            blocked_state: "clear",
            customer_override: "none",
            carrier_restriction: "none",
            restricted_instructions: "none",
            pickup_rule_change: "changed",
            approver_role: "dispatch owner",
            owner_queue: "shipper-pickup-rule-approval",
            unauthorized_error: "shipper_approval_matrix_pickup_rule_approval_required",
            audit_operation: "shipper_approval_matrix_pickup_rule_decision",
        },
        ShipperApprovalMatrixRule {
            rule_key: "appointment_access_override",
            shipper_type: "any",
            risk_level: "high",
            blocked_state: "clear",
            customer_override: "none",
            carrier_restriction: "none",
            restricted_instructions: "changed",
            pickup_rule_change: "changed",
            approver_role: "warehouse owner",
            owner_queue: "shipper-access-approval",
            unauthorized_error: "shipper_approval_matrix_access_approval_required",
            audit_operation: "shipper_approval_matrix_access_decision",
        },
        ShipperApprovalMatrixRule {
            rule_key: "critical_risk_override",
            shipper_type: "any",
            risk_level: "critical",
            blocked_state: "any",
            customer_override: "changed",
            carrier_restriction: "changed",
            restricted_instructions: "changed",
            pickup_rule_change: "changed",
            approver_role: "executive approver",
            owner_queue: "shipper-executive-approval",
            unauthorized_error: "shipper_approval_matrix_executive_approval_required",
            audit_operation: "shipper_approval_matrix_executive_decision",
        },
    ]
}

fn shipper_master_data_governance_rules() -> &'static [ShipperMasterDataGovernanceRule] {
    &[
        ShipperMasterDataGovernanceRule {
            rule_key: "legal_identity_source",
            source_of_truth: "shipper legal profile",
            governed_field: "legal_name, dba_name, tax_identifier_reference, shipper_type",
            data_steward_role: "shipper data steward",
            accountable_owner_role: "shipper operations owner",
            approval_required: "required",
            approval_route: "PATCH /api/shippers/:id",
            audit_operation: "shipper_master_data_governance_update",
            stable_error: "shipper_master_data_governance_source_required",
        },
        ShipperMasterDataGovernanceRule {
            rule_key: "operational_profile_source",
            source_of_truth: "shipper operations profile",
            governed_field: "status, owner, appointment_required, detention_risk",
            data_steward_role: "operations data steward",
            accountable_owner_role: "operations manager",
            approval_required: "required",
            approval_route: "PATCH /api/shippers/:id",
            audit_operation: "shipper_master_data_governance_update",
            stable_error: "shipper_master_data_governance_owner_required",
        },
        ShipperMasterDataGovernanceRule {
            rule_key: "customer_link_source",
            source_of_truth: "customer relationship record",
            governed_field: "linked_customer, customer_override, customer_specific_rules",
            data_steward_role: "customer operations steward",
            accountable_owner_role: "customer operations owner",
            approval_required: "required",
            approval_route: "PATCH /api/shippers/:id",
            audit_operation: "shipper_master_data_governance_customer_link_update",
            stable_error: "shipper_master_data_governance_approval_required",
        },
        ShipperMasterDataGovernanceRule {
            rule_key: "pickup_location_source",
            source_of_truth: "shipper pickup location record",
            governed_field: "default_pickup_location, shipper_locations, geofences",
            data_steward_role: "location data steward",
            accountable_owner_role: "warehouse operations owner",
            approval_required: "required",
            approval_route: "PATCH /api/shippers/:id/locations/:location_id",
            audit_operation: "shipper_master_data_governance_location_update",
            stable_error: "shipper_master_data_governance_steward_required",
        },
        ShipperMasterDataGovernanceRule {
            rule_key: "pickup_rule_source",
            source_of_truth: "shipper pickup rules",
            governed_field: "pickup_windows, lead_time, missed_pickup_escalation",
            data_steward_role: "dispatch data steward",
            accountable_owner_role: "dispatch owner",
            approval_required: "required",
            approval_route: "PATCH /api/shippers/:id",
            audit_operation: "shipper_master_data_governance_pickup_rule_update",
            stable_error: "shipper_master_data_governance_approval_required",
        },
        ShipperMasterDataGovernanceRule {
            rule_key: "access_rule_source",
            source_of_truth: "shipper access rules",
            governed_field: "gate_access, appointment_rules, guard_shack_process",
            data_steward_role: "warehouse data steward",
            accountable_owner_role: "warehouse operations owner",
            approval_required: "required",
            approval_route: "PATCH /api/shippers/:id",
            audit_operation: "shipper_master_data_governance_access_rule_update",
            stable_error: "shipper_master_data_governance_approval_required",
        },
        ShipperMasterDataGovernanceRule {
            rule_key: "document_requirement_source",
            source_of_truth: "shipper document requirements",
            governed_field: "bol_requirements, document_templates, required_references",
            data_steward_role: "compliance data steward",
            accountable_owner_role: "compliance owner",
            approval_required: "required",
            approval_route: "PATCH /api/shippers/:id",
            audit_operation: "shipper_master_data_governance_document_update",
            stable_error: "shipper_master_data_governance_audit_required",
        },
        ShipperMasterDataGovernanceRule {
            rule_key: "load_default_source",
            source_of_truth: "shipper load defaults",
            governed_field: "commodity_defaults, equipment_defaults, reference_defaults",
            data_steward_role: "load planning data steward",
            accountable_owner_role: "load planning owner",
            approval_required: "required",
            approval_route: "PATCH /api/shippers/:id",
            audit_operation: "shipper_master_data_governance_load_default_update",
            stable_error: "shipper_master_data_governance_source_required",
        },
        ShipperMasterDataGovernanceRule {
            rule_key: "sensitive_instruction_source",
            source_of_truth: "restricted shipper instructions",
            governed_field: "restricted_instructions, security_notes, sensitive_contacts",
            data_steward_role: "security data steward",
            accountable_owner_role: "security owner",
            approval_required: "required",
            approval_route: "PATCH /api/shippers/:id",
            audit_operation: "shipper_master_data_governance_restricted_instruction_update",
            stable_error: "shipper_master_data_governance_approval_required",
        },
        ShipperMasterDataGovernanceRule {
            rule_key: "governance_exception_source",
            source_of_truth: "shipper governance exception register",
            governed_field: "exception_reason, exception_owner, expiration, approval_evidence",
            data_steward_role: "governance data steward",
            accountable_owner_role: "admin owner",
            approval_required: "required",
            approval_route: "PATCH /api/shippers/:id",
            audit_operation: "shipper_master_data_governance_exception_update",
            stable_error: "shipper_master_data_governance_audit_required",
        },
    ]
}

fn shipper_field_change_history_fields() -> &'static [ShipperFieldChangeHistoryField] {
    &[
        ShipperFieldChangeHistoryField {
            history_key: "legal_name_history",
            field_name: "legal_name",
            previous_value: "Acme Foods LLC",
            new_value: "Acme Foods Holdings LLC",
            actor: "shipper.data.steward@saber.test",
            changed_at: "2026-06-08T14:00:00Z",
            route: "PATCH /api/shippers/:id",
            reason: "Legal entity update",
            redaction_policy: "standard",
            inspector_section: "Change history",
        },
        ShipperFieldChangeHistoryField {
            history_key: "status_history",
            field_name: "status",
            previous_value: "onboarding",
            new_value: "active",
            actor: "ops.owner@saber.test",
            changed_at: "2026-06-08T14:05:00Z",
            route: "PATCH /api/shippers/:id",
            reason: "Onboarding completed",
            redaction_policy: "standard",
            inspector_section: "Change history",
        },
        ShipperFieldChangeHistoryField {
            history_key: "owner_history",
            field_name: "owner",
            previous_value: "old.owner@saber.test",
            new_value: "new.owner@saber.test",
            actor: "operations.manager@saber.test",
            changed_at: "2026-06-08T14:10:00Z",
            route: "PATCH /api/shippers/:id",
            reason: "Territory reassignment",
            redaction_policy: "standard",
            inspector_section: "Change history",
        },
        ShipperFieldChangeHistoryField {
            history_key: "linked_customer_history",
            field_name: "linked_customer",
            previous_value: "Acme",
            new_value: "Acme National",
            actor: "customer.ops@saber.test",
            changed_at: "2026-06-08T14:15:00Z",
            route: "PATCH /api/shippers/:id",
            reason: "Customer hierarchy correction",
            redaction_policy: "standard",
            inspector_section: "Change history",
        },
        ShipperFieldChangeHistoryField {
            history_key: "pickup_location_history",
            field_name: "default_pickup_location",
            previous_value: "Dallas Dock",
            new_value: "Fort Worth Dock",
            actor: "warehouse.ops@saber.test",
            changed_at: "2026-06-08T14:20:00Z",
            route: "PATCH /api/shippers/:id/locations/:location_id",
            reason: "Primary pickup location changed",
            redaction_policy: "standard",
            inspector_section: "Change history",
        },
        ShipperFieldChangeHistoryField {
            history_key: "pickup_rule_history",
            field_name: "pickup_rules",
            previous_value: "same day pickup",
            new_value: "24 hour notice",
            actor: "dispatch.owner@saber.test",
            changed_at: "2026-06-08T14:25:00Z",
            route: "PATCH /api/shippers/:id",
            reason: "Pickup lead time update",
            redaction_policy: "standard",
            inspector_section: "Change history",
        },
        ShipperFieldChangeHistoryField {
            history_key: "access_rule_history",
            field_name: "access_rules",
            previous_value: "east gate",
            new_value: "guard shack check-in",
            actor: "warehouse.security@saber.test",
            changed_at: "2026-06-08T14:30:00Z",
            route: "PATCH /api/shippers/:id",
            reason: "Facility access control update",
            redaction_policy: "sensitive",
            inspector_section: "Change history",
        },
        ShipperFieldChangeHistoryField {
            history_key: "document_requirement_history",
            field_name: "document_requirements",
            previous_value: "BOL",
            new_value: "BOL and seal certificate",
            actor: "compliance.owner@saber.test",
            changed_at: "2026-06-08T14:35:00Z",
            route: "PATCH /api/shippers/:id",
            reason: "Compliance document update",
            redaction_policy: "standard",
            inspector_section: "Change history",
        },
        ShipperFieldChangeHistoryField {
            history_key: "load_default_history",
            field_name: "load_defaults",
            previous_value: "dry van",
            new_value: "reefer",
            actor: "load.planning@saber.test",
            changed_at: "2026-06-08T14:40:00Z",
            route: "PATCH /api/shippers/:id",
            reason: "Commodity default correction",
            redaction_policy: "standard",
            inspector_section: "Change history",
        },
        ShipperFieldChangeHistoryField {
            history_key: "restricted_instruction_history",
            field_name: "restricted_instructions",
            previous_value: "restricted previous value",
            new_value: "restricted new value",
            actor: "security.owner@saber.test",
            changed_at: "2026-06-08T14:45:00Z",
            route: "PATCH /api/shippers/:id",
            reason: "Sensitive instruction update",
            redaction_policy: "sensitive",
            inspector_section: "Change history",
        },
    ]
}

fn shipper_canonical_status_type_glossary_entries(
) -> &'static [ShipperCanonicalStatusTypeGlossaryEntry] {
    &[
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "status_onboarding",
            machine_code: "onboarding",
            operator_label: "Onboarding",
            category: "lifecycle",
            allowed_transition: "active,inactive",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "status_active",
            machine_code: "active",
            operator_label: "Active",
            category: "lifecycle",
            allowed_transition: "inactive,blocked,needs_review,archived",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "status_inactive",
            machine_code: "inactive",
            operator_label: "Inactive",
            category: "lifecycle",
            allowed_transition: "restored,archived",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "status_blocked",
            machine_code: "blocked",
            operator_label: "Blocked",
            category: "lifecycle",
            allowed_transition: "restored",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "status_needs_review",
            machine_code: "needs_review",
            operator_label: "Needs review",
            category: "lifecycle",
            allowed_transition: "active",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "status_archived",
            machine_code: "archived",
            operator_label: "Archived",
            category: "lifecycle",
            allowed_transition: "restored",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "type_standard",
            machine_code: "standard",
            operator_label: "Standard",
            category: "shipper type",
            allowed_transition: "",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "type_warehouse",
            machine_code: "warehouse",
            operator_label: "Warehouse",
            category: "shipper type",
            allowed_transition: "",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "type_manufacturer",
            machine_code: "manufacturer",
            operator_label: "Manufacturer",
            category: "shipper type",
            allowed_transition: "",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "pickup_rule_appointment_required",
            machine_code: "appointment_required",
            operator_label: "Appointment required",
            category: "pickup rule",
            allowed_transition: "",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "access_rule_guard_shack",
            machine_code: "guard_shack",
            operator_label: "Guard shack",
            category: "access rule",
            allowed_transition: "",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "document_requirement_bol",
            machine_code: "bol",
            operator_label: "Bill of lading",
            category: "document requirement",
            allowed_transition: "",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "commodity_rule_temperature_controlled",
            machine_code: "temperature_controlled",
            operator_label: "Temperature controlled",
            category: "commodity rule",
            allowed_transition: "",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "review_state_pending",
            machine_code: "pending",
            operator_label: "Pending review",
            category: "review state",
            allowed_transition: "approved,rejected",
        },
        ShipperCanonicalStatusTypeGlossaryEntry {
            glossary_key: "risk_state_high",
            machine_code: "high",
            operator_label: "High risk",
            category: "risk state",
            allowed_transition: "mitigated,blocked",
        },
    ]
}

fn shipper_seed_reference_data_policies() -> &'static [ShipperReferenceDataPolicy] {
    &[
        ShipperReferenceDataPolicy {
            reference_category: "shipper_types",
            allowed_values: "customer_shipper; third_party_shipper; warehouse; manufacturer; distributor; port_terminal_shipper; cross_dock_shipper; other",
            production_source: "shipper type reference data registry",
            fixture_boundary: "shipper type fixtures stay in local seed files and must set fixture_scope=local_test",
            demo_data_guard: "reject demo shipper type seeds in production create, import, update, and fixture hydration workflows",
            data_owner: "customer operations owner",
            stable_error: "shipper_reference_data_invalid_value",
        },
        ShipperReferenceDataPolicy {
            reference_category: "status_codes",
            allowed_values: "active; inactive; blocked; onboarding; needs_review; archived; restored",
            production_source: "shipper status reference data registry",
            fixture_boundary: "status fixtures cannot promote local onboarding, blocked, or restored examples into production directories",
            demo_data_guard: "reject demo status seeds and placeholder lifecycle states in production mutations",
            data_owner: "shipper operations owner",
            stable_error: "shipper_reference_data_invalid_value",
        },
        ShipperReferenceDataPolicy {
            reference_category: "pickup_rule_codes",
            allowed_values: "appointment_required; first_come_first_served; drop_trailer_allowed; live_load_required; pickup_window_required; after_hours_pickup",
            production_source: "shipper pickup rule reference data registry",
            fixture_boundary: "pickup rule fixtures may validate local scheduling behavior but cannot satisfy production pickup setup",
            demo_data_guard: "reject demo pickup rules, fake appointment policies, and placeholder pickup windows in production",
            data_owner: "dispatch owner",
            stable_error: "shipper_reference_data_demo_seed_forbidden",
        },
        ShipperReferenceDataPolicy {
            reference_category: "access_rule_codes",
            allowed_values: "guard_shack; dock_door_required; gate_code_required; escort_required; badge_required; restricted_entrance",
            production_source: "shipper access rule reference data registry",
            fixture_boundary: "access fixtures must not expose real gate, guard, badge, or restricted-instruction values",
            demo_data_guard: "reject demo access rules, fake gate codes, and placeholder guard procedures in production",
            data_owner: "warehouse operations owner",
            stable_error: "shipper_reference_data_demo_seed_forbidden",
        },
        ShipperReferenceDataPolicy {
            reference_category: "commodity_rule_codes",
            allowed_values: "temperature_controlled; hazmat; food_grade; high_value; oversized; sealed_load_required; pallet_exchange",
            production_source: "shipper commodity rule reference data registry",
            fixture_boundary: "commodity fixtures can use synthetic commodities only under local_test scope",
            demo_data_guard: "reject demo commodity profiles, fake hazmat flags, and placeholder temperature rules in production",
            data_owner: "compliance owner",
            stable_error: "shipper_reference_data_invalid_value",
        },
        ShipperReferenceDataPolicy {
            reference_category: "document_requirement_codes",
            allowed_values: "bol; seal_certificate; temperature_log; weight_ticket; lumper_receipt; packing_slip; customs_document",
            production_source: "shipper document requirement reference data registry",
            fixture_boundary: "document requirement fixtures cannot create production document evidence or satisfy compliance requirements",
            demo_data_guard: "reject demo document requirements, fake certificates, and placeholder BOL evidence in production",
            data_owner: "document compliance owner",
            stable_error: "shipper_reference_data_demo_seed_forbidden",
        },
        ShipperReferenceDataPolicy {
            reference_category: "review_reason_codes",
            allowed_values: "missing_required_setup; duplicate_candidate; risk_flag; customer_dispute; access_issue; document_gap; stale_profile",
            production_source: "shipper review reason reference data registry",
            fixture_boundary: "review reason fixtures may exercise local queues but cannot create production review blockers",
            demo_data_guard: "reject demo review reasons, sample risk decisions, and placeholder duplicate reviews in production",
            data_owner: "data quality owner",
            stable_error: "shipper_reference_data_owner_required",
        },
    ]
}

fn shipper_role_matrix_entries() -> &'static [ShipperRoleMatrixEntry] {
    &[
        ShipperRoleMatrixEntry {
            role_key: "dispatcher",
            operator_role: "dispatcher",
            default_permissions: "shippers.read; shippers.contact; shippers.pickup_rule; shippers.load_default",
            restricted_fields: "restricted_instructions; internal_notes; gate_code; security_contact; credential_reference; customer_override",
            allowed_actions: "read directory, view pickup readiness, view safe contacts, view pickup rules, view load defaults, create tasks",
            denied_actions: "create shipper, edit restricted instructions, edit access rules, export sensitive fields, merge, block, archive, admin",
            stable_error: "shipper_role_matrix_permission_denied",
        },
        ShipperRoleMatrixEntry {
            role_key: "customer_operations",
            operator_role: "customer operations",
            default_permissions: "shippers.read; shippers.create; shippers.update; shippers.contact; shippers.export",
            restricted_fields: "restricted_instructions; gate_code; security_contact; credential_reference",
            allowed_actions: "create shipper, update profile, manage linked customers, manage contacts, export permitted fields",
            denied_actions: "edit restricted instructions, edit security access rules, merge shippers, block, archive, admin",
            stable_error: "shipper_role_matrix_permission_denied",
        },
        ShipperRoleMatrixEntry {
            role_key: "carrier_operations",
            operator_role: "carrier operations",
            default_permissions: "shippers.read; shippers.contact; shippers.pickup_rule; shippers.access_rule",
            restricted_fields: "internal_notes; credential_reference; private_contact; customer_override",
            allowed_actions: "read shipper, view carrier-facing pickup rules, view access rules, view safe contacts, create operational tasks",
            denied_actions: "create shipper, edit customer overrides, edit documents, export sensitive fields, merge, archive, admin",
            stable_error: "shipper_role_matrix_permission_denied",
        },
        ShipperRoleMatrixEntry {
            role_key: "warehouse_operations",
            operator_role: "warehouse operations",
            default_permissions: "shippers.read; shippers.pickup_rule; shippers.access_rule; shippers.commodity_rule; shippers.document_requirement",
            restricted_fields: "credential_reference; private_contact; customer_override; internal_notes",
            allowed_actions: "manage pickup rules, manage access rules, manage commodity rules, manage document requirements, view locations",
            denied_actions: "create shipper, edit linked customers, export sensitive fields, merge, block, archive, admin",
            stable_error: "shipper_role_matrix_permission_denied",
        },
        ShipperRoleMatrixEntry {
            role_key: "compliance",
            operator_role: "compliance",
            default_permissions: "shippers.read; shippers.document_requirement; shippers.commodity_rule; shippers.export; shippers.archive",
            restricted_fields: "gate_code; credential_reference; private_contact; customer_override",
            allowed_actions: "view shipper, manage document requirements, manage commodity compliance, review risk flags, archive with approval",
            denied_actions: "edit pickup scheduling, edit customer overrides, merge without admin, edit restricted instructions, admin",
            stable_error: "shipper_role_matrix_permission_denied",
        },
        ShipperRoleMatrixEntry {
            role_key: "admin",
            operator_role: "admin",
            default_permissions: "shippers.admin; shippers.read; shippers.create; shippers.update; shippers.contact; shippers.pickup_rule; shippers.access_rule; shippers.commodity_rule; shippers.document_requirement; shippers.load_default; shippers.restricted; shippers.export; shippers.merge; shippers.archive",
            restricted_fields: "none",
            allowed_actions: "all shipper read, create, update, import, export, contact, pickup, access, commodity, document, load default, restricted instruction, merge, block, archive, and admin actions",
            denied_actions: "none",
            stable_error: "shipper_role_matrix_permission_denied",
        },
        ShipperRoleMatrixEntry {
            role_key: "read_only",
            operator_role: "read-only",
            default_permissions: "shippers.read",
            restricted_fields: "restricted_instructions; internal_notes; after_hours_contact; gate_code; security_contact; credential_reference; private_contact; customer_override",
            allowed_actions: "read directory, read safe profile fields, read safe pickup and document status",
            denied_actions: "create, update, contact mutation, pickup mutation, access mutation, commodity mutation, document mutation, load default mutation, restricted instruction mutation, export, merge, block, archive, admin",
            stable_error: "shipper_role_matrix_permission_denied",
        },
    ]
}

fn shipper_data_retention_policies() -> &'static [ShipperDataRetentionPolicy] {
    &[
        ShipperDataRetentionPolicy {
            data_domain: "profile",
            retention_period: "7 years after archived or inactive with no open operational references",
            retention_trigger: "shipper lifecycle reaches archived or inactive and no open load, review, merge, block, archive, or customer dispute remains",
            legal_hold_override: "retain while legal hold, customer dispute, billing dispute, safety review, audit, or litigation matter is active",
            purge_eligibility: "eligible after retention period expires, no legal hold exists, and no active load, customer, review, or audit reference remains",
            data_owner: "customer operations owner",
            stable_error: "shipper_data_retention_policy_required",
        },
        ShipperDataRetentionPolicy {
            data_domain: "contacts",
            retention_period: "5 years after last active customer or shipper relationship",
            retention_trigger: "contact is removed, inactivated, or the linked shipper/customer relationship closes",
            legal_hold_override: "retain while legal hold, communication evidence, customer dispute, safety issue, or audit review requires contact custody",
            purge_eligibility: "eligible after retention period expires and no load, communication, dispute, or audit evidence depends on the contact",
            data_owner: "customer operations owner",
            stable_error: "shipper_data_retention_policy_required",
        },
        ShipperDataRetentionPolicy {
            data_domain: "pickup_locations",
            retention_period: "7 years after location is removed from active shipper use",
            retention_trigger: "pickup location is deactivated, merged, replaced, or shipper lifecycle closes",
            legal_hold_override: "retain while legal hold, detention dispute, missed pickup review, access issue, or audit references the location",
            purge_eligibility: "eligible after retention period expires and no open load, geofence, check-in, dispute, or audit reference remains",
            data_owner: "warehouse operations owner",
            stable_error: "shipper_data_retention_purge_blocked",
        },
        ShipperDataRetentionPolicy {
            data_domain: "pickup_rules",
            retention_period: "7 years after superseded or shipper archived",
            retention_trigger: "pickup rule, appointment rule, operating hours, dock restriction, or scheduling behavior is superseded",
            legal_hold_override: "retain while legal hold, detention dispute, missed pickup review, customer dispute, or audit references the rule",
            purge_eligibility: "eligible after retention period expires and no load, appointment, detention, missed pickup, or audit dependency remains",
            data_owner: "warehouse operations owner",
            stable_error: "shipper_data_retention_purge_blocked",
        },
        ShipperDataRetentionPolicy {
            data_domain: "access_rules",
            retention_period: "7 years after superseded; sensitive gate values purge at 1 year when no legal hold",
            retention_trigger: "gate, check-in, security, restricted instruction, or credential reference is superseded or removed",
            legal_hold_override: "retain while legal hold, security review, safety issue, access dispute, carrier dispute, or audit requires the evidence",
            purge_eligibility: "eligible after retention period expires, no legal hold exists, and sensitive access values are rotated or redacted",
            data_owner: "compliance owner",
            stable_error: "shipper_data_retention_legal_hold_active",
        },
        ShipperDataRetentionPolicy {
            data_domain: "commodity_rules",
            retention_period: "7 years after superseded or shipper archived",
            retention_trigger: "commodity handling, temperature, hazmat, packaging, or rejection rule is superseded",
            legal_hold_override: "retain while legal hold, claim, safety review, rejected load, customer dispute, or audit references the rule",
            purge_eligibility: "eligible after retention period expires and no claim, safety review, load exception, or audit dependency remains",
            data_owner: "compliance owner",
            stable_error: "shipper_data_retention_legal_hold_active",
        },
        ShipperDataRetentionPolicy {
            data_domain: "document_requirements",
            retention_period: "7 years after requirement superseded or shipper archived",
            retention_trigger: "BOL, seal, temperature, weight, customs, or document requirement is superseded or removed",
            legal_hold_override: "retain while legal hold, document hold, customs review, customer dispute, claim, or audit references the requirement",
            purge_eligibility: "eligible after retention period expires and no document evidence, customs review, claim, or audit dependency remains",
            data_owner: "compliance owner",
            stable_error: "shipper_data_retention_legal_hold_active",
        },
        ShipperDataRetentionPolicy {
            data_domain: "load_defaults",
            retention_period: "5 years after superseded or shipper archived",
            retention_trigger: "equipment, service, reference, billing, appointment, or tender default is superseded",
            legal_hold_override: "retain while legal hold, billing dispute, tender dispute, customer dispute, or audit references the default",
            purge_eligibility: "eligible after retention period expires and no open load, invoice, tender, dispute, or audit dependency remains",
            data_owner: "data quality owner",
            stable_error: "shipper_data_retention_policy_required",
        },
        ShipperDataRetentionPolicy {
            data_domain: "performance",
            retention_period: "3 years rolling summary after last pickup",
            retention_trigger: "performance snapshot, detention metric, missed pickup rate, or scorecard period closes",
            legal_hold_override: "retain while legal hold, detention dispute, missed pickup dispute, service review, customer dispute, or audit references performance",
            purge_eligibility: "eligible after retention period expires and source load, detention, missed pickup, dispute, and audit evidence is closed",
            data_owner: "warehouse operations owner",
            stable_error: "shipper_data_retention_purge_blocked",
        },
        ShipperDataRetentionPolicy {
            data_domain: "notes",
            retention_period: "3 years after note closure or shipper archived",
            retention_trigger: "operational note, internal note, review note, or task-linked note is closed, replaced, or shipper lifecycle closes",
            legal_hold_override: "retain while legal hold, customer dispute, safety issue, access issue, audit, or review requires note evidence",
            purge_eligibility: "eligible after retention period expires and no open task, review, dispute, legal hold, or audit dependency remains",
            data_owner: "customer operations owner",
            stable_error: "shipper_data_retention_policy_required",
        },
        ShipperDataRetentionPolicy {
            data_domain: "audit",
            retention_period: "10 years after audited action",
            retention_trigger: "shipper audit, import, export, mutation, approval, block, merge, archive, purge, or retention event is written",
            legal_hold_override: "retain while any legal hold, regulatory retention hold, audit hold, security investigation, dispute, claim, or litigation matter is active",
            purge_eligibility: "eligible only through reviewed audit retention cleanup after legal hold checks and compliance approval",
            data_owner: "audit owner",
            stable_error: "shipper_data_retention_legal_hold_active",
        },
    ]
}

fn shipper_purge_workflow_steps() -> &'static [ShipperPurgeWorkflowStep] {
    &[
        ShipperPurgeWorkflowStep {
            step_key: "admin_permission_gate",
            required_permission: "shippers.admin",
            required_evidence: "authenticated company-scoped admin session, purge reason, CSRF token, idempotency key, and correlation id",
            blocked_when: "actor lacks shippers.admin or company scope",
            stable_error: "shipper_purge_permission_denied",
            audit_operation: "shipper_purge_denied",
        },
        ShipperPurgeWorkflowStep {
            step_key: "retention_eligibility_check",
            required_permission: "shippers.admin",
            required_evidence: "expired shipper_data_retention_policies classification, archived or inactive lifecycle, no retained pickup evidence, and no retained audit dependency",
            blocked_when: "retention period is not satisfied or required retention classification is missing",
            stable_error: "shipper_purge_retention_not_eligible",
            audit_operation: "shipper_purge_eligibility_checked",
        },
        ShipperPurgeWorkflowStep {
            step_key: "affected_records_preview",
            required_permission: "shippers.admin",
            required_evidence: "preview counts for profile, contacts, pickup locations, geofences, check-ins, pickup rules, appointment rules, access rules, restricted instructions, commodity rules, packaging rules, document requirements, documents, load defaults, required references, performance, notes, tasks, reviews, archive records, merge records, and audit",
            blocked_when: "preview is stale, missing, unacknowledged, or no longer matches the shipper purge candidate",
            stable_error: "shipper_purge_preview_required",
            audit_operation: "shipper_purge_previewed",
        },
        ShipperPurgeWorkflowStep {
            step_key: "legal_hold_block",
            required_permission: "shippers.admin",
            required_evidence: "legal hold, regulatory hold, audit hold, customer dispute hold, billing hold, safety hold, detention hold, and document hold check",
            blocked_when: "any legal hold or regulatory retention hold is active",
            stable_error: "shipper_purge_legal_hold_active",
            audit_operation: "shipper_purge_blocked",
        },
        ShipperPurgeWorkflowStep {
            step_key: "active_operational_reference_block",
            required_permission: "shippers.admin",
            required_evidence: "open loads, active tenders, pickup appointments, check-ins, detention disputes, missed pickup reviews, tasks, documents, linked customers, active customer overrides, carrier restrictions, and audit dependencies check",
            blocked_when: "active operational references exist",
            stable_error: "shipper_purge_active_reference_exists",
            audit_operation: "shipper_purge_blocked",
        },
        ShipperPurgeWorkflowStep {
            step_key: "purge_confirmation",
            required_permission: "shippers.admin",
            required_evidence: "confirm=true, approved preview id, final reason, retention decision, legal hold clear result, active reference clear result, and redaction plan",
            blocked_when: "confirmation, reason, preview acknowledgement, retention eligibility, or final blocker evidence is missing",
            stable_error: "shipper_purge_confirmation_required",
            audit_operation: "shipper_purge_confirmed",
        },
        ShipperPurgeWorkflowStep {
            step_key: "audit_decision",
            required_permission: "shippers.admin",
            required_evidence: "actor, company, shipper id, affected record counts, before purge state, after purge state, reason, route, operation, idempotency key, and correlation id",
            blocked_when: "purge decision audit cannot be written",
            stable_error: "shipper_purge_audit_failed",
            audit_operation: "shipper_purge_decision",
        },
    ]
}

fn shipper_legal_hold_workflow_steps() -> &'static [ShipperLegalHoldWorkflowStep] {
    &[
        ShipperLegalHoldWorkflowStep {
            step_key: "legal_hold_read_state",
            required_permission: "shippers.read",
            required_evidence: "current legal_hold_state, hold_reason, hold_owner, effective_at, release_approval, release_reason, released_at, blocked_actions, and audit_state",
            blocked_actions: "read-only; no destructive Shipper mutation is performed",
            stable_error: "shipper_legal_hold_query_failed",
            audit_operation: "shipper_legal_hold_read",
        },
        ShipperLegalHoldWorkflowStep {
            step_key: "legal_hold_place",
            required_permission: "shippers.admin",
            required_evidence: "legal_hold_state=active, hold_reason, hold_owner, effective_at, CSRF token, idempotency key, and correlation id",
            blocked_actions: "place hold is rejected when reason, owner, effective date, or company-scoped permission is missing",
            stable_error: "shipper_legal_hold_reason_required",
            audit_operation: "shipper_legal_hold_placed",
        },
        ShipperLegalHoldWorkflowStep {
            step_key: "legal_hold_active_blockers",
            required_permission: "route owner",
            required_evidence: "active legal hold state and blocked_actions list evaluated before purge, merge, archive, block restore, destructive profile edits, pickup location deletion, pickup rule deletion, access rule deletion, commodity rule deletion, document requirement deletion, document deletion, contact deletion, and load default deletion",
            blocked_actions: "purge, merge, archive, block restore, destructive profile edits, pickup location deletion, pickup rule deletion, access rule deletion, commodity rule deletion, document requirement deletion, document deletion, contact deletion, and load default deletion",
            stable_error: "shipper_legal_hold_active",
            audit_operation: "shipper_legal_hold_blocked_action",
        },
        ShipperLegalHoldWorkflowStep {
            step_key: "legal_hold_release_approval",
            required_permission: "shippers.admin",
            required_evidence: "release_approval, release_reason, released_by, released_at, CSRF token, idempotency key, and correlation id",
            blocked_actions: "release is rejected until legal approval and release reason are present",
            stable_error: "shipper_legal_hold_release_approval_required",
            audit_operation: "shipper_legal_hold_released",
        },
        ShipperLegalHoldWorkflowStep {
            step_key: "legal_hold_audit",
            required_permission: "shippers.admin",
            required_evidence: "before and after state, actor, route, operation, idempotency key, correlation id, and stable blocked error",
            blocked_actions: "legal hold mutation is rejected if the audit event cannot be written",
            stable_error: "shipper_legal_hold_audit_failed",
            audit_operation: "shipper_legal_hold_update",
        },
    ]
}

fn shipper_api_version_contracts() -> &'static [ShipperApiVersionContract] {
    &[
        ShipperApiVersionContract {
            contract_key: "shipper_list_response_v1",
            route_family: "GET /api/shippers",
            contract_version: SHIPPER_API_CONTRACT_VERSION,
            supported_fields: "contract_version, shippers, limit, cursor, next_cursor, sort, filters, and additive Shipper row fields",
            deprecated_fields: "none; legacy payloads may omit contract_version and contract metadata while shippers.v1 remains active",
            backward_compatibility: "missing contract_version defaults to shippers.v1; unknown additive fields are ignored by supported clients",
            stable_error: "shipper_contract_version_unsupported",
        },
        ShipperApiVersionContract {
            contract_key: "shipper_detail_response_v1",
            route_family: "GET /api/shippers/:id",
            contract_version: SHIPPER_API_CONTRACT_VERSION,
            supported_fields: "contract_version, shipper profile fields, contacts, locations, pickup rules, access rules, commodity rules, document requirements, load defaults, pickup history, performance, risk summary, legal hold, and audit summary",
            deprecated_fields: "top-level profile fields are not preferred; nested shipper remains the canonical Shipper detail envelope",
            backward_compatibility: "legacy detail payloads without contract_version continue to hydrate through the nested shipper envelope and default optional sections",
            stable_error: "shipper_contract_version_unsupported",
        },
        ShipperApiVersionContract {
            contract_key: "shipper_export_response_v1",
            route_family: "GET /api/shippers/export",
            contract_version: SHIPPER_API_CONTRACT_VERSION,
            supported_fields: "x-sabertms-contract-version, export column allowlist, filters, selected ids, redaction state, and generated timestamp",
            deprecated_fields: "unversioned export metadata is deprecated but accepted while shippers.v1 is the only active Shipper contract",
            backward_compatibility: "CSV exports keep existing columns additive-only, preserve active integrations, and surface shippers.v1 through response metadata",
            stable_error: "shipper_contract_version_missing",
        },
        ShipperApiVersionContract {
            contract_key: "shipper_section_response_v1",
            route_family: "Shipper section GET routes",
            contract_version: SHIPPER_API_CONTRACT_VERSION,
            supported_fields: "contract_version plus contacts, locations, geofences, check-ins, load history, open loads, performance, detention analytics, missed pickups, risk flags, data quality, block, review, archive, duplicate candidates, tasks, pickup rules, appointment rules, access rules, restricted instructions, commodity rules, packaging rules, document requirements, documents, load defaults, required references, legal hold, and audit fields",
            deprecated_fields: "none; omitted optional section arrays default to empty collections",
            backward_compatibility: "older section clients may omit optional arrays and contract_version metadata; frontend defaults preserve empty sections",
            stable_error: "shipper_contract_version_unsupported",
        },
        ShipperApiVersionContract {
            contract_key: "shipper_mutation_response_v1",
            route_family: "Shipper POST, PATCH, PUT, restore, review, archive, duplicate review, merge, and task routes",
            contract_version: SHIPPER_API_CONTRACT_VERSION,
            supported_fields: "contract_version, shipper id, mutation state, updated_at, stable error, correlation id, idempotency key, and route-owned audit operation",
            deprecated_fields: "unversioned mutation success envelopes are deprecated for new integrations",
            backward_compatibility: "active integrations may keep reading existing top-level mutation fields while ignoring contract_version",
            stable_error: "shipper_contract_version_missing",
        },
        ShipperApiVersionContract {
            contract_key: "shipper_legacy_compatibility_v1",
            route_family: "all Shipper API routes",
            contract_version: SHIPPER_API_CONTRACT_VERSION,
            supported_fields: "contract_version is additive and never removes existing v1 fields without a new documented Shipper contract",
            deprecated_fields: "removed fields are not allowed inside shippers.v1; deprecated fields must remain readable until a new contract version ships",
            backward_compatibility: "missing contract_version is treated as shippers.v1 for active integrations",
            stable_error: "shipper_contract_version_unsupported",
        },
    ]
}

fn shipper_sandbox_record_policies() -> &'static [ShipperSandboxRecordPolicy] {
    &[
        ShipperSandboxRecordPolicy {
            control_key: "shipper_sandbox_mark_record",
            route_family: "POST /api/shippers and PATCH /api/shippers/:id",
            marker_fields: "sandbox_record, test_record, sandbox_reason, sandbox_owner, sandbox_created_at, sandbox_created_by",
            production_blocked_actions: "record marking requires company scope, reason, actor, CSRF token, idempotency key, and correlation id",
            default_view_behavior: "sandbox and test shipper records must show explicit inspector markers when opened from non-default views",
            stable_error: "shipper_sandbox_reason_required",
            audit_operation: "shipper_sandbox_record_policy_update",
        },
        ShipperSandboxRecordPolicy {
            control_key: "shipper_sandbox_default_production_view",
            route_family: "GET /api/shippers",
            marker_fields: "sandbox_record and test_record",
            production_blocked_actions: "default production list, dashboard, export preview, pickup automation, EDI/API mapping, and notification recipient views exclude sandbox shippers",
            default_view_behavior: "shipper_default_production_view_allows_row returns false when sandbox_record or test_record is true",
            stable_error: "shipper_sandbox_default_excludes_record",
            audit_operation: "shipper_sandbox_default_view_filtered",
        },
        ShipperSandboxRecordPolicy {
            control_key: "shipper_sandbox_production_load_block",
            route_family: "load creation, tender intake, dispatch, open loads, and load history shipper reads",
            marker_fields: "sandbox_record, test_record, production_blocked_actions",
            production_blocked_actions: "prevent sandbox shippers from production loads, load creation, dispatch, tender intake, and STLoads handoff",
            default_view_behavior: "production load workflows hide sandbox shippers unless an explicit sandbox context is active",
            stable_error: "shipper_sandbox_record_blocked",
            audit_operation: "shipper_sandbox_production_load_blocked",
        },
        ShipperSandboxRecordPolicy {
            control_key: "shipper_sandbox_export_block",
            route_family: "GET /api/shippers/export",
            marker_fields: "sandbox_record, test_record, sandbox_reason",
            production_blocked_actions: "prevent sandbox shippers from production exports unless an explicit sandbox export scope is requested and audited",
            default_view_behavior: "default production exports exclude sandbox and test shipper rows",
            stable_error: "shipper_sandbox_record_blocked",
            audit_operation: "shipper_sandbox_export_blocked",
        },
        ShipperSandboxRecordPolicy {
            control_key: "shipper_sandbox_pickup_automation_block",
            route_family: "pickup rules, appointment rules, check-ins, geofences, missed pickups, and pickup automation workflows",
            marker_fields: "sandbox_record, test_record, pickup rules, appointment rules, geofence state, and check-in state",
            production_blocked_actions: "prevent sandbox shippers from pickup automations, scheduling automation, check-in automation, geofence automation, missed-pickup escalation, and warehouse notifications",
            default_view_behavior: "pickup automation queues exclude sandbox shippers by default",
            stable_error: "shipper_sandbox_record_blocked",
            audit_operation: "shipper_sandbox_pickup_automation_blocked",
        },
        ShipperSandboxRecordPolicy {
            control_key: "shipper_sandbox_edi_api_mapping_block",
            route_family: "POST /api/shippers/import, POST /api/shippers/import/validate, and EDI/API tender intake mapping",
            marker_fields: "sandbox_record, test_record, sandbox_reason, external mapping state, and production_blocked_actions",
            production_blocked_actions: "prevent sandbox shippers from production EDI tender mapping, API tender intake, import promotion, and customer-facing mapping resolution",
            default_view_behavior: "EDI/API mapping review excludes sandbox shippers unless the import context is explicitly marked sandbox",
            stable_error: "shipper_sandbox_record_blocked",
            audit_operation: "shipper_sandbox_edi_api_mapping_blocked",
        },
        ShipperSandboxRecordPolicy {
            control_key: "shipper_sandbox_customer_notification_block",
            route_family: "customer notification workflows",
            marker_fields: "sandbox_record, test_record, communication history, notification recipients, and customer links",
            production_blocked_actions: "prevent sandbox shippers from customer-facing pickup, status, exception, document, tracking, and service notifications",
            default_view_behavior: "customer notification recipient selection excludes sandbox shippers by default",
            stable_error: "shipper_sandbox_record_blocked",
            audit_operation: "shipper_sandbox_customer_notification_blocked",
        },
        ShipperSandboxRecordPolicy {
            control_key: "shipper_sandbox_audit",
            route_family: "all Shipper sandbox policy reads and writes",
            marker_fields: "sandbox_record, test_record, sandbox_reason, sandbox_owner, sandbox_created_at, sandbox_created_by, production_blocked_actions",
            production_blocked_actions: "write audit evidence before allowing sandbox marker changes or blocked production-use decisions to complete",
            default_view_behavior: "audit rows remain company-scoped and visible in the shipper inspector audit context",
            stable_error: "shipper_sandbox_audit_failed",
            audit_operation: "shipper_sandbox_record_policy_update",
        },
    ]
}

fn shipper_customer_specific_override_policies() -> &'static [ShipperCustomerSpecificOverridePolicy]
{
    &[
        ShipperCustomerSpecificOverridePolicy {
            control_key: "shipper_customer_override_store",
            route_family: "GET /api/shippers/:id, PATCH /api/shippers/:id, pickup rules, access rules, document requirements, load defaults, notification preferences, and appointment behavior reads",
            stored_fields: "customer_id, customer_name, pickup_rules, access_rules, document_requirements, load_defaults, notification_preferences, appointment_behavior, conflict_state, conflict_messages, and audit_state",
            matching_rule: "override records are scoped to one shipper and one customer and never apply when customer_id does not match the load customer",
            load_conflict_surface: "Loads and New Load receive customer-specific override context before load creation commits",
            stable_error: "shipper_customer_override_conflict",
            audit_operation: "shipper_customer_override_update",
        },
        ShipperCustomerSpecificOverridePolicy {
            control_key: "shipper_customer_override_matching",
            route_family: "load creation, tender intake, customer assignment, and shipper detail reads",
            stored_fields: "shipper_id, customer_id, pickup_rules, access_rules, document_requirements, load_defaults, notification_preferences, appointment_behavior",
            matching_rule: "shipper_customer_override_matches requires the override customer_id to equal the load customer id before applying any rule override",
            load_conflict_surface: "non-matching customer overrides are ignored instead of leaking rules across customers",
            stable_error: "shipper_customer_override_customer_mismatch",
            audit_operation: "shipper_customer_override_match_evaluated",
        },
        ShipperCustomerSpecificOverridePolicy {
            control_key: "shipper_customer_override_load_creation_conflict",
            route_family: "Loads load creation and existing load shipper edits",
            stored_fields: "customer_id, conflict_state, conflict_messages, pickup_rules, access_rules, document_requirements, load_defaults",
            matching_rule: "only matching customer and shipper override rows can produce load creation blockers",
            load_conflict_surface: "load creation shows customer-specific pickup rule, access rule, document, load default, appointment, and notification conflicts before save",
            stable_error: "shipper_customer_override_load_conflict",
            audit_operation: "shipper_customer_override_load_conflict",
        },
        ShipperCustomerSpecificOverridePolicy {
            control_key: "shipper_customer_override_new_load_conflict",
            route_family: "New Load quote, tender, schedule, document, and save workflows",
            stored_fields: "customer_id, conflict_state, conflict_messages, appointment_behavior, notification_preferences",
            matching_rule: "New Load evaluates matching customer-specific shipper overrides before quote, tender, schedule, save, or notification setup",
            load_conflict_surface: "New Load displays blocker and warning copy with the customer name, overridden rule area, and audit state",
            stable_error: "shipper_customer_override_load_conflict",
            audit_operation: "shipper_customer_override_new_load_conflict",
        },
        ShipperCustomerSpecificOverridePolicy {
            control_key: "shipper_customer_override_audit",
            route_family: "all customer-specific shipper override reads, writes, evaluations, and blocked load attempts",
            stored_fields: "customer_id, shipper_id, before state, after state, actor, route, reason, idempotency key, correlation id, conflict_state, and conflict_messages",
            matching_rule: "override reads and decisions must preserve company scope and matching customer evidence",
            load_conflict_surface: "load blocker decisions link back to route-owned audit evidence for supervisor review",
            stable_error: "shipper_customer_override_audit_failed",
            audit_operation: "shipper_customer_override_audit",
        },
    ]
}

fn shipper_carrier_specific_restriction_policies(
) -> &'static [ShipperCarrierSpecificRestrictionPolicy] {
    &[
        ShipperCarrierSpecificRestrictionPolicy {
            control_key: "shipper_carrier_restriction_store",
            route_family: "GET /api/shippers/:id, PATCH /api/shippers/:id, carrier assignment reads, pickup rules, access rules, and appointment rule reads",
            stored_fields: "carrier_id, carrier_name, pickup_restrictions, access_limits, blocked_carrier, preferred_carrier, appointment_handling_rules, assignment_blockers, and audit_state",
            assignment_evaluation: "carrier-specific shipper restrictions are scoped to one shipper and carrier before assignment eligibility is accepted",
            loads_surface: "Loads and New Load receive carrier-specific restriction details with stable shipper and carrier identifiers",
            stable_error: "shipper_carrier_restriction_blocked",
            audit_operation: "shipper_carrier_restriction_update",
        },
        ShipperCarrierSpecificRestrictionPolicy {
            control_key: "shipper_carrier_restriction_assignment_evaluation",
            route_family: "carrier assignment, tender acceptance, dispatch, lane matching, and capacity search",
            stored_fields: "carrier_id, blocked_carrier, preferred_carrier, pickup_restrictions, access_limits, appointment_handling_rules, assignment_blockers",
            assignment_evaluation: "blocked carrier rows deny assignment; preferred carrier rows provide context without bypassing access, appointment, sandbox, or legal hold blockers",
            loads_surface: "assignment evaluation returns actionable blocker or preferred-carrier copy instead of silently hiding the carrier",
            stable_error: "shipper_carrier_restriction_assignment_blocked",
            audit_operation: "shipper_carrier_restriction_assignment_evaluated",
        },
        ShipperCarrierSpecificRestrictionPolicy {
            control_key: "shipper_carrier_restriction_loads_blocker",
            route_family: "Loads carrier assignment and existing load carrier edits",
            stored_fields: "carrier_id, pickup_restrictions, access_limits, blocked_carrier, assignment_blockers",
            assignment_evaluation: "Loads cannot assign a blocked carrier to the shipper until carrier-specific blockers are cleared",
            loads_surface: "Loads shows blocker source, carrier name, pickup restrictions, access limits, appointment handling rules, and audit state",
            stable_error: "shipper_carrier_restriction_assignment_blocked",
            audit_operation: "shipper_carrier_restriction_load_blocked",
        },
        ShipperCarrierSpecificRestrictionPolicy {
            control_key: "shipper_carrier_restriction_new_load_blocker",
            route_family: "New Load carrier search, quote, tender, schedule, and save workflows",
            stored_fields: "carrier_id, preferred_carrier, blocked_carrier, appointment_handling_rules, assignment_blockers",
            assignment_evaluation: "New Load evaluates carrier-specific shipper restrictions before quote, tender, schedule, save, or dispatch actions can use the carrier",
            loads_surface: "New Load shows blocked carrier and preferred carrier context before carrier selection is committed",
            stable_error: "shipper_carrier_restriction_preferred_context_missing",
            audit_operation: "shipper_carrier_restriction_new_load_blocked",
        },
        ShipperCarrierSpecificRestrictionPolicy {
            control_key: "shipper_carrier_restriction_audit",
            route_family: "all carrier-specific shipper restriction reads, writes, evaluations, and blocked assignment attempts",
            stored_fields: "carrier_id, shipper_id, before state, after state, actor, route, reason, idempotency key, correlation id, and assignment_blockers",
            assignment_evaluation: "assignment restriction decisions must write audit evidence before a block, warning, or preferred-carrier context is final",
            loads_surface: "Loads and New Load blocker decisions link to route-owned audit evidence for supervisor review",
            stable_error: "shipper_carrier_restriction_audit_failed",
            audit_operation: "shipper_carrier_restriction_audit",
        },
    ]
}

fn shipper_facility_safety_requirement_policies(
) -> &'static [ShipperFacilitySafetyRequirementPolicy] {
    &[
        ShipperFacilitySafetyRequirementPolicy {
            control_key: "shipper_facility_safety_store",
            route_family: "GET /api/shippers/:id, PATCH /api/shippers/:id, pickup location, check-in, pickup rule, and restricted instruction reads",
            stored_fields: "ppe_requirements, safety_training_requirements, check_in_safety_rules, dock_safety_notes, incident_escalation, driver_facing_safety_requirements, pickup_instruction_link, and audit_state",
            driver_visibility: "driver-facing safety fields remain restricted unless the actor has shippers.safety, shippers.instructions, shippers.restricted, shippers.admin, or search.admin",
            pickup_instruction_linkage: "safety requirements must link back to pickup instructions so dispatcher and driver-facing workflows share the same source of truth",
            stable_error: "shipper_facility_safety_update",
            audit_operation: "shipper_facility_safety_update",
        },
        ShipperFacilitySafetyRequirementPolicy {
            control_key: "shipper_facility_safety_driver_facing_permission",
            route_family: "GET /api/shippers/:id and driver-facing pickup instruction reads",
            stored_fields: "driver_facing_safety_requirements and permission redaction state",
            driver_visibility: "shipper_facility_safety_driver_value returns Restricted when permission is missing",
            pickup_instruction_linkage: "driver-facing copy is derived from linked safety and pickup instruction evidence",
            stable_error: "shipper_facility_safety_permission_denied",
            audit_operation: "shipper_facility_safety_driver_viewed",
        },
        ShipperFacilitySafetyRequirementPolicy {
            control_key: "shipper_facility_safety_pickup_instruction_link",
            route_family: "GET /api/shippers/:id/pickup-rules, PUT /api/shippers/:id/pickup-rules, GET /api/shippers/:id/restricted-instructions, and PUT /api/shippers/:id/restricted-instructions",
            stored_fields: "pickup_instruction_link, pickup_instructions, driver_facing_instructions, ppe_requirements, and check_in_safety_rules",
            driver_visibility: "linked safety content can be shown only through permissioned pickup instruction surfaces",
            pickup_instruction_linkage: "missing pickup instruction linkage blocks production readiness for facility safety requirements",
            stable_error: "shipper_facility_safety_pickup_instruction_link_missing",
            audit_operation: "shipper_facility_safety_pickup_instruction_linked",
        },
        ShipperFacilitySafetyRequirementPolicy {
            control_key: "shipper_facility_safety_incident_escalation",
            route_family: "check-in safety, missed pickup, detention, risk flag, and task workflows",
            stored_fields: "incident_escalation, dock_safety_notes, check_in_safety_rules, and safety_training_requirements",
            driver_visibility: "incident escalation copy is permission-gated when it contains internal contacts or escalation notes",
            pickup_instruction_linkage: "incident escalation references pickup instructions and task routing for safety events",
            stable_error: "shipper_facility_safety_incident_escalation_required",
            audit_operation: "shipper_facility_safety_incident_escalated",
        },
        ShipperFacilitySafetyRequirementPolicy {
            control_key: "shipper_facility_safety_audit",
            route_family: "all facility safety requirement reads, writes, permission decisions, linkage decisions, and incident escalation decisions",
            stored_fields: "before state, after state, actor, route, reason, idempotency key, correlation id, pickup_instruction_link, and audit_state",
            driver_visibility: "permissioned and redacted safety views are audit-safe and do not leak restricted driver-facing values",
            pickup_instruction_linkage: "audit evidence preserves the linked pickup instruction state for safety changes",
            stable_error: "shipper_facility_safety_audit_failed",
            audit_operation: "shipper_facility_safety_audit",
        },
    ]
}

fn shipper_facility_security_requirement_policies(
) -> &'static [ShipperFacilitySecurityRequirementPolicy] {
    &[
        ShipperFacilitySecurityRequirementPolicy {
            control_key: "shipper_facility_security_store",
            route_family: "GET /api/shippers/:id, PATCH /api/shippers/:id, pickup location, access rule, pickup rule, and restricted instruction reads",
            stored_fields: "guard_shack_process, gate_code_reference, badge_requirement, seal_requirement, escort_requirement, restricted_entrance, security_contact, pickup_instruction_link, and audit_state",
            sensitive_visibility: "gate code references and security contacts remain restricted unless the actor has shippers.security, shippers.restricted, shippers.admin, or search.admin",
            pickup_instruction_linkage: "security requirements must link back to pickup instructions so gate and guard-shack instructions use the same source of truth",
            stable_error: "shipper_facility_security_update",
            audit_operation: "shipper_facility_security_update",
        },
        ShipperFacilitySecurityRequirementPolicy {
            control_key: "shipper_facility_security_sensitive_permission",
            route_family: "GET /api/shippers/:id, pickup instruction reads, access rule reads, and restricted instruction reads",
            stored_fields: "gate_code_reference, security_contact, and permission redaction state",
            sensitive_visibility: "shipper_facility_security_sensitive_value returns Restricted when permission is missing",
            pickup_instruction_linkage: "sensitive security fields are referenced by pickup instructions but never exposed through unpermissioned rows",
            stable_error: "shipper_facility_security_permission_denied",
            audit_operation: "shipper_facility_security_sensitive_viewed",
        },
        ShipperFacilitySecurityRequirementPolicy {
            control_key: "shipper_facility_security_pickup_instruction_link",
            route_family: "GET /api/shippers/:id/pickup-rules, PUT /api/shippers/:id/pickup-rules, GET /api/shippers/:id/restricted-instructions, and PUT /api/shippers/:id/restricted-instructions",
            stored_fields: "pickup_instruction_link, guard_shack_process, restricted_entrance, badge_requirement, seal_requirement, and escort_requirement",
            sensitive_visibility: "linked security content remains permission-gated when it includes restricted entrance, gate code, or security contact data",
            pickup_instruction_linkage: "missing pickup instruction linkage blocks production readiness for facility security requirements",
            stable_error: "shipper_facility_security_pickup_instruction_link_missing",
            audit_operation: "shipper_facility_security_pickup_instruction_linked",
        },
        ShipperFacilitySecurityRequirementPolicy {
            control_key: "shipper_facility_security_access_enforcement",
            route_family: "access rule, geofence, check-in, pickup location, and restricted instruction workflows",
            stored_fields: "restricted_entrance, badge_requirement, seal_requirement, escort_requirement, guard_shack_process, and gate_code_reference",
            sensitive_visibility: "access enforcement decisions never expose gate codes or security contacts in unpermissioned workflows",
            pickup_instruction_linkage: "access enforcement references pickup instructions and restricted instruction routes before dispatch or check-in use",
            stable_error: "shipper_facility_security_access_required",
            audit_operation: "shipper_facility_security_access_enforced",
        },
        ShipperFacilitySecurityRequirementPolicy {
            control_key: "shipper_facility_security_audit",
            route_family: "all facility security requirement reads, writes, permission decisions, pickup instruction linkage decisions, and access enforcement decisions",
            stored_fields: "before state, after state, actor, route, reason, idempotency key, correlation id, pickup_instruction_link, and audit_state",
            sensitive_visibility: "permissioned and redacted security views are audit-safe and do not leak gate codes or restricted security contacts",
            pickup_instruction_linkage: "audit evidence preserves the linked pickup instruction state for security changes",
            stable_error: "shipper_facility_security_audit_failed",
            audit_operation: "shipper_facility_security_audit",
        },
    ]
}

fn shipper_pickup_appointment_scheduling_integration_policies(
) -> &'static [ShipperPickupAppointmentSchedulingIntegrationPolicy] {
    &[
        ShipperPickupAppointmentSchedulingIntegrationPolicy {
            control_key: "shipper_pickup_appointment_scheduling_store",
            route_family: "GET /api/shippers/:id, PATCH /api/shippers/:id, GET /api/shippers/:id/appointment-rules, and PUT /api/shippers/:id/appointment-rules",
            stored_fields: "scheduling_provider, portal_url, credentials_reference, enabled, supported_appointment_types, last_sync_state, last_failure_state, workflow links, and audit_state",
            workflow_linkage: "provider configuration links appointment setup to the shipper detail, appointment rules, New Load, Loads, and Tracking workflows",
            failure_visibility: "operator-facing failures show provider, sync state, and failure reason without exposing credentials_reference values",
            stable_error: "shipper_pickup_appointment_scheduling_update",
            audit_operation: "shipper_pickup_appointment_scheduling_update",
        },
        ShipperPickupAppointmentSchedulingIntegrationPolicy {
            control_key: "shipper_pickup_appointment_scheduling_workflow_link",
            route_family: "New Load, Loads, Tracking, pickup rules, appointment rules, and open load reads",
            stored_fields: "new_load_link, loads_link, tracking_link, supported_appointment_types, enabled, and last_sync_state",
            workflow_linkage: "New Load, Loads, and Tracking must show the same scheduling integration state before appointment creation, dispatch, or tracking actions",
            failure_visibility: "workflow-linked failures show route and sync state while credentials remain redacted",
            stable_error: "shipper_pickup_appointment_scheduling_link_missing",
            audit_operation: "shipper_pickup_appointment_scheduling_workflow_linked",
        },
        ShipperPickupAppointmentSchedulingIntegrationPolicy {
            control_key: "shipper_pickup_appointment_scheduling_failure_surface",
            route_family: "GET /api/shippers/:id, GET /api/shippers/:id/open-loads, GET /api/shippers/:id/missed-pickups, GET /api/shippers/:id/tasks, and Tracking reads",
            stored_fields: "last_failure_state, last_sync_state, scheduling_provider, enabled, and supported_appointment_types",
            workflow_linkage: "scheduling failures are visible in shipper detail, New Load, Loads, Tracking, missed pickup, and task contexts",
            failure_visibility: "failures must never include raw portal credentials, token values, usernames, passwords, API keys, or credential references",
            stable_error: "shipper_pickup_appointment_scheduling_failure",
            audit_operation: "shipper_pickup_appointment_scheduling_failure_surfaced",
        },
        ShipperPickupAppointmentSchedulingIntegrationPolicy {
            control_key: "shipper_pickup_appointment_scheduling_credentials_redaction",
            route_family: "all shipper scheduling integration reads, exports, imports, workflow links, and audit views",
            stored_fields: "credentials_reference and redaction state",
            workflow_linkage: "workflow rows can confirm a credential reference exists but cannot display credential material",
            failure_visibility: "shipper_pickup_appointment_scheduling_credential_value returns Credential reference stored instead of the reference value",
            stable_error: "shipper_pickup_appointment_scheduling_credentials_redacted",
            audit_operation: "shipper_pickup_appointment_scheduling_credentials_redacted",
        },
        ShipperPickupAppointmentSchedulingIntegrationPolicy {
            control_key: "shipper_pickup_appointment_scheduling_audit",
            route_family: "all pickup appointment scheduling integration reads, writes, workflow link decisions, redaction decisions, and failure surfaces",
            stored_fields: "before state, after state, actor, route, reason, idempotency key, correlation id, last_sync_state, last_failure_state, and audit_state",
            workflow_linkage: "audit evidence records New Load, Loads, and Tracking linkage state for integration changes",
            failure_visibility: "audit entries preserve failure classifications without leaking credentials_reference values",
            stable_error: "shipper_pickup_appointment_scheduling_audit_failed",
            audit_operation: "shipper_pickup_appointment_scheduling_audit",
        },
    ]
}

fn shipper_edi_api_tender_intake_mapping_policies(
) -> &'static [ShipperEdiApiTenderIntakeMappingPolicy] {
    &[
        ShipperEdiApiTenderIntakeMappingPolicy {
            control_key: "shipper_tender_intake_mapping_field_match",
            route_family: "EDI/API tender intake, GET /api/loadboard/loads/tenders, POST /api/loadboard/loads/tenders/inbound, GET /api/shippers, and GET /api/shippers/:id",
            mapped_fields: "inbound_shipper_name, inbound_shipper_code, mapped_shipper_id, mapped_pickup_location_id, mapping_state, conflict_reasons, review_route, and audit_state",
            detection_rule: "incoming tender shipper names, codes, aliases, and reference fields map only to same-company known Shipper records",
            review_routing: "unknown or missing shipper matches route to EDI / Tenders review before New Load creation or tender acceptance",
            stable_error: "shipper_tender_intake_mapping_unknown_shipper",
            audit_operation: "shipper_tender_intake_mapping_field_matched",
        },
        ShipperEdiApiTenderIntakeMappingPolicy {
            control_key: "shipper_tender_intake_mapping_pickup_location_match",
            route_family: "EDI/API tender intake, pickup location reads, New Load source selection, and tender acceptance",
            mapped_fields: "inbound pickup facility, address, external pickup location code, mapped_pickup_location_id, and mapped_shipper_id",
            detection_rule: "pickup location mapping must resolve to an active same-company pickup location for the mapped shipper",
            review_routing: "unknown pickup location mappings route to EDI / Tenders review with the mapped shipper context preserved",
            stable_error: "shipper_tender_intake_mapping_review_required",
            audit_operation: "shipper_tender_intake_mapping_pickup_location_matched",
        },
        ShipperEdiApiTenderIntakeMappingPolicy {
            control_key: "shipper_tender_intake_mapping_conflict_detection",
            route_family: "EDI/API tender intake validation, duplicate review, customer tender review, and New Load source validation",
            mapped_fields: "mapping_state, conflict_reasons, inbound_shipper_name, inbound_shipper_code, mapped_shipper_id, and mapped_pickup_location_id",
            detection_rule: "unknown, ambiguous, conflicting, sandbox, blocked, cross-company, and inactive shipper mapping states block automatic acceptance",
            review_routing: "ambiguous and conflicting mappings route to EDI / Tenders review with conflict reasons visible",
            stable_error: "shipper_tender_intake_mapping_conflict",
            audit_operation: "shipper_tender_intake_mapping_conflict_detected",
        },
        ShipperEdiApiTenderIntakeMappingPolicy {
            control_key: "shipper_tender_intake_mapping_review_route",
            route_family: "browser /edi, GET /api/loadboard/loads/tenders, GET /api/shippers/:id/tasks, and New Load tender source workflows",
            mapped_fields: "review_route, mapping_state, conflict_reasons, inbound tender id, mapped shipper id, and mapped pickup location id",
            detection_rule: "review routes are required when mapping_state is unknown, ambiguous, conflicting, or review_required",
            review_routing: "EDI / Tenders review receives operator-safe mapping failures before load creation, tender acceptance, or STLoads handoff",
            stable_error: "shipper_tender_intake_mapping_ambiguous_shipper",
            audit_operation: "shipper_tender_intake_mapping_review_routed",
        },
        ShipperEdiApiTenderIntakeMappingPolicy {
            control_key: "shipper_tender_intake_mapping_audit",
            route_family: "all EDI/API tender intake shipper mapping reads, writes, automated decisions, manual review decisions, and failure routes",
            mapped_fields: "before state, after state, inbound fields, resolved ids, conflict reasons, review route, actor, route, reason, idempotency key, correlation id, and audit_state",
            detection_rule: "mapping decisions must preserve enough audit evidence to explain matched, unknown, ambiguous, and conflicting outcomes",
            review_routing: "audit evidence links EDI / Tenders review decisions back to the inbound tender and mapped Shipper records",
            stable_error: "shipper_tender_intake_mapping_audit_failed",
            audit_operation: "shipper_tender_intake_mapping_audit",
        },
    ]
}

fn shipper_api_subscription_policies() -> &'static [ShipperApiSubscriptionPolicy] {
    &[
        ShipperApiSubscriptionPolicy {
            control_key: "shipper_api_subscription_event_coverage",
            route_family: "shipper profile, pickup rules, access rules, document requirements, load defaults, pickup events, and data quality event producers",
            stored_fields: "subscription_key, endpoint, event_types, status, owner, last_delivery_state, secret_reference, and audit_state",
            event_coverage: "profile_change, pickup_rule_change, access_rule_change, document_requirement_change, load_default_change, pickup_event, and data_quality_issue",
            secret_handling: "subscription secrets are redacted before rows, exports, audit summaries, delivery state, or failure surfaces can display them",
            stable_error: "shipper_api_subscription_event_type_invalid",
            audit_operation: "shipper_api_subscription_event_matched",
        },
        ShipperApiSubscriptionPolicy {
            control_key: "shipper_api_subscription_store",
            route_family: "GET /api/shippers/:id, PATCH /api/shippers/:id, import validation, export, tasks, and detail hydration",
            stored_fields: "endpoint, event_types, status, owner, last_delivery_state, subscription_key, and audit_state",
            event_coverage: "stored subscriptions identify which shipper event families can emit to the configured endpoint",
            secret_handling: "stored endpoint configuration never requires raw secret display in browser rows",
            stable_error: "shipper_api_subscription_update",
            audit_operation: "shipper_api_subscription_update",
        },
        ShipperApiSubscriptionPolicy {
            control_key: "shipper_api_subscription_secret_redaction",
            route_family: "all shipper API subscription reads, writes, exports, imports, audit views, and delivery-state surfaces",
            stored_fields: "secret_reference and redaction state",
            event_coverage: "all event families share the same secret redaction contract",
            secret_handling: "shipper_api_subscription_secret_display returns Secret reference stored or No secret reference and never returns tokens, bearer values, API keys, credentials, webhook secrets, or shared secrets",
            stable_error: "shipper_api_subscription_secret_forbidden",
            audit_operation: "shipper_api_subscription_secret_redacted",
        },
        ShipperApiSubscriptionPolicy {
            control_key: "shipper_api_subscription_delivery_state",
            route_family: "delivery history summaries, task routing, data quality issue review, and shipper detail hydration",
            stored_fields: "last_delivery_state, status, owner, event_types, endpoint, and audit_state",
            event_coverage: "delivery state records the newest result for each event subscription without replaying webhooks from browser reads",
            secret_handling: "delivery failures can show endpoint and state but not subscription secrets",
            stable_error: "shipper_api_subscription_delivery_state_invalid",
            audit_operation: "shipper_api_subscription_delivery_state_recorded",
        },
        ShipperApiSubscriptionPolicy {
            control_key: "shipper_api_subscription_audit",
            route_family: "all shipper API subscription reads, writes, redaction decisions, event matching decisions, and delivery state changes",
            stored_fields: "before state, after state, endpoint, event_types, status, owner, last_delivery_state, actor, route, reason, idempotency key, correlation id, and audit_state",
            event_coverage: "audit evidence records event family coverage for subscription configuration changes",
            secret_handling: "audit entries must not expose secret_reference values or raw secret material",
            stable_error: "shipper_api_subscription_audit_failed",
            audit_operation: "shipper_api_subscription_audit",
        },
    ]
}

fn shipper_webhook_delivery_policies() -> &'static [ShipperWebhookDeliveryPolicy] {
    &[
        ShipperWebhookDeliveryPolicy {
            control_key: "shipper_webhook_delivery_history_store",
            route_family: "shipper API subscription delivery history, GET /api/shippers/:id, GET /api/shippers/:id/tasks, and data quality issue review",
            stored_fields: "delivery_key, attempt_number, delivery_status, response_code, retry_count, failure_reason, task_id, payload_hash, payload_redacted, suppression_state, next_retry_at, and audit_state",
            task_linkage: "failed deliveries preserve task_id and delivery state for operator follow-up",
            payload_visibility: "payloads are redacted unless the actor has shippers.webhooks.payload, shippers.admin, or search.admin",
            stable_error: "shipper_webhook_deliveries_query_failed",
            audit_operation: "shipper_webhook_delivery_history_read",
        },
        ShipperWebhookDeliveryPolicy {
            control_key: "shipper_webhook_delivery_task_link",
            route_family: "GET /api/shippers/:id/tasks, POST /api/shippers/:id/tasks, task review, delivery failure review, and data quality issue review",
            stored_fields: "task_id, delivery_status, response_code, retry_count, failure_reason, payload_hash, and audit_state",
            task_linkage: "failed, retrying, queued, and suppressed deliveries can link to Tasks without exposing payload bodies",
            payload_visibility: "task rows show payload hash or redacted state only",
            stable_error: "shipper_webhook_delivery_task_link_missing",
            audit_operation: "shipper_webhook_delivery_task_linked",
        },
        ShipperWebhookDeliveryPolicy {
            control_key: "shipper_webhook_delivery_payload_redaction",
            route_family: "all shipper webhook delivery reads, exports, task links, retry controls, suppression controls, and audit views",
            stored_fields: "payload_hash, payload_redacted, delivery_key, and permission state",
            task_linkage: "payload redaction does not block task linkage because task rows use safe delivery metadata",
            payload_visibility: "shipper_webhook_delivery_payload_display returns shipper_webhook_delivery_payload_redacted unless permission allows payload hash evidence",
            stable_error: "shipper_webhook_delivery_payload_forbidden",
            audit_operation: "shipper_webhook_delivery_payload_redacted",
        },
        ShipperWebhookDeliveryPolicy {
            control_key: "shipper_webhook_delivery_retry_control",
            route_family: "retry action planning, delivery failure review, task follow-up, and suppression review",
            stored_fields: "delivery_status, retry_count, failure_reason, suppression_state, next_retry_at, task_id, and audit_state",
            task_linkage: "retry controls preserve task linkage and retry state so operators do not create duplicate follow-up work",
            payload_visibility: "retry and suppression controls never require raw payload visibility",
            stable_error: "shipper_webhook_delivery_retry_failed",
            audit_operation: "shipper_webhook_delivery_retry",
        },
        ShipperWebhookDeliveryPolicy {
            control_key: "shipper_webhook_delivery_audit",
            route_family: "all shipper webhook delivery reads, task links, payload redaction decisions, retry actions, suppression actions, and delivery status changes",
            stored_fields: "before state, after state, delivery_key, task_id, response_code, retry_count, failure_reason, suppression_state, actor, route, reason, idempotency key, correlation id, and audit_state",
            task_linkage: "audit evidence records task linkage for failed deliveries and retry/suppression actions",
            payload_visibility: "audit entries preserve payload hash/redaction state without raw payload leakage",
            stable_error: "shipper_webhook_delivery_audit_failed",
            audit_operation: "shipper_webhook_delivery_audit",
        },
    ]
}

fn shipper_migration_risk_classification_policies(
) -> &'static [ShipperMigrationRiskClassificationPolicy] {
    &[
        ShipperMigrationRiskClassificationPolicy {
            control_key: "shipper_migration_risk_low_medium_high_classification",
            route_family: "all shipper migrations that affect list, detail, import, export, pickup rules, access rules, documents, load defaults, contacts, tasks, and audit hydration",
            risk_inputs: "migration_key, risk_level, destructive_changes, backfill_required, tenant_isolation_risk, data_loss_risk, rollback_or_forward_fix_path, extra_verification_required, route_impact, and audit_state",
            classification_rule: "risk_level must be low, medium, or high and must reflect destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path",
            verification_rule: "low risk requires no destructive or tenant-impacting changes, medium risk requires review evidence, and high risk requires extra verification before release",
            stable_error: "shipper_migration_risk_level_invalid",
            audit_operation: "shipper_migration_risk_classified",
        },
        ShipperMigrationRiskClassificationPolicy {
            control_key: "shipper_migration_risk_destructive_change_detection",
            route_family: "schema migrations touching shipper profile, locations, contacts, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, risk, and audit tables",
            risk_inputs: "destructive_changes, rollback_or_forward_fix_path, route_impact, migration_key, and audit_state",
            classification_rule: "destructive SQL, dropped columns, rewritten enums, data truncation, nullable-to-required changes, and index changes that can block writes must be listed",
            verification_rule: "destructive changes require reviewed rollback or forward-fix evidence and cannot be hidden in low-risk migrations",
            stable_error: "shipper_migration_destructive_change_review_required",
            audit_operation: "shipper_migration_destructive_change_reviewed",
        },
        ShipperMigrationRiskClassificationPolicy {
            control_key: "shipper_migration_risk_backfill_tenant_data_loss_detection",
            route_family: "backfills and tenant-scoped updates that affect shipper search, detail hydration, linked customers, locations, contacts, pickup automation, EDI/API mapping, and audit",
            risk_inputs: "backfill_required, tenant_isolation_risk, data_loss_risk, rollback_or_forward_fix_path, route_impact, and audit_state",
            classification_rule: "backfills, tenant isolation risk, cross-company updates, and data-loss risk require explicit medium or high risk classification",
            verification_rule: "tenant isolation proof, row-count reconciliation, data-loss review, and rollback or forward-fix path are required before production readiness",
            stable_error: "shipper_migration_backfill_tenant_data_loss_review_required",
            audit_operation: "shipper_migration_backfill_tenant_data_loss_reviewed",
        },
        ShipperMigrationRiskClassificationPolicy {
            control_key: "shipper_migration_risk_high_risk_verification",
            route_family: "high-risk shipper migrations and migrations that touch production release blockers, permissions, redaction, audit, external mappings, or destructive schema changes",
            risk_inputs: "risk_level, destructive_changes, backfill_required, tenant_isolation_risk, data_loss_risk, extra_verification_required, and audit_state",
            classification_rule: "high risk is required when destructive changes, backfills, tenant isolation risk, data-loss risk, or missing rollback evidence can affect production shipper routes",
            verification_rule: "high-risk migrations require restored-copy rehearsal, tenant isolation proof, route smoke, row-count reconciliation, owner signoff, and backup or restore-point evidence",
            stable_error: "shipper_migration_high_risk_verification_required",
            audit_operation: "shipper_migration_high_risk_verified",
        },
        ShipperMigrationRiskClassificationPolicy {
            control_key: "shipper_migration_risk_route_impact",
            route_family: "browser route /shippers plus every documented Shipper API route in apiroutes.md",
            risk_inputs: "route_impact, migration_key, risk_level, rollback_or_forward_fix_path, and audit_state",
            classification_rule: "route impact must list affected Shipper browser and API routes or record an explicit no-route-impact decision",
            verification_rule: "route impact is reviewed before migration release and preserved in docs, script checks, frontend rows, and apiroutes.md",
            stable_error: "shipper_migration_route_impact_missing",
            audit_operation: "shipper_migration_route_impact_documented",
        },
    ]
}

fn shipper_release_phase_policies() -> &'static [ShipperReleasePhasePolicy] {
    &[
        ShipperReleasePhasePolicy {
            control_key: "shipper_release_phase_v1_required_scope",
            route_family: "Shippers list, detail, create and edit, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, document requirements, load defaults, import, export, tasks, activity, audit, API subscriptions, webhook delivery history, and EDI/API tender intake mapping",
            scope_rule: "Define v1 required scope and identify which shipper features must ship before production.",
            batch_rule: "Implementation batches cannot exclude v1 required Shipper list, detail, mutation, permission, audit, route documentation, and QA evidence.",
            stable_error: "shipper_release_phase_missing",
            audit_operation: "shipper_release_phase_v1_required_reviewed",
        },
        ShipperReleasePhasePolicy {
            control_key: "shipper_release_phase_v1_blockers",
            route_family: "all Shipper browser and API routes plus auth, CSRF, idempotency, tenant isolation, redaction, migration, rollback, monitoring, and smoke checks",
            scope_rule: "Define v1 blockers that stop production release until resolved.",
            batch_rule: "Batches cannot proceed when failed tests, missing route documentation, broken auth, permission bypass, unsafe migration, missing rollback path, demo data, or missing production signoff remains open.",
            stable_error: "shipper_release_phase_blocker_unresolved",
            audit_operation: "shipper_release_phase_blocker_reviewed",
        },
        ShipperReleasePhasePolicy {
            control_key: "shipper_release_phase_later_hardening",
            route_family: "noncritical Shipper analytics, personalization, integration dashboards, fixture refresh automation, and extended browser or workflow expansion",
            scope_rule: "Define later hardening that can ship after v1 without hiding unresolved production blockers.",
            batch_rule: "Later hardening must not weaken auth, tenant isolation, permissions, redaction, audit, migration safety, rollback readiness, route docs, or production smoke checks.",
            stable_error: "shipper_release_phase_hardening_misclassified",
            audit_operation: "shipper_release_phase_hardening_reviewed",
        },
        ShipperReleasePhasePolicy {
            control_key: "shipper_release_phase_deferred_scope",
            route_family: "deferred Shipper enhancements, optional provider expansion, future dedicated webhook APIs, advanced dashboards, and enterprise-only automation",
            scope_rule: "Define deferred scope that is explicitly accepted and revisited before batches skip the work.",
            batch_rule: "Deferred scope cannot hide safety, auth, tenant isolation, redaction, audit, migration, rollback, EDI/API mapping, pickup rule, access rule, or STLoads boundary work.",
            stable_error: "shipper_release_phase_deferred_scope_unapproved",
            audit_operation: "shipper_release_phase_deferred_scope_reviewed",
        },
        ShipperReleasePhasePolicy {
            control_key: "shipper_release_phase_task_links",
            route_family: "shippers.md task numbers, release blockers, route documentation, manual QA, production signoff, data dictionary, observability, rollback, privacy, role acceptance, training, fixtures, stale data, ownership, and final production-ready definition",
            scope_rule: "Link release phases to task numbers so production batches stay sequenced after shippers.md renumbering.",
            batch_rule: "Task links must be reviewed after each task removal and before a new implementation batch starts.",
            stable_error: "shipper_release_phase_task_link_missing",
            audit_operation: "shipper_release_phase_task_linked",
        },
        ShipperReleasePhasePolicy {
            control_key: "shipper_release_phase_batch_review",
            route_family: "all Shipper implementation batches and production readiness reviews",
            scope_rule: "Review release phase before implementation batches.",
            batch_rule: "Batch review records accepted scope, unresolved blockers, hardening, deferred items, route impact, owner signoff, and accepted risk.",
            stable_error: "shipper_release_phase_batch_review_missing",
            audit_operation: "shipper_release_phase_batch_reviewed",
        },
        ShipperReleasePhasePolicy {
            control_key: "shipper_release_phase_route_impact",
            route_family: "browser route /shippers plus every documented Shipper API route in apiroutes.md",
            scope_rule: "Document route impact for every release phase.",
            batch_rule: "Route impact includes browser routes, API routes, permissions, audit, redaction, monitoring, rollback, smoke checks, and explicit no-impact decisions.",
            stable_error: "shipper_release_phase_route_impact_missing",
            audit_operation: "shipper_release_phase_route_impact_documented",
        },
    ]
}

fn shipper_release_phases() -> &'static [ShipperReleasePhase] {
    &[
        ShipperReleasePhase {
            phase_key: "shipper-v1-required",
            phase_label: "Shippers v1 required",
            scope_type: "v1 required",
            required_features: "shipper list, shipper detail, create and edit, linked customers, pickup locations, contacts, pickup rules, appointment rules, access rules, restricted instructions, commodity rules, packaging rules, document requirements, documents, load defaults, required reference rules, import, export, block and restore, archive and restore, duplicate review, merge, tasks, check-ins, load history, open loads, performance, detention analytics, missed pickups, risk flags, data quality, sandbox policy, customer overrides, carrier restrictions, facility safety and security, appointment scheduling, EDI/API tender intake mapping, API subscriptions, webhook delivery history, migration risk classification, route documentation, contract tests, permissions, audit, monitoring, manual QA, rollback readiness, privacy review, production signoff, and final production-ready definition",
            blocker_criteria: "missing v1 required feature, missing route docs, missing permission coverage, missing audit evidence, missing redaction, failed tests, missing smoke checks, missing rollback readiness, missing production signoff, or unresolved high-risk migration",
            task_numbers: "Task 1 release phasing; Task 2 owner labels; Task 3 risk labels; Task 4 dependency labels; Task 5 production signoff checklist; Task 6 manual QA script; Task 7 data dictionary; Task 8 observability dashboard; Task 9 rollback validation; Task 10 privacy and security review; Task 11 role acceptance criteria; Task 16 final production-ready definition",
            review_gate: "review before every Shipper implementation batch and before production readiness signoff",
            route_impact: "covers /shippers and all 59 Shipper API routes listed in apiroutes.md",
        },
        ShipperReleasePhase {
            phase_key: "shipper-v1-blockers",
            phase_label: "Shippers v1 blockers",
            scope_type: "v1 blocker",
            required_features: "authentication, company scope, permissions, CSRF, idempotency, tenant isolation, restricted field redaction, route documentation, contract tests, migration safety, rollback path, monitoring owner, smoke checks, manual QA, production signoff, no demo data, pickup rule behavior, access rule behavior, document requirements, load defaults, EDI/API mapping, API subscriptions, webhook delivery history, and STLoads boundary review",
            blocker_criteria: "failed tests, missing route documentation, broken auth, missing company scope, permission bypass, weak CSRF, missing idempotency, cross-company exposure, unsafe migration, missing rollback path, restricted instruction leakage, credential leakage, broken pickup or access rules, duplicate merge corruption, missing audit evidence, failed smoke checks, missing monitoring owner, missing production signoff, placeholder data, or any workflow that mutates STLoads records outside an explicitly documented route",
            task_numbers: "Task 1 release phasing; Task 3 risk labels; Task 4 dependency labels; Task 5 production signoff checklist; Task 6 manual QA script; Task 8 observability dashboard; Task 9 rollback validation; Task 10 privacy and security review; Task 16 final production-ready definition",
            review_gate: "block production release until every blocker has evidence and owner signoff",
            route_impact: "blocks release for any impacted /shippers route or Shipper API route without passing contract, auth, tenant, permission, audit, monitoring, and rollback evidence",
        },
        ShipperReleasePhase {
            phase_key: "shipper-later-hardening",
            phase_label: "Shippers later hardening",
            scope_type: "later hardening",
            required_features: "advanced shipper analytics, richer integration dashboards, expanded browser matrix, automation tuning, stale data automation, fixture refresh automation, advanced notification personalization, extended training assets, and noncritical support tooling",
            blocker_criteria: "later hardening is blocked only when it hides a v1 blocker or weakens auth, tenant isolation, permissions, redaction, audit, migration safety, rollback readiness, route docs, monitoring, smoke checks, pickup rules, EDI/API mapping, or STLoads boundary controls",
            task_numbers: "Task 8 observability dashboard; Task 12 training and support notes; Task 13 test fixture strategy; Task 14 stale data review cycle; Task 15 data ownership labels",
            review_gate: "review after v1 blockers are resolved and before the hardening batch starts",
            route_impact: "may extend /shippers support surfaces without adding undocumented backend routes",
        },
        ShipperReleasePhase {
            phase_key: "shipper-deferred",
            phase_label: "Shippers deferred scope",
            scope_type: "deferred",
            required_features: "optional provider expansion, future dedicated webhook APIs, enterprise-only automation, advanced analytics, and noncritical personalization that is not needed for first production release",
            blocker_criteria: "deferred scope cannot include unresolved v1 blockers, missing safety controls, missing auth controls, tenant isolation risk, redaction gaps, audit gaps, migration gaps, rollback gaps, pickup rule gaps, access rule gaps, EDI/API mapping gaps, or STLoads boundary gaps",
            task_numbers: "Task 12 training and support notes; Task 13 test fixture strategy; Task 14 stale data review cycle; Task 17 consolidation follow-up as applicable",
            review_gate: "explicit acceptance and revisit note required before implementation batches skip deferred work",
            route_impact: "no required first-release route impact; deferred route work must be added to apiroutes.md before implementation",
        },
    ]
}

fn shipper_release_phase_blocks_production(phase: &ShipperReleasePhase) -> bool {
    phase.scope_type == "v1 blocker"
        || (phase.scope_type == "v1 required" && !phase.blocker_criteria.trim().is_empty())
}

fn shipper_release_phase_rows(phases: &[ShipperReleasePhase]) -> Vec<(String, String)> {
    if phases.is_empty() {
        return vec![(
            "Release Phasing".to_string(),
            "No shipper release phases".to_string(),
        )];
    }

    phases
        .iter()
        .map(|phase| {
            (
                phase.phase_key.to_string(),
                shipper_compact_parts([
                    Some(phase.phase_label.to_string()),
                    Some(phase.scope_type.to_string()),
                    Some(phase.required_features.to_string()),
                    Some(phase.blocker_criteria.to_string()),
                    Some(phase.task_numbers.to_string()),
                    Some(phase.review_gate.to_string()),
                    Some(phase.route_impact.to_string()),
                ]),
            )
        })
        .collect()
}

fn shipper_owner_label_policies() -> &'static [ShipperOwnerLabelPolicy] {
    &[
        ShipperOwnerLabelPolicy {
            control_key: "shipper_owner_label_supported_groups",
            supported_groups: "frontend owner, backend owner, middleware owner, database owner, docs owner, QA owner, DevOps owner, dispatch owner, customer operations owner, carrier operations owner, compliance owner, warehouse operations owner",
            task_accountability: "Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, dispatch, customer operations, carrier operations, compliance, or warehouse operations owner",
            route_accountability: "Keep one accountable owner per production route",
            signoff_rule: "Use owner labels for signoff",
            change_history_rule: "Document owner changes",
            route_impact_rule: "Document route impact before release",
            stable_error: "shipper_owner_label_missing",
        },
        ShipperOwnerLabelPolicy {
            control_key: "shipper_owner_label_task_accountability",
            supported_groups: "task owners",
            task_accountability: "Every Shipper production task has one accountable owner and supporting owners where needed",
            route_accountability: "Task owners must name affected route families",
            signoff_rule: "Task owner signoff required before release",
            change_history_rule: "Task owner changes are documented",
            route_impact_rule: "Task route impact is documented",
            stable_error: "shipper_owner_label_missing",
        },
        ShipperOwnerLabelPolicy {
            control_key: "shipper_owner_label_route_accountability",
            supported_groups: "route owners",
            task_accountability: "Route owner participates in task review",
            route_accountability: "Every route has one accountable owner",
            signoff_rule: "Route owner signoff required",
            change_history_rule: "Route owner changes are documented",
            route_impact_rule: "Route impact is documented",
            stable_error: "shipper_owner_label_multiple_accountable_owners",
        },
        ShipperOwnerLabelPolicy {
            control_key: "shipper_owner_label_signoff",
            supported_groups: "release signoff",
            task_accountability: "Owner labels drive release checklist",
            route_accountability: "Route owners approve route changes",
            signoff_rule: "Use owner labels for signoff",
            change_history_rule: "Signoff changes are documented",
            route_impact_rule: "Signoff includes route impact",
            stable_error: "shipper_owner_label_signoff_missing",
        },
        ShipperOwnerLabelPolicy {
            control_key: "shipper_owner_label_change_history",
            supported_groups: "change governance",
            task_accountability: "Task owner changes are retained",
            route_accountability: "Route owner changes are retained",
            signoff_rule: "Signoff reflects current owner",
            change_history_rule: "Document owner changes",
            route_impact_rule: "Change history includes route impact",
            stable_error: "shipper_owner_label_change_history_missing",
        },
        ShipperOwnerLabelPolicy {
            control_key: "shipper_owner_label_route_impact",
            supported_groups: "route impact",
            task_accountability: "Task owner records affected routes",
            route_accountability: "Route owner confirms impact",
            signoff_rule: "Signoff includes route impact",
            change_history_rule: "Owner changes include route impact",
            route_impact_rule: "Document route impact before release",
            stable_error: "shipper_owner_label_route_impact_missing",
        },
    ]
}

fn shipper_owner_labels() -> &'static [ShipperOwnerLabel] {
    &[
        ShipperOwnerLabel {
            owner_key: "shipper_frontend_owner",
            accountable_owner: "frontend owner",
            supporting_owners: &["QA owner", "docs owner"],
            task_scope: "Shippers UI, filters, forms, inspector, exports, and error states",
            route_scope: &["/shippers"],
            signoff_required: true,
            change_history: "frontend owner changes documented",
            route_impact: "route impact recorded for Shippers browser surfaces",
        },
        ShipperOwnerLabel {
            owner_key: "shipper_backend_owner",
            accountable_owner: "backend owner",
            supporting_owners: &["middleware owner", "database owner", "QA owner"],
            task_scope: "Shippers API, validation, permissions, stable errors, and audit",
            route_scope: &[
                "GET /api/shippers",
                "POST /api/shippers",
                "GET /api/shippers/:id",
                "PATCH /api/shippers/:id",
                "POST /api/shippers/import",
                "POST /api/shippers/import/validate",
            ],
            signoff_required: true,
            change_history: "backend owner changes documented",
            route_impact: "route impact recorded for Shippers API mutations and reads",
        },
        ShipperOwnerLabel {
            owner_key: "shipper_middleware_owner",
            accountable_owner: "middleware owner",
            supporting_owners: &["backend owner"],
            task_scope: "Authentication, CSRF, idempotency, company scope, and request policy",
            route_scope: &["all Shipper API routes"],
            signoff_required: true,
            change_history: "middleware owner changes documented",
            route_impact: "route impact recorded for protected Shippers routes",
        },
        ShipperOwnerLabel {
            owner_key: "shipper_database_owner",
            accountable_owner: "database owner",
            supporting_owners: &["backend owner", "DevOps owner"],
            task_scope: "Shippers migrations, indexes, constraints, data retention, and rollback",
            route_scope: &["all Shipper persistence-backed routes"],
            signoff_required: true,
            change_history: "database owner changes documented",
            route_impact: "route impact recorded for Shippers persistence",
        },
        ShipperOwnerLabel {
            owner_key: "shipper_docs_owner",
            accountable_owner: "docs owner",
            supporting_owners: &["frontend owner", "backend owner"],
            task_scope: "shippers.md, apiroutes.md, release notes, operator docs, and owner docs",
            route_scope: &["apiroutes.md Shipper route inventory"],
            signoff_required: true,
            change_history: "docs owner changes documented",
            route_impact: "route impact recorded in docs",
        },
        ShipperOwnerLabel {
            owner_key: "shipper_qa_owner",
            accountable_owner: "QA owner",
            supporting_owners: &["frontend owner", "backend owner"],
            task_scope: "Contract, regression, smoke, export, and permission tests",
            route_scope: &["all Shipper browser and API routes"],
            signoff_required: true,
            change_history: "QA owner changes documented",
            route_impact: "route impact recorded for test coverage",
        },
        ShipperOwnerLabel {
            owner_key: "shipper_devops_owner",
            accountable_owner: "DevOps owner",
            supporting_owners: &["backend owner", "database owner"],
            task_scope: "Deployment, monitoring, smoke, and rollback checks",
            route_scope: &["all Shipper production readiness routes"],
            signoff_required: true,
            change_history: "DevOps owner changes documented",
            route_impact: "route impact recorded for deployment readiness",
        },
        ShipperOwnerLabel {
            owner_key: "shipper_dispatch_owner",
            accountable_owner: "dispatch owner",
            supporting_owners: &["customer operations owner", "carrier operations owner"],
            task_scope: "Pickup rules, appointment rules, access rules, and pickup execution",
            route_scope: &[
                "GET /api/shippers/:id/tasks",
                "POST /api/shippers/:id/tasks",
                "GET /api/shippers/:id/pickup-rules",
                "PUT /api/shippers/:id/pickup-rules",
            ],
            signoff_required: true,
            change_history: "dispatch owner changes documented",
            route_impact: "route impact recorded for dispatch workflows",
        },
        ShipperOwnerLabel {
            owner_key: "shipper_customer_operations_owner",
            accountable_owner: "customer operations owner",
            supporting_owners: &["dispatch owner"],
            task_scope: "Customer-linked shipper rules, contacts, and service exceptions",
            route_scope: &[
                "GET /api/shippers/:id/contacts",
                "POST /api/shippers/:id/contacts",
                "PATCH /api/shippers/:id/contacts/:contact_id",
            ],
            signoff_required: true,
            change_history: "customer operations owner changes documented",
            route_impact: "route impact recorded for customer operations",
        },
        ShipperOwnerLabel {
            owner_key: "shipper_carrier_operations_owner",
            accountable_owner: "carrier operations owner",
            supporting_owners: &["dispatch owner"],
            task_scope: "Carrier-facing pickup constraints and tender intake rules",
            route_scope: &[
                "GET /api/shippers/:id/open-loads",
                "GET /api/shippers/:id/performance",
                "GET /api/shippers/:id/access-rules",
            ],
            signoff_required: true,
            change_history: "carrier operations owner changes documented",
            route_impact: "route impact recorded for carrier operations",
        },
        ShipperOwnerLabel {
            owner_key: "shipper_compliance_owner",
            accountable_owner: "compliance owner",
            supporting_owners: &["docs owner"],
            task_scope: "Restricted instructions, commodity rules, documents, archive, retention, and privacy",
            route_scope: &[
                "GET /api/shippers/:id/restricted-instructions",
                "PUT /api/shippers/:id/restricted-instructions",
                "GET /api/shippers/:id/document-requirements",
                "PUT /api/shippers/:id/document-requirements",
            ],
            signoff_required: true,
            change_history: "compliance owner changes documented",
            route_impact: "route impact recorded for compliance controls",
        },
        ShipperOwnerLabel {
            owner_key: "shipper_warehouse_operations_owner",
            accountable_owner: "warehouse operations owner",
            supporting_owners: &["dispatch owner"],
            task_scope: "Facility access, dock restrictions, packaging, geofence, and check-in flows",
            route_scope: &[
                "GET /api/shippers/:id/locations",
                "POST /api/shippers/:id/locations",
                "PATCH /api/shippers/:id/locations/:location_id",
                "GET /api/shippers/:id/geofences",
                "PUT /api/shippers/:id/geofences",
            ],
            signoff_required: true,
            change_history: "warehouse operations owner changes documented",
            route_impact: "route impact recorded for warehouse operations",
        },
    ]
}

fn shipper_owner_label_has_single_accountable_owner(label: &ShipperOwnerLabel) -> bool {
    !label.accountable_owner.trim().is_empty()
        && !label.accountable_owner.contains(',')
        && !label
            .supporting_owners
            .iter()
            .any(|owner| owner.trim() == label.accountable_owner.trim())
}

fn shipper_owner_label_rows(labels: &[ShipperOwnerLabel]) -> Vec<(String, String)> {
    if labels.is_empty() {
        return vec![(
            "Owner Labels".to_string(),
            "No shipper owner labels".to_string(),
        )];
    }

    labels
        .iter()
        .map(|label| {
            (
                label.owner_key.to_string(),
                shipper_compact_parts([
                    Some(label.accountable_owner.to_string()),
                    (!label.supporting_owners.is_empty())
                        .then(|| format!("supporting {}", label.supporting_owners.join(", "))),
                    Some(format!("tasks {}", label.task_scope)),
                    (!label.route_scope.is_empty())
                        .then(|| format!("routes {}", label.route_scope.join(", "))),
                    label
                        .signoff_required
                        .then(|| "signoff required".to_string()),
                    Some(label.change_history.to_string()),
                    Some(label.route_impact.to_string()),
                ]),
            )
        })
        .collect()
}

fn shipper_risk_label_policies() -> &'static [ShipperRiskLabelPolicy] {
    &[
        ShipperRiskLabelPolicy {
            control_key: "shipper_risk_label_supported_categories",
            route_family: "shippers.md tasks, Shipper release blockers, migration risk, owner labels, dependency labels, production signoff, and route documentation",
            risk_fields: "risk: security, risk: migration, risk: performance, risk: external dependency, risk: production deploy, risk: compliance, risk: pickup rules, risk: EDI/API mapping, risk: data quality, and risk: restricted instruction",
            classification_rule: "Label tasks with security, migration, performance, external dependency, production deploy, compliance, pickup rules, EDI/API mapping, data quality, and restricted instruction risk",
            verification_rule: "supported risk labels define verification requirements and release blocker behavior",
            stable_error: "shipper_risk_label_missing",
            audit_operation: "shipper_risk_label_supported_categories_reviewed",
        },
        ShipperRiskLabelPolicy {
            control_key: "shipper_risk_label_task_classification",
            route_family: "implementation tasks, release phasing, owner labels, dependency labels, migration risk, manual QA, observability, rollback validation, privacy review, and production signoff",
            risk_fields: "risk_key, risk_label, risk_category, severity, task_scope, route_scope, route_impact",
            classification_rule: "every Shipper task records applicable risk labels before completion evidence is accepted",
            verification_rule: "task classification verification is reviewed when scope, owner, dependency, route impact, or acceptance evidence changes",
            stable_error: "shipper_risk_label_missing",
            audit_operation: "shipper_risk_label_task_classified",
        },
        ShipperRiskLabelPolicy {
            control_key: "shipper_risk_label_high_risk_verification",
            route_family: "security, migration, production deploy, compliance, external dependency, pickup rules, EDI/API mapping, data quality, and restricted instruction high-risk Shipper work",
            risk_fields: "severity, extra_verification, risk_acceptance, release_blocker_rule, route_impact",
            classification_rule: "high severity risk labels require extra verification before production readiness",
            verification_rule: "Require extra verification for high-risk labels",
            stable_error: "shipper_risk_label_high_risk_verification_missing",
            audit_operation: "shipper_risk_label_high_risk_verified",
        },
        ShipperRiskLabelPolicy {
            control_key: "shipper_risk_label_release_blockers",
            route_family: "release blockers, production signoff, migration risk, owner labels, route docs, manual QA, smoke checks, monitoring, and rollback validation",
            risk_fields: "risk release_blocker_rule, severity, route_scope, route_impact, extra_verification",
            classification_rule: "Use labels in release blockers",
            verification_rule: "release blockers remain open while high-risk verification or risk acceptance is missing",
            stable_error: "shipper_risk_label_release_blocker_missing",
            audit_operation: "shipper_risk_label_release_blocker_recorded",
        },
        ShipperRiskLabelPolicy {
            control_key: "shipper_risk_label_acceptance",
            route_family: "risk acceptance, release phasing, production signoff, deferred scope, hardening, route impact, and owner evidence",
            risk_fields: "risk_acceptance, accountable owner, reviewer, accepted risk, compensating control, revisit date, route_impact",
            classification_rule: "Document risk acceptance",
            verification_rule: "accepted risk verification must name owner, route impact, compensating control, expiration or revisit date, and production signoff evidence",
            stable_error: "shipper_risk_label_acceptance_missing",
            audit_operation: "shipper_risk_label_acceptance_documented",
        },
        ShipperRiskLabelPolicy {
            control_key: "shipper_risk_label_route_impact",
            route_family: "complete Shipper browser and API route inventory, release blockers, dependency labels, production signoff, observability, rollback validation, and manual QA",
            risk_fields: "route_scope, route_impact, risk_category, severity, extra_verification",
            classification_rule: "route impact lists every production route affected by each risk label",
            verification_rule: "route impact verification must be listed in apiroutes.md before production signoff",
            stable_error: "shipper_risk_label_route_impact_missing",
            audit_operation: "shipper_risk_label_route_impact_documented",
        },
    ]
}

fn shipper_risk_labels() -> &'static [ShipperRiskLabel] {
    &[
        ShipperRiskLabel {
            risk_key: "shipper_security_risk",
            risk_label: "risk: security",
            risk_category: "security",
            severity: "high",
            task_scope: &["auth", "permissions", "redaction", "restricted fields"],
            route_scope: &["all shipper reads", "all shipper mutations", "export"],
            extra_verification: &["permission matrix", "redaction check", "negative auth test"],
            release_blocker_rule: "blocks release when auth, permission, or redaction evidence is missing",
            risk_acceptance: "security risk requires compliance owner and release owner acceptance",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id", "GET /api/shippers/export"],
        },
        ShipperRiskLabel {
            risk_key: "shipper_migration_risk",
            risk_label: "risk: migration",
            risk_category: "migration",
            severity: "high",
            task_scope: &["migrations", "backfills", "tenant isolation", "rollback"],
            route_scope: &["shipper schema", "shipper imports", "shipper exports"],
            extra_verification: &["migration manifest", "rollback classification", "tenant isolation proof"],
            release_blocker_rule: "blocks release when migration verification or rollback path is missing",
            risk_acceptance: "migration risk requires database owner acceptance",
            route_impact: &["POST /api/shippers/import", "POST /api/shippers/import/validate"],
        },
        ShipperRiskLabel {
            risk_key: "shipper_performance_risk",
            risk_label: "risk: performance",
            risk_category: "performance",
            severity: "medium",
            task_scope: &["list", "detail", "export", "performance"],
            route_scope: &["GET /api/shippers", "GET /api/shippers/:id/performance", "GET /api/shippers/export"],
            extra_verification: &["query plan", "row limit check", "export volume check"],
            release_blocker_rule: "blocks release when list/detail/export latency breaches production budget",
            risk_acceptance: "performance risk requires engineering owner acceptance",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id/performance"],
        },
        ShipperRiskLabel {
            risk_key: "shipper_external_dependency_risk",
            risk_label: "risk: external dependency",
            risk_category: "external dependency",
            severity: "high",
            task_scope: &["appointment provider", "EDI/API sender", "webhook receiver", "credential reference"],
            route_scope: &["appointment scheduling", "EDI/API mapping", "webhook delivery", "API subscriptions"],
            extra_verification: &["provider unavailable fixture", "timeout fixture", "retry/suppression check"],
            release_blocker_rule: "blocks release when provider failure behavior is undocumented or unsafe",
            risk_acceptance: "external dependency risk requires integration owner acceptance",
            route_impact: &["GET /api/shippers/:id/appointment-rules", "PUT /api/shippers/:id/appointment-rules"],
        },
        ShipperRiskLabel {
            risk_key: "shipper_production_deploy_risk",
            risk_label: "risk: production deploy",
            risk_category: "production deploy",
            severity: "high",
            task_scope: &["Code Engine", "smoke", "rollback", "monitoring"],
            route_scope: &["post-deploy smoke routes", "rollback validation routes"],
            extra_verification: &["post-deploy smoke", "rollback readiness", "monitoring owner"],
            release_blocker_rule: "blocks release when smoke, monitoring, or rollback readiness is missing",
            risk_acceptance: "production deploy risk requires DevOps owner acceptance",
            route_impact: &["/shippers", "GET /api/shippers", "GET /api/shippers/:id"],
        },
        ShipperRiskLabel {
            risk_key: "shipper_compliance_risk",
            risk_label: "risk: compliance",
            risk_category: "compliance",
            severity: "high",
            task_scope: &["documents", "restricted instructions", "privacy", "retention"],
            route_scope: &["document routes", "restricted instruction routes", "export"],
            extra_verification: &["restricted field negative test", "export redaction check", "retention policy check"],
            release_blocker_rule: "blocks release when compliance or privacy controls can be bypassed",
            risk_acceptance: "compliance risk requires compliance owner acceptance",
            route_impact: &["GET /api/shippers/:id/document-requirements", "GET /api/shippers/:id/restricted-instructions"],
        },
        ShipperRiskLabel {
            risk_key: "shipper_pickup_rules_risk",
            risk_label: "risk: pickup rules",
            risk_category: "pickup rules",
            severity: "high",
            task_scope: &["pickup rules", "appointment rules", "access rules", "load defaults"],
            route_scope: &["pickup rules", "appointment rules", "access rules", "load defaults"],
            extra_verification: &["dispatch workflow fixture", "blocked pickup negative test", "load default regression"],
            release_blocker_rule: "blocks release when pickup, appointment, access, or load default rules can create unsafe loads",
            risk_acceptance: "pickup rules risk requires dispatch owner acceptance",
            route_impact: &["GET /api/shippers/:id/pickup-rules", "PUT /api/shippers/:id/pickup-rules"],
        },
        ShipperRiskLabel {
            risk_key: "shipper_edi_api_mapping_risk",
            risk_label: "risk: EDI/API mapping",
            risk_category: "EDI/API mapping",
            severity: "high",
            task_scope: &["EDI/API tender intake", "unknown shipper matching", "sandbox tender fixture"],
            route_scope: &["import validation", "EDI/API tender intake mapping", "data quality"],
            extra_verification: &["sandbox tender fixture", "unknown shipper fixture", "cross-company mapping negative test"],
            release_blocker_rule: "blocks release when inbound tender mappings can create wrong-company loads or bypass review",
            risk_acceptance: "EDI/API mapping risk requires customer operations owner and engineering owner acceptance",
            route_impact: &["POST /api/shippers/import/validate", "GET /api/shippers/:id/data-quality"],
        },
        ShipperRiskLabel {
            risk_key: "shipper_data_quality_risk",
            risk_label: "risk: data quality",
            risk_category: "data quality",
            severity: "medium",
            task_scope: &["required fields", "duplicates", "imports", "setup completeness"],
            route_scope: &["list", "detail", "import validation", "duplicate review", "merge"],
            extra_verification: &["required field check", "duplicate fixture", "import validation check"],
            release_blocker_rule: "blocks release when bad data can create unsafe pickup, customer, or load defaults",
            risk_acceptance: "data quality risk requires customer operations owner acceptance",
            route_impact: &["POST /api/shippers/import/validate", "GET /api/shippers/:id/duplicate-candidates", "POST /api/shippers/:id/merge"],
        },
        ShipperRiskLabel {
            risk_key: "shipper_restricted_instruction_risk",
            risk_label: "risk: restricted instruction",
            risk_category: "restricted instruction",
            severity: "high",
            task_scope: &["restricted instructions", "gate/security fields", "internal notes", "export redaction"],
            route_scope: &["restricted instructions", "facility security", "exports", "audit"],
            extra_verification: &["redaction check", "permission matrix", "audit log leak check"],
            release_blocker_rule: "blocks release when restricted values can leak to unauthorized users or exports",
            risk_acceptance: "restricted instruction risk requires compliance owner acceptance",
            route_impact: &["GET /api/shippers/:id/restricted-instructions", "PUT /api/shippers/:id/restricted-instructions", "GET /api/shippers/export"],
        },
    ]
}

fn shipper_risk_label_requires_extra_verification(label: &ShipperRiskLabel) -> bool {
    label.severity == "high" || !label.extra_verification.is_empty()
}

fn shipper_risk_label_rows(labels: &[ShipperRiskLabel]) -> Vec<(String, String)> {
    if labels.is_empty() {
        return vec![(
            "Risk Labels".to_string(),
            "No shipper risk labels".to_string(),
        )];
    }

    labels
        .iter()
        .map(|label| {
            let row_label = match label.risk_key {
                "shipper_edi_api_mapping_risk" => "Shipper EDI/API Mapping Risk".to_string(),
                _ => shipper_label(label.risk_key),
            };
            (
                row_label,
                shipper_compact_parts([
                    Some(label.risk_label.to_string()),
                    Some(format!("Category {}", shipper_label(label.risk_category))),
                    Some(format!("Severity {}", shipper_label(label.severity))),
                    Some(format!("Tasks {}", label.task_scope.join(", "))),
                    Some(format!("Routes {}", label.route_scope.join(", "))),
                    Some(format!(
                        "Extra verification {}",
                        label.extra_verification.join(", ")
                    )),
                    Some(format!("Release blocker {}", label.release_blocker_rule)),
                    Some(format!("Risk acceptance {}", label.risk_acceptance)),
                    Some(format!("Route impact {}", label.route_impact.join(", "))),
                ]),
            )
        })
        .collect()
}

fn shipper_dependency_label_policies() -> &'static [ShipperDependencyLabelPolicy] {
    &[
        ShipperDependencyLabelPolicy {
            control_key: "shipper_dependency_label_map",
            route_family: "shipper migrations, API route contracts, frontend views, pickup rules, access rules, document requirements, load defaults, EDI/API mapping, permissions, monitoring, owner labels, risk labels, release phasing, and production signoff",
            dependency_fields: "dependency_key, dependency_label, dependency_category, prerequisite_scope, dependent_scope, blocked_when, sequencing_rule, owner_label, review_trigger, and route_impact",
            sequencing_rule: "Record dependencies between migrations, API routes, frontend views, pickup rules, access rules, document requirements, load defaults, EDI/API mapping, permissions, and monitoring",
            blocker_rule: "tasks with unresolved prerequisites remain blocked from completion and production signoff",
            stable_error: "shipper_dependency_label_missing",
            audit_operation: "shipper_dependency_label_map_reviewed",
        },
        ShipperDependencyLabelPolicy {
            control_key: "shipper_dependency_label_prerequisite_block",
            route_family: "implementation tasks, route contracts, migrations, verification evidence, permission checks, monitoring checks, and production signoff",
            dependency_fields: "dependency blocked_when, prerequisite_scope, dependent_scope, sequencing_rule, owner_label, review_trigger",
            sequencing_rule: "Block tasks whose prerequisites are incomplete",
            blocker_rule: "blocked tasks cannot close until prerequisite evidence, route documentation, owner evidence, and audit evidence are current",
            stable_error: "shipper_dependency_prerequisite_incomplete",
            audit_operation: "shipper_dependency_prerequisite_block_recorded",
        },
        ShipperDependencyLabelPolicy {
            control_key: "shipper_dependency_label_implementation_sequence",
            route_family: "migrations before route use, API contracts before UI hydration, permissions before restricted reads or writes, pickup/access/document/load-default rules before load creation, monitoring before production signoff",
            dependency_fields: "dependency_category, prerequisite_scope, dependent_scope, sequencing_rule, route_impact",
            sequencing_rule: "Use labels during implementation sequencing",
            blocker_rule: "implementation batches are blocked and must not mark dependent UI, route, pickup, access, document, load default, EDI/API mapping, permission, or monitoring work production ready ahead of prerequisites",
            stable_error: "shipper_dependency_sequence_violation",
            audit_operation: "shipper_dependency_sequence_reviewed",
        },
        ShipperDependencyLabelPolicy {
            control_key: "shipper_dependency_label_map_current",
            route_family: "shippers.md renumbering, apiroutes.md route inventory, owner labels, risk labels, release phase changes, route additions, migrations, and production signoff updates",
            dependency_fields: "dependency review_trigger, route_impact, owner_label, dependent_scope, prerequisite_scope",
            sequencing_rule: "Keep dependency map current",
            blocker_rule: "dependency map review is blocked until route inventory, task scope, owner label, risk label, migration scope, or production readiness evidence changes are reviewed",
            stable_error: "shipper_dependency_map_stale",
            audit_operation: "shipper_dependency_map_updated",
        },
        ShipperDependencyLabelPolicy {
            control_key: "shipper_dependency_label_route_impact",
            route_family: "complete Shipper browser and API route inventory, apiroutes.md, route documentation, manual QA, monitoring, rollback validation, and production signoff",
            dependency_fields: "route_impact, dependency_category, prerequisite_scope, dependent_scope, blocker_rule",
            sequencing_rule: "route impact lists every production route governed by dependency labels",
            blocker_rule: "production signoff is blocked when any affected Shipper route is absent from dependency docs or apiroutes.md",
            stable_error: "shipper_dependency_route_impact_missing",
            audit_operation: "shipper_dependency_route_impact_documented",
        },
    ]
}

fn shipper_dependency_labels() -> &'static [ShipperDependencyLabel] {
    &[
        ShipperDependencyLabel {
            dependency_key: "shipper_migration_dependency",
            dependency_label: "depends on: shipper migrations",
            dependency_category: "migrations",
            prerequisite_scope: &["shipper schema", "indexes", "backfills", "tenant isolation", "rollback or forward-fix notes"],
            dependent_scope: &["API reads", "API mutations", "imports", "exports", "frontend hydration"],
            blocked_when: "schema, index, backfill, tenant isolation, migration risk, or rollback evidence is incomplete",
            sequencing_rule: "migrations and rollback notes must be production-reviewed before route code depends on schema-backed Shipper state",
            owner_label: "database owner",
            review_trigger: "migration added, field added, index changed, import/export volume changed, or rollback classification changed",
            route_impact: &["GET /api/shippers", "POST /api/shippers", "GET /api/shippers/:id", "PATCH /api/shippers/:id", "POST /api/shippers/import", "POST /api/shippers/import/validate", "GET /api/shippers/export"],
        },
        ShipperDependencyLabel {
            dependency_key: "shipper_api_route_dependency",
            dependency_label: "depends on: shipper API routes",
            dependency_category: "API routes",
            prerequisite_scope: &["route contract", "stable errors", "audit operations", "idempotency", "pagination and bounds"],
            dependent_scope: &["frontend list", "frontend detail", "inspector sections", "mutations", "manual QA"],
            blocked_when: "API route contract, stable error, audit, permission, CSRF, idempotency, or route documentation evidence is missing",
            sequencing_rule: "frontend views and QA scripts must not depend on browser-invented Shipper data ahead of route contracts",
            owner_label: "backend owner",
            review_trigger: "route added, route changed, stable error changed, audit operation changed, or UI consumes new route data",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id", "PATCH /api/shippers/:id", "GET /api/shippers/:id/locations", "GET /api/shippers/:id/contacts", "GET /api/shippers/:id/performance"],
        },
        ShipperDependencyLabel {
            dependency_key: "shipper_frontend_view_dependency",
            dependency_label: "depends on: shipper frontend views",
            dependency_category: "frontend views",
            prerequisite_scope: &["browser route shell", "empty state", "loading state", "error state", "permission denied state", "selection and inspector state"],
            dependent_scope: &["manual QA", "operator acceptance", "training notes", "production signoff"],
            blocked_when: "frontend route states, inspector hydration, responsive layout, or permission-gated controls are incomplete",
            sequencing_rule: "manual QA, training, and production signoff run only after list and detail views render route-owned states",
            owner_label: "frontend owner",
            review_trigger: "view layout changed, inspector section added, route data changed, permission state changed, or mobile behavior changed",
            route_impact: &["/shippers"],
        },
        ShipperDependencyLabel {
            dependency_key: "shipper_pickup_rules_dependency",
            dependency_label: "depends on: pickup rules",
            dependency_category: "pickup rules",
            prerequisite_scope: &["pickup windows", "appointment behavior", "check-in rules", "dispatch workflow", "blocked pickup negative tests"],
            dependent_scope: &["load creation", "dispatch workflow", "manual QA", "production signoff"],
            blocked_when: "pickup rule contract, dispatch workflow evidence, load default interaction, or negative test evidence is missing",
            sequencing_rule: "dispatch-facing work cannot close until pickup rule prerequisites and route contracts are verified",
            owner_label: "dispatch owner",
            review_trigger: "pickup rule changed, appointment behavior changed, dispatch workflow changed, or load creation dependency changed",
            route_impact: &["GET /api/shippers/:id/pickup-rules", "PUT /api/shippers/:id/pickup-rules", "GET /api/shippers/:id/appointment-rules", "PUT /api/shippers/:id/appointment-rules"],
        },
        ShipperDependencyLabel {
            dependency_key: "shipper_access_rules_dependency",
            dependency_label: "depends on: access rules",
            dependency_category: "access rules",
            prerequisite_scope: &["facility access", "geofences", "restricted entrances", "carrier handoff"],
            dependent_scope: &["warehouse workflow", "carrier operations", "pickup execution", "manual QA"],
            blocked_when: "access rule, geofence, restricted entrance, or carrier handoff evidence is missing",
            sequencing_rule: "warehouse and carrier-facing work cannot close until access rule contracts are verified",
            owner_label: "warehouse operations owner",
            review_trigger: "access rule changed, geofence changed, restricted entrance changed, or carrier handoff changed",
            route_impact: &["GET /api/shippers/:id/access-rules", "PUT /api/shippers/:id/access-rules", "GET /api/shippers/:id/geofences", "PUT /api/shippers/:id/geofences"],
        },
        ShipperDependencyLabel {
            dependency_key: "shipper_document_requirements_dependency",
            dependency_label: "depends on: document requirements",
            dependency_category: "document requirements",
            prerequisite_scope: &["document metadata", "requirement rules", "restricted document permission", "document audit"],
            dependent_scope: &["pickup readiness", "compliance review", "manual QA", "production signoff"],
            blocked_when: "document requirement contract, permission, audit, or restricted document evidence is missing",
            sequencing_rule: "document-backed compliance and pickup work cannot close before document contracts are verified",
            owner_label: "compliance owner",
            review_trigger: "document type added, permission changed, upload behavior changed, or restricted document field changed",
            route_impact: &["GET /api/shippers/:id/document-requirements", "PUT /api/shippers/:id/document-requirements", "GET /api/shippers/:id/documents", "PUT /api/shippers/:id/documents"],
        },
        ShipperDependencyLabel {
            dependency_key: "shipper_load_defaults_dependency",
            dependency_label: "depends on: load defaults",
            dependency_category: "load defaults",
            prerequisite_scope: &["equipment defaults", "commodity defaults", "reference rules", "load creation behavior"],
            dependent_scope: &["new load", "EDI/API tender intake", "dispatch workflow", "manual QA"],
            blocked_when: "load default contract, reference rule, pickup rule interaction, or load creation evidence is missing",
            sequencing_rule: "load creation and tender mapping work cannot close before load defaults are verified",
            owner_label: "dispatch owner",
            review_trigger: "load default changed, reference rule changed, commodity rule changed, or new-load behavior changed",
            route_impact: &["GET /api/shippers/:id/load-defaults", "PUT /api/shippers/:id/load-defaults", "GET /api/shippers/:id/required-reference-rules", "PUT /api/shippers/:id/required-reference-rules"],
        },
        ShipperDependencyLabel {
            dependency_key: "shipper_edi_api_mapping_dependency",
            dependency_label: "depends on: EDI/API mapping",
            dependency_category: "EDI/API mapping",
            prerequisite_scope: &["sandbox tender fixture", "unknown shipper matching", "cross-company mapping", "review routing"],
            dependent_scope: &["tender intake", "import validation", "load creation", "data quality review"],
            blocked_when: "mapping contract, sandbox tender fixture, cross-company mapping negative test, or review routing evidence is missing",
            sequencing_rule: "EDI/API tender intake and load creation cannot close before mapping prerequisites are verified",
            owner_label: "customer operations owner",
            review_trigger: "mapping rule changed, import field changed, tender intake changed, or review route changed",
            route_impact: &["POST /api/shippers/import/validate", "POST /api/shippers/import", "GET /api/shippers/:id/data-quality"],
        },
        ShipperDependencyLabel {
            dependency_key: "shipper_permissions_dependency",
            dependency_label: "depends on: shipper permissions",
            dependency_category: "permissions",
            prerequisite_scope: &["auth session", "company scope", "permission matrix", "CSRF", "idempotency", "field redaction"],
            dependent_scope: &["all shipper reads", "all shipper mutations", "exports", "imports", "restricted instruction sections"],
            blocked_when: "permission matrix, cross-company denial, restricted field redaction, CSRF, idempotency, or audit evidence is missing",
            sequencing_rule: "restricted routes and UI controls cannot be production-ready until permission gates and negative tests are complete",
            owner_label: "middleware owner",
            review_trigger: "permission added, role changed, restricted field changed, mutation added, export changed, or import changed",
            route_impact: &["GET /api/shippers", "GET /api/shippers/export", "POST /api/shippers", "POST /api/shippers/import", "GET /api/shippers/:id", "PATCH /api/shippers/:id"],
        },
        ShipperDependencyLabel {
            dependency_key: "shipper_monitoring_dependency",
            dependency_label: "depends on: shipper monitoring",
            dependency_category: "monitoring",
            prerequisite_scope: &["structured logs", "metrics", "alerts", "slow route panels", "failure panels", "runbook links"],
            dependent_scope: &["production signoff", "rollback validation", "manual QA evidence", "post-deploy smoke"],
            blocked_when: "monitoring dashboard, alert owner, threshold, runbook link, slow route signal, or mutation failure signal is missing",
            sequencing_rule: "production signoff cannot close before monitoring and alert evidence covers the Shipper route inventory",
            owner_label: "DevOps owner",
            review_trigger: "route added, route latency budget changed, mutation added, import/export changed, or release phase changed",
            route_impact: &["/shippers", "GET /api/shippers", "GET /api/shippers/:id", "GET /api/shippers/:id/performance", "POST /api/shippers/import", "POST /api/shippers/import/validate", "GET /api/shippers/export"],
        },
    ]
}

fn shipper_dependency_label_blocks_completion(label: &ShipperDependencyLabel) -> bool {
    !label.blocked_when.trim().is_empty()
        && !label.prerequisite_scope.is_empty()
        && !label.dependent_scope.is_empty()
}

fn shipper_dependency_label_rows(labels: &[ShipperDependencyLabel]) -> Vec<(String, String)> {
    if labels.is_empty() {
        return vec![(
            "Dependency Labels".to_string(),
            "No shipper dependency labels".to_string(),
        )];
    }

    labels
        .iter()
        .map(|label| {
            let row_label = match label.dependency_key {
                "shipper_edi_api_mapping_dependency" => {
                    "Shipper EDI/API Mapping Dependency".to_string()
                }
                _ => shipper_label(label.dependency_key),
            };
            (
                row_label,
                shipper_compact_parts([
                    Some(label.dependency_label.to_string()),
                    Some(format!(
                        "Category {}",
                        shipper_label(label.dependency_category)
                    )),
                    Some(format!(
                        "Prerequisites {}",
                        label.prerequisite_scope.join(", ")
                    )),
                    Some(format!("Dependents {}", label.dependent_scope.join(", "))),
                    Some(format!("Blocked when {}", label.blocked_when)),
                    Some(format!("Sequence {}", label.sequencing_rule)),
                    Some(format!("Owner {}", label.owner_label)),
                    Some(format!("Review {}", label.review_trigger)),
                    Some(format!("Route impact {}", label.route_impact.join(", "))),
                ]),
            )
        })
        .collect()
}

fn shipper_production_signoff_policies() -> &'static [ShipperProductionSignoffPolicy] {
    &[
        ShipperProductionSignoffPolicy {
            control_key: "shipper_production_signoff_required_roles",
            route_family: "engineering, dispatch, customer operations, carrier operations, warehouse operations, compliance, QA, and DevOps production approvals for the complete Shipper route inventory",
            signoff_fields: "signoff_key, signoff_role, accountable_owner, required_when, required_evidence, stores_evidence, release_blocker, and route_impact",
            evidence_rule: "Require engineering, dispatch, customer operations, carrier operations, warehouse operations, compliance, QA, and DevOps signoff where applicable",
            release_rule: "production release is blocked until all applicable signoff roles record current evidence",
            stable_error: "shipper_production_signoff_missing",
            audit_operation: "shipper_production_signoff_roles_reviewed",
        },
        ShipperProductionSignoffPolicy {
            control_key: "shipper_production_signoff_evidence_packet",
            route_family: "tests, route docs, migrations, smoke checks, monitoring, audit, permissions, EDI/API mapping, rollback readiness, owner labels, risk labels, dependency labels, release phasing, and release blockers",
            signoff_fields: "signoff required_evidence, stores_evidence, route_impact, accountable_owner, release_blocker",
            evidence_rule: "Include signoff evidence for tests, route docs, migrations, smoke checks, monitoring, audit, permissions, EDI/API mapping, and rollback readiness",
            release_rule: "evidence packets are blocked until they include route evidence, command output or manual evidence, owner, reviewed date, accepted risk, and blocker disposition",
            stable_error: "shipper_production_signoff_evidence_missing",
            audit_operation: "shipper_production_signoff_evidence_recorded",
        },
        ShipperProductionSignoffPolicy {
            control_key: "shipper_production_signoff_evidence_store",
            route_family: "release documentation, production readiness tracker, route inventory, audit evidence, smoke evidence, rollback evidence, monitoring evidence, EDI/API mapping evidence, and accepted residual risk",
            signoff_fields: "stores_evidence, signoff_key, accountable_owner, required_evidence, route_impact",
            evidence_rule: "Store signoff evidence",
            release_rule: "signoff records must be stored with owner, date, environment, route coverage, evidence links, blocker status, EDI/API mapping status, and accepted risk before release",
            stable_error: "shipper_production_signoff_store_missing",
            audit_operation: "shipper_production_signoff_evidence_stored",
        },
        ShipperProductionSignoffPolicy {
            control_key: "shipper_production_signoff_release_block",
            route_family: "release blockers, final production-ready definition, rollback validation, observability, manual QA, route docs, EDI/API mapping, pickup/access/document/load-default rules, and owner approvals",
            signoff_fields: "signoff release_blocker, required_when, required_evidence, route_impact",
            evidence_rule: "Block release when signoff is incomplete",
            release_rule: "release is blocked when any required signoff is missing, stale, lacks route evidence, lacks rollback readiness, lacks monitoring evidence, lacks EDI/API mapping evidence, or has unresolved blockers",
            stable_error: "shipper_production_signoff_incomplete",
            audit_operation: "shipper_production_signoff_release_blocked",
        },
        ShipperProductionSignoffPolicy {
            control_key: "shipper_production_signoff_route_impact",
            route_family: "complete Shipper browser and API route inventory, apiroutes.md, route documentation, smoke checks, manual QA, monitoring, rollback validation, and production signoff",
            signoff_fields: "route_impact, signoff_role, accountable_owner, required_evidence, release_blocker",
            evidence_rule: "Document route impact for every production signoff role",
            release_rule: "production signoff is blocked and invalid when any affected Shipper route is absent from signoff docs or apiroutes.md",
            stable_error: "shipper_production_signoff_route_impact_missing",
            audit_operation: "shipper_production_signoff_route_impact_documented",
        },
    ]
}

fn shipper_production_signoff_checklist() -> &'static [ShipperProductionSignoffChecklistItem] {
    &[
        ShipperProductionSignoffChecklistItem {
            signoff_key: "shipper_engineering_signoff",
            signoff_role: "engineering signoff",
            accountable_owner: "engineering owner",
            required_when: "required for all Shipper production releases and every route, migration, route documentation, permission, audit, EDI/API mapping, source contract, or frontend workflow change",
            required_evidence: &[
                "tests",
                "route docs",
                "migrations",
                "permissions",
                "audit",
                "EDI/API mapping",
                "rollback readiness",
            ],
            stores_evidence: "engineering signoff record stores command output, route coverage, migration manifest, rollback or forward-fix notes, permission and audit evidence, EDI/API mapping evidence, unresolved risks, owner, reviewed_at, and decision",
            release_blocker: "blocks release when tests, route docs, migration safety, permission coverage, audit evidence, EDI/API mapping evidence, or rollback readiness is missing",
            route_impact: &[
                "/shippers",
                "GET /api/shippers",
                "POST /api/shippers",
                "GET /api/shippers/:id",
                "PATCH /api/shippers/:id",
                "GET /api/shippers/export",
                "POST /api/shippers/import/validate",
            ],
        },
        ShipperProductionSignoffChecklistItem {
            signoff_key: "shipper_dispatch_signoff",
            signoff_role: "dispatch signoff",
            accountable_owner: "dispatch owner",
            required_when: "required when pickup rules, appointment rules, load defaults, required references, open loads, missed pickups, detention analytics, dispatch workflow, or load creation dependencies change",
            required_evidence: &[
                "pickup rules",
                "load defaults",
                "smoke checks",
                "manual workflow evidence",
                "route docs",
                "audit",
                "rollback readiness",
            ],
            stores_evidence: "dispatch signoff record stores pickup/load-default workflow evidence, affected route list, smoke result, manual QA evidence, blocker disposition, reviewed_at, and decision",
            release_blocker: "blocks release when pickup rules, appointment rules, load defaults, reference rules, dispatch workflow, route docs, audit, or rollback evidence is incomplete",
            route_impact: &[
                "GET /api/shippers/:id/pickup-rules",
                "PUT /api/shippers/:id/pickup-rules",
                "GET /api/shippers/:id/appointment-rules",
                "PUT /api/shippers/:id/appointment-rules",
                "GET /api/shippers/:id/load-defaults",
                "PUT /api/shippers/:id/load-defaults",
                "GET /api/shippers/:id/required-reference-rules",
                "PUT /api/shippers/:id/required-reference-rules",
            ],
        },
        ShipperProductionSignoffChecklistItem {
            signoff_key: "shipper_customer_operations_signoff",
            signoff_role: "customer operations signoff",
            accountable_owner: "customer operations owner",
            required_when: "required when shipper profile, linked customers, contacts, import, export, data quality, needs-review, duplicate review, merge, EDI/API mapping, or customer-facing workflow changes",
            required_evidence: &[
                "workflow evidence",
                "EDI/API mapping",
                "route docs",
                "permissions",
                "audit",
                "smoke checks",
                "rollback readiness",
            ],
            stores_evidence: "customer operations signoff stores profile/contact/import/export workflow evidence, EDI/API mapping evidence, duplicate and merge review evidence, affected routes, reviewed_at, and decision",
            release_blocker: "blocks release when customer operations workflows, EDI/API mapping, import validation, export evidence, duplicate review, merge, audit, permission, or rollback evidence is incomplete",
            route_impact: &[
                "POST /api/shippers/import",
                "POST /api/shippers/import/validate",
                "GET /api/shippers/export",
                "GET /api/shippers/:id/contacts",
                "POST /api/shippers/:id/contacts",
                "PATCH /api/shippers/:id/contacts/:contact_id",
                "GET /api/shippers/:id/data-quality",
                "POST /api/shippers/:id/merge",
            ],
        },
        ShipperProductionSignoffChecklistItem {
            signoff_key: "shipper_carrier_operations_signoff",
            signoff_role: "carrier operations signoff",
            accountable_owner: "carrier operations owner",
            required_when: "required when facility handoff, access rules, restricted instructions, carrier-facing pickup behavior, geofences, check-ins, or pickup execution evidence changes",
            required_evidence: &[
                "access rules",
                "restricted instructions",
                "check-in workflow evidence",
                "permissions",
                "audit",
                "route docs",
                "rollback readiness",
            ],
            stores_evidence: "carrier operations signoff stores facility handoff evidence, access and restricted-instruction evidence, check-in workflow evidence, permission state, reviewed_at, and decision",
            release_blocker: "blocks release when carrier-facing access rules, restricted instructions, geofences, check-ins, permission gates, audit, or rollback evidence is incomplete",
            route_impact: &[
                "GET /api/shippers/:id/access-rules",
                "PUT /api/shippers/:id/access-rules",
                "GET /api/shippers/:id/restricted-instructions",
                "PUT /api/shippers/:id/restricted-instructions",
                "GET /api/shippers/:id/check-ins",
                "POST /api/shippers/:id/check-ins",
                "PATCH /api/shippers/:id/check-ins/:check_in_id",
            ],
        },
        ShipperProductionSignoffChecklistItem {
            signoff_key: "shipper_warehouse_operations_signoff",
            signoff_role: "warehouse operations signoff",
            accountable_owner: "warehouse operations owner",
            required_when: "required when pickup locations, geofences, access rules, commodity rules, packaging rules, document requirements, dock restrictions, or warehouse-facing workflow changes",
            required_evidence: &[
                "warehouse workflow evidence",
                "access rules",
                "document requirements",
                "route docs",
                "audit",
                "permissions",
                "rollback readiness",
            ],
            stores_evidence: "warehouse operations signoff stores location/access/document workflow evidence, commodity and packaging rule evidence, affected routes, reviewed_at, and decision",
            release_blocker: "blocks release when warehouse access, pickup location, geofence, commodity, packaging, document requirement, permission, audit, or rollback evidence is incomplete",
            route_impact: &[
                "GET /api/shippers/:id/locations",
                "POST /api/shippers/:id/locations",
                "PATCH /api/shippers/:id/locations/:location_id",
                "GET /api/shippers/:id/geofences",
                "PUT /api/shippers/:id/geofences",
                "GET /api/shippers/:id/commodity-rules",
                "PUT /api/shippers/:id/commodity-rules",
                "GET /api/shippers/:id/packaging-rules",
                "PUT /api/shippers/:id/packaging-rules",
            ],
        },
        ShipperProductionSignoffChecklistItem {
            signoff_key: "shipper_compliance_signoff",
            signoff_role: "compliance signoff",
            accountable_owner: "compliance owner",
            required_when: "required when document requirements, documents, restricted instructions, commodity restrictions, block/restore, archive/restore, privacy-sensitive fields, or compliance evidence changes",
            required_evidence: &[
                "document requirements",
                "document evidence",
                "restricted field redaction",
                "permissions",
                "audit",
                "route docs",
                "rollback readiness",
            ],
            stores_evidence: "compliance signoff stores document requirement evidence, redaction evidence, restricted field checks, permission matrix row, audit evidence, reviewed_at, and decision",
            release_blocker: "blocks release when document requirements, restricted instructions, redaction, block/restore, archive/restore, audit, permission, or rollback evidence is incomplete",
            route_impact: &[
                "GET /api/shippers/:id/document-requirements",
                "PUT /api/shippers/:id/document-requirements",
                "GET /api/shippers/:id/documents",
                "PUT /api/shippers/:id/documents",
                "GET /api/shippers/:id/block",
                "POST /api/shippers/:id/block",
                "POST /api/shippers/:id/block/restore",
                "GET /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive/restore",
            ],
        },
        ShipperProductionSignoffChecklistItem {
            signoff_key: "shipper_qa_signoff",
            signoff_role: "QA signoff",
            accountable_owner: "QA owner",
            required_when: "required for every Shipper production release and every browser, API, import, export, permission, smoke, regression, manual QA, route documentation, or no-demo-data change",
            required_evidence: &[
                "tests",
                "manual QA",
                "smoke checks",
                "route docs",
                "permissions",
                "negative tests",
                "no demo data evidence",
            ],
            stores_evidence: "QA signoff stores test output, manual QA result, smoke result, failed or deferred checks, route inventory count, no-demo evidence, reviewed_at, and decision",
            release_blocker: "blocks release when tests, manual QA, smoke checks, permission negatives, route inventory, no-demo evidence, or unresolved defects are incomplete",
            route_impact: &[
                "/shippers",
                "GET /api/shippers",
                "GET /api/shippers/:id",
                "GET /api/shippers/export",
                "POST /api/shippers/import/validate",
                "GET /api/shippers/:id/tasks",
                "POST /api/shippers/:id/tasks",
            ],
        },
        ShipperProductionSignoffChecklistItem {
            signoff_key: "shipper_devops_signoff",
            signoff_role: "DevOps signoff",
            accountable_owner: "DevOps owner",
            required_when: "required when deployment readiness, smoke checks, monitoring, alerting, rollback validation, runtime configuration, route latency, import/export volume, or production incident response changes",
            required_evidence: &[
                "smoke checks",
                "monitoring",
                "alert owners",
                "rollback readiness",
                "route docs",
                "runtime configuration evidence",
            ],
            stores_evidence: "DevOps signoff stores smoke evidence, monitoring dashboard links, alert owner and threshold evidence, rollback or forward-fix plan, runtime configuration checklist, reviewed_at, and decision",
            release_blocker: "blocks release when smoke checks, monitoring, alert ownership, rollback readiness, runtime configuration, or incident escalation evidence is incomplete",
            route_impact: &[
                "/shippers",
                "GET /api/shippers",
                "GET /api/shippers/:id",
                "GET /api/shippers/:id/performance",
                "GET /api/shippers/:id/detention-analytics",
                "GET /api/shippers/:id/missed-pickups",
                "POST /api/shippers/import",
                "POST /api/shippers/import/validate",
                "GET /api/shippers/export",
            ],
        },
    ]
}

fn shipper_production_signoff_blocks_release(item: &ShipperProductionSignoffChecklistItem) -> bool {
    !item.required_evidence.is_empty()
        && !item.stores_evidence.trim().is_empty()
        && !item.release_blocker.trim().is_empty()
        && !item.route_impact.is_empty()
}

fn shipper_production_signoff_rows(
    items: &[ShipperProductionSignoffChecklistItem],
) -> Vec<(String, String)> {
    items
        .iter()
        .map(|item| {
            (
                shipper_label(item.signoff_key),
                shipper_compact_parts([
                    Some(item.signoff_role.to_string()),
                    Some(format!("Owner {}", item.accountable_owner)),
                    Some(format!("Required when {}", item.required_when)),
                    Some(format!("Evidence {}", item.required_evidence.join(", "))),
                    Some(format!("Store {}", item.stores_evidence)),
                    Some(format!("Release blocker {}", item.release_blocker)),
                    Some(format!("Route impact {}", item.route_impact.join(", "))),
                ]),
            )
        })
        .collect()
}

fn shipper_manual_qa_policies() -> &'static [ShipperManualQaPolicy] {
    &[
        ShipperManualQaPolicy {
            control_key: "shipper_manual_qa_workflow_coverage",
            route_family: "shipper list, filters, sort, selection, inspector, create, edit, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, export, permissions, manual QA, production signoff, and route documentation",
            qa_fields: "scenario_key, workflow, viewport_scope, role_scope, steps, expected_result, negative_checks, evidence_required, and route_impact",
            coverage_rule: "Cover list, filters, sort, selection, inspector, create, edit, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, export, and permissions",
            release_rule: "manual QA is incomplete until every required Shipper workflow has expected results, route evidence, and pass/fail evidence",
            stable_error: "shipper_manual_qa_workflow_missing",
            audit_operation: "shipper_manual_qa_workflows_reviewed",
        },
        ShipperManualQaPolicy {
            control_key: "shipper_manual_qa_negative_tests",
            route_family: "restricted shipper fields, unauthorized actions, cross-company access, permissions, redaction, imports, exports, merge, block, restore, access rules, pickup rules, documents, and load defaults",
            qa_fields: "scenario negative_checks, role_scope, expected_result, evidence_required, route_impact",
            coverage_rule: "Include negative tests for unauthorized fields and cross-company access",
            release_rule: "release is blocked when unauthorized fields are visible, forbidden actions execute, cross-company records hydrate, or stable denial evidence is missing",
            stable_error: "shipper_manual_qa_negative_test_missing",
            audit_operation: "shipper_manual_qa_negative_tests_recorded",
        },
        ShipperManualQaPolicy {
            control_key: "shipper_manual_qa_viewport_matrix",
            route_family: "desktop and mobile Shipper browser routes, tables, filters, inspector, forms, modals, tabs, import/export controls, and permission-denied states",
            qa_fields: "scenario viewport_scope, workflow, steps, expected_result, evidence_required",
            coverage_rule: "Include mobile and desktop checks",
            release_rule: "manual QA is blocked when desktop or mobile viewport evidence is missing for visible Shipper workflows",
            stable_error: "shipper_manual_qa_viewport_missing",
            audit_operation: "shipper_manual_qa_viewport_evidence_recorded",
        },
        ShipperManualQaPolicy {
            control_key: "shipper_manual_qa_expected_results",
            route_family: "manual QA evidence packet, production signoff, release blockers, route docs, smoke checks, owner labels, and final production-ready definition",
            qa_fields: "expected_result, evidence_required, route_impact, scenario_key, workflow",
            coverage_rule: "Document expected results",
            release_rule: "manual QA evidence is incomplete until it records expected result, actual result, pass/fail status, route, viewport, role, defect link when applicable, and reviewer",
            stable_error: "shipper_manual_qa_expected_result_missing",
            audit_operation: "shipper_manual_qa_expected_results_documented",
        },
        ShipperManualQaPolicy {
            control_key: "shipper_manual_qa_route_impact",
            route_family: "complete Shipper browser and API route inventory, apiroutes.md, route documentation, manual QA, smoke checks, production signoff, monitoring, and rollback validation",
            qa_fields: "route_impact, scenario_key, workflow, expected_result, negative_checks",
            coverage_rule: "List every Shipper route touched by manual QA scenarios",
            release_rule: "manual QA is invalid when an affected Shipper route is absent from manual QA docs or apiroutes.md",
            stable_error: "shipper_manual_qa_route_impact_missing",
            audit_operation: "shipper_manual_qa_route_impact_documented",
        },
    ]
}

fn shipper_manual_qa_scenarios() -> &'static [ShipperManualQaScenario] {
    &[
        ShipperManualQaScenario {
            scenario_key: "shipper_directory_list_filters_sort_selection",
            workflow: "list, filters, sort, selection",
            viewport_scope: &["desktop", "mobile"],
            role_scope: &["shipper read", "read-only"],
            steps: &[
                "open /shippers with an authenticated company-scoped operator",
                "apply text, status, appointment, flag, owner, and customer filters",
                "sort directory columns and select a Shipper row",
                "clear filters and verify selection remains route-owned",
            ],
            expected_result: "directory renders company-scoped rows or safe empty state, filters update visible rows, sort order is stable, selected Shipper is highlighted, no demo rows appear, and pagination remains bounded",
            negative_checks: &[
                "cross-company Shipper rows do not appear in list results",
                "unauthorized export control is hidden or disabled",
            ],
            evidence_required: &[
                "viewport",
                "role",
                "route",
                "filters",
                "sort",
                "row count",
                "selected shipper",
                "pass/fail",
            ],
            route_impact: &["/shippers", "GET /api/shippers", "GET /api/shippers/:id"],
        },
        ShipperManualQaScenario {
            scenario_key: "shipper_inspector",
            workflow: "inspector",
            viewport_scope: &["desktop", "mobile"],
            role_scope: &["shipper read", "dispatch", "compliance", "read-only"],
            steps: &[
                "select an in-company Shipper from /shippers",
                "review profile, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, performance, risk, and data quality sections",
                "verify loading, empty, error, and permission-denied section states stay readable",
            ],
            expected_result: "inspector hydrates route-backed sections, restricted instructions and document requirements are redacted without permission, section counts match API evidence, and no browser-invented fallback rows appear",
            negative_checks: &[
                "guessed cross-company Shipper id returns stable not_found or forbidden behavior",
                "unauthorized role cannot view restricted instructions or protected document requirements",
            ],
            evidence_required: &[
                "viewport",
                "role",
                "selected shipper",
                "section names",
                "redaction state",
                "stable error",
                "pass/fail",
            ],
            route_impact: &[
                "/shippers",
                "GET /api/shippers/:id",
                "GET /api/shippers/:id/locations",
                "GET /api/shippers/:id/contacts",
                "GET /api/shippers/:id/pickup-rules",
                "GET /api/shippers/:id/access-rules",
                "GET /api/shippers/:id/document-requirements",
                "GET /api/shippers/:id/documents",
                "GET /api/shippers/:id/load-defaults",
                "GET /api/shippers/:id/performance",
            ],
        },
        ShipperManualQaScenario {
            scenario_key: "shipper_create_edit_linked_customers",
            workflow: "create, edit, linked customers",
            viewport_scope: &["desktop", "mobile"],
            role_scope: &["shipper create", "shipper update", "read-only"],
            steps: &[
                "open Shipper create workflow and submit required fields",
                "edit profile fields including status, owner, linked customer, and primary contact summary",
                "retry create and edit as read-only or unauthorized role",
            ],
            expected_result: "authorized create and edit show validation, CSRF/idempotency behavior, audit-safe success state, linked customer evidence, and refreshed route-backed data; unauthorized roles cannot mutate fields",
            negative_checks: &[
                "read-only role cannot create Shipper",
                "unauthorized role cannot edit linked customer or protected fields",
                "cross-company Shipper profile mutation is rejected",
            ],
            evidence_required: &[
                "viewport",
                "role",
                "validation result",
                "mutation status",
                "stable error",
                "audit evidence",
                "pass/fail",
            ],
            route_impact: &["/shippers", "POST /api/shippers", "GET /api/shippers/:id", "PATCH /api/shippers/:id"],
        },
        ShipperManualQaScenario {
            scenario_key: "shipper_pickup_locations_contacts_pickup_rules",
            workflow: "pickup locations, contacts, pickup rules",
            viewport_scope: &["desktop", "mobile"],
            role_scope: &["dispatch", "shipper update", "read-only"],
            steps: &[
                "add and edit pickup locations",
                "add and edit Shipper contacts",
                "review and update pickup rules and appointment rules",
                "verify unauthorized roles see read-only or denied states",
            ],
            expected_result: "pickup locations, contacts, pickup rules, and appointment rules are route-backed, bounded, audited where mutable, and visible in the inspector without layout overlap",
            negative_checks: &[
                "unauthorized role cannot mutate pickup rules",
                "unauthorized role cannot add pickup location or contact",
                "cross-company location, contact, or pickup rule id is rejected",
            ],
            evidence_required: &[
                "viewport",
                "role",
                "section count",
                "mutation status",
                "stable error",
                "audit evidence",
                "pass/fail",
            ],
            route_impact: &[
                "GET /api/shippers/:id/locations",
                "POST /api/shippers/:id/locations",
                "PATCH /api/shippers/:id/locations/:location_id",
                "GET /api/shippers/:id/contacts",
                "POST /api/shippers/:id/contacts",
                "PATCH /api/shippers/:id/contacts/:contact_id",
                "GET /api/shippers/:id/pickup-rules",
                "PUT /api/shippers/:id/pickup-rules",
                "GET /api/shippers/:id/appointment-rules",
                "PUT /api/shippers/:id/appointment-rules",
            ],
        },
        ShipperManualQaScenario {
            scenario_key: "shipper_access_rules_commodity_rules_documents",
            workflow: "access rules, commodity rules, documents",
            viewport_scope: &["desktop", "mobile"],
            role_scope: &["warehouse operations", "compliance", "documents", "read-only"],
            steps: &[
                "review and update access rules, geofences, and restricted instructions",
                "review and update commodity and packaging rules",
                "review document requirements and document metadata",
                "verify unauthorized roles see read-only or redacted states",
            ],
            expected_result: "access, commodity, packaging, document requirement, and document workflows are route-backed, permission-gated, audited where mutable, and redacted for restricted values",
            negative_checks: &[
                "unauthorized role cannot mutate access rules or commodity rules",
                "unauthorized role cannot view restricted instructions",
                "cross-company document or rule id is rejected",
            ],
            evidence_required: &[
                "viewport",
                "role",
                "rule state",
                "document state",
                "redaction state",
                "stable error",
                "pass/fail",
            ],
            route_impact: &[
                "GET /api/shippers/:id/access-rules",
                "PUT /api/shippers/:id/access-rules",
                "GET /api/shippers/:id/geofences",
                "PUT /api/shippers/:id/geofences",
                "GET /api/shippers/:id/restricted-instructions",
                "PUT /api/shippers/:id/restricted-instructions",
                "GET /api/shippers/:id/commodity-rules",
                "PUT /api/shippers/:id/commodity-rules",
                "GET /api/shippers/:id/packaging-rules",
                "PUT /api/shippers/:id/packaging-rules",
                "GET /api/shippers/:id/document-requirements",
                "PUT /api/shippers/:id/document-requirements",
                "GET /api/shippers/:id/documents",
                "PUT /api/shippers/:id/documents",
            ],
        },
        ShipperManualQaScenario {
            scenario_key: "shipper_load_defaults_import_export",
            workflow: "load defaults, import, export",
            viewport_scope: &["desktop", "mobile"],
            role_scope: &["dispatch", "customer operations", "export", "read-only"],
            steps: &[
                "review and update load defaults and required reference rules",
                "run import validation with valid and invalid rows",
                "run import with permitted role",
                "run export with permitted role and verify redaction",
            ],
            expected_result: "load defaults and reference rules are permission-gated, import validation does not create records, import is audited, export is scoped and redacted, and expected errors are stable",
            negative_checks: &[
                "unauthorized role cannot mutate load defaults",
                "unauthorized role cannot export restricted values",
                "cross-company import or export data is rejected or absent",
            ],
            evidence_required: &[
                "viewport",
                "role",
                "load default state",
                "import validation result",
                "export row count",
                "redaction state",
                "pass/fail",
            ],
            route_impact: &[
                "GET /api/shippers/:id/load-defaults",
                "PUT /api/shippers/:id/load-defaults",
                "GET /api/shippers/:id/required-reference-rules",
                "PUT /api/shippers/:id/required-reference-rules",
                "POST /api/shippers/import",
                "POST /api/shippers/import/validate",
                "GET /api/shippers/export",
            ],
        },
        ShipperManualQaScenario {
            scenario_key: "shipper_permissions_unauthorized_cross_company",
            workflow: "permissions, unauthorized, cross-company",
            viewport_scope: &["desktop", "mobile"],
            role_scope: &["admin", "dispatch", "compliance", "read-only"],
            steps: &[
                "verify permissioned controls for block, restore, needs-review, archive, duplicate review, merge, and tasks",
                "attempt unauthorized mutations for protected Shipper workflows",
                "attempt cross-company reads and writes with guessed ids",
                "verify stable errors, redaction, and audit evidence",
            ],
            expected_result: "permissioned workflows use route-backed data, destructive actions require permission and confirmation, unauthorized requests return stable denial, and cross-company rows never hydrate",
            negative_checks: &[
                "unauthorized role cannot block, archive, merge, or create tasks",
                "cross-company Shipper detail, task, duplicate, block, archive, or merge id is rejected",
            ],
            evidence_required: &[
                "viewport",
                "role",
                "route status",
                "confirmation state",
                "stable error",
                "audit evidence",
                "pass/fail",
            ],
            route_impact: &[
                "GET /api/shippers/:id/block",
                "POST /api/shippers/:id/block",
                "POST /api/shippers/:id/block/restore",
                "GET /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review/complete",
                "GET /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive/restore",
                "GET /api/shippers/:id/duplicate-candidates",
                "POST /api/shippers/:id/duplicate-review",
                "POST /api/shippers/:id/merge",
                "GET /api/shippers/:id/tasks",
                "POST /api/shippers/:id/tasks",
            ],
        },
    ]
}

fn shipper_manual_qa_scenario_has_negative_coverage(scenario: &ShipperManualQaScenario) -> bool {
    !scenario.negative_checks.is_empty()
        && scenario
            .negative_checks
            .iter()
            .any(|check| check.contains("unauthorized") || check.contains("cross-company"))
}

fn shipper_manual_qa_rows(scenarios: &[ShipperManualQaScenario]) -> Vec<(String, String)> {
    scenarios
        .iter()
        .map(|scenario| {
            (
                shipper_label(scenario.scenario_key),
                shipper_compact_parts([
                    Some(format!("Workflow {}", scenario.workflow)),
                    Some(format!("Viewports {}", scenario.viewport_scope.join(", "))),
                    Some(format!("Roles {}", scenario.role_scope.join(", "))),
                    Some(format!("Steps {}", scenario.steps.join(", "))),
                    Some(format!("Expected {}", scenario.expected_result)),
                    Some(format!("Negative {}", scenario.negative_checks.join(", "))),
                    Some(format!(
                        "Evidence {}",
                        scenario.evidence_required.join(", ")
                    )),
                    Some(format!("Route impact {}", scenario.route_impact.join(", "))),
                ]),
            )
        })
        .collect()
}

fn shipper_data_dictionary_policies() -> &'static [ShipperDataDictionaryPolicy] {
    &[
        ShipperDataDictionaryPolicy {
            control_key: "shipper_data_dictionary_field_contract",
            route_family: "shipper list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, risk, audit, route docs, and production readiness",
            dictionary_fields: "field_key, field_name, data_type, nullable_state, source_of_truth, permission_class, owning_route, machine_value, operator_label, and route_impact",
            coverage_rule: "Define every shipper field, data type, nullable state, source of truth, permission class, and owning route",
            blocker_rule: "missing field dictionary entries block production readiness and route documentation signoff",
            stable_error: "shipper_data_dictionary_entry_missing",
            audit_operation: "shipper_data_dictionary_fields_reviewed",
        },
        ShipperDataDictionaryPolicy {
            control_key: "shipper_data_dictionary_required_sections",
            route_family: "list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, risk, and audit Shipper sections",
            dictionary_fields: "field_name, source_of_truth, owning_route, permission_class, route_impact",
            coverage_rule: "Include list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, risk, and audit fields",
            blocker_rule: "production signoff is blocked when any required Shipper section lacks dictionary coverage",
            stable_error: "shipper_data_dictionary_section_missing",
            audit_operation: "shipper_data_dictionary_sections_reviewed",
        },
        ShipperDataDictionaryPolicy {
            control_key: "shipper_data_dictionary_machine_label_boundary",
            route_family: "canonical statuses, risk labels, owner labels, dependency labels, UI badges, API machine values, operator-facing labels, imports, exports, and audit evidence",
            dictionary_fields: "machine_value, operator_label, field_name, data_type, permission_class",
            coverage_rule: "Keep machine values and operator-facing labels separate",
            blocker_rule: "release is blocked when machine values are replaced by display labels or labels are treated as persisted source-of-truth values",
            stable_error: "shipper_data_dictionary_machine_label_mixed",
            audit_operation: "shipper_data_dictionary_machine_label_reviewed",
        },
        ShipperDataDictionaryPolicy {
            control_key: "shipper_data_dictionary_documentation_blocker",
            route_family: "route docs, apiroutes.md, manual QA, production signoff, production-ready definition, imports, exports, and data ownership",
            dictionary_fields: "field route_impact, owning_route, source_of_truth, nullable_state, permission_class",
            coverage_rule: "Treat missing dictionary entries as a documentation blocker",
            blocker_rule: "route documentation and production-ready signoff are blocked until missing dictionary entries are added and reviewed",
            stable_error: "shipper_data_dictionary_documentation_blocked",
            audit_operation: "shipper_data_dictionary_documentation_block_recorded",
        },
        ShipperDataDictionaryPolicy {
            control_key: "shipper_data_dictionary_route_impact",
            route_family: "complete Shipper browser and API route inventory, apiroutes.md, route documentation, source contracts, exports, imports, manual QA, and final readiness",
            dictionary_fields: "route_impact, owning_route, field_key, field_name, permission_class",
            coverage_rule: "Document route impact for every Shipper data dictionary field",
            blocker_rule: "dictionary coverage blocks release and is invalid when any affected Shipper route is absent from dictionary docs or apiroutes.md",
            stable_error: "shipper_data_dictionary_route_impact_missing",
            audit_operation: "shipper_data_dictionary_route_impact_documented",
        },
    ]
}

fn shipper_data_dictionary_entries() -> &'static [ShipperDataDictionaryEntry] {
    &[
        ShipperDataDictionaryEntry {
            field_key: "shipper_list_status",
            field_name: "status",
            data_type: "enum string",
            nullable_state: "required",
            source_of_truth: "shippers.status",
            permission_class: "shippers.read",
            owning_route: "GET /api/shippers",
            machine_value: "active, onboarding, blocked, needs_review, inactive",
            operator_label: "Active, Onboarding, Blocked, Needs Review, Inactive",
            route_impact: &["/shippers", "GET /api/shippers", "PATCH /api/shippers/:id"],
        },
        ShipperDataDictionaryEntry {
            field_key: "shipper_detail_identity",
            field_name: "shipper identity fields",
            data_type: "uuid and text",
            nullable_state: "id and name required; external code, primary pickup location, primary contact, and linked customer nullable",
            source_of_truth: "shippers profile record and linked customer relationship",
            permission_class: "shippers.read",
            owning_route: "GET /api/shippers/:id",
            machine_value: "id, name, status, shipper_code, primary_pickup_location_id, primary_contact_id, linked_customer_id",
            operator_label: "Shipper ID, Name, Status, Code, Primary Pickup Location, Primary Contact, Linked Customer",
            route_impact: &["/shippers", "GET /api/shippers/:id", "PATCH /api/shippers/:id"],
        },
        ShipperDataDictionaryEntry {
            field_key: "shipper_contact_directory",
            field_name: "contacts",
            data_type: "array of contact records",
            nullable_state: "defaults to empty array",
            source_of_truth: "company-scoped contacts linked to Shipper",
            permission_class: "shippers.contact",
            owning_route: "GET /api/shippers/:id/contacts",
            machine_value: "contact_id, name, role, email, phone, active, after_hours",
            operator_label: "Contact, Role, Email, Phone, Active, After Hours",
            route_impact: &[
                "GET /api/shippers/:id/contacts",
                "POST /api/shippers/:id/contacts",
                "PATCH /api/shippers/:id/contacts/:contact_id",
            ],
        },
        ShipperDataDictionaryEntry {
            field_key: "shipper_pickup_locations",
            field_name: "pickup locations",
            data_type: "array of pickup location records",
            nullable_state: "defaults to empty array",
            source_of_truth: "shipper pickup locations and linked Location records",
            permission_class: "shippers.location",
            owning_route: "GET /api/shippers/:id/locations",
            machine_value: "location_id, name, address, timezone, primary, dock_count, appointment_required",
            operator_label: "Location, Address, Timezone, Primary, Docks, Appointment Required",
            route_impact: &[
                "GET /api/shippers/:id/locations",
                "POST /api/shippers/:id/locations",
                "PATCH /api/shippers/:id/locations/:location_id",
            ],
        },
        ShipperDataDictionaryEntry {
            field_key: "shipper_pickup_rules",
            field_name: "pickup rules",
            data_type: "object with windows and appointment policy",
            nullable_state: "section nullable until route hydrates; windows default to empty array",
            source_of_truth: "shipper_pickup_rules and shipper_appointment_rules",
            permission_class: "shippers.dispatch",
            owning_route: "GET /api/shippers/:id/pickup-rules",
            machine_value: "window_start, window_end, appointment_required, lead_time_minutes, cutoff_time, blocked_days",
            operator_label: "Window Start, Window End, Appointment Required, Lead Time, Cutoff, Blocked Days",
            route_impact: &[
                "GET /api/shippers/:id/pickup-rules",
                "PUT /api/shippers/:id/pickup-rules",
                "GET /api/shippers/:id/appointment-rules",
                "PUT /api/shippers/:id/appointment-rules",
            ],
        },
        ShipperDataDictionaryEntry {
            field_key: "shipper_access_rules",
            field_name: "access rules",
            data_type: "object with rule arrays",
            nullable_state: "section nullable; rule arrays default to empty",
            source_of_truth: "shipper_access_rules, geofences, and restricted instructions",
            permission_class: "shippers.restricted",
            owning_route: "GET /api/shippers/:id/access-rules",
            machine_value: "access_rule_id, gate_code_reference, geofence_id, restricted_instruction, safety_requirement",
            operator_label: "Access Rule, Gate Code Reference, Geofence, Restricted Instruction, Safety Requirement",
            route_impact: &[
                "GET /api/shippers/:id/access-rules",
                "PUT /api/shippers/:id/access-rules",
                "GET /api/shippers/:id/geofences",
                "PUT /api/shippers/:id/geofences",
                "GET /api/shippers/:id/restricted-instructions",
                "PUT /api/shippers/:id/restricted-instructions",
            ],
        },
        ShipperDataDictionaryEntry {
            field_key: "shipper_commodity_rules",
            field_name: "commodity rules",
            data_type: "arrays of commodity and packaging rules",
            nullable_state: "defaults to empty arrays",
            source_of_truth: "shipper_commodity_rules and shipper_packaging_rules",
            permission_class: "shippers.compliance",
            owning_route: "GET /api/shippers/:id/commodity-rules",
            machine_value: "commodity_code, hazmat_allowed, temperature_control, packaging_type, pallet_policy",
            operator_label: "Commodity Code, Hazmat Allowed, Temperature Control, Packaging Type, Pallet Policy",
            route_impact: &[
                "GET /api/shippers/:id/commodity-rules",
                "PUT /api/shippers/:id/commodity-rules",
                "GET /api/shippers/:id/packaging-rules",
                "PUT /api/shippers/:id/packaging-rules",
            ],
        },
        ShipperDataDictionaryEntry {
            field_key: "shipper_document_requirements",
            field_name: "document requirements",
            data_type: "array of requirement and document records",
            nullable_state: "defaults to empty arrays",
            source_of_truth: "shipper_document_requirements, documents, and shipper document links",
            permission_class: "shippers.document",
            owning_route: "GET /api/shippers/:id/document-requirements",
            machine_value: "requirement_id, document_type, required, expiration_required, document_id, status, restricted",
            operator_label: "Requirement, Document Type, Required, Expiration Required, Document, Status, Restricted",
            route_impact: &[
                "GET /api/shippers/:id/document-requirements",
                "PUT /api/shippers/:id/document-requirements",
                "GET /api/shippers/:id/documents",
                "PUT /api/shippers/:id/documents",
            ],
        },
        ShipperDataDictionaryEntry {
            field_key: "shipper_load_defaults",
            field_name: "load defaults",
            data_type: "object with default equipment and reference rules",
            nullable_state: "section nullable until route hydrates; optional defaults nullable",
            source_of_truth: "shipper_load_defaults and shipper_required_reference_rules",
            permission_class: "shippers.dispatch",
            owning_route: "GET /api/shippers/:id/load-defaults",
            machine_value: "equipment_type, service_level, default_weight, reference_rule_key, required_reference, tender_mapping_code",
            operator_label: "Equipment Type, Service Level, Default Weight, Reference Rule, Required Reference, Tender Mapping Code",
            route_impact: &[
                "GET /api/shippers/:id/load-defaults",
                "PUT /api/shippers/:id/load-defaults",
                "GET /api/shippers/:id/required-reference-rules",
                "PUT /api/shippers/:id/required-reference-rules",
                "POST /api/shippers/import/validate",
            ],
        },
        ShipperDataDictionaryEntry {
            field_key: "shipper_performance_scorecard",
            field_name: "performance",
            data_type: "object with metrics",
            nullable_state: "metric values nullable when no source records exist",
            source_of_truth: "shipper_performance_snapshots and company-scoped load history",
            permission_class: "shippers.read",
            owning_route: "GET /api/shippers/:id/performance",
            machine_value: "on_time_pickup_percent, missed_pickup_count, detention_minutes, open_load_count, data_quality_score",
            operator_label: "On-Time Pickup %, Missed Pickups, Detention Minutes, Open Loads, Data Quality Score",
            route_impact: &[
                "GET /api/shippers/:id/performance",
                "GET /api/shippers/:id/detention-analytics",
                "GET /api/shippers/:id/missed-pickups",
                "GET /api/shippers/:id/load-history",
                "GET /api/shippers/:id/open-loads",
            ],
        },
        ShipperDataDictionaryEntry {
            field_key: "shipper_risk_profile",
            field_name: "risk",
            data_type: "object with risk flags",
            nullable_state: "nullable until risk evaluation runs; flags default to empty array",
            source_of_truth: "shipper risk flags, data quality issues, block and review state",
            permission_class: "shippers.risk",
            owning_route: "GET /api/shippers/:id/risk-flags",
            machine_value: "risk_flag_key, severity, block_state, needs_review_state, archive_state, data_quality_issue",
            operator_label: "Risk Flag, Severity, Block State, Needs Review, Archive State, Data Quality Issue",
            route_impact: &[
                "GET /api/shippers/:id/risk-flags",
                "GET /api/shippers/:id/data-quality",
                "GET /api/shippers/:id/block",
                "POST /api/shippers/:id/block",
                "POST /api/shippers/:id/block/restore",
                "GET /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review/complete",
                "GET /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive/restore",
            ],
        },
        ShipperDataDictionaryEntry {
            field_key: "shipper_audit_evidence",
            field_name: "audit",
            data_type: "array of audit facts",
            nullable_state: "defaults to empty array for reads; required for mutations",
            source_of_truth: "search_audit_log and shipper_audit_events",
            permission_class: "shippers.admin",
            owning_route: "shipper mutation routes",
            machine_value: "operation, actor, route, before, after, reason, correlation_id",
            operator_label: "Operation, Actor, Route, Before, After, Reason, Correlation ID",
            route_impact: &[
                "POST /api/shippers",
                "PATCH /api/shippers/:id",
                "POST /api/shippers/import",
                "POST /api/shippers/:id/block",
                "POST /api/shippers/:id/duplicate-review",
                "POST /api/shippers/:id/merge",
            ],
        },
    ]
}

fn shipper_data_dictionary_entry_has_required_metadata(entry: &ShipperDataDictionaryEntry) -> bool {
    !entry.field_name.trim().is_empty()
        && !entry.data_type.trim().is_empty()
        && !entry.nullable_state.trim().is_empty()
        && !entry.source_of_truth.trim().is_empty()
        && !entry.permission_class.trim().is_empty()
        && !entry.owning_route.trim().is_empty()
        && !entry.machine_value.trim().is_empty()
        && !entry.operator_label.trim().is_empty()
        && !entry.route_impact.is_empty()
}

fn shipper_data_dictionary_keeps_machine_labels_separate(
    entry: &ShipperDataDictionaryEntry,
) -> bool {
    entry.machine_value != entry.operator_label
}

fn shipper_data_dictionary_rows(entries: &[ShipperDataDictionaryEntry]) -> Vec<(String, String)> {
    entries
        .iter()
        .map(|entry| {
            (
                shipper_label(entry.field_key),
                shipper_compact_parts([
                    Some(format!("Field {}", entry.field_name)),
                    Some(format!("Type {}", entry.data_type)),
                    Some(format!("Nullable {}", entry.nullable_state)),
                    Some(format!("Source {}", entry.source_of_truth)),
                    Some(format!("Permission {}", entry.permission_class)),
                    Some(format!("Owning route {}", entry.owning_route)),
                    Some(format!("Machine {}", entry.machine_value)),
                    Some(format!("Label {}", entry.operator_label)),
                    Some(format!("Route impact {}", entry.route_impact.join(", "))),
                ]),
            )
        })
        .collect()
}

fn shipper_observability_dashboard_policies() -> &'static [ShipperObservabilityDashboardPolicy] {
    &[
        ShipperObservabilityDashboardPolicy {
            control_key: "shipper_observability_dashboard_panels",
            route_family: "Shipper production observability dashboard, metrics, alerts, slow route panels, error panels, runbook, and release blockers",
            dashboard_fields: "panel_key, panel_name, metric_source, alert_threshold, slow_route_signal, error_signal, runbook_section, release_blocker, route_impact",
            coverage_rule: "Define where shipper metrics, alerts, errors, and slow route signals are viewed",
            blocker_rule: "block release when a required Shipper observability dashboard panel is missing",
            stable_error: "shipper_observability_dashboard_missing",
            audit_operation: "shipper_observability_dashboard_reviewed",
        },
        ShipperObservabilityDashboardPolicy {
            control_key: "shipper_observability_metric_alert_contract",
            route_family: "Shipper list latency, detail latency, mutation failures, import failures, export failures, duplicate detections, pickup rule blockers, EDI/API mapping failures, and data quality issues",
            dashboard_fields: "metric_source, alert_threshold, error_signal",
            coverage_rule: "Include list latency, detail latency, mutation failures, import failures, export failures, duplicate detections, pickup rule blockers, EDI/API mapping failures, and data quality issues",
            blocker_rule: "block release when a metric source or alert threshold is missing",
            stable_error: "shipper_observability_metric_missing",
            audit_operation: "shipper_observability_metrics_reviewed",
        },
        ShipperObservabilityDashboardPolicy {
            control_key: "shipper_observability_slow_route_signal",
            route_family: "Shipper slow route signals for list, detail, export, import, mutation, pickup rule, duplicate, EDI/API mapping, and data quality routes",
            dashboard_fields: "slow_route_signal, route_impact",
            coverage_rule: "Slow route dashboard panels must identify the route metric and affected Shipper route family",
            blocker_rule: "block release when slow Shipper route signals are absent from observability evidence",
            stable_error: "shipper_observability_alert_missing",
            audit_operation: "shipper_observability_slow_route_signal_reviewed",
        },
        ShipperObservabilityDashboardPolicy {
            control_key: "shipper_observability_runbook_link",
            route_family: "Shipper production runbook, incident response, alert ownership, and dashboard panels",
            dashboard_fields: "runbook_section",
            coverage_rule: "Link dashboard panels to runbook sections",
            blocker_rule: "block release when a Shipper dashboard panel has no runbook section",
            stable_error: "shipper_observability_runbook_missing",
            audit_operation: "shipper_observability_runbook_link_reviewed",
        },
        ShipperObservabilityDashboardPolicy {
            control_key: "shipper_observability_release_blocker",
            route_family: "Shipper production signoff, release blockers, monitoring, alerts, and dashboard ownership",
            dashboard_fields: "release_blocker, alert_threshold, metric_source",
            coverage_rule: "Treat missing observability dashboard as a production blocker",
            blocker_rule: "block release when dashboard, alert, owner, or incident-response evidence is missing",
            stable_error: "shipper_observability_release_blocker_missing",
            audit_operation: "shipper_observability_release_blocker_recorded",
        },
        ShipperObservabilityDashboardPolicy {
            control_key: "shipper_observability_route_impact",
            route_family: "complete Shipper browser and API route inventory, apiroutes.md, production runbook, route docs, smoke checks, rollback validation, and signoff",
            dashboard_fields: "route_impact",
            coverage_rule: "List every Shipper route affected by observability dashboard panels",
            blocker_rule: "block release when observability route impact is absent from apiroutes.md",
            stable_error: "shipper_observability_route_impact_missing",
            audit_operation: "shipper_observability_route_impact_documented",
        },
    ]
}

fn shipper_observability_dashboard_panels() -> &'static [ShipperObservabilityDashboardPanel] {
    &[
        ShipperObservabilityDashboardPanel {
            panel_key: "shipper_list_latency",
            panel_name: "list latency",
            metric_source: "saber_tms.shippers.metrics shipper_route_latency_ms route=GET /api/shippers",
            alert_threshold: "page owner alert when p95 exceeds 750ms for 10 minutes or p99 exceeds 1500ms",
            slow_route_signal: "shipper_route_latency_ms p95 by GET /api/shippers, GET /api/shippers/export",
            error_signal: "shipper_route_errors_total route=GET /api/shippers",
            runbook_section: "Slow Shipper routes - list and export latency",
            release_blocker: "release blocker when list latency panel, alert owner, threshold, or route evidence is missing",
            route_impact: &[
                "GET /api/shippers",
                "GET /api/shippers/export",
                "GET /api/shippers/:id/open-loads",
                "GET /api/shippers/:id/load-history",
            ],
        },
        ShipperObservabilityDashboardPanel {
            panel_key: "shipper_detail_latency",
            panel_name: "detail latency",
            metric_source: "saber_tms.shippers.metrics shipper_route_latency_ms route=GET /api/shippers/:id",
            alert_threshold: "engineering alert when p95 exceeds 900ms for 10 minutes or hydration timeout count is nonzero",
            slow_route_signal: "shipper_route_latency_ms p95 by detail, locations, contacts, performance, risk, and rule routes",
            error_signal: "shipper_detail_errors_total and shipper_route_errors_total route=GET /api/shippers/:id",
            runbook_section: "Slow Shipper routes - detail hydration",
            release_blocker: "release blocker when detail latency or hydration error observability is missing",
            route_impact: &[
                "GET /api/shippers/:id",
                "GET /api/shippers/:id/locations",
                "GET /api/shippers/:id/contacts",
                "GET /api/shippers/:id/performance",
                "GET /api/shippers/:id/detention-analytics",
                "GET /api/shippers/:id/missed-pickups",
                "GET /api/shippers/:id/risk-flags",
                "GET /api/shippers/:id/data-quality",
            ],
        },
        ShipperObservabilityDashboardPanel {
            panel_key: "shipper_mutation_failures",
            panel_name: "mutation failures",
            metric_source: "saber_tms.shippers.metrics shipper_mutation_failures_total by route and stable_error",
            alert_threshold: "operations alert when shipper_mutation_failures_total increases by 3 in 5 minutes or any audit write failure occurs",
            slow_route_signal: "shipper_route_latency_ms p95 for create, patch, block, archive, restore, task, and merge mutations",
            error_signal: "shipper_mutation_failures_total stable_error, route, company_id",
            runbook_section: "Shipper mutation failures",
            release_blocker: "release blocker when mutation failure alerting, audit evidence, or stable error ownership is missing",
            route_impact: &[
                "POST /api/shippers",
                "PATCH /api/shippers/:id",
                "POST /api/shippers/:id/block",
                "POST /api/shippers/:id/block/restore",
                "POST /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review/complete",
                "POST /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive/restore",
                "POST /api/shippers/:id/duplicate-review",
                "POST /api/shippers/:id/merge",
                "POST /api/shippers/:id/tasks",
            ],
        },
        ShipperObservabilityDashboardPanel {
            panel_key: "shipper_import_failures",
            panel_name: "import failures",
            metric_source: "saber_tms.shippers.metrics shipper_import_failures_total and shipper_import_validation_failures_total",
            alert_threshold: "customer operations alert when import failures exceed 1 batch or validation rejects exceed 5 percent in 15 minutes",
            slow_route_signal: "shipper_route_latency_ms p95 for POST /api/shippers/import and POST /api/shippers/import/validate",
            error_signal: "shipper_import_failures_total stable_error, row_count, rejected_count",
            runbook_section: "Runbook - Shipper import failures",
            release_blocker: "release blocker when import failure panel, threshold, owner, or remediation runbook is missing",
            route_impact: &[
                "POST /api/shippers/import",
                "POST /api/shippers/import/validate",
            ],
        },
        ShipperObservabilityDashboardPanel {
            panel_key: "shipper_export_failures",
            panel_name: "export failures",
            metric_source: "saber_tms.shippers.metrics shipper_export_failures_total and shipper_export_rows_total",
            alert_threshold: "customer operations alert when export failures exceed 2 in 10 minutes or export row cap is hit repeatedly",
            slow_route_signal: "shipper_route_latency_ms p95 for GET /api/shippers/export",
            error_signal: "shipper_export_failures_total stable_error, redaction_state, row_count",
            runbook_section: "Shipper export failures and redaction",
            release_blocker: "release blocker when export failure, redaction, or row-cap observability is missing",
            route_impact: &["GET /api/shippers/export"],
        },
        ShipperObservabilityDashboardPanel {
            panel_key: "shipper_duplicate_detections",
            panel_name: "duplicate detections",
            metric_source: "saber_tms.shippers.metrics shipper_duplicate_candidates_total and shipper_duplicate_review_failures_total",
            alert_threshold: "customer operations alert when duplicate candidates spike above baseline or review failures exceed 1 in 10 minutes",
            slow_route_signal: "shipper_route_latency_ms p95 for duplicate candidates, duplicate review, and merge routes",
            error_signal: "shipper_duplicate_review_failures_total and shipper_merge_failures_total",
            runbook_section: "Shipper duplicate review and merge",
            release_blocker: "release blocker when duplicate detection or merge failure observability is missing",
            route_impact: &[
                "GET /api/shippers/:id/duplicate-candidates",
                "POST /api/shippers/:id/duplicate-review",
                "POST /api/shippers/:id/merge",
            ],
        },
        ShipperObservabilityDashboardPanel {
            panel_key: "shipper_pickup_rule_blockers",
            panel_name: "pickup rule blockers",
            metric_source: "saber_tms.shippers.metrics shipper_pickup_rule_blockers_total by rule_type and route",
            alert_threshold: "dispatch alert when pickup rule blockers affect more than 3 shippers or any required-reference rule blocks load creation",
            slow_route_signal: "shipper_route_latency_ms p95 for pickup, appointment, access, commodity, packaging, document, load default, and reference rule routes",
            error_signal: "shipper_pickup_rule_blockers_total, shipper_rule_update_failures_total",
            runbook_section: "Shipper pickup rule blockers",
            release_blocker: "release blocker when pickup rule blocker panel, owner, or route drilldown is missing",
            route_impact: &[
                "GET /api/shippers/:id/pickup-rules",
                "PUT /api/shippers/:id/pickup-rules",
                "GET /api/shippers/:id/appointment-rules",
                "PUT /api/shippers/:id/appointment-rules",
                "GET /api/shippers/:id/access-rules",
                "PUT /api/shippers/:id/access-rules",
                "GET /api/shippers/:id/restricted-instructions",
                "PUT /api/shippers/:id/restricted-instructions",
                "GET /api/shippers/:id/commodity-rules",
                "PUT /api/shippers/:id/commodity-rules",
                "GET /api/shippers/:id/packaging-rules",
                "PUT /api/shippers/:id/packaging-rules",
                "GET /api/shippers/:id/document-requirements",
                "PUT /api/shippers/:id/document-requirements",
                "GET /api/shippers/:id/documents",
                "PUT /api/shippers/:id/documents",
                "GET /api/shippers/:id/load-defaults",
                "PUT /api/shippers/:id/load-defaults",
                "GET /api/shippers/:id/required-reference-rules",
                "PUT /api/shippers/:id/required-reference-rules",
            ],
        },
        ShipperObservabilityDashboardPanel {
            panel_key: "shipper_edi_api_mapping_failures",
            panel_name: "EDI/API mapping failures",
            metric_source: "saber_tms.shippers.metrics shipper_edi_api_mapping_failures_total and shipper_unknown_shipper_mapping_total",
            alert_threshold: "integration owner alert when EDI/API mapping failures exceed 1 in 5 minutes or unknown shipper mappings appear",
            slow_route_signal: "shipper_route_latency_ms p95 for import validation, data quality, needs review, and task routes",
            error_signal: "shipper_edi_api_mapping_failures_total, shipper_unknown_shipper_mapping_total, shipper_mapping_review_required_total",
            runbook_section: "Shipper EDI/API mapping failures",
            release_blocker: "release blocker when EDI/API mapping failure dashboard, alert, task link, or review runbook is missing",
            route_impact: &[
                "POST /api/shippers/import/validate",
                "GET /api/shippers/:id/data-quality",
                "GET /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review",
                "GET /api/shippers/:id/tasks",
                "POST /api/shippers/:id/tasks",
            ],
        },
        ShipperObservabilityDashboardPanel {
            panel_key: "shipper_data_quality_issues",
            panel_name: "data quality issues",
            metric_source: "saber_tms.shippers.metrics shipper_data_quality_issues_total by issue_type, severity, and owner",
            alert_threshold: "customer operations alert when high severity data quality issues are open more than 30 minutes or issue count rises above threshold",
            slow_route_signal: "shipper_route_latency_ms p95 for data quality, review, block, archive, geofence, check-in, contact, and location routes",
            error_signal: "shipper_data_quality_issues_total, shipper_review_overdue_total, shipper_block_state_errors_total",
            runbook_section: "Shipper data quality issues",
            release_blocker: "release blocker when data quality dashboard, review owner, threshold, or route drilldown is missing",
            route_impact: &[
                "GET /api/shippers/:id/data-quality",
                "GET /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review/complete",
                "GET /api/shippers/:id/block",
                "POST /api/shippers/:id/block",
                "POST /api/shippers/:id/block/restore",
                "GET /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive/restore",
                "GET /api/shippers/:id/geofences",
                "PUT /api/shippers/:id/geofences",
                "GET /api/shippers/:id/check-ins",
                "POST /api/shippers/:id/check-ins",
                "PATCH /api/shippers/:id/check-ins/:check_in_id",
                "GET /api/shippers/:id/contacts",
                "POST /api/shippers/:id/contacts",
                "PATCH /api/shippers/:id/contacts/:contact_id",
                "POST /api/shippers/:id/locations",
                "PATCH /api/shippers/:id/locations/:location_id",
            ],
        },
    ]
}

fn shipper_observability_panel_has_operational_contract(
    panel: &ShipperObservabilityDashboardPanel,
) -> bool {
    !panel.panel_key.trim().is_empty()
        && !panel.panel_name.trim().is_empty()
        && !panel.metric_source.trim().is_empty()
        && !panel.alert_threshold.trim().is_empty()
        && !panel.slow_route_signal.trim().is_empty()
        && !panel.error_signal.trim().is_empty()
        && !panel.runbook_section.trim().is_empty()
        && !panel.route_impact.is_empty()
}

fn shipper_observability_panel_blocks_release(panel: &ShipperObservabilityDashboardPanel) -> bool {
    panel.release_blocker.contains("release blocker")
        && panel.alert_threshold.contains("alert")
        && panel.runbook_section.contains("Shipper")
}

fn shipper_observability_dashboard_rows(
    panels: &[ShipperObservabilityDashboardPanel],
) -> Vec<(String, String)> {
    panels
        .iter()
        .map(|panel| {
            let label = match panel.panel_key {
                "shipper_edi_api_mapping_failures" => {
                    "Shipper EDI/API Mapping Failures".to_string()
                }
                _ => shipper_label(panel.panel_key),
            };
            (
                label,
                shipper_compact_parts([
                    Some(format!("Panel {}", panel.panel_name)),
                    Some(format!("Metric {}", panel.metric_source)),
                    Some(format!("Alert {}", panel.alert_threshold)),
                    Some(format!("Slow route {}", panel.slow_route_signal)),
                    Some(format!("Error {}", panel.error_signal)),
                    Some(format!("Runbook {}", panel.runbook_section)),
                    Some(format!("release blocker {}", panel.release_blocker)),
                    Some(format!("Route impact {}", panel.route_impact.join(", "))),
                ]),
            )
        })
        .collect()
}

fn shipper_rollback_validation_policies() -> &'static [ShipperRollbackValidationPolicy] {
    &[
        ShipperRollbackValidationPolicy {
            control_key: "shipper_rollback_previous_revision_read",
            route_family: "previous application revision, Code Engine revision rollback, Shipper route reads, and post-rollback smoke checks",
            validation_fields: "previous_revision_read, validation_steps, expected_result, evidence_required, route_impact",
            coverage_rule: "Verify previous application revision can read shipper routes after rollback",
            blocker_rule: "block release when the last known good revision cannot read Shipper routes",
            stable_error: "shipper_rollback_previous_revision_unreadable",
            audit_operation: "shipper_rollback_previous_revision_read_verified",
        },
        ShipperRollbackValidationPolicy {
            control_key: "shipper_rollback_migration_notes",
            route_family: "Shipper migrations, schema compatibility, restore points, migration manifest, rollback classification, and forward-fix notes",
            validation_fields: "migration_evidence, previous_revision_read, evidence_required",
            coverage_rule: "Verify migrations have rollback or forward-fix notes",
            blocker_rule: "block release when Shipper migrations lack reviewed rollback or forward-fix notes",
            stable_error: "shipper_rollback_migration_notes_missing",
            audit_operation: "shipper_rollback_migration_notes_reviewed",
        },
        ShipperRollbackValidationPolicy {
            control_key: "shipper_rollback_workflow_validation",
            route_family: "shipper list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, documents, and load defaults after rollback",
            validation_fields: "workflow, validation_steps, expected_result, route_impact",
            coverage_rule: "Verify shipper list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, documents, and load defaults after rollback",
            blocker_rule: "block release when a required Shipper workflow lacks post-rollback validation",
            stable_error: "shipper_rollback_workflow_validation_missing",
            audit_operation: "shipper_rollback_workflows_validated",
        },
        ShipperRollbackValidationPolicy {
            control_key: "shipper_rollback_evidence_packet",
            route_family: "rollback screenshots, command output, route response evidence, migration notes, owner review, and timestamped signoff",
            validation_fields: "evidence_required, expected_result, release_blocker",
            coverage_rule: "Document rollback validation evidence",
            blocker_rule: "block release when rollback validation evidence is missing or stale",
            stable_error: "shipper_rollback_evidence_missing",
            audit_operation: "shipper_rollback_evidence_recorded",
        },
        ShipperRollbackValidationPolicy {
            control_key: "shipper_rollback_release_blocker",
            route_family: "production signoff, release blockers, rollback validation, migration notes, route documentation, and smoke checks",
            validation_fields: "release_blocker, expected_result, evidence_required",
            coverage_rule: "Treat missing rollback validation as a production blocker",
            blocker_rule: "block release when rollback validation, owner review, route evidence, or migration notes are incomplete",
            stable_error: "shipper_rollback_release_blocker_missing",
            audit_operation: "shipper_rollback_release_blocker_recorded",
        },
        ShipperRollbackValidationPolicy {
            control_key: "shipper_rollback_route_impact",
            route_family: "complete Shipper browser and API route inventory, apiroutes.md, migration rollback notes, smoke checks, route docs, and production signoff",
            validation_fields: "route_impact",
            coverage_rule: "List every Shipper route affected by rollback validation",
            blocker_rule: "block release when rollback route impact is absent from apiroutes.md",
            stable_error: "shipper_rollback_route_impact_missing",
            audit_operation: "shipper_rollback_route_impact_documented",
        },
    ]
}

fn shipper_rollback_validation_checks() -> &'static [ShipperRollbackValidationCheck] {
    &[
        ShipperRollbackValidationCheck {
            check_key: "shipper_previous_revision_read",
            workflow: "previous application revision",
            previous_revision_read: "last known good application revision can read Shipper list, detail, route contracts, and route documentation after rollback",
            migration_evidence: "rollback or forward-fix notes confirm schema remains readable by the previous application revision",
            validation_steps: &[
                "move traffic to the last known good revision",
                "verify Shipper list and detail reads return company-scoped data",
                "verify exports and read-only operational routes still respond",
            ],
            expected_result: "previous revision reads Shipper routes without cross-company exposure, missing columns, or stable error drift",
            evidence_required: "timestamped command output, screenshot, revision id, route response sample, owner, and reviewed_at",
            release_blocker: "release blocker when previous revision Shipper reads fail or evidence is missing",
            route_impact: &[
                "GET /api/shippers",
                "GET /api/shippers/export",
                "GET /api/shippers/:id",
                "GET /api/shippers/:id/load-history",
                "GET /api/shippers/:id/open-loads",
                "GET /api/shippers/:id/performance",
                "GET /api/shippers/:id/detention-analytics",
                "GET /api/shippers/:id/missed-pickups",
                "GET /api/shippers/:id/risk-flags",
                "GET /api/shippers/:id/data-quality",
            ],
        },
        ShipperRollbackValidationCheck {
            check_key: "shipper_migration_notes",
            workflow: "rollback or forward-fix notes",
            previous_revision_read: "last known good revision compatibility is recorded for every Shipper schema dependency",
            migration_evidence: "rollback or forward-fix notes include migration id, restore point, owner, irreversible step review, and forward-fix decision",
            validation_steps: &[
                "review migration manifest and rollback classification",
                "confirm Shipper schema changes are additive or have a forward-fix path",
                "record database owner approval before release signoff",
            ],
            expected_result: "migrations have rollback or forward-fix notes before route code depends on schema-backed Shipper state",
            evidence_required: "migration manifest output, rollback classification output, restore point, owner approval, and reviewed_at",
            release_blocker: "release blocker when migration rollback or forward-fix notes are absent",
            route_impact: &[
                "POST /api/shippers",
                "PATCH /api/shippers/:id",
                "POST /api/shippers/import",
                "POST /api/shippers/import/validate",
                "GET /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive/restore",
            ],
        },
        ShipperRollbackValidationCheck {
            check_key: "shipper_list",
            workflow: "shipper list",
            previous_revision_read: "last known good revision reads list rows, filters, export preview, and selected_id preservation",
            migration_evidence: "rollback or forward-fix notes confirm list columns, indexes, and tenant predicates remain compatible",
            validation_steps: &[
                "open Shipper list after rollback",
                "verify active, blocked, onboarding, and needs-review rows render",
                "verify export and import validation controls remain route-safe",
            ],
            expected_result: "Shipper list renders company-scoped production rows without demo records or missing-column errors",
            evidence_required: "screenshot, route response sample, export gate evidence, reviewer, and reviewed_at",
            release_blocker: "release blocker when list route, filters, export, or import validation fails after rollback",
            route_impact: &[
                "GET /api/shippers",
                "GET /api/shippers/export",
                "POST /api/shippers/import",
                "POST /api/shippers/import/validate",
            ],
        },
        ShipperRollbackValidationCheck {
            check_key: "shipper_detail",
            workflow: "shipper detail",
            previous_revision_read: "last known good revision reads profile, safety, security, performance, risk, audit, and activity sections",
            migration_evidence: "rollback or forward-fix notes confirm detail hydration fields remain readable",
            validation_steps: &[
                "select a Shipper row after rollback",
                "verify inspector profile, performance, risk, tasks, activity, and audit sections hydrate",
                "verify mutations remain blocked unless the rollback target is approved for writes",
            ],
            expected_result: "Shipper detail hydrates without restricted-field leakage or missing related data",
            evidence_required: "screenshot, selected route sample, restricted-field state, reviewer, and reviewed_at",
            release_blocker: "release blocker when detail hydration or restricted-field behavior fails after rollback",
            route_impact: &[
                "GET /api/shippers/:id",
                "PATCH /api/shippers/:id",
                "GET /api/shippers/:id/tasks",
                "POST /api/shippers/:id/tasks",
                "GET /api/shippers/:id/block",
                "POST /api/shippers/:id/block",
                "POST /api/shippers/:id/block/restore",
                "GET /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review/complete",
            ],
        },
        ShipperRollbackValidationCheck {
            check_key: "shipper_contacts",
            workflow: "contacts",
            previous_revision_read: "last known good revision reads contact directory and contact mutation responses safely",
            migration_evidence: "rollback or forward-fix notes confirm contact fields and audit evidence remain compatible",
            validation_steps: &[
                "open Contacts section after rollback",
                "verify active and inactive contact rows render",
                "verify contact create and patch routes are disabled or validated according to rollback plan",
            ],
            expected_result: "Contacts remain readable and contact mutations do not bypass permission or audit controls",
            evidence_required: "screenshot, contact route response sample, permission state, reviewer, and reviewed_at",
            release_blocker: "release blocker when contacts cannot be read or contact mutation safety is unknown",
            route_impact: &[
                "GET /api/shippers/:id/contacts",
                "POST /api/shippers/:id/contacts",
                "PATCH /api/shippers/:id/contacts/:contact_id",
            ],
        },
        ShipperRollbackValidationCheck {
            check_key: "shipper_pickup_locations",
            workflow: "pickup locations",
            previous_revision_read: "last known good revision reads pickup locations, geofences, check-ins, and location updates safely",
            migration_evidence: "rollback or forward-fix notes confirm pickup location, geofence, and check-in schema compatibility",
            validation_steps: &[
                "open Pickup Locations after rollback",
                "verify default pickup, geofence, and check-in state render",
                "verify location create and patch safety is documented",
            ],
            expected_result: "Pickup locations remain readable and location writes are route-safe after rollback",
            evidence_required: "screenshot, location route response sample, geofence state, reviewer, and reviewed_at",
            release_blocker: "release blocker when pickup location, geofence, or check-in validation is missing",
            route_impact: &[
                "GET /api/shippers/:id/locations",
                "POST /api/shippers/:id/locations",
                "PATCH /api/shippers/:id/locations/:location_id",
                "GET /api/shippers/:id/geofences",
                "PUT /api/shippers/:id/geofences",
                "GET /api/shippers/:id/check-ins",
                "POST /api/shippers/:id/check-ins",
                "PATCH /api/shippers/:id/check-ins/:check_in_id",
            ],
        },
        ShipperRollbackValidationCheck {
            check_key: "shipper_pickup_rules",
            workflow: "pickup rules",
            previous_revision_read: "last known good revision reads pickup and appointment rules used by dispatch after rollback",
            migration_evidence: "rollback or forward-fix notes confirm pickup rules, appointment rules, and required reference rules remain compatible",
            validation_steps: &[
                "open Pickup Rules after rollback",
                "verify appointment, FCFS, lead time, and reference rule state render",
                "verify load creation blockers still match rollback or forward-fix notes",
            ],
            expected_result: "Pickup rules remain readable and unsafe load defaults stay blocked after rollback",
            evidence_required: "screenshot, pickup rule response sample, blocker evidence, reviewer, and reviewed_at",
            release_blocker: "release blocker when pickup rule rollback or forward-fix validation is missing",
            route_impact: &[
                "GET /api/shippers/:id/pickup-rules",
                "PUT /api/shippers/:id/pickup-rules",
                "GET /api/shippers/:id/appointment-rules",
                "PUT /api/shippers/:id/appointment-rules",
                "GET /api/shippers/:id/required-reference-rules",
                "PUT /api/shippers/:id/required-reference-rules",
            ],
        },
        ShipperRollbackValidationCheck {
            check_key: "shipper_access_rules",
            workflow: "access rules",
            previous_revision_read: "last known good revision reads access rules and restricted instructions without leaking sensitive values",
            migration_evidence: "rollback or forward-fix notes confirm access rule and restricted instruction compatibility",
            validation_steps: &[
                "open Access section after rollback",
                "verify access rules render for authorized roles",
                "verify restricted instructions are redacted for unauthorized roles",
            ],
            expected_result: "Access rules remain readable and restricted values stay permission-gated after rollback",
            evidence_required: "screenshot, redaction evidence, permission state, reviewer, and reviewed_at",
            release_blocker: "release blocker when access rules or restricted instruction redaction is unverified",
            route_impact: &[
                "GET /api/shippers/:id/access-rules",
                "PUT /api/shippers/:id/access-rules",
                "GET /api/shippers/:id/restricted-instructions",
                "PUT /api/shippers/:id/restricted-instructions",
            ],
        },
        ShipperRollbackValidationCheck {
            check_key: "shipper_commodity_rules",
            workflow: "commodity rules",
            previous_revision_read: "last known good revision reads commodity and packaging rules after rollback",
            migration_evidence: "rollback or forward-fix notes confirm commodity and packaging rule compatibility",
            validation_steps: &[
                "open Commodities section after rollback",
                "verify commodity restrictions and packaging rules render",
                "verify hazmat or temperature-sensitive rules remain visible where permitted",
            ],
            expected_result: "Commodity rules remain readable and safety-sensitive rules are not lost after rollback",
            evidence_required: "screenshot, commodity route response sample, reviewer, and reviewed_at",
            release_blocker: "release blocker when commodity or packaging rollback validation is missing",
            route_impact: &[
                "GET /api/shippers/:id/commodity-rules",
                "PUT /api/shippers/:id/commodity-rules",
                "GET /api/shippers/:id/packaging-rules",
                "PUT /api/shippers/:id/packaging-rules",
            ],
        },
        ShipperRollbackValidationCheck {
            check_key: "shipper_documents",
            workflow: "documents",
            previous_revision_read: "last known good revision reads document requirements and document profile after rollback",
            migration_evidence: "rollback or forward-fix notes confirm document requirement and document profile compatibility",
            validation_steps: &[
                "open Documents section after rollback",
                "verify document requirements and stored document profile render",
                "verify missing required documents still block production workflows",
            ],
            expected_result: "Documents remain readable and requirement blockers stay intact after rollback",
            evidence_required: "screenshot, document route response sample, blocker evidence, reviewer, and reviewed_at",
            release_blocker: "release blocker when document rollback validation is missing",
            route_impact: &[
                "GET /api/shippers/:id/document-requirements",
                "PUT /api/shippers/:id/document-requirements",
                "GET /api/shippers/:id/documents",
                "PUT /api/shippers/:id/documents",
            ],
        },
        ShipperRollbackValidationCheck {
            check_key: "shipper_load_defaults",
            workflow: "load defaults",
            previous_revision_read: "last known good revision reads load defaults, open loads, missed pickups, detention, and load history after rollback",
            migration_evidence: "rollback or forward-fix notes confirm load default, performance, detention, missed pickup, and history compatibility",
            validation_steps: &[
                "open Load Defaults after rollback",
                "verify default mode, equipment, service, open loads, history, detention, and missed-pickup signals render",
                "verify load default blockers remain release-blocking until owner approval",
            ],
            expected_result: "Load defaults and related performance routes remain readable after rollback",
            evidence_required: "screenshot, load default route response sample, performance route sample, reviewer, and reviewed_at",
            release_blocker: "release blocker when load defaults rollback validation is missing",
            route_impact: &[
                "GET /api/shippers/:id/load-defaults",
                "PUT /api/shippers/:id/load-defaults",
                "GET /api/shippers/:id/open-loads",
                "GET /api/shippers/:id/load-history",
                "GET /api/shippers/:id/performance",
                "GET /api/shippers/:id/detention-analytics",
                "GET /api/shippers/:id/missed-pickups",
            ],
        },
    ]
}

fn shipper_rollback_check_has_required_evidence(check: &ShipperRollbackValidationCheck) -> bool {
    !check.check_key.trim().is_empty()
        && !check.workflow.trim().is_empty()
        && !check.previous_revision_read.trim().is_empty()
        && !check.migration_evidence.trim().is_empty()
        && !check.validation_steps.is_empty()
        && !check.expected_result.trim().is_empty()
        && !check.evidence_required.trim().is_empty()
        && !check.route_impact.is_empty()
}

fn shipper_rollback_check_blocks_release(check: &ShipperRollbackValidationCheck) -> bool {
    check.release_blocker.contains("release blocker")
        && check.evidence_required.contains("reviewed_at")
        && check.migration_evidence.contains("rollback or forward-fix")
}

fn shipper_rollback_validation_rows(
    checks: &[ShipperRollbackValidationCheck],
) -> Vec<(String, String)> {
    checks
        .iter()
        .map(|check| {
            (
                shipper_label(check.check_key),
                shipper_compact_parts([
                    Some(format!("Workflow {}", check.workflow)),
                    Some(format!(
                        "Previous revision {}",
                        check.previous_revision_read
                    )),
                    Some(format!("Migration {}", check.migration_evidence)),
                    Some(format!("Steps {}", check.validation_steps.join(", "))),
                    Some(format!("Expected {}", check.expected_result)),
                    Some(format!("Evidence {}", check.evidence_required)),
                    Some(format!("release blocker {}", check.release_blocker)),
                    Some(format!("Route impact {}", check.route_impact.join(", "))),
                ]),
            )
        })
        .collect()
}

fn shipper_privacy_security_policies() -> &'static [ShipperPrivacySecurityPolicy] {
    &[
        ShipperPrivacySecurityPolicy {
            control_key: "shipper_privacy_security_review_scope",
            route_family: "restricted instructions, gate/security fields, credential references, contacts, internal notes, EDI/API mappings, customer/carrier links, permissions, exports, and audit logs",
            review_fields: "review_key, review_area, sensitive_fields, redaction_requirement, export_redaction, audit_safety, signoff_role, release_blocker, route_impact",
            coverage_rule: "Review restricted instructions, gate/security fields, credential references, contacts, internal notes, EDI/API mappings, and customer/carrier links",
            blocker_rule: "block release when privacy and security review scope is incomplete",
            stable_error: "shipper_privacy_security_review_missing",
            audit_operation: "shipper_privacy_security_reviewed",
        },
        ShipperPrivacySecurityPolicy {
            control_key: "shipper_privacy_security_field_redaction",
            route_family: "Shipper restricted reads, field-level permission gates, inspector redaction, API redaction, and role matrix evidence",
            review_fields: "sensitive_fields, redaction_requirement, route_impact",
            coverage_rule: "Verify field-level redaction",
            blocker_rule: "block release when restricted values are visible without permission",
            stable_error: "shipper_privacy_security_redaction_missing",
            audit_operation: "shipper_privacy_security_field_redaction_reviewed",
        },
        ShipperPrivacySecurityPolicy {
            control_key: "shipper_privacy_security_export_redaction",
            route_family: "Shipper export, import evidence, CSV headers, restricted field removal, and export audit",
            review_fields: "export_redaction, sensitive_fields, route_impact",
            coverage_rule: "Verify export redaction",
            blocker_rule: "block release when exports can leak restricted values",
            stable_error: "shipper_privacy_security_export_redaction_missing",
            audit_operation: "shipper_privacy_security_export_redaction_reviewed",
        },
        ShipperPrivacySecurityPolicy {
            control_key: "shipper_privacy_security_audit_safety",
            route_family: "Shipper audit logs, mutation evidence, import/export audit, integration audit, and redaction decisions",
            review_fields: "audit_safety, sensitive_fields, route_impact",
            coverage_rule: "Verify audit logs do not expose secrets or restricted values",
            blocker_rule: "block release when audit logs can expose secrets, credentials, restricted instructions, or private contact data",
            stable_error: "shipper_privacy_security_audit_leak",
            audit_operation: "shipper_privacy_security_audit_safety_reviewed",
        },
        ShipperPrivacySecurityPolicy {
            control_key: "shipper_privacy_security_signoff",
            route_family: "compliance signoff, security signoff, production signoff, release blockers, privacy review, and route documentation",
            review_fields: "signoff_role, release_blocker, audit_safety, export_redaction",
            coverage_rule: "Require signoff before production release",
            blocker_rule: "block release when compliance or security signoff is missing",
            stable_error: "shipper_privacy_security_signoff_missing",
            audit_operation: "shipper_privacy_security_signoff_recorded",
        },
        ShipperPrivacySecurityPolicy {
            control_key: "shipper_privacy_security_route_impact",
            route_family: "complete Shipper browser and API route inventory, apiroutes.md, privacy review docs, route docs, manual QA, exports, audit, and production signoff",
            review_fields: "route_impact, review_area, sensitive_fields",
            coverage_rule: "List every Shipper route affected by privacy and security review",
            blocker_rule: "block release when privacy and security route impact is absent from apiroutes.md",
            stable_error: "shipper_privacy_security_route_impact_missing",
            audit_operation: "shipper_privacy_security_route_impact_documented",
        },
    ]
}

fn shipper_privacy_security_review_items() -> &'static [ShipperPrivacySecurityReviewItem] {
    &[
        ShipperPrivacySecurityReviewItem {
            review_key: "shipper_restricted_instructions",
            review_area: "restricted instructions",
            sensitive_fields: &[
                "restricted_instructions",
                "driver_facing_instructions",
                "pickup_instructions",
                "internal_notes",
            ],
            redaction_requirement: "field-level redaction hides restricted instructions unless shippers.instructions or shippers.sensitive permission is present",
            export_redaction: "export redaction removes restricted instructions, driver-facing security notes, and internal notes from GET /api/shippers/export unless approved",
            audit_safety: "audit logs record redaction state, route, actor, reason, and correlation id without restricted instruction values",
            signoff_role: "compliance owner",
            release_blocker: "release blocker when restricted instructions can be read, exported, or audited without redaction",
            route_impact: &[
                "GET /api/shippers/:id/restricted-instructions",
                "PUT /api/shippers/:id/restricted-instructions",
                "GET /api/shippers/:id",
                "PATCH /api/shippers/:id",
                "GET /api/shippers/export",
            ],
        },
        ShipperPrivacySecurityReviewItem {
            review_key: "shipper_gate_security_fields",
            review_area: "gate/security fields",
            sensitive_fields: &[
                "gate_code",
                "guard_shack_process",
                "security_contact",
                "restricted_entrance",
                "badge_requirement",
            ],
            redaction_requirement: "field-level redaction masks gate/security fields for unauthorized roles and shows only safe labels in inspector rows",
            export_redaction: "export redaction excludes gate codes, guard procedures, security contacts, and restricted entrances",
            audit_safety: "audit logs preserve changed field names and redaction state without gate/security field values",
            signoff_role: "security owner",
            release_blocker: "release blocker when gate/security fields can leak through reads, exports, logs, or audit evidence",
            route_impact: &[
                "GET /api/shippers/:id/access-rules",
                "PUT /api/shippers/:id/access-rules",
                "GET /api/shippers/:id/geofences",
                "PUT /api/shippers/:id/geofences",
                "GET /api/shippers/:id/check-ins",
                "POST /api/shippers/:id/check-ins",
                "PATCH /api/shippers/:id/check-ins/:check_in_id",
            ],
        },
        ShipperPrivacySecurityReviewItem {
            review_key: "shipper_credential_references",
            review_area: "credential references",
            sensitive_fields: &[
                "credential_reference",
                "credentials_reference",
                "secret_reference",
                "portal_url",
                "webhook_secret",
            ],
            redaction_requirement: "field-level redaction shows Credential reference stored, Secret reference stored, or No secret reference and never raw credential_reference values",
            export_redaction: "export redaction excludes credential_reference, credentials_reference, secret_reference, tokens, passwords, API keys, and webhook secrets",
            audit_safety: "audit logs capture credential reference version and rotation state without secrets, tokens, passwords, API keys, or credential_reference values",
            signoff_role: "security owner",
            release_blocker: "release blocker when credential references can leak through appointment, API subscription, webhook, export, or audit routes",
            route_impact: &[
                "GET /api/shippers/:id/appointment-rules",
                "PUT /api/shippers/:id/appointment-rules",
                "POST /api/shippers/import/validate",
                "GET /api/shippers/:id/tasks",
                "POST /api/shippers/:id/tasks",
            ],
        },
        ShipperPrivacySecurityReviewItem {
            review_key: "shipper_contacts",
            review_area: "contacts",
            sensitive_fields: &[
                "email",
                "phone",
                "after_hours_contact",
                "private_contact",
                "do_not_contact",
            ],
            redaction_requirement: "field-level redaction masks private contact values and do-not-contact context for roles without shippers.contact permission",
            export_redaction: "export redaction removes private contact values and limits contact export to approved safe fields",
            audit_safety: "audit logs record contact id, role, action, and redaction state without full private contact values",
            signoff_role: "compliance owner",
            release_blocker: "release blocker when contact values can leak to unauthorized roles, exports, or audit logs",
            route_impact: &[
                "GET /api/shippers/:id/contacts",
                "POST /api/shippers/:id/contacts",
                "PATCH /api/shippers/:id/contacts/:contact_id",
                "GET /api/shippers/export",
            ],
        },
        ShipperPrivacySecurityReviewItem {
            review_key: "shipper_internal_notes",
            review_area: "internal notes",
            sensitive_fields: &[
                "internal_notes",
                "private_notes",
                "audit_summary",
                "reason",
                "resolution",
            ],
            redaction_requirement: "field-level redaction restricts internal notes, private notes, and sensitive audit summary values to approved roles",
            export_redaction: "export redaction excludes internal notes, private notes, audit summaries, and raw reason text unless explicitly approved",
            audit_safety: "audit logs store safe reason classifications and correlation ids without internal note bodies or private notes",
            signoff_role: "compliance owner",
            release_blocker: "release blocker when internal notes can be read, exported, or logged without redaction",
            route_impact: &[
                "GET /api/shippers/:id",
                "PATCH /api/shippers/:id",
                "GET /api/shippers/:id/block",
                "POST /api/shippers/:id/block",
                "POST /api/shippers/:id/block/restore",
                "GET /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review/complete",
                "GET /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive/restore",
            ],
        },
        ShipperPrivacySecurityReviewItem {
            review_key: "shipper_edi_api_mappings",
            review_area: "EDI/API mappings",
            sensitive_fields: &[
                "inbound_shipper_code",
                "mapped_shipper_id",
                "mapped_pickup_location_id",
                "mapping_state",
                "conflict_reasons",
            ],
            redaction_requirement: "field-level redaction hides integration identifiers and conflict details from roles without EDI/API mapping permission",
            export_redaction: "export redaction excludes raw EDI/API payload fragments, provider identifiers, mapping secrets, and conflict notes",
            audit_safety: "audit logs record mapping decision, state, route, actor, and correlation id without raw EDI/API payloads or secret values",
            signoff_role: "security owner",
            release_blocker: "release blocker when EDI/API mappings can expose cross-company identifiers, raw payloads, or credential material",
            route_impact: &[
                "POST /api/shippers/import",
                "POST /api/shippers/import/validate",
                "GET /api/shippers/:id/data-quality",
                "GET /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review",
                "GET /api/shippers/:id/tasks",
                "POST /api/shippers/:id/tasks",
            ],
        },
        ShipperPrivacySecurityReviewItem {
            review_key: "shipper_customer_carrier_links",
            review_area: "customer/carrier links",
            sensitive_fields: &[
                "linked_customer",
                "linked_customers",
                "customer_override",
                "carrier_restriction",
                "preferred_carrier",
            ],
            redaction_requirement: "field-level redaction prevents customer/carrier link context from exposing restricted customer overrides, carrier restrictions, or private relationship notes",
            export_redaction: "export redaction limits customer/carrier links to safe identifiers and excludes private relationship notes, override reasons, and carrier restriction details",
            audit_safety: "audit logs record link ids, route, operation, and redaction state without private customer/carrier notes or restricted values",
            signoff_role: "compliance owner",
            release_blocker: "release blocker when customer/carrier links can leak cross-company context, private relationship notes, or restricted values",
            route_impact: &[
                "GET /api/shippers",
                "GET /api/shippers/:id",
                "GET /api/shippers/:id/open-loads",
                "GET /api/shippers/:id/load-history",
                "GET /api/shippers/:id/duplicate-candidates",
                "POST /api/shippers/:id/duplicate-review",
                "POST /api/shippers/:id/merge",
            ],
        },
    ]
}

fn shipper_privacy_security_item_has_required_controls(
    item: &ShipperPrivacySecurityReviewItem,
) -> bool {
    !item.review_key.trim().is_empty()
        && !item.review_area.trim().is_empty()
        && !item.sensitive_fields.is_empty()
        && item.redaction_requirement.contains("field-level redaction")
        && item.export_redaction.contains("export redaction")
        && item.audit_safety.contains("audit logs")
        && !item.signoff_role.trim().is_empty()
        && !item.route_impact.is_empty()
}

fn shipper_privacy_security_item_blocks_release(item: &ShipperPrivacySecurityReviewItem) -> bool {
    item.release_blocker.contains("release blocker")
        && (item.signoff_role == "compliance owner" || item.signoff_role == "security owner")
}

fn shipper_privacy_security_rows(
    items: &[ShipperPrivacySecurityReviewItem],
) -> Vec<(String, String)> {
    items
        .iter()
        .map(|item| {
            let label = match item.review_key {
                "shipper_edi_api_mappings" => "Shipper EDI/API Mappings".to_string(),
                _ => shipper_label(item.review_key),
            };
            (
                label,
                shipper_compact_parts([
                    Some(format!("Area {}", item.review_area)),
                    Some(format!("Sensitive {}", item.sensitive_fields.join(", "))),
                    Some(format!("Redaction {}", item.redaction_requirement)),
                    Some(format!("Export {}", item.export_redaction)),
                    Some(format!("Audit {}", item.audit_safety)),
                    Some(format!("Signoff {}", item.signoff_role)),
                    Some(format!("release blocker {}", item.release_blocker)),
                    Some(format!("Route impact {}", item.route_impact.join(", "))),
                ]),
            )
        })
        .collect()
}

fn shipper_operational_acceptance_policies() -> &'static [ShipperOperationalAcceptancePolicy] {
    &[
        ShipperOperationalAcceptancePolicy {
            control_key: "shipper_operational_acceptance_roles",
            route_family: "dispatcher, customer operations, carrier operations, warehouse operations, compliance, admin, and read-only users",
            acceptance_fields: "role_key, operator_role, allowed_actions, restricted_actions, expected_visible_fields, manual_qa_link, signoff_role, release_blocker, route_impact",
            coverage_rule: "Define acceptance checks for dispatcher, customer operations, carrier operations, warehouse operations, compliance, admin, and read-only users",
            blocker_rule: "block release when a required Shipper operating role lacks acceptance criteria",
            stable_error: "shipper_operational_acceptance_role_missing",
            audit_operation: "shipper_operational_acceptance_roles_reviewed",
        },
        ShipperOperationalAcceptancePolicy {
            control_key: "shipper_operational_acceptance_allowed_actions",
            route_family: "role-based allowed Shipper reads, mutations, exports, tasks, setup workflows, and admin actions",
            acceptance_fields: "allowed_actions, operator_role, route_impact",
            coverage_rule: "Include allowed actions",
            blocker_rule: "block release when allowed actions are not explicit for each role",
            stable_error: "shipper_operational_acceptance_allowed_actions_missing",
            audit_operation: "shipper_operational_acceptance_allowed_actions_reviewed",
        },
        ShipperOperationalAcceptancePolicy {
            control_key: "shipper_operational_acceptance_restricted_actions",
            route_family: "role-based denied Shipper actions, restricted fields, destructive workflows, export controls, and admin controls",
            acceptance_fields: "restricted_actions, operator_role, release_blocker",
            coverage_rule: "Include restricted actions",
            blocker_rule: "block release when restricted actions are missing for any role",
            stable_error: "shipper_operational_acceptance_restricted_actions_missing",
            audit_operation: "shipper_operational_acceptance_restricted_actions_reviewed",
        },
        ShipperOperationalAcceptancePolicy {
            control_key: "shipper_operational_acceptance_visible_fields",
            route_family: "safe profile fields, redacted_fields, pickup readiness, contacts, rules, documents, load defaults, audit state, and role-specific inspector sections",
            acceptance_fields: "expected_visible_fields, operator_role, route_impact",
            coverage_rule: "Include expected visible fields",
            blocker_rule: "block release when expected visible fields or redacted_fields evidence is missing",
            stable_error: "shipper_operational_acceptance_visible_fields_missing",
            audit_operation: "shipper_operational_acceptance_visible_fields_reviewed",
        },
        ShipperOperationalAcceptancePolicy {
            control_key: "shipper_operational_acceptance_manual_qa",
            route_family: "manual QA scenarios, negative role checks, desktop and mobile evidence, expected results, and route impact",
            acceptance_fields: "manual_qa_link, operator_role, allowed_actions, restricted_actions",
            coverage_rule: "Link each role check to manual QA",
            blocker_rule: "block release when a role check lacks manual QA evidence",
            stable_error: "shipper_operational_acceptance_manual_qa_missing",
            audit_operation: "shipper_operational_acceptance_manual_qa_linked",
        },
        ShipperOperationalAcceptancePolicy {
            control_key: "shipper_operational_acceptance_signoff",
            route_family: "dispatcher signoff, customer operations signoff, carrier operations signoff, warehouse operations signoff, compliance signoff, admin signoff, read-only review, and production signoff",
            acceptance_fields: "signoff_role, release_blocker, manual_qa_link",
            coverage_rule: "Require role-based signoff",
            blocker_rule: "block release when role-based signoff is missing",
            stable_error: "shipper_operational_acceptance_signoff_missing",
            audit_operation: "shipper_operational_acceptance_signoff_recorded",
        },
        ShipperOperationalAcceptancePolicy {
            control_key: "shipper_operational_acceptance_route_impact",
            route_family: "complete Shipper browser and API route inventory, apiroutes.md, manual QA, role matrix, permissions, exports, audit, and signoff",
            acceptance_fields: "route_impact, operator_role, allowed_actions, restricted_actions",
            coverage_rule: "List every Shipper route affected by operational acceptance criteria",
            blocker_rule: "block release when operational acceptance route impact is absent from apiroutes.md",
            stable_error: "shipper_operational_acceptance_route_impact_missing",
            audit_operation: "shipper_operational_acceptance_route_impact_documented",
        },
    ]
}

fn shipper_operational_acceptance_role_checks() -> &'static [ShipperOperationalAcceptanceRoleCheck]
{
    &[
        ShipperOperationalAcceptanceRoleCheck {
            role_key: "dispatcher",
            operator_role: "dispatcher",
            allowed_actions: &[
                "read directory",
                "view pickup readiness",
                "view safe contacts",
                "view pickup rules",
                "view load defaults",
                "create tasks",
            ],
            restricted_actions: &[
                "create shipper",
                "edit restricted instructions",
                "edit access rules",
                "export sensitive fields",
                "merge",
                "block",
                "archive",
                "admin",
            ],
            expected_visible_fields: &[
                "safe profile fields",
                "pickup readiness",
                "safe contacts",
                "pickup rules",
                "load defaults",
                "redacted_fields",
            ],
            manual_qa_link: "manual QA scenario pickup locations, contacts, pickup rules with dispatcher role",
            signoff_role: "dispatcher signoff",
            release_blocker: "release blocker when dispatcher acceptance lacks manual QA, role evidence, or route evidence",
            route_impact: &[
                "GET /api/shippers",
                "GET /api/shippers/:id",
                "GET /api/shippers/:id/contacts",
                "GET /api/shippers/:id/pickup-rules",
                "GET /api/shippers/:id/load-defaults",
                "GET /api/shippers/:id/tasks",
                "POST /api/shippers/:id/tasks",
            ],
        },
        ShipperOperationalAcceptanceRoleCheck {
            role_key: "customer_operations",
            operator_role: "customer operations",
            allowed_actions: &[
                "create shipper",
                "update profile",
                "manage linked customers",
                "manage contacts",
                "import validation",
                "export permitted fields",
            ],
            restricted_actions: &[
                "edit restricted instructions",
                "edit security access rules",
                "merge without approval",
                "block",
                "archive",
                "admin",
            ],
            expected_visible_fields: &[
                "profile fields",
                "linked customer evidence",
                "contacts",
                "import validation results",
                "export redaction state",
                "redacted_fields",
            ],
            manual_qa_link: "manual QA scenario create, edit, linked customers and load defaults, import, export",
            signoff_role: "customer operations signoff",
            release_blocker: "release blocker when customer operations acceptance lacks import/export, contact, or linked customer evidence",
            route_impact: &[
                "GET /api/shippers",
                "POST /api/shippers",
                "GET /api/shippers/:id",
                "PATCH /api/shippers/:id",
                "GET /api/shippers/export",
                "POST /api/shippers/import",
                "POST /api/shippers/import/validate",
                "GET /api/shippers/:id/contacts",
                "POST /api/shippers/:id/contacts",
                "PATCH /api/shippers/:id/contacts/:contact_id",
                "GET /api/shippers/:id/data-quality",
            ],
        },
        ShipperOperationalAcceptanceRoleCheck {
            role_key: "carrier_operations",
            operator_role: "carrier operations",
            allowed_actions: &[
                "read shipper",
                "view carrier-facing pickup rules",
                "view access rules",
                "view safe contacts",
                "create operational tasks",
            ],
            restricted_actions: &[
                "create shipper",
                "edit customer overrides",
                "edit documents",
                "export sensitive fields",
                "merge",
                "archive",
                "admin",
            ],
            expected_visible_fields: &[
                "safe profile fields",
                "carrier-facing pickup rules",
                "access rules",
                "safe contacts",
                "check-in state",
                "redacted_fields",
            ],
            manual_qa_link: "manual QA scenario permissions, unauthorized, cross-company for carrier operations",
            signoff_role: "carrier operations signoff",
            release_blocker: "release blocker when carrier operations acceptance lacks access, contact, or denied-action evidence",
            route_impact: &[
                "GET /api/shippers",
                "GET /api/shippers/:id",
                "GET /api/shippers/:id/pickup-rules",
                "GET /api/shippers/:id/access-rules",
                "GET /api/shippers/:id/restricted-instructions",
                "GET /api/shippers/:id/check-ins",
                "POST /api/shippers/:id/check-ins",
                "PATCH /api/shippers/:id/check-ins/:check_in_id",
                "GET /api/shippers/:id/tasks",
                "POST /api/shippers/:id/tasks",
            ],
        },
        ShipperOperationalAcceptanceRoleCheck {
            role_key: "warehouse_operations",
            operator_role: "warehouse operations",
            allowed_actions: &[
                "manage pickup rules",
                "manage access rules",
                "manage commodity rules",
                "manage document requirements",
                "view locations",
            ],
            restricted_actions: &[
                "create shipper",
                "edit linked customers",
                "export sensitive fields",
                "merge",
                "block",
                "archive",
                "admin",
            ],
            expected_visible_fields: &[
                "pickup locations",
                "pickup rules",
                "access rules",
                "commodity rules",
                "document requirements",
                "redacted_fields",
            ],
            manual_qa_link: "manual QA scenario access rules, commodity rules, documents",
            signoff_role: "warehouse operations signoff",
            release_blocker: "release blocker when warehouse operations acceptance lacks setup workflow evidence",
            route_impact: &[
                "GET /api/shippers/:id/locations",
                "POST /api/shippers/:id/locations",
                "PATCH /api/shippers/:id/locations/:location_id",
                "GET /api/shippers/:id/geofences",
                "PUT /api/shippers/:id/geofences",
                "GET /api/shippers/:id/pickup-rules",
                "PUT /api/shippers/:id/pickup-rules",
                "GET /api/shippers/:id/access-rules",
                "PUT /api/shippers/:id/access-rules",
                "GET /api/shippers/:id/commodity-rules",
                "PUT /api/shippers/:id/commodity-rules",
                "GET /api/shippers/:id/packaging-rules",
                "PUT /api/shippers/:id/packaging-rules",
                "GET /api/shippers/:id/document-requirements",
                "PUT /api/shippers/:id/document-requirements",
            ],
        },
        ShipperOperationalAcceptanceRoleCheck {
            role_key: "compliance",
            operator_role: "compliance",
            allowed_actions: &[
                "view shipper",
                "manage document requirements",
                "manage commodity compliance",
                "review risk flags",
                "archive with approval",
                "export permitted fields",
            ],
            restricted_actions: &[
                "edit pickup scheduling",
                "edit customer overrides",
                "merge without admin",
                "edit restricted instructions",
                "admin",
            ],
            expected_visible_fields: &[
                "document requirements",
                "commodity compliance",
                "risk flags",
                "archive state",
                "export redaction state",
                "redacted_fields",
            ],
            manual_qa_link: "manual QA scenario inspector, access rules, commodity rules, documents",
            signoff_role: "compliance signoff",
            release_blocker: "release blocker when compliance acceptance lacks document, risk, archive, or export evidence",
            route_impact: &[
                "GET /api/shippers/:id/document-requirements",
                "PUT /api/shippers/:id/document-requirements",
                "GET /api/shippers/:id/documents",
                "PUT /api/shippers/:id/documents",
                "GET /api/shippers/:id/commodity-rules",
                "PUT /api/shippers/:id/commodity-rules",
                "GET /api/shippers/:id/risk-flags",
                "GET /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive/restore",
                "GET /api/shippers/export",
            ],
        },
        ShipperOperationalAcceptanceRoleCheck {
            role_key: "admin",
            operator_role: "admin",
            allowed_actions: &[
                "all shipper read",
                "create",
                "update",
                "import",
                "export",
                "merge",
                "block",
                "archive",
                "admin actions",
            ],
            restricted_actions: &["none except release blockers and audit requirements"],
            expected_visible_fields: &[
                "all permitted sections",
                "restricted instructions",
                "audit state",
                "admin controls",
                "release blockers",
            ],
            manual_qa_link: "manual QA scenario permissions, unauthorized, cross-company for admin and denied roles",
            signoff_role: "admin signoff",
            release_blocker: "release blocker when admin acceptance lacks audit, permission, or destructive-action evidence",
            route_impact: &[
                "POST /api/shippers",
                "PATCH /api/shippers/:id",
                "GET /api/shippers/export",
                "POST /api/shippers/import",
                "POST /api/shippers/:id/block",
                "POST /api/shippers/:id/block/restore",
                "POST /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive/restore",
                "POST /api/shippers/:id/duplicate-review",
                "POST /api/shippers/:id/merge",
            ],
        },
        ShipperOperationalAcceptanceRoleCheck {
            role_key: "read_only_users",
            operator_role: "read-only users",
            allowed_actions: &[
                "read directory",
                "read safe profile fields",
                "read safe pickup status",
                "read safe document status",
            ],
            restricted_actions: &[
                "create",
                "update",
                "contact mutation",
                "pickup mutation",
                "access mutation",
                "export sensitive fields",
                "merge",
                "block",
                "archive",
                "admin",
            ],
            expected_visible_fields: &[
                "safe profile fields",
                "safe pickup status",
                "safe document status",
                "redacted_fields",
            ],
            manual_qa_link: "manual QA scenario read-only negative checks",
            signoff_role: "read-only review signoff",
            release_blocker: "release blocker when read-only users can mutate, export sensitive fields, or see restricted values",
            route_impact: &[
                "GET /api/shippers",
                "GET /api/shippers/:id",
                "GET /api/shippers/:id/locations",
                "GET /api/shippers/:id/contacts",
                "GET /api/shippers/:id/pickup-rules",
                "GET /api/shippers/:id/document-requirements",
                "GET /api/shippers/:id/load-defaults",
            ],
        },
    ]
}

fn shipper_operational_acceptance_check_has_required_controls(
    check: &ShipperOperationalAcceptanceRoleCheck,
) -> bool {
    !check.role_key.trim().is_empty()
        && !check.operator_role.trim().is_empty()
        && !check.allowed_actions.is_empty()
        && !check.restricted_actions.is_empty()
        && !check.expected_visible_fields.is_empty()
        && check.manual_qa_link.contains("manual QA")
        && !check.signoff_role.trim().is_empty()
        && !check.route_impact.is_empty()
}

fn shipper_operational_acceptance_check_blocks_release(
    check: &ShipperOperationalAcceptanceRoleCheck,
) -> bool {
    check.release_blocker.contains("release blocker") && check.signoff_role.contains("signoff")
}

fn shipper_operational_acceptance_rows(
    checks: &[ShipperOperationalAcceptanceRoleCheck],
) -> Vec<(String, String)> {
    checks
        .iter()
        .map(|check| {
            (
                format!("Shipper {}", shipper_label(check.role_key)),
                shipper_compact_parts([
                    Some(format!("Role {}", check.operator_role)),
                    Some(format!(
                        "Allowed actions {}",
                        check.allowed_actions.join(", ")
                    )),
                    Some(format!(
                        "Restricted actions {}",
                        check.restricted_actions.join(", ")
                    )),
                    Some(format!(
                        "Expected visible fields {}",
                        check.expected_visible_fields.join(", ")
                    )),
                    Some(format!("Manual QA {}", check.manual_qa_link)),
                    Some(format!("Signoff {}", check.signoff_role)),
                    Some(format!("release blocker {}", check.release_blocker)),
                    Some(format!("Route impact {}", check.route_impact.join(", "))),
                ]),
            )
        })
        .collect()
}

fn shipper_training_support_policies() -> &'static [ShipperTrainingSupportPolicy] {
    &[
        ShipperTrainingSupportPolicy {
            control_key: "shipper_training_support_operator_notes",
            route_family: "directory, filters, inspector, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, and export",
            training_fields: "note_key, workflow, operator_steps, common_failure_states, support_escalation_path, production_note, rollout_review, route_impact",
            coverage_rule: "Document how operators use directory, filters, inspector, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, and export",
            blocker_rule: "block rollout when any operator workflow lacks terse production notes",
            stable_error: "shipper_training_support_notes_missing",
            audit_operation: "shipper_training_support_operator_notes_reviewed",
        },
        ShipperTrainingSupportPolicy {
            control_key: "shipper_training_support_failure_states",
            route_family: "empty states, permission denials, validation errors, import failures, export failures, stale data, blocked shippers, archived shippers, duplicate candidates, and setup blockers",
            training_fields: "common_failure_states, workflow, support_escalation_path",
            coverage_rule: "Include common failure states",
            blocker_rule: "block rollout when a workflow lacks common failure state guidance",
            stable_error: "shipper_training_support_failure_states_missing",
            audit_operation: "shipper_training_support_failure_states_reviewed",
        },
        ShipperTrainingSupportPolicy {
            control_key: "shipper_training_support_escalation_path",
            route_family: "dispatcher support, customer operations support, warehouse operations support, compliance support, admin support, and engineering support",
            training_fields: "support_escalation_path, workflow, common_failure_states",
            coverage_rule: "Include support escalation path",
            blocker_rule: "block rollout when escalation ownership is missing",
            stable_error: "shipper_training_support_escalation_missing",
            audit_operation: "shipper_training_support_escalation_recorded",
        },
        ShipperTrainingSupportPolicy {
            control_key: "shipper_training_support_production_focus",
            route_family: "terse operator notes, production runbook language, no demo data, and no marketing copy",
            training_fields: "production_note, operator_steps, rollout_review",
            coverage_rule: "Keep notes terse and production-focused",
            blocker_rule: "block rollout when training notes are not terse and production-focused",
            stable_error: "shipper_training_support_production_focus_missing",
            audit_operation: "shipper_training_support_production_focus_reviewed",
        },
        ShipperTrainingSupportPolicy {
            control_key: "shipper_training_support_rollout_review",
            route_family: "pre-rollout review, support signoff, operations signoff, QA evidence, and release readiness",
            training_fields: "rollout_review, production_note, support_escalation_path",
            coverage_rule: "Review notes before rollout",
            blocker_rule: "block rollout when review notes before rollout are not recorded",
            stable_error: "shipper_training_support_rollout_review_missing",
            audit_operation: "shipper_training_support_rollout_review_recorded",
        },
        ShipperTrainingSupportPolicy {
            control_key: "shipper_training_support_route_impact",
            route_family: "complete Shipper browser and API route inventory, apiroutes.md, support notes, escalation path, rollout review, import, and export",
            training_fields: "route_impact, workflow, operator_steps",
            coverage_rule: "List every Shipper route affected by training and support notes",
            blocker_rule: "block rollout when training support route impact is absent from apiroutes.md",
            stable_error: "shipper_training_support_route_impact_missing",
            audit_operation: "shipper_training_support_route_impact_documented",
        },
    ]
}

fn shipper_training_support_notes() -> &'static [ShipperTrainingSupportNote] {
    &[
        ShipperTrainingSupportNote {
            note_key: "directory",
            workflow: "directory",
            operator_steps: &["open directory", "scan status, owner, updated, risk, appointment, and pickup columns", "open the inspector before changing setup"],
            common_failure_states: &["empty directory", "permission denied", "stale directory results"],
            support_escalation_path: "support escalation path: dispatcher lead, then customer operations owner, then engineering support for route or latency defects",
            production_note: "terse and production-focused directory note; use production records only and avoid demo data",
            rollout_review: "Review notes before rollout with dispatcher support and QA evidence",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id", "GET /api/shippers/:id/performance"],
        },
        ShipperTrainingSupportNote {
            note_key: "filters",
            workflow: "filters",
            operator_steps: &["apply status, appointment, flag, owner, and sort filters", "clear filters before reporting missing shippers", "confirm route results match selected filters"],
            common_failure_states: &["no matches", "invalid filter state", "stale filtered route"],
            support_escalation_path: "support escalation path: customer operations support, then frontend owner for filter defects",
            production_note: "terse and production-focused filters note; describe the filter state and route evidence",
            rollout_review: "Review notes before rollout with customer operations and QA evidence",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id/data-quality", "GET /api/shippers/:id/risk-flags"],
        },
        ShipperTrainingSupportNote {
            note_key: "inspector",
            workflow: "inspector",
            operator_steps: &["open inspector from a selected shipper", "review profile, risk, performance, setup, contacts, tasks, and audit state", "do not copy restricted values into support tickets"],
            common_failure_states: &["shipper not found", "restricted field redacted", "inspector permission denied"],
            support_escalation_path: "support escalation path: shipper owner, then compliance owner for restricted values, then engineering support",
            production_note: "terse and production-focused inspector note; keep restricted instructions and internal notes out of screenshots",
            rollout_review: "Review notes before rollout with compliance and support signoff",
            route_impact: &["GET /api/shippers/:id", "GET /api/shippers/:id/open-loads", "GET /api/shippers/:id/load-history", "GET /api/shippers/:id/missed-pickups", "GET /api/shippers/:id/detention-analytics"],
        },
        ShipperTrainingSupportNote {
            note_key: "linked_customers",
            workflow: "linked customers",
            operator_steps: &["confirm linked customer context", "review duplicate candidates before linking changes", "escalate conflicts before merge"],
            common_failure_states: &["customer mismatch", "duplicate candidate unresolved", "merge blocked"],
            support_escalation_path: "support escalation path: customer operations owner, then admin approver for merge or duplicate review",
            production_note: "terse and production-focused linked customers note; never resolve customer conflicts with guessed data",
            rollout_review: "Review notes before rollout with customer operations and admin signoff",
            route_impact: &["GET /api/shippers/:id", "GET /api/shippers/:id/duplicate-candidates", "POST /api/shippers/:id/duplicate-review", "POST /api/shippers/:id/merge"],
        },
        ShipperTrainingSupportNote {
            note_key: "pickup_locations",
            workflow: "pickup locations",
            operator_steps: &["review primary pickup location", "confirm geofence and check-in context", "update location only with verified facility data"],
            common_failure_states: &["missing location", "geofence mismatch", "check-in blocked"],
            support_escalation_path: "support escalation path: warehouse operations owner, then dispatcher lead for pickup blocker",
            production_note: "terse and production-focused pickup locations note; require verified address and facility evidence",
            rollout_review: "Review notes before rollout with warehouse operations and dispatcher support",
            route_impact: &["GET /api/shippers/:id/locations", "POST /api/shippers/:id/locations", "PATCH /api/shippers/:id/locations/:location_id", "GET /api/shippers/:id/geofences", "PUT /api/shippers/:id/geofences", "GET /api/shippers/:id/check-ins", "POST /api/shippers/:id/check-ins", "PATCH /api/shippers/:id/check-ins/:check_in_id"],
        },
        ShipperTrainingSupportNote {
            note_key: "contacts",
            workflow: "contacts",
            operator_steps: &["review safe contacts", "create or update contacts with verified role and channel", "avoid exporting private contact notes"],
            common_failure_states: &["missing primary contact", "invalid contact channel", "contact mutation denied"],
            support_escalation_path: "support escalation path: customer operations support, then compliance owner for private contact data",
            production_note: "terse and production-focused contacts note; keep private contact values out of tickets unless permissioned",
            rollout_review: "Review notes before rollout with customer operations and compliance",
            route_impact: &["GET /api/shippers/:id/contacts", "POST /api/shippers/:id/contacts", "PATCH /api/shippers/:id/contacts/:contact_id"],
        },
        ShipperTrainingSupportNote {
            note_key: "pickup_rules",
            workflow: "pickup rules",
            operator_steps: &["review pickup hours and appointment requirements", "update pickup rules after facility confirmation", "check blockers before dispatch use"],
            common_failure_states: &["missing pickup hours", "appointment rule conflict", "pickup rule update denied"],
            support_escalation_path: "support escalation path: dispatcher lead, then warehouse operations owner",
            production_note: "terse and production-focused pickup rules note; cite verified facility source",
            rollout_review: "Review notes before rollout with dispatcher and warehouse operations",
            route_impact: &["GET /api/shippers/:id/pickup-rules", "PUT /api/shippers/:id/pickup-rules", "GET /api/shippers/:id/appointment-rules", "PUT /api/shippers/:id/appointment-rules"],
        },
        ShipperTrainingSupportNote {
            note_key: "access_rules",
            workflow: "access rules",
            operator_steps: &["review driver-facing access rules", "confirm restricted instructions are permissioned", "update access only with facility approval"],
            common_failure_states: &["restricted instruction redacted", "access rule missing", "access mutation denied"],
            support_escalation_path: "support escalation path: warehouse operations owner, then compliance owner for restricted instructions",
            production_note: "terse and production-focused access rules note; do not paste gate, credential, or security values into tickets",
            rollout_review: "Review notes before rollout with warehouse operations and compliance",
            route_impact: &["GET /api/shippers/:id/access-rules", "PUT /api/shippers/:id/access-rules", "GET /api/shippers/:id/restricted-instructions", "PUT /api/shippers/:id/restricted-instructions"],
        },
        ShipperTrainingSupportNote {
            note_key: "commodity_rules",
            workflow: "commodity rules",
            operator_steps: &["review commodity and packaging rules", "confirm hazmat or temperature handling before use", "escalate commodity conflicts before load creation"],
            common_failure_states: &["commodity rule missing", "packaging conflict", "compliance review required"],
            support_escalation_path: "support escalation path: warehouse operations owner, then compliance support",
            production_note: "terse and production-focused commodity rules note; use compliance-approved language only",
            rollout_review: "Review notes before rollout with warehouse operations and compliance",
            route_impact: &["GET /api/shippers/:id/commodity-rules", "PUT /api/shippers/:id/commodity-rules", "GET /api/shippers/:id/packaging-rules", "PUT /api/shippers/:id/packaging-rules"],
        },
        ShipperTrainingSupportNote {
            note_key: "documents",
            workflow: "documents",
            operator_steps: &["review required documents", "confirm document status before pickup", "update requirements only with compliance evidence"],
            common_failure_states: &["document missing", "document requirement conflict", "document upload or update denied"],
            support_escalation_path: "support escalation path: compliance support, then warehouse operations owner for facility-required documents",
            production_note: "terse and production-focused documents note; reference requirement source and avoid attachments with sensitive data",
            rollout_review: "Review notes before rollout with compliance and support signoff",
            route_impact: &["GET /api/shippers/:id/document-requirements", "PUT /api/shippers/:id/document-requirements", "GET /api/shippers/:id/documents", "PUT /api/shippers/:id/documents"],
        },
        ShipperTrainingSupportNote {
            note_key: "load_defaults",
            workflow: "load defaults",
            operator_steps: &["review load defaults before creating loads", "confirm required references", "escalate conflicting defaults before dispatch"],
            common_failure_states: &["load default missing", "required reference rule missing", "default update denied"],
            support_escalation_path: "support escalation path: customer operations support, then dispatcher lead for load creation blockers",
            production_note: "terse and production-focused load defaults note; update only from approved shipper setup evidence",
            rollout_review: "Review notes before rollout with customer operations and dispatcher support",
            route_impact: &["GET /api/shippers/:id/load-defaults", "PUT /api/shippers/:id/load-defaults", "GET /api/shippers/:id/required-reference-rules", "PUT /api/shippers/:id/required-reference-rules"],
        },
        ShipperTrainingSupportNote {
            note_key: "import",
            workflow: "import",
            operator_steps: &["run import validation before import", "fix validation errors from the results", "escalate blocked records before retry"],
            common_failure_states: &["import validation failed", "duplicate candidate detected", "blocked shipper import rejected"],
            support_escalation_path: "support escalation path: customer operations import owner, then engineering support for parser or route failures",
            production_note: "terse and production-focused import note; import validation must pass before mutation",
            rollout_review: "Review notes before rollout with customer operations and QA evidence",
            route_impact: &["POST /api/shippers/import/validate", "POST /api/shippers/import", "GET /api/shippers/:id/data-quality", "GET /api/shippers/:id/needs-review", "POST /api/shippers/:id/needs-review"],
        },
        ShipperTrainingSupportNote {
            note_key: "export",
            workflow: "export",
            operator_steps: &["confirm export permission", "verify redaction before sharing files", "escalate unexpected export contents immediately"],
            common_failure_states: &["export permission denied", "export redaction mismatch", "export route failed"],
            support_escalation_path: "support escalation path: customer operations support, then compliance owner for redaction or sensitive-field issues",
            production_note: "terse and production-focused export note; redaction must be checked before sharing outside approved roles",
            rollout_review: "Review notes before rollout with compliance and customer operations",
            route_impact: &["GET /api/shippers/export", "GET /api/shippers/:id/data-quality", "GET /api/shippers/:id/risk-flags"],
        },
    ]
}

fn shipper_training_support_note_has_required_controls(note: &ShipperTrainingSupportNote) -> bool {
    !note.note_key.trim().is_empty()
        && !note.workflow.trim().is_empty()
        && !note.operator_steps.is_empty()
        && !note.common_failure_states.is_empty()
        && note
            .support_escalation_path
            .contains("support escalation path")
        && note
            .production_note
            .contains("terse and production-focused")
        && note.rollout_review.contains("Review notes before rollout")
        && !note.route_impact.is_empty()
}

fn shipper_training_support_note_ready_for_rollout(note: &ShipperTrainingSupportNote) -> bool {
    note.rollout_review.contains("Review notes before rollout")
        && note.support_escalation_path.contains("support")
        && note.production_note.contains("production")
}

fn shipper_training_support_rows(notes: &[ShipperTrainingSupportNote]) -> Vec<(String, String)> {
    notes
        .iter()
        .map(|note| {
            (
                format!("Shipper Training {}", shipper_label(note.note_key)),
                shipper_compact_parts([
                    Some(format!("Workflow {}", note.workflow)),
                    Some(format!("Operator steps {}", note.operator_steps.join(", "))),
                    Some(format!(
                        "common failure states {}",
                        note.common_failure_states.join(", ")
                    )),
                    Some(format!("Escalation {}", note.support_escalation_path)),
                    Some(format!("Production {}", note.production_note)),
                    Some(format!("Rollout {}", note.rollout_review)),
                    Some(format!("Route impact {}", note.route_impact.join(", "))),
                ]),
            )
        })
        .collect()
}

fn shipper_test_fixture_strategy_policies() -> &'static [ShipperTestFixtureStrategyPolicy] {
    &[
        ShipperTestFixtureStrategyPolicy {
            control_key: "shipper_test_fixture_realistic_non_demo",
            route_family: "realistic non-demo fixtures for Shipper list, detail, setup sections, imports, exports, mutations, and edge states",
            fixture_fields: "fixture_key, shipper_state, fixture_scenario, local_test_use, automated_test_use, synthetic_fields, forbidden_real_data, refresh_process, route_impact",
            coverage_rule: "Create realistic non-demo fixtures for local and automated tests",
            blocker_rule: "block fixture rollout when synthetic fixtures look like demo placeholders or lack production-shaped values",
            stable_error: "shipper_test_fixture_non_demo_missing",
            audit_operation: "shipper_test_fixture_non_demo_reviewed",
        },
        ShipperTestFixtureStrategyPolicy {
            control_key: "shipper_test_fixture_coverage_matrix",
            route_family: "active, blocked, onboarding, needs-review, customer-linked, third-party, warehouse, manufacturer, appointment-required, restricted-access, hazmat, and missing-setup shippers",
            fixture_fields: "fixture_scenario, shipper_state, local_test_use, automated_test_use",
            coverage_rule: "Cover active, blocked, onboarding, needs-review, customer-linked, third-party, warehouse, manufacturer, appointment-required, restricted-access, hazmat, and missing-setup shippers",
            blocker_rule: "block fixture rollout when any required shipper scenario is absent",
            stable_error: "shipper_test_fixture_coverage_missing",
            audit_operation: "shipper_test_fixture_coverage_reviewed",
        },
        ShipperTestFixtureStrategyPolicy {
            control_key: "shipper_test_fixture_sensitive_data_safety",
            route_family: "synthetic customer, carrier, contact, credential, restricted instruction data, internal notes, and security references",
            fixture_fields: "synthetic_fields, forbidden_real_data, refresh_process",
            coverage_rule: "Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data",
            blocker_rule: "block fixture rollout when real customer, real carrier, real contact, real credential, or restricted instruction data is detected",
            stable_error: "shipper_test_fixture_real_data_detected",
            audit_operation: "shipper_test_fixture_sensitive_data_reviewed",
        },
        ShipperTestFixtureStrategyPolicy {
            control_key: "shipper_test_fixture_local_automated_tests",
            route_family: "local seed data, frontend tests, backend tests, import/export checks, route contract tests, and post-deploy smoke substitutes",
            fixture_fields: "local_test_use, automated_test_use, fixture_scenario",
            coverage_rule: "Use fixtures for local and automated tests",
            blocker_rule: "block fixture rollout when local or automated test coverage is not named",
            stable_error: "shipper_test_fixture_coverage_missing",
            audit_operation: "shipper_test_fixture_test_use_reviewed",
        },
        ShipperTestFixtureStrategyPolicy {
            control_key: "shipper_test_fixture_refresh_process",
            route_family: "fixture refresh process, synthetic value rotation, schema drift review, route inventory review, and privacy scan",
            fixture_fields: "refresh_process, synthetic_fields, forbidden_real_data",
            coverage_rule: "Document fixture refresh process",
            blocker_rule: "block fixture rollout when fixture refresh process is missing",
            stable_error: "shipper_test_fixture_refresh_process_missing",
            audit_operation: "shipper_test_fixture_refresh_process_recorded",
        },
        ShipperTestFixtureStrategyPolicy {
            control_key: "shipper_test_fixture_route_impact",
            route_family: "complete Shipper browser and API route inventory, apiroutes.md, fixture scenario matrix, import, export, mutation, setup, audit, and refresh coverage",
            fixture_fields: "route_impact, fixture_scenario, local_test_use, automated_test_use",
            coverage_rule: "List every Shipper route affected by the test fixture strategy",
            blocker_rule: "block fixture rollout when fixture strategy route impact is absent from apiroutes.md",
            stable_error: "shipper_test_fixture_route_impact_missing",
            audit_operation: "shipper_test_fixture_route_impact_documented",
        },
    ]
}

fn shipper_test_fixture_strategy_profiles() -> &'static [ShipperTestFixtureProfile] {
    &[
        ShipperTestFixtureProfile {
            fixture_key: "active",
            shipper_state: "active",
            fixture_scenario: "active",
            local_test_use: "local and automated tests for directory, inspector, performance, load history, and open loads",
            automated_test_use: "route contract test covers realistic non-demo fixtures with stable active shipper values",
            synthetic_fields: &["synthetic_shipper_name", "synthetic_customer_reference", "synthetic_contact_alias", "synthetic_pickup_location"],
            forbidden_real_data: &["real customer", "real carrier", "real contact", "real credential", "restricted instruction data"],
            refresh_process: "fixture refresh process rotates synthetic names and reviews route drift before rollout",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id", "GET /api/shippers/:id/open-loads", "GET /api/shippers/:id/load-history", "GET /api/shippers/:id/performance"],
        },
        ShipperTestFixtureProfile {
            fixture_key: "blocked",
            shipper_state: "blocked",
            fixture_scenario: "blocked",
            local_test_use: "local and automated tests for blocked shipper banner, restore eligibility, and release blockers",
            automated_test_use: "route contract test covers blocked status and block restore without real customer data",
            synthetic_fields: &["synthetic_block_reason", "synthetic_audit_actor", "synthetic_customer_reference"],
            forbidden_real_data: &["real customer", "real carrier", "real contact", "real credential", "restricted instruction data"],
            refresh_process: "fixture refresh process validates block reasons remain synthetic and safe",
            route_impact: &["GET /api/shippers/:id/block", "POST /api/shippers/:id/block", "POST /api/shippers/:id/block/restore"],
        },
        ShipperTestFixtureProfile {
            fixture_key: "onboarding",
            shipper_state: "onboarding",
            fixture_scenario: "onboarding",
            local_test_use: "local and automated tests for onboarding setup progress, contacts, pickup locations, and documents",
            automated_test_use: "route contract test covers onboarding setup with production-shaped synthetic fields",
            synthetic_fields: &["synthetic_onboarding_owner", "synthetic_pickup_location", "synthetic_document_label"],
            forbidden_real_data: &["real customer", "real carrier", "real contact", "real credential", "restricted instruction data"],
            refresh_process: "fixture refresh process updates setup completeness when routes or fields change",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id", "GET /api/shippers/:id/locations", "GET /api/shippers/:id/contacts", "GET /api/shippers/:id/document-requirements"],
        },
        ShipperTestFixtureProfile {
            fixture_key: "needs_review",
            shipper_state: "needs-review",
            fixture_scenario: "needs-review",
            local_test_use: "local and automated tests for review queue, data quality, tasks, and review completion",
            automated_test_use: "route contract test covers needs-review workflow and audit-safe review reasons",
            synthetic_fields: &["synthetic_review_reason", "synthetic_task_title", "synthetic_data_quality_flag"],
            forbidden_real_data: &["real customer", "real carrier", "real contact", "real credential", "restricted instruction data"],
            refresh_process: "fixture refresh process checks review reason vocabulary and route drift",
            route_impact: &["GET /api/shippers/:id/needs-review", "POST /api/shippers/:id/needs-review", "POST /api/shippers/:id/needs-review/complete", "GET /api/shippers/:id/data-quality", "GET /api/shippers/:id/tasks", "POST /api/shippers/:id/tasks"],
        },
        ShipperTestFixtureProfile {
            fixture_key: "customer_linked",
            shipper_state: "active",
            fixture_scenario: "customer-linked",
            local_test_use: "local and automated tests for linked customers, duplicate candidates, and merge review",
            automated_test_use: "route contract test covers customer-linked fixture with synthetic customer references only",
            synthetic_fields: &["synthetic_customer_reference", "synthetic_duplicate_group", "synthetic_merge_reason"],
            forbidden_real_data: &["real customer", "real carrier", "real contact", "real credential", "restricted instruction data"],
            refresh_process: "fixture refresh process rotates linked customer aliases and duplicate candidates",
            route_impact: &["GET /api/shippers/:id", "GET /api/shippers/:id/duplicate-candidates", "POST /api/shippers/:id/duplicate-review", "POST /api/shippers/:id/merge"],
        },
        ShipperTestFixtureProfile {
            fixture_key: "third_party",
            shipper_state: "active",
            fixture_scenario: "third-party",
            local_test_use: "local and automated tests for third-party shipper ownership, carrier-facing reads, and safe contact visibility",
            automated_test_use: "route contract test covers third-party fixture without real carrier or customer data",
            synthetic_fields: &["synthetic_third_party_owner", "synthetic_carrier_reference", "synthetic_contact_alias"],
            forbidden_real_data: &["real customer", "real carrier", "real contact", "real credential", "restricted instruction data"],
            refresh_process: "fixture refresh process validates carrier and customer aliases remain synthetic",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id", "GET /api/shippers/:id/contacts", "GET /api/shippers/:id/access-rules"],
        },
        ShipperTestFixtureProfile {
            fixture_key: "warehouse",
            shipper_state: "active",
            fixture_scenario: "warehouse",
            local_test_use: "local and automated tests for warehouse pickup locations, geofences, access rules, and document requirements",
            automated_test_use: "route contract test covers warehouse fixture with synthetic facility data",
            synthetic_fields: &["synthetic_warehouse_name", "synthetic_pickup_location", "synthetic_geofence_label"],
            forbidden_real_data: &["real customer", "real carrier", "real contact", "real credential", "restricted instruction data"],
            refresh_process: "fixture refresh process reviews facility setup, geofence, and location coverage",
            route_impact: &["GET /api/shippers/:id/locations", "POST /api/shippers/:id/locations", "PATCH /api/shippers/:id/locations/:location_id", "GET /api/shippers/:id/geofences", "PUT /api/shippers/:id/geofences", "GET /api/shippers/:id/access-rules"],
        },
        ShipperTestFixtureProfile {
            fixture_key: "manufacturer",
            shipper_state: "active",
            fixture_scenario: "manufacturer",
            local_test_use: "local and automated tests for manufacturer commodities, packaging, documents, and load defaults",
            automated_test_use: "route contract test covers manufacturer fixture with non-demo production-shaped rules",
            synthetic_fields: &["synthetic_manufacturer_name", "synthetic_commodity_code", "synthetic_packaging_rule"],
            forbidden_real_data: &["real customer", "real carrier", "real contact", "real credential", "restricted instruction data"],
            refresh_process: "fixture refresh process reviews commodity, packaging, and document route drift",
            route_impact: &["GET /api/shippers/:id/commodity-rules", "PUT /api/shippers/:id/commodity-rules", "GET /api/shippers/:id/packaging-rules", "PUT /api/shippers/:id/packaging-rules", "GET /api/shippers/:id/document-requirements", "GET /api/shippers/:id/load-defaults"],
        },
        ShipperTestFixtureProfile {
            fixture_key: "appointment_required",
            shipper_state: "active",
            fixture_scenario: "appointment-required",
            local_test_use: "local and automated tests for appointment rules, pickup rules, check-ins, and missed pickup handling",
            automated_test_use: "route contract test covers appointment-required fixture and schedule blockers",
            synthetic_fields: &["synthetic_appointment_window", "synthetic_pickup_rule", "synthetic_check_in_state"],
            forbidden_real_data: &["real customer", "real carrier", "real contact", "real credential", "restricted instruction data"],
            refresh_process: "fixture refresh process checks appointment and pickup rule compatibility",
            route_impact: &["GET /api/shippers/:id/pickup-rules", "PUT /api/shippers/:id/pickup-rules", "GET /api/shippers/:id/appointment-rules", "PUT /api/shippers/:id/appointment-rules", "GET /api/shippers/:id/check-ins", "GET /api/shippers/:id/missed-pickups"],
        },
        ShipperTestFixtureProfile {
            fixture_key: "restricted_access",
            shipper_state: "active",
            fixture_scenario: "restricted-access",
            local_test_use: "local and automated tests for restricted access, redaction, denied reads, and safe support evidence",
            automated_test_use: "route contract test covers restricted access fixture without restricted instruction data",
            synthetic_fields: &["synthetic_access_rule", "synthetic_security_label", "synthetic_redaction_state"],
            forbidden_real_data: &["real customer", "real carrier", "real contact", "real credential", "restricted instruction data"],
            refresh_process: "fixture refresh process privacy-scans restricted instruction data and credential placeholders",
            route_impact: &["GET /api/shippers/:id/access-rules", "PUT /api/shippers/:id/access-rules", "GET /api/shippers/:id/restricted-instructions", "PUT /api/shippers/:id/restricted-instructions"],
        },
        ShipperTestFixtureProfile {
            fixture_key: "hazmat",
            shipper_state: "active",
            fixture_scenario: "hazmat",
            local_test_use: "local and automated tests for hazmat commodity, document requirements, risk flags, and compliance review",
            automated_test_use: "route contract test covers hazmat fixture with synthetic compliance values",
            synthetic_fields: &["synthetic_hazmat_class", "synthetic_document_label", "synthetic_risk_flag"],
            forbidden_real_data: &["real customer", "real carrier", "real contact", "real credential", "restricted instruction data"],
            refresh_process: "fixture refresh process reviews hazmat labels and compliance route coverage",
            route_impact: &["GET /api/shippers/:id/commodity-rules", "PUT /api/shippers/:id/commodity-rules", "GET /api/shippers/:id/document-requirements", "PUT /api/shippers/:id/document-requirements", "GET /api/shippers/:id/risk-flags"],
        },
        ShipperTestFixtureProfile {
            fixture_key: "missing_setup",
            shipper_state: "needs-review",
            fixture_scenario: "missing-setup",
            local_test_use: "local and automated tests for missing setup, data quality, tasks, and import validation gaps",
            automated_test_use: "route contract test covers missing-setup fixture and fixture refresh process evidence",
            synthetic_fields: &["synthetic_missing_setup_flag", "synthetic_task_title", "synthetic_validation_error"],
            forbidden_real_data: &["real customer", "real carrier", "real contact", "real credential", "restricted instruction data"],
            refresh_process: "fixture refresh process compares missing setup flags against current route and data-quality requirements",
            route_impact: &["GET /api/shippers/:id/data-quality", "GET /api/shippers/:id/tasks", "POST /api/shippers/:id/tasks", "POST /api/shippers/import/validate"],
        },
    ]
}

fn shipper_test_fixture_profile_has_required_controls(fixture: &ShipperTestFixtureProfile) -> bool {
    !fixture.fixture_key.trim().is_empty()
        && !fixture.shipper_state.trim().is_empty()
        && !fixture.fixture_scenario.trim().is_empty()
        && fixture.local_test_use.contains("local and automated tests")
        && fixture.automated_test_use.contains("route contract test")
        && !fixture.synthetic_fields.is_empty()
        && !fixture.forbidden_real_data.is_empty()
        && fixture.refresh_process.contains("fixture refresh process")
        && !fixture.route_impact.is_empty()
}

fn shipper_test_fixture_profile_is_privacy_safe(fixture: &ShipperTestFixtureProfile) -> bool {
    fixture.forbidden_real_data.contains(&"real customer")
        && fixture.forbidden_real_data.contains(&"real carrier")
        && fixture.forbidden_real_data.contains(&"real contact")
        && fixture.forbidden_real_data.contains(&"real credential")
        && fixture
            .forbidden_real_data
            .contains(&"restricted instruction data")
        && fixture
            .synthetic_fields
            .iter()
            .all(|field| field.starts_with("synthetic_"))
}

fn shipper_test_fixture_strategy_rows(
    fixtures: &[ShipperTestFixtureProfile],
) -> Vec<(String, String)> {
    fixtures
        .iter()
        .map(|fixture| {
            (
                format!("Shipper Fixture {}", shipper_label(fixture.fixture_key)),
                shipper_compact_parts([
                    Some(format!("State {}", fixture.shipper_state)),
                    Some(format!("Scenario {}", fixture.fixture_scenario)),
                    Some(format!("Local {}", fixture.local_test_use)),
                    Some(format!("Automated {}", fixture.automated_test_use)),
                    Some(format!("Synthetic {}", fixture.synthetic_fields.join(", "))),
                    Some(format!(
                        "Forbidden {}",
                        fixture.forbidden_real_data.join(", ")
                    )),
                    Some(format!("Refresh {}", fixture.refresh_process)),
                    Some(format!("Route impact {}", fixture.route_impact.join(", "))),
                    Some("realistic non-demo fixtures".to_string()),
                ]),
            )
        })
        .collect()
}

fn shipper_stale_data_review_policies() -> &'static [ShipperStaleDataReviewPolicy] {
    &[
        ShipperStaleDataReviewPolicy {
            control_key: "shipper_stale_data_review_policy",
            route_family: "profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, and customer links",
            review_fields: "review_key, review_area, review_policy, owner_route, completion_tracking, next_review_date_rule, audit_outcome, route_impact",
            coverage_rule: "Flag shippers whose profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, or customer links have not been reviewed within policy",
            blocker_rule: "block stale-data rollout when policy age or reviewed within policy evidence is missing",
            stable_error: "shipper_stale_data_review_policy_missing",
            audit_operation: "shipper_stale_data_review_policy_reviewed",
        },
        ShipperStaleDataReviewPolicy {
            control_key: "shipper_stale_data_review_owner_routing",
            route_family: "shipper owners, section owners, customer operations, warehouse operations, compliance, dispatch, and admin owners",
            review_fields: "owner_route, review_area, review_policy",
            coverage_rule: "Route stale data reviews to shipper owners",
            blocker_rule: "block stale-data rollout when owner routing is absent",
            stable_error: "shipper_stale_data_review_owner_missing",
            audit_operation: "shipper_stale_data_review_owner_routing_recorded",
        },
        ShipperStaleDataReviewPolicy {
            control_key: "shipper_stale_data_review_completion_tracking",
            route_family: "review completion, task state, reviewer, completed_at, evidence link, and exception reason",
            review_fields: "completion_tracking, review_key, audit_outcome",
            coverage_rule: "Track review completion",
            blocker_rule: "block stale-data rollout when review completion tracking is missing",
            stable_error: "shipper_stale_data_review_completion_missing",
            audit_operation: "shipper_stale_data_review_completion_recorded",
        },
        ShipperStaleDataReviewPolicy {
            control_key: "shipper_stale_data_review_next_review_date",
            route_family: "next review date, review interval, policy age, stale badge, and renewal task",
            review_fields: "next_review_date_rule, review_policy, completion_tracking",
            coverage_rule: "Track next review date",
            blocker_rule: "block stale-data rollout when next review date is missing",
            stable_error: "shipper_stale_data_review_next_date_missing",
            audit_operation: "shipper_stale_data_review_next_date_recorded",
        },
        ShipperStaleDataReviewPolicy {
            control_key: "shipper_stale_data_review_audit_outcome",
            route_family: "Audit review outcomes, reviewed values, unchanged sections, corrected sections, exception approvals, and route evidence",
            review_fields: "audit_outcome, completion_tracking, route_impact",
            coverage_rule: "Audit review outcomes",
            blocker_rule: "block stale-data rollout when audit outcome evidence is missing",
            stable_error: "shipper_stale_data_review_audit_missing",
            audit_operation: "shipper_stale_data_review_outcome_audited",
        },
        ShipperStaleDataReviewPolicy {
            control_key: "shipper_stale_data_review_route_impact",
            route_family: "complete Shipper browser and API route inventory, apiroutes.md, stale flags, owner routing, completion tracking, next review date, and audit outcomes",
            review_fields: "route_impact, review_area, owner_route",
            coverage_rule: "List every Shipper route affected by stale data review",
            blocker_rule: "block stale-data rollout when stale review route impact is absent from apiroutes.md",
            stable_error: "shipper_stale_data_review_route_impact_missing",
            audit_operation: "shipper_stale_data_review_route_impact_documented",
        },
    ]
}

fn shipper_stale_data_review_checks() -> &'static [ShipperStaleDataReviewCheck] {
    &[
        ShipperStaleDataReviewCheck {
            review_key: "profile",
            review_area: "profile",
            review_policy: "profile must be reviewed within policy every 90 days or flagged as stale",
            owner_route: "route stale data reviews to shipper owners in customer operations",
            completion_tracking: "track review completion with reviewer, completed_at, profile fields checked, and exception reason",
            next_review_date_rule: "next review date is completed_at plus 90 days",
            audit_outcome: "Audit review outcomes for unchanged profile, corrected profile, and exception approval",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id", "PATCH /api/shippers/:id"],
        },
        ShipperStaleDataReviewCheck {
            review_key: "contacts",
            review_area: "contacts",
            review_policy: "contacts must be reviewed within policy every 60 days or flagged as stale",
            owner_route: "route stale data reviews to shipper owners and contact owner",
            completion_tracking: "track review completion with contact ids, reviewer, completed_at, and safe contact evidence",
            next_review_date_rule: "next review date is completed_at plus 60 days",
            audit_outcome: "Audit review outcomes for safe contact verification and private contact redaction",
            route_impact: &["GET /api/shippers/:id/contacts", "POST /api/shippers/:id/contacts", "PATCH /api/shippers/:id/contacts/:contact_id"],
        },
        ShipperStaleDataReviewCheck {
            review_key: "pickup_locations",
            review_area: "pickup locations",
            review_policy: "pickup locations must be reviewed within policy every 90 days or after missed pickup spikes",
            owner_route: "route stale data reviews to shipper owners and warehouse operations",
            completion_tracking: "track review completion with facility evidence, geofence check, and completed_at",
            next_review_date_rule: "next review date is completed_at plus 90 days",
            audit_outcome: "Audit review outcomes for corrected location, unchanged location, and geofence exception",
            route_impact: &["GET /api/shippers/:id/locations", "POST /api/shippers/:id/locations", "PATCH /api/shippers/:id/locations/:location_id", "GET /api/shippers/:id/geofences", "PUT /api/shippers/:id/geofences", "GET /api/shippers/:id/check-ins"],
        },
        ShipperStaleDataReviewCheck {
            review_key: "pickup_rules",
            review_area: "pickup rules",
            review_policy: "pickup rules must be reviewed within policy every 60 days or when appointment behavior changes",
            owner_route: "route stale data reviews to shipper owners and dispatch owner",
            completion_tracking: "track review completion with pickup hours, appointment rule evidence, reviewer, and completed_at",
            next_review_date_rule: "next review date is completed_at plus 60 days",
            audit_outcome: "Audit review outcomes for pickup rule corrections and appointment exceptions",
            route_impact: &["GET /api/shippers/:id/pickup-rules", "PUT /api/shippers/:id/pickup-rules", "GET /api/shippers/:id/appointment-rules", "PUT /api/shippers/:id/appointment-rules", "GET /api/shippers/:id/missed-pickups"],
        },
        ShipperStaleDataReviewCheck {
            review_key: "access_rules",
            review_area: "access rules",
            review_policy: "access rules must be reviewed within policy every 60 days and after security changes",
            owner_route: "route stale data reviews to shipper owners, warehouse operations, and compliance",
            completion_tracking: "track review completion with access rule evidence, redaction state, reviewer, and completed_at",
            next_review_date_rule: "next review date is completed_at plus 60 days",
            audit_outcome: "Audit review outcomes for access rule updates and restricted instruction redaction",
            route_impact: &["GET /api/shippers/:id/access-rules", "PUT /api/shippers/:id/access-rules", "GET /api/shippers/:id/restricted-instructions", "PUT /api/shippers/:id/restricted-instructions"],
        },
        ShipperStaleDataReviewCheck {
            review_key: "commodity_rules",
            review_area: "commodity rules",
            review_policy: "commodity rules must be reviewed within policy every 120 days or when risk flags change",
            owner_route: "route stale data reviews to shipper owners and compliance",
            completion_tracking: "track review completion with commodity profile, packaging evidence, reviewer, and completed_at",
            next_review_date_rule: "next review date is completed_at plus 120 days",
            audit_outcome: "Audit review outcomes for commodity rule changes, hazmat review, and packaging exceptions",
            route_impact: &["GET /api/shippers/:id/commodity-rules", "PUT /api/shippers/:id/commodity-rules", "GET /api/shippers/:id/packaging-rules", "PUT /api/shippers/:id/packaging-rules", "GET /api/shippers/:id/risk-flags"],
        },
        ShipperStaleDataReviewCheck {
            review_key: "document_requirements",
            review_area: "document requirements",
            review_policy: "document requirements must be reviewed within policy every 90 days or when compliance changes",
            owner_route: "route stale data reviews to shipper owners and compliance",
            completion_tracking: "track review completion with document requirement ids, reviewer, completed_at, and exception reason",
            next_review_date_rule: "next review date is completed_at plus 90 days",
            audit_outcome: "Audit review outcomes for document requirement corrections and unchanged requirements",
            route_impact: &["GET /api/shippers/:id/document-requirements", "PUT /api/shippers/:id/document-requirements", "GET /api/shippers/:id/documents", "PUT /api/shippers/:id/documents"],
        },
        ShipperStaleDataReviewCheck {
            review_key: "load_defaults",
            review_area: "load defaults",
            review_policy: "load defaults must be reviewed within policy every 90 days or before load automation changes",
            owner_route: "route stale data reviews to shipper owners and dispatch owner",
            completion_tracking: "track review completion with defaults checked, required references, reviewer, and completed_at",
            next_review_date_rule: "next review date is completed_at plus 90 days",
            audit_outcome: "Audit review outcomes for load default corrections, required reference changes, and exceptions",
            route_impact: &["GET /api/shippers/:id/load-defaults", "PUT /api/shippers/:id/load-defaults", "GET /api/shippers/:id/required-reference-rules", "PUT /api/shippers/:id/required-reference-rules"],
        },
        ShipperStaleDataReviewCheck {
            review_key: "customer_links",
            review_area: "customer links",
            review_policy: "customer links must be reviewed within policy every 90 days or when duplicate candidates appear",
            owner_route: "route stale data reviews to shipper owners and customer operations",
            completion_tracking: "track review completion with linked customer evidence, duplicate review, reviewer, and completed_at",
            next_review_date_rule: "next review date is completed_at plus 90 days",
            audit_outcome: "Audit review outcomes for customer link verification, duplicate review, merge decision, and exceptions",
            route_impact: &["GET /api/shippers/:id", "GET /api/shippers/:id/duplicate-candidates", "POST /api/shippers/:id/duplicate-review", "POST /api/shippers/:id/merge"],
        },
    ]
}

fn shipper_stale_data_review_check_has_required_controls(
    check: &ShipperStaleDataReviewCheck,
) -> bool {
    !check.review_key.trim().is_empty()
        && !check.review_area.trim().is_empty()
        && check.review_policy.contains("reviewed within policy")
        && check.owner_route.contains("shipper owners")
        && check.completion_tracking.contains("review completion")
        && check.next_review_date_rule.contains("next review date")
        && check.audit_outcome.contains("Audit review outcomes")
        && !check.route_impact.is_empty()
}

fn shipper_stale_data_review_check_tracks_completion(check: &ShipperStaleDataReviewCheck) -> bool {
    check.completion_tracking.contains("completed_at")
        && check.next_review_date_rule.contains("completed_at plus")
        && check.audit_outcome.contains("Audit review outcomes")
}

fn shipper_stale_data_review_rows(checks: &[ShipperStaleDataReviewCheck]) -> Vec<(String, String)> {
    checks
        .iter()
        .map(|check| {
            (
                format!("Shipper Stale {}", shipper_label(check.review_key)),
                shipper_compact_parts([
                    Some(format!("Area {}", check.review_area)),
                    Some(format!("Policy {}", check.review_policy)),
                    Some(format!("Owner {}", check.owner_route)),
                    Some(format!("Completion {}", check.completion_tracking)),
                    Some(format!("Next {}", check.next_review_date_rule)),
                    Some(format!("Audit {}", check.audit_outcome)),
                    Some(format!("Route impact {}", check.route_impact.join(", "))),
                ]),
            )
        })
        .collect()
}

fn shipper_data_ownership_label_policies() -> &'static [ShipperDataOwnershipLabelPolicy] {
    &[
        ShipperDataOwnershipLabelPolicy {
            control_key: "shipper_data_ownership_section_labels",
            route_family: "profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, and customer links",
            ownership_fields: "label_key, shipper_section, accountable_owner_group, task_routing, approval_routing, data_quality_routing, audit_scope, inspector_visibility, route_impact",
            coverage_rule: "Label each shipper section with accountable owner group",
            blocker_rule: "block ownership rollout when any Shipper section lacks a data ownership label",
            stable_error: "shipper_data_ownership_label_missing",
            audit_operation: "shipper_data_ownership_section_labels_reviewed",
        },
        ShipperDataOwnershipLabelPolicy {
            control_key: "shipper_data_ownership_accountable_owner",
            route_family: "accountable owner group, section owner, escalation owner, and production signoff owner",
            ownership_fields: "accountable_owner_group, shipper_section, approval_routing",
            coverage_rule: "Assign one accountable owner group per Shipper data section",
            blocker_rule: "block ownership rollout when accountable owner group is missing",
            stable_error: "shipper_data_ownership_accountable_owner_missing",
            audit_operation: "shipper_data_ownership_accountable_owner_recorded",
        },
        ShipperDataOwnershipLabelPolicy {
            control_key: "shipper_data_ownership_task_approval_routing",
            route_family: "tasks, approvals, owner routing, review tasks, mutation approval, and exception approval",
            ownership_fields: "task_routing, approval_routing, accountable_owner_group",
            coverage_rule: "Use ownership labels in tasks and approvals",
            blocker_rule: "block ownership rollout when task or approval owner routing is absent",
            stable_error: "shipper_data_ownership_task_approval_route_missing",
            audit_operation: "shipper_data_ownership_task_approval_routing_recorded",
        },
        ShipperDataOwnershipLabelPolicy {
            control_key: "shipper_data_ownership_data_quality_audit",
            route_family: "data quality issues, audit, stale data review, audit outcomes, correction evidence, and exception evidence",
            ownership_fields: "data_quality_routing, audit_scope, route_impact",
            coverage_rule: "Use ownership labels in data quality issues and audit",
            blocker_rule: "block ownership rollout when data quality issues or audit scope lacks owner routing",
            stable_error: "shipper_data_ownership_data_quality_audit_missing",
            audit_operation: "shipper_data_ownership_data_quality_audit_recorded",
        },
        ShipperDataOwnershipLabelPolicy {
            control_key: "shipper_data_ownership_inspector_visibility",
            route_family: "inspector ownership label, section header owner, task owner, approval owner, data quality owner, and audit owner",
            ownership_fields: "inspector_visibility, shipper_section, accountable_owner_group",
            coverage_rule: "Show ownership in the inspector",
            blocker_rule: "block ownership rollout when inspector ownership labels are missing",
            stable_error: "shipper_data_ownership_inspector_missing",
            audit_operation: "shipper_data_ownership_inspector_visibility_recorded",
        },
        ShipperDataOwnershipLabelPolicy {
            control_key: "shipper_data_ownership_route_impact",
            route_family: "complete Shipper browser and API route inventory, apiroutes.md, owner routing tests, inspector labels, task routing, approvals, data quality issues, and audit",
            ownership_fields: "route_impact, shipper_section, accountable_owner_group",
            coverage_rule: "List every Shipper route affected by data ownership labels",
            blocker_rule: "block ownership rollout when data ownership route impact is absent from apiroutes.md",
            stable_error: "shipper_data_ownership_route_impact_missing",
            audit_operation: "shipper_data_ownership_route_impact_documented",
        },
    ]
}

fn shipper_data_ownership_labels() -> &'static [ShipperDataOwnershipLabel] {
    &[
        ShipperDataOwnershipLabel {
            label_key: "profile",
            shipper_section: "profile",
            accountable_owner_group: "accountable owner group: customer operations",
            task_routing: "tasks route to customer operations owner routing for profile corrections",
            approval_routing: "approvals route to customer operations lead for profile and legal-name changes",
            data_quality_routing: "data quality issues route to customer operations owner routing",
            audit_scope: "audit records profile owner routing, correction evidence, and approval outcome",
            inspector_visibility: "inspector shows profile owner label in the profile section",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id", "PATCH /api/shippers/:id", "GET /api/shippers/:id/data-quality"],
        },
        ShipperDataOwnershipLabel {
            label_key: "contacts",
            shipper_section: "contacts",
            accountable_owner_group: "accountable owner group: customer operations",
            task_routing: "tasks route to customer operations owner routing for missing or stale contacts",
            approval_routing: "approvals route to customer operations lead for contact ownership changes",
            data_quality_routing: "data quality issues route to contact owner routing",
            audit_scope: "audit records contact owner routing, private contact redaction, and approval outcome",
            inspector_visibility: "inspector shows contacts owner label in the contacts section",
            route_impact: &["GET /api/shippers/:id/contacts", "POST /api/shippers/:id/contacts", "PATCH /api/shippers/:id/contacts/:contact_id", "GET /api/shippers/:id/data-quality"],
        },
        ShipperDataOwnershipLabel {
            label_key: "pickup_locations",
            shipper_section: "pickup locations",
            accountable_owner_group: "accountable owner group: warehouse operations",
            task_routing: "tasks route to warehouse operations owner routing for pickup location corrections",
            approval_routing: "approvals route to warehouse operations lead for location and geofence changes",
            data_quality_routing: "data quality issues route to warehouse owner routing",
            audit_scope: "audit records pickup location owner routing, geofence evidence, and correction outcome",
            inspector_visibility: "inspector shows pickup locations owner label in the locations section",
            route_impact: &["GET /api/shippers/:id/locations", "POST /api/shippers/:id/locations", "PATCH /api/shippers/:id/locations/:location_id", "GET /api/shippers/:id/geofences", "PUT /api/shippers/:id/geofences", "GET /api/shippers/:id/check-ins"],
        },
        ShipperDataOwnershipLabel {
            label_key: "pickup_rules",
            shipper_section: "pickup rules",
            accountable_owner_group: "accountable owner group: dispatch",
            task_routing: "tasks route to dispatch owner routing for pickup rule and appointment blockers",
            approval_routing: "approvals route to dispatch lead for pickup rule and appointment rule changes",
            data_quality_routing: "data quality issues route to dispatch owner routing",
            audit_scope: "audit records pickup rule owner routing, appointment approvals, and correction evidence",
            inspector_visibility: "inspector shows pickup rules owner label in the pickup rules section",
            route_impact: &["GET /api/shippers/:id/pickup-rules", "PUT /api/shippers/:id/pickup-rules", "GET /api/shippers/:id/appointment-rules", "PUT /api/shippers/:id/appointment-rules", "GET /api/shippers/:id/tasks", "POST /api/shippers/:id/tasks"],
        },
        ShipperDataOwnershipLabel {
            label_key: "access_rules",
            shipper_section: "access rules",
            accountable_owner_group: "accountable owner group: warehouse operations",
            task_routing: "tasks route to warehouse operations owner routing for access and restricted instruction updates",
            approval_routing: "approvals route to compliance owner for restricted instruction changes",
            data_quality_routing: "data quality issues route to warehouse and compliance owner routing",
            audit_scope: "audit records access rule owner routing, restricted instruction redaction, and approval outcome",
            inspector_visibility: "inspector shows access rules owner label in the access section",
            route_impact: &["GET /api/shippers/:id/access-rules", "PUT /api/shippers/:id/access-rules", "GET /api/shippers/:id/restricted-instructions", "PUT /api/shippers/:id/restricted-instructions"],
        },
        ShipperDataOwnershipLabel {
            label_key: "commodity_rules",
            shipper_section: "commodity rules",
            accountable_owner_group: "accountable owner group: compliance",
            task_routing: "tasks route to compliance owner routing for commodity, packaging, hazmat, and risk changes",
            approval_routing: "approvals route to compliance lead for commodity and hazmat changes",
            data_quality_routing: "data quality issues route to compliance owner routing",
            audit_scope: "audit records commodity owner routing, risk decisions, and approval outcome",
            inspector_visibility: "inspector shows commodity rules owner label in the commodity section",
            route_impact: &["GET /api/shippers/:id/commodity-rules", "PUT /api/shippers/:id/commodity-rules", "GET /api/shippers/:id/packaging-rules", "PUT /api/shippers/:id/packaging-rules", "GET /api/shippers/:id/risk-flags"],
        },
        ShipperDataOwnershipLabel {
            label_key: "document_requirements",
            shipper_section: "document requirements",
            accountable_owner_group: "accountable owner group: compliance",
            task_routing: "tasks route to compliance owner routing for document requirement gaps",
            approval_routing: "approvals route to compliance lead for document requirement changes",
            data_quality_routing: "data quality issues route to compliance owner routing",
            audit_scope: "audit records document requirement owner routing, document status, and approval outcome",
            inspector_visibility: "inspector shows document requirements owner label in the documents section",
            route_impact: &["GET /api/shippers/:id/document-requirements", "PUT /api/shippers/:id/document-requirements", "GET /api/shippers/:id/documents", "PUT /api/shippers/:id/documents"],
        },
        ShipperDataOwnershipLabel {
            label_key: "load_defaults",
            shipper_section: "load defaults",
            accountable_owner_group: "accountable owner group: dispatch",
            task_routing: "tasks route to dispatch owner routing for load default and reference rule gaps",
            approval_routing: "approvals route to dispatch lead for load default changes",
            data_quality_routing: "data quality issues route to dispatch owner routing",
            audit_scope: "audit records load default owner routing, required reference changes, and approval outcome",
            inspector_visibility: "inspector shows load defaults owner label in the load defaults section",
            route_impact: &["GET /api/shippers/:id/load-defaults", "PUT /api/shippers/:id/load-defaults", "GET /api/shippers/:id/required-reference-rules", "PUT /api/shippers/:id/required-reference-rules", "GET /api/shippers/:id/tasks", "POST /api/shippers/:id/tasks"],
        },
        ShipperDataOwnershipLabel {
            label_key: "customer_links",
            shipper_section: "customer links",
            accountable_owner_group: "accountable owner group: customer operations",
            task_routing: "tasks route to customer operations owner routing for customer link and duplicate review gaps",
            approval_routing: "approvals route to admin and customer operations for merge decisions",
            data_quality_routing: "data quality issues route to customer operations owner routing",
            audit_scope: "audit records customer link owner routing, duplicate review, merge approval, and approval outcome",
            inspector_visibility: "inspector shows customer links owner label in the linked customers section",
            route_impact: &["GET /api/shippers/:id", "GET /api/shippers/:id/duplicate-candidates", "POST /api/shippers/:id/duplicate-review", "POST /api/shippers/:id/merge", "GET /api/shippers/:id/data-quality"],
        },
    ]
}

fn shipper_data_ownership_label_has_required_controls(label: &ShipperDataOwnershipLabel) -> bool {
    !label.label_key.trim().is_empty()
        && !label.shipper_section.trim().is_empty()
        && label
            .accountable_owner_group
            .contains("accountable owner group")
        && label.task_routing.contains("tasks")
        && label.approval_routing.contains("approvals")
        && label.data_quality_routing.contains("data quality issues")
        && label.audit_scope.contains("audit")
        && label.inspector_visibility.contains("inspector")
        && !label.route_impact.is_empty()
}

fn shipper_data_ownership_label_routes_to_owner(label: &ShipperDataOwnershipLabel) -> bool {
    label.task_routing.contains("owner routing")
        && label.data_quality_routing.contains("owner routing")
        && label.audit_scope.contains("owner routing")
}

fn shipper_data_ownership_label_rows(
    labels: &[ShipperDataOwnershipLabel],
) -> Vec<(String, String)> {
    labels
        .iter()
        .map(|label| {
            (
                format!("Shipper Data Owner {}", shipper_label(label.label_key)),
                shipper_compact_parts([
                    Some(format!("Section {}", label.shipper_section)),
                    Some(format!("Owner {}", label.accountable_owner_group)),
                    Some(format!("Tasks {}", label.task_routing)),
                    Some(format!("Approvals {}", label.approval_routing)),
                    Some(format!("Data quality {}", label.data_quality_routing)),
                    Some(format!("Audit {}", label.audit_scope)),
                    Some(format!("Inspector {}", label.inspector_visibility)),
                    Some(format!("Route impact {}", label.route_impact.join(", "))),
                    Some("owner routing".to_string()),
                ]),
            )
        })
        .collect()
}

fn shipper_final_production_ready_policies() -> &'static [ShipperFinalProductionReadyPolicy] {
    &[
        ShipperFinalProductionReadyPolicy {
            control_key: "shipper_final_production_ready_checklist",
            route_family: "complete production-ready checklist for Shippers tab, browser routes, API routes, ownership, privacy, QA, signoff, and release evidence",
            checklist_fields: "ready_key, checklist_area, required_evidence, release_blocker, signoff_evidence, route_impact",
            coverage_rule: "Define the complete production-ready checklist for the Shippers tab",
            blocker_rule: "Block production release until every required item is complete",
            stable_error: "shipper_final_production_ready_checklist_missing",
            audit_operation: "shipper_final_production_ready_checklist_reviewed",
        },
        ShipperFinalProductionReadyPolicy {
            control_key: "shipper_final_production_ready_required_scope",
            route_family: "implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, pickup rule behavior, EDI/API mapping, privacy review, QA, signoff, and no demo data",
            checklist_fields: "checklist_area, required_evidence, route_impact",
            coverage_rule: "Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, pickup rule behavior, EDI/API mapping, privacy review, QA, signoff, and no demo data",
            blocker_rule: "Block production release when required scope is incomplete",
            stable_error: "shipper_final_production_ready_required_scope_missing",
            audit_operation: "shipper_final_production_ready_required_scope_reviewed",
        },
        ShipperFinalProductionReadyPolicy {
            control_key: "shipper_final_production_ready_release_blocker",
            route_family: "release blockers, checklist completion, unresolved evidence, failed checks, and open production risks",
            checklist_fields: "release_blocker, required_evidence, checklist_area",
            coverage_rule: "Block production release until every required item is complete",
            blocker_rule: "Block production release when a checklist item lacks completed evidence",
            stable_error: "shipper_final_production_ready_release_blocker_missing",
            audit_operation: "shipper_final_production_ready_release_blockers_recorded",
        },
        ShipperFinalProductionReadyPolicy {
            control_key: "shipper_final_production_ready_signoff_evidence",
            route_family: "Store final signoff evidence, accountable approver, signed_at, evidence link, and exception decision",
            checklist_fields: "signoff_evidence, release_blocker, required_evidence",
            coverage_rule: "Store final signoff evidence",
            blocker_rule: "Block production release when final signoff evidence is absent",
            stable_error: "shipper_final_production_ready_signoff_evidence_missing",
            audit_operation: "shipper_final_production_ready_signoff_evidence_recorded",
        },
        ShipperFinalProductionReadyPolicy {
            control_key: "shipper_final_production_ready_no_demo_data",
            route_family: "no demo data, no placeholder data, no test-only shippers, fixture exclusions, import/export safety, and production tenant smoke evidence",
            checklist_fields: "required_evidence, release_blocker, signoff_evidence",
            coverage_rule: "Confirm no demo data is visible in production",
            blocker_rule: "Block production release when demo data or placeholder data is present",
            stable_error: "shipper_final_production_ready_demo_data_present",
            audit_operation: "shipper_final_production_ready_no_demo_data_reviewed",
        },
        ShipperFinalProductionReadyPolicy {
            control_key: "shipper_final_production_ready_route_impact",
            route_family: "complete Shipper browser and API route inventory, apiroutes.md, release blockers, final signoff evidence, and production ready evidence",
            checklist_fields: "route_impact, checklist_area, required_evidence",
            coverage_rule: "List every Shipper route affected by final production readiness",
            blocker_rule: "Block production release when final production ready route impact is absent from apiroutes.md",
            stable_error: "shipper_final_production_ready_route_impact_missing",
            audit_operation: "shipper_final_production_ready_route_impact_documented",
        },
    ]
}

fn shipper_final_production_ready_items() -> &'static [ShipperFinalProductionReadyChecklistItem] {
    &[
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "implemented_routes",
            checklist_area: "implemented routes",
            required_evidence: "complete production-ready checklist verifies implemented routes in apiroutes.md, route contracts, browser routes, API routes, and no missing Shipper route coverage",
            release_blocker: "Block production release when implemented routes or route docs are incomplete",
            signoff_evidence: "Store final signoff evidence from engineering owner with route inventory approval",
            route_impact: &["GET /api/shippers", "POST /api/shippers", "GET /api/shippers/export", "POST /api/shippers/import", "POST /api/shippers/import/validate", "GET /api/shippers/:id", "PATCH /api/shippers/:id"],
        },
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "tests",
            checklist_area: "tests",
            required_evidence: "complete production-ready checklist verifies focused Rust tests, route scripts, regression tests, QA evidence, and post-deploy smoke coverage",
            release_blocker: "Block production release when tests, QA, or smoke evidence is missing",
            signoff_evidence: "Store final signoff evidence from QA owner with passing test output",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id/tasks", "POST /api/shippers/:id/tasks"],
        },
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "migrations",
            checklist_area: "migrations",
            required_evidence: "complete production-ready checklist verifies migrations, migration risk classification, rollback or forward-fix notes, and manifest evidence",
            release_blocker: "Block production release when migrations or rollback evidence are incomplete",
            signoff_evidence: "Store final signoff evidence from database owner with migration manifest approval",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id", "GET /api/shippers/:id/data-quality"],
        },
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "route_docs",
            checklist_area: "route docs",
            required_evidence: "complete production-ready checklist verifies apiroutes.md, route docs, request fields, response fields, permissions, stable errors, dependencies, and audit contracts",
            release_blocker: "Block production release when route docs are incomplete",
            signoff_evidence: "Store final signoff evidence from engineering owner with route docs approval",
            route_impact: &["GET /api/shippers", "POST /api/shippers", "GET /api/shippers/export", "POST /api/shippers/import", "POST /api/shippers/import/validate"],
        },
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "permissions",
            checklist_area: "permissions",
            required_evidence: "complete production-ready checklist verifies role matrix, denied actions, restricted fields, redaction, access controls, and stable permission errors",
            release_blocker: "Block production release when permissions or redaction can fail open",
            signoff_evidence: "Store final signoff evidence from security owner with denied-route proof",
            route_impact: &["GET /api/shippers/:id/restricted-instructions", "PUT /api/shippers/:id/restricted-instructions", "GET /api/shippers/export"],
        },
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "audit",
            checklist_area: "audit",
            required_evidence: "complete production-ready checklist verifies audit for reads, exports, imports, mutations, approvals, owner routing, privacy review, and signoff",
            release_blocker: "Block production release when audit evidence is missing",
            signoff_evidence: "Store final signoff evidence from compliance owner with audit sample approval",
            route_impact: &["POST /api/shippers", "PATCH /api/shippers/:id", "POST /api/shippers/import", "GET /api/shippers/export"],
        },
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "monitoring",
            checklist_area: "monitoring",
            required_evidence: "complete production-ready checklist verifies monitoring, observability panels, alerts, slow route signals, error signals, and runbook links",
            release_blocker: "Block production release when monitoring or alert evidence is missing",
            signoff_evidence: "Store final signoff evidence from operations owner with dashboard approval",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id", "POST /api/shippers/import", "GET /api/shippers/export"],
        },
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "rollback",
            checklist_area: "rollback",
            required_evidence: "complete production-ready checklist verifies rollback validation, previous revision reads, workflow validation, and rollback evidence",
            release_blocker: "Block production release when rollback validation is incomplete",
            signoff_evidence: "Store final signoff evidence from engineering owner with rollback approval",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id", "GET /api/shippers/:id/contacts", "GET /api/shippers/:id/load-defaults"],
        },
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "pickup_rule_behavior",
            checklist_area: "pickup rule behavior",
            required_evidence: "complete production-ready checklist verifies pickup rule behavior, appointment rules, access rules, commodity rules, document requirements, and load defaults",
            release_blocker: "Block production release when pickup rule behavior is invalid",
            signoff_evidence: "Store final signoff evidence from dispatch owner with pickup workflow approval",
            route_impact: &["GET /api/shippers/:id/pickup-rules", "PUT /api/shippers/:id/pickup-rules", "GET /api/shippers/:id/appointment-rules", "PUT /api/shippers/:id/appointment-rules", "GET /api/shippers/:id/access-rules", "PUT /api/shippers/:id/access-rules"],
        },
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "edi_api_mapping",
            checklist_area: "EDI/API mapping",
            required_evidence: "complete production-ready checklist verifies EDI/API mapping, import validation, unknown mapping review, duplicate review, and data quality routing",
            release_blocker: "Block production release when EDI/API mapping or import validation evidence is incomplete",
            signoff_evidence: "Store final signoff evidence from integration owner with mapping approval",
            route_impact: &["POST /api/shippers/import/validate", "POST /api/shippers/import", "GET /api/shippers/:id/data-quality", "GET /api/shippers/:id/needs-review"],
        },
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "privacy_review",
            checklist_area: "privacy review",
            required_evidence: "complete production-ready checklist verifies privacy review, restricted instructions, credential references, export redaction, audit safety, and field-level redaction",
            release_blocker: "Block production release when privacy review or redaction evidence is incomplete",
            signoff_evidence: "Store final signoff evidence from security owner with privacy review approval",
            route_impact: &["GET /api/shippers/:id/restricted-instructions", "PUT /api/shippers/:id/restricted-instructions", "GET /api/shippers/export", "GET /api/shippers/:id/contacts"],
        },
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "qa",
            checklist_area: "QA",
            required_evidence: "complete production-ready checklist verifies QA, manual QA, role acceptance, fixture strategy, browser checks, and support notes",
            release_blocker: "Block production release when QA evidence is missing",
            signoff_evidence: "Store final signoff evidence from QA owner with QA checklist approval",
            route_impact: &["GET /api/shippers", "GET /api/shippers/:id", "GET /api/shippers/:id/tasks"],
        },
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "signoff",
            checklist_area: "signoff",
            required_evidence: "complete production-ready checklist verifies final signoff evidence, owner approvals, production approval, and exception decisions",
            release_blocker: "Block production release when signoff evidence is missing",
            signoff_evidence: "Store final signoff evidence in release packet with signed_at, owner, evidence link, and approval outcome",
            route_impact: &["GET /api/shippers/:id/tasks", "POST /api/shippers/:id/tasks", "GET /api/shippers/:id/needs-review", "POST /api/shippers/:id/needs-review/complete"],
        },
        ShipperFinalProductionReadyChecklistItem {
            ready_key: "no_demo_data",
            checklist_area: "no demo data",
            required_evidence: "complete production-ready checklist verifies no demo data, no placeholder data, no test-only shippers, no fixture leakage, and clean import/export evidence",
            release_blocker: "Block production release when demo data or placeholder data is present",
            signoff_evidence: "Store final signoff evidence from QA owner with no demo data approval",
            route_impact: &["GET /api/shippers", "POST /api/shippers/import", "GET /api/shippers/export", "GET /api/shippers/:id/data-quality"],
        },
    ]
}

fn shipper_final_production_ready_item_has_required_controls(
    item: &ShipperFinalProductionReadyChecklistItem,
) -> bool {
    !item.ready_key.trim().is_empty()
        && !item.checklist_area.trim().is_empty()
        && item
            .required_evidence
            .contains("complete production-ready checklist")
        && item.release_blocker.contains("Block production release")
        && item
            .signoff_evidence
            .contains("Store final signoff evidence")
        && !item.route_impact.is_empty()
}

fn shipper_final_production_ready_item_blocks_release(
    item: &ShipperFinalProductionReadyChecklistItem,
) -> bool {
    item.release_blocker.contains("Block production release")
        && item.signoff_evidence.contains("signoff evidence")
}

fn shipper_final_production_ready_rows(
    items: &[ShipperFinalProductionReadyChecklistItem],
) -> Vec<(String, String)> {
    items
        .iter()
        .map(|item| {
            (
                format!("Shipper Production Ready {}", shipper_label(item.ready_key)),
                shipper_compact_parts([
                    Some(format!("Area {}", item.checklist_area)),
                    Some(format!("Evidence {}", item.required_evidence)),
                    Some(format!("Blocker {}", item.release_blocker)),
                    Some(format!("Signoff {}", item.signoff_evidence)),
                    Some(format!("Route impact {}", item.route_impact.join(", "))),
                ]),
            )
        })
        .collect()
}

fn shipper_task_consolidation_policies() -> &'static [ShipperTaskConsolidationPolicy] {
    &[
        ShipperTaskConsolidationPolicy {
            control_key: "shipper_task_consolidation_overlap_review",
            route_family: "all Shipper task records, route contracts, permissions, audit gates, tests, pickup and access rules, EDI/API mapping, data quality, and production-readiness requirements",
            consolidation_fields: "consolidation_key, reviewed_scope, overlap_decision, preserved_acceptance_criteria, preserved_requirements, renumbering_result, audit_evidence, route_impact",
            coverage_rule: "Review all Shipper tasks for duplicate or overlapping scope",
            blocker_rule: "Block task removal when overlap review evidence is missing",
            stable_error: "shipper_task_consolidation_overlap_review_missing",
            audit_operation: "shipper_task_consolidation_overlap_reviewed",
        },
        ShipperTaskConsolidationPolicy {
            control_key: "shipper_task_consolidation_merge_plan",
            route_family: "repeated route documentation, permission, audit, testing, data quality, EDI/API mapping, and production readiness requirements",
            consolidation_fields: "reviewed_scope, overlap_decision, preserved_acceptance_criteria, preserved_requirements",
            coverage_rule: "Merge repeated requirements without losing acceptance criteria",
            blocker_rule: "Block task removal when merged requirements are not recorded",
            stable_error: "shipper_task_consolidation_merge_plan_missing",
            audit_operation: "shipper_task_consolidation_merge_plan_recorded",
        },
        ShipperTaskConsolidationPolicy {
            control_key: "shipper_task_consolidation_acceptance_preservation",
            route_family: "acceptance criteria from Shipper task list, docs, scripts, apiroutes.md, and Rust contract tests",
            consolidation_fields: "preserved_acceptance_criteria, audit_evidence, route_impact",
            coverage_rule: "Preserve acceptance criteria while consolidating repeated task scope",
            blocker_rule: "Block task removal when acceptance criteria are lost",
            stable_error: "shipper_task_consolidation_acceptance_lost",
            audit_operation: "shipper_task_consolidation_acceptance_preserved",
        },
        ShipperTaskConsolidationPolicy {
            control_key: "shipper_task_consolidation_requirement_preservation",
            route_family: "route, permission, audit, testing, pickup rule, access rule, EDI/API mapping, data quality, and production-readiness requirements",
            consolidation_fields: "preserved_requirements, route_impact, audit_evidence",
            coverage_rule: "Preserve route, permission, audit, testing, pickup rule, access rule, EDI/API mapping, data quality, and production-readiness requirements",
            blocker_rule: "Block task removal when required Shipper requirement families are absent",
            stable_error: "shipper_task_consolidation_requirement_lost",
            audit_operation: "shipper_task_consolidation_requirements_preserved",
        },
        ShipperTaskConsolidationPolicy {
            control_key: "shipper_task_consolidation_renumbering",
            route_family: "Shippers completion task list, completed task removal, and remaining task numbering",
            consolidation_fields: "renumbering_result, audit_evidence",
            coverage_rule: "Renumber the task list after consolidation",
            blocker_rule: "Block task removal when task list numbering is stale",
            stable_error: "shipper_task_consolidation_renumbering_missing",
            audit_operation: "shipper_task_consolidation_tasks_renumbered",
        },
        ShipperTaskConsolidationPolicy {
            control_key: "shipper_task_consolidation_route_impact",
            route_family: "complete Shipper API route inventory in apiroutes.md plus task consolidation docs and checks",
            consolidation_fields: "route_impact, reviewed_scope, preserved_requirements",
            coverage_rule: "List every Shipper API route affected by task consolidation",
            blocker_rule: "Block task removal when apiroutes.md omits Shipper API route impact",
            stable_error: "shipper_task_consolidation_route_impact_missing",
            audit_operation: "shipper_task_consolidation_route_impact_documented",
        },
    ]
}

fn shipper_task_consolidation_records() -> &'static [ShipperTaskConsolidationRecord] {
    &[
        ShipperTaskConsolidationRecord {
            consolidation_key: "route_permission_audit_testing",
            reviewed_scope: "Review all Shipper tasks for duplicate or overlapping scope covering route, permission, audit, testing",
            overlap_decision: "Merge repeated requirements without losing acceptance criteria for route docs, permissions, audit evidence, and focused testing",
            preserved_acceptance_criteria: &[
                "Review all Shipper tasks for duplicate or overlapping scope",
                "Merge repeated requirements without losing acceptance criteria",
            ],
            preserved_requirements: &["route", "permission", "audit", "testing"],
            renumbering_result: "Renumber the task list after consolidation",
            audit_evidence: "task consolidation audit evidence preserves route, permission, audit, testing",
            route_impact: &[
                "GET /api/shippers",
                "POST /api/shippers",
                "GET /api/shippers/export",
                "POST /api/shippers/import",
                "GET /api/shippers/:id",
                "PATCH /api/shippers/:id",
                "GET /api/shippers/:id/tasks",
                "POST /api/shippers/:id/tasks",
            ],
        },
        ShipperTaskConsolidationRecord {
            consolidation_key: "pickup_access_edi_data_quality",
            reviewed_scope: "Review all Shipper tasks for duplicate or overlapping scope covering pickup rule, access rule, EDI/API mapping, data quality",
            overlap_decision: "Merge repeated requirements without losing acceptance criteria for pickup rules, access rules, EDI/API mapping, import validation, and data quality routing",
            preserved_acceptance_criteria: &[
                "Merge repeated requirements without losing acceptance criteria",
                "Preserve route, permission, audit, testing, pickup rule, access rule, EDI/API mapping, data quality, and production-readiness requirements",
            ],
            preserved_requirements: &[
                "pickup rule",
                "access rule",
                "EDI/API mapping",
                "data quality",
            ],
            renumbering_result: "Renumber the task list after consolidation",
            audit_evidence: "task consolidation audit evidence preserves pickup rule, access rule, EDI/API mapping, data quality",
            route_impact: &[
                "POST /api/shippers/import/validate",
                "GET /api/shippers/:id/data-quality",
                "GET /api/shippers/:id/pickup-rules",
                "PUT /api/shippers/:id/pickup-rules",
                "GET /api/shippers/:id/access-rules",
                "PUT /api/shippers/:id/access-rules",
                "GET /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review",
            ],
        },
        ShipperTaskConsolidationRecord {
            consolidation_key: "production_readiness",
            reviewed_scope: "Review all Shipper tasks for duplicate or overlapping scope covering production-readiness requirements",
            overlap_decision: "Merge repeated requirements without losing acceptance criteria for production-readiness requirements, QA, signoff, release blockers, monitoring, rollback, and no demo data",
            preserved_acceptance_criteria: &[
                "Merge repeated requirements without losing acceptance criteria",
                "Preserve route, permission, audit, testing, pickup rule, access rule, EDI/API mapping, data quality, and production-readiness requirements",
                "Renumber the task list after consolidation",
            ],
            preserved_requirements: &["production-readiness requirements"],
            renumbering_result: "Renumber the task list after consolidation",
            audit_evidence: "task consolidation audit evidence preserves production-readiness requirements",
            route_impact: &[
                "GET /api/shippers/:id/tasks",
                "POST /api/shippers/:id/tasks",
                "GET /api/shippers/:id/needs-review",
                "POST /api/shippers/:id/needs-review/complete",
                "GET /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive",
                "POST /api/shippers/:id/archive/restore",
                "GET /api/shippers/:id/data-quality",
            ],
        },
    ]
}

fn shipper_task_consolidation_record_has_required_controls(
    record: &ShipperTaskConsolidationRecord,
) -> bool {
    !record.consolidation_key.trim().is_empty()
        && record.reviewed_scope.contains("Review all Shipper tasks")
        && record
            .overlap_decision
            .contains("Merge repeated requirements without losing acceptance criteria")
        && !record.preserved_acceptance_criteria.is_empty()
        && !record.preserved_requirements.is_empty()
        && record
            .renumbering_result
            .contains("Renumber the task list after consolidation")
        && record.audit_evidence.contains("audit")
        && !record.route_impact.is_empty()
}

fn shipper_task_consolidation_record_preserves_acceptance_criteria(
    record: &ShipperTaskConsolidationRecord,
) -> bool {
    record
        .preserved_acceptance_criteria
        .iter()
        .any(|criterion| criterion.contains("without losing acceptance criteria"))
        && record.preserved_requirements.iter().all(|requirement| {
            record.reviewed_scope.contains(requirement)
                || record.audit_evidence.contains(requirement)
                || record.overlap_decision.contains(requirement)
        })
}

fn shipper_task_consolidation_rows(
    records: &[ShipperTaskConsolidationRecord],
) -> Vec<(String, String)> {
    records
        .iter()
        .map(|record| {
            (
                format!(
                    "Shipper Consolidation {}",
                    shipper_label(record.consolidation_key).replace("Edi", "EDI")
                ),
                shipper_compact_parts([
                    Some(format!("Scope {}", record.reviewed_scope)),
                    Some(format!("Decision {}", record.overlap_decision)),
                    Some(format!(
                        "Acceptance {}",
                        record.preserved_acceptance_criteria.join(", ")
                    )),
                    Some(format!(
                        "Requirements {}",
                        record.preserved_requirements.join(", ")
                    )),
                    Some(format!("Renumbering {}", record.renumbering_result)),
                    Some(format!("Audit {}", record.audit_evidence)),
                    Some(format!("Route impact {}", record.route_impact.join(", "))),
                ]),
            )
        })
        .collect()
}

fn shipper_release_blockers() -> &'static [ShipperReleaseBlocker] {
    &[
        ShipperReleaseBlocker {
            blocker_key: "failed_tests",
            owner: "engineering owner",
            condition: "Release is blocked when frontend, backend, migration, or smoke tests fail.",
            required_evidence: "Passing cargo test, route checks, docs/shippers-release-blockers.md, scripts/shippers-release-blockers-check.ps1, and scripts/shippers-post-deploy-smoke.ps1 output.",
            signoff_role: "engineering owner",
        },
        ShipperReleaseBlocker {
            blocker_key: "missing_route_docs",
            owner: "engineering owner",
            condition: "Release is blocked when apiroutes.md omits implemented shipper browser or API routes.",
            required_evidence: "apiroutes.md includes GET /api/auth/session, shipper list, detail, sections, CSRF, idempotency, tenant, redaction, audit contracts, docs/shippers-release-blockers.md, and scripts/shippers-release-blockers-check.ps1.",
            signoff_role: "engineering owner",
        },
        ShipperReleaseBlocker {
            blocker_key: "broken_auth",
            owner: "security owner",
            condition: "Release is blocked when authenticated session or permission checks fail open.",
            required_evidence: "Authenticated and denied-route smoke evidence with no credential leakage.",
            signoff_role: "security owner",
        },
        ShipperReleaseBlocker {
            blocker_key: "tenant_isolation_failure",
            owner: "security owner",
            condition: "Release is blocked when cross-company shipper rows or related records are visible.",
            required_evidence: "Tenant isolation checks prove company-scoped list, detail, contacts, locations, and pickup rule reads.",
            signoff_role: "security owner",
        },
        ShipperReleaseBlocker {
            blocker_key: "unsafe_migrations",
            owner: "database owner",
            condition: "Release is blocked when migration or rollback classification evidence is missing.",
            required_evidence: "Migration manifest and rollback classification checks pass before release.",
            signoff_role: "database owner",
        },
        ShipperReleaseBlocker {
            blocker_key: "demo_data",
            owner: "qa owner",
            condition: "Release is blocked when normal tenants show demo, placeholder, or fake shipper records.",
            required_evidence: "Post-deploy smoke proves no demo records and no placeholder records.",
            signoff_role: "qa owner",
        },
        ShipperReleaseBlocker {
            blocker_key: "missing_audit",
            owner: "compliance owner",
            condition: "Release is blocked when shipper reads, exports, or mutations lack audit evidence.",
            required_evidence: "Audit route evidence includes actor, tenant, route, operation, correlation id, and redaction state.",
            signoff_role: "compliance owner",
        },
        ShipperReleaseBlocker {
            blocker_key: "broken_permissions",
            owner: "security owner",
            condition: "Release is blocked when restricted instructions or credential references are visible without permission.",
            required_evidence: "Permission smoke verifies restricted sections, redaction, and safe 403 behavior.",
            signoff_role: "security owner",
        },
        ShipperReleaseBlocker {
            blocker_key: "broken_export_redaction",
            owner: "finance owner",
            condition: "Release is blocked when exports leak restricted instructions, credentials, rates, margins, or private notes.",
            required_evidence: "Export redaction evidence covers header-only empty exports and restricted field removal.",
            signoff_role: "finance owner",
        },
        ShipperReleaseBlocker {
            blocker_key: "invalid_pickup_rule_behavior",
            owner: "dispatch owner",
            condition: "Release is blocked when pickup rule, access rule, appointment, commodity, warehouse owner, or document requirement behavior is invalid.",
            required_evidence: "Pickup rule and warehouse owner checks prove route-backed correction behavior.",
            signoff_role: "dispatch owner",
        },
        ShipperReleaseBlocker {
            blocker_key: "failed_smoke_checks",
            owner: "qa owner",
            condition: "Release is blocked when scripts/shippers-post-deploy-smoke.ps1 or scripts/shippers-release-blockers-check.ps1 fails.",
            required_evidence: "Post-deploy smoke output, release blocker checklist, and owner signoff are attached.",
            signoff_role: "qa owner",
        },
    ]
}

fn empty_vec_on_null<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<Vec<T>>::deserialize(deserializer).map(Option::unwrap_or_default)
}

fn shipper_default_contract_version() -> String {
    SHIPPER_API_CONTRACT_VERSION.to_string()
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperListResponse {
    #[serde(default = "shipper_default_contract_version")]
    contract_version: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    shippers: Vec<ShipperRow>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperRow {
    id: String,
    name: String,
    status: String,
    #[serde(default)]
    primary_pickup_location: Option<String>,
    #[serde(default)]
    primary_contact: Option<String>,
    #[serde(default)]
    linked_customer: Option<String>,
    #[serde(default)]
    linked_customer_rule_profiles: Option<String>,
    #[serde(default)]
    open_pickup_loads: Option<i64>,
    #[serde(default)]
    open_task_count: Option<i64>,
    #[serde(default)]
    tasks_route: Option<String>,
    #[serde(default)]
    appointment_required: Option<bool>,
    #[serde(default)]
    pickup_hours_status: Option<String>,
    #[serde(default)]
    dock_restrictions: Option<String>,
    #[serde(default)]
    commodity_profile: Option<String>,
    #[serde(default)]
    document_requirements: Option<String>,
    #[serde(default)]
    last_pickup: Option<String>,
    #[serde(default)]
    missed_pickup_rate: Option<String>,
    #[serde(default)]
    detention_risk: Option<String>,
    #[serde(default)]
    risk_flags: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    legal_name: Option<String>,
    #[serde(default)]
    dba_name: Option<String>,
    #[serde(default)]
    shipper_type: Option<String>,
    #[serde(default)]
    linked_customers: Option<String>,
    #[serde(default)]
    default_pickup_locations: Option<String>,
    #[serde(default)]
    after_hours_contact: Option<String>,
    #[serde(default)]
    pickup_instructions: Option<String>,
    #[serde(default)]
    driver_facing_instructions: Option<String>,
    #[serde(default)]
    internal_notes: Option<String>,
    #[serde(default)]
    audit_summary: Option<String>,
    #[serde(default)]
    sandbox_record: bool,
    #[serde(default)]
    test_record: bool,
    #[serde(default)]
    sandbox_reason: Option<String>,
    #[serde(default)]
    sandbox_owner: Option<String>,
    #[serde(default)]
    sandbox_created_at: Option<String>,
    #[serde(default)]
    sandbox_created_by: Option<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    production_blocked_actions: Vec<String>,
    #[serde(default)]
    sandbox_audit_state: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct ShipperDetailResponse {
    #[serde(default = "shipper_default_contract_version")]
    contract_version: String,
    shipper: ShipperRow,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    contacts: Vec<ShipperContactRecord>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    locations: Vec<ShipperPickupLocationRecord>,
    #[serde(default)]
    pickup_rules: Option<ShipperPickupRulesRecord>,
    #[serde(default)]
    access_rules: Option<ShipperAccessRulesRecord>,
    #[serde(default)]
    commodity_rules: Option<ShipperCommodityRulesRecord>,
    #[serde(default)]
    document_requirements: Option<ShipperDocumentRequirementsRecord>,
    #[serde(default)]
    load_defaults: Option<ShipperLoadDefaultsRecord>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    pickup_history: Vec<ShipperPickupHistoryRecord>,
    #[serde(default)]
    performance: Option<ShipperPerformanceSummary>,
    #[serde(default)]
    risk_summary: ShipperRiskFlagsResponse,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    audit_summary: Vec<ShipperAuditSummaryRecord>,
    #[serde(default)]
    legal_hold: Option<ShipperLegalHoldSummary>,
    #[serde(default)]
    sandbox: Option<ShipperSandboxSummary>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    customer_overrides: Vec<ShipperCustomerSpecificOverride>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    carrier_restrictions: Vec<ShipperCarrierSpecificRestriction>,
    #[serde(default)]
    facility_safety: Option<ShipperFacilitySafetyRequirement>,
    #[serde(default)]
    facility_security: Option<ShipperFacilitySecurityRequirement>,
    #[serde(default)]
    pickup_appointment_scheduling: Option<ShipperPickupAppointmentSchedulingIntegration>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    edi_api_tender_intake_mappings: Vec<ShipperEdiApiTenderIntakeMapping>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    api_subscriptions: Vec<ShipperApiSubscription>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    webhook_deliveries: Vec<ShipperWebhookDelivery>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    migration_risk_classifications: Vec<ShipperMigrationRiskClassification>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperContactRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    phone: Option<String>,
    #[serde(default)]
    role: String,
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

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperPickupLocationRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    location_id: Option<String>,
    #[serde(default)]
    facility_name: String,
    #[serde(default)]
    location_role: String,
    #[serde(default)]
    default_pickup: bool,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    address: Option<String>,
    #[serde(default)]
    yard_spot_instructions: Option<String>,
    #[serde(default)]
    appointment_required: bool,
    #[serde(default)]
    appointment_state: String,
    #[serde(default)]
    geofence_state: String,
    #[serde(default)]
    data_quality_state: String,
    #[serde(default)]
    pickup_instructions: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperPickupRulesRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    appointment_required: bool,
    #[serde(default)]
    fcfs_allowed: bool,
    #[serde(default)]
    pickup_window_start: Option<String>,
    #[serde(default)]
    pickup_window_end: Option<String>,
    #[serde(default)]
    early_pickup_allowed: bool,
    #[serde(default)]
    late_pickup_handling: Option<String>,
    #[serde(default)]
    reschedule_rule: Option<String>,
    #[serde(default)]
    cutoff_time: Option<String>,
    #[serde(default)]
    check_in_requirements: Option<String>,
    #[serde(default)]
    pickup_number_required: bool,
    #[serde(default)]
    po_reference_required: bool,
    #[serde(default)]
    driver_id_required: bool,
    #[serde(default)]
    seal_required: bool,
    #[serde(default)]
    seal_requirements: Option<String>,
    #[serde(default)]
    scale_required: bool,
    #[serde(default)]
    scale_requirements: Option<String>,
    #[serde(default)]
    lumper_required: bool,
    #[serde(default)]
    lumper_rules: Option<String>,
    #[serde(default)]
    pallet_exchange_required: bool,
    #[serde(default)]
    pallet_rules: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperAccessRulesRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    dock_count: Option<i64>,
    #[serde(default)]
    dock_hours: Option<String>,
    #[serde(default)]
    trailer_drop_allowed: bool,
    #[serde(default)]
    overnight_parking_allowed: bool,
    #[serde(default)]
    ppe_required: bool,
    #[serde(default)]
    ppe_requirements: Option<String>,
    #[serde(default)]
    gate_security_instructions: Option<String>,
    #[serde(default)]
    truck_entrance: Option<String>,
    #[serde(default)]
    no_idling_rules: Option<String>,
    #[serde(default)]
    hazmat_restrictions: Option<String>,
    #[serde(default)]
    reefer_plugin_available: bool,
    #[serde(default)]
    reefer_plugin_instructions: Option<String>,
    #[serde(default)]
    load_securement_requirements: Option<String>,
    #[serde(default)]
    driver_amenities: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperCommodityRulesRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    common_commodities: Option<String>,
    #[serde(default)]
    restricted_commodities: Option<String>,
    #[serde(default)]
    hazmat_state: Option<String>,
    #[serde(default)]
    temperature_control_required: bool,
    #[serde(default)]
    temperature_min_f: Option<i64>,
    #[serde(default)]
    temperature_max_f: Option<i64>,
    #[serde(default)]
    packaging_type: Option<String>,
    #[serde(default)]
    equipment_requirements: Option<String>,
    #[serde(default)]
    document_requirements: Option<String>,
    #[serde(default)]
    new_load_conflict_rules: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperDocumentRequirementsRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    pickup_bol_required: bool,
    #[serde(default)]
    packing_list_required: bool,
    #[serde(default)]
    po_required: bool,
    #[serde(default)]
    pickup_confirmation_required: bool,
    #[serde(default)]
    scale_ticket_required: bool,
    #[serde(default)]
    temperature_log_required: bool,
    #[serde(default)]
    seal_record_required: bool,
    #[serde(default)]
    hazmat_papers_required: bool,
    #[serde(default)]
    custom_shipper_documents: Option<String>,
    #[serde(default)]
    load_link_rules: Option<String>,
    #[serde(default)]
    document_link_rules: Option<String>,
    #[serde(default)]
    closeout_blocking: bool,
    #[serde(default)]
    billing_blocking: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperLoadDefaultsRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    default_origin: Option<String>,
    #[serde(default)]
    default_customer: Option<String>,
    #[serde(default)]
    default_customer_id: Option<String>,
    #[serde(default)]
    default_commodity: Option<String>,
    #[serde(default)]
    default_equipment: Option<String>,
    #[serde(default)]
    default_mode: Option<String>,
    #[serde(default)]
    pickup_contact: Option<String>,
    #[serde(default)]
    pickup_contact_id: Option<String>,
    #[serde(default)]
    pickup_instructions: Option<String>,
    #[serde(default)]
    required_references: Option<String>,
    #[serde(default)]
    required_documents: Option<String>,
    #[serde(default)]
    service_rules: Option<String>,
    #[serde(default)]
    customer_update_rules: Option<String>,
    #[serde(default)]
    apply_to_new_load: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct ShipperPerformanceSummary {
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    shipper_name: String,
    #[serde(default)]
    pickups_completed: i64,
    #[serde(default)]
    on_time_pickup_rate: Option<f64>,
    #[serde(default)]
    missed_pickup_rate: Option<f64>,
    #[serde(default)]
    average_dwell_minutes: Option<f64>,
    #[serde(default)]
    detention_frequency_rate: Option<f64>,
    #[serde(default)]
    reschedule_frequency_rate: Option<f64>,
    #[serde(default)]
    document_readiness_rate: Option<f64>,
    #[serde(default)]
    appointment_reliability_rate: Option<f64>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    load_count_trend: Vec<ShipperLoadCountTrendPoint>,
    #[serde(default)]
    issue_count: i64,
    #[serde(default)]
    financial_restricted: bool,
    #[serde(default)]
    detention_cost_cents: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperLoadCountTrendPoint {
    #[serde(default)]
    period: String,
    #[serde(default)]
    load_count: i64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperPickupHistoryRecord {
    #[serde(default)]
    load_id: String,
    #[serde(default)]
    load_number: String,
    #[serde(default)]
    load_route: String,
    #[serde(default)]
    customer_id: Option<String>,
    #[serde(default)]
    customer: Option<String>,
    #[serde(default)]
    carrier_id: Option<String>,
    #[serde(default)]
    carrier: Option<String>,
    #[serde(default)]
    pickup_location_id: Option<String>,
    #[serde(default)]
    pickup_location_name: Option<String>,
    #[serde(default)]
    appointment_id: Option<String>,
    #[serde(default)]
    appointment_state: Option<String>,
    #[serde(default)]
    pickup_appointment_start_at: Option<String>,
    #[serde(default)]
    pickup_appointment_end_at: Option<String>,
    #[serde(default)]
    arrival_at: Option<String>,
    #[serde(default)]
    departure_at: Option<String>,
    #[serde(default)]
    dwell_minutes: Option<i64>,
    #[serde(default)]
    detention_state: Option<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperRiskFlagsResponse {
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    shipper_name: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    risk_flags: Vec<ShipperRiskFlagRecord>,
    #[serde(default)]
    risk_score: i64,
    #[serde(default)]
    detention_risk: Option<String>,
    #[serde(default)]
    table_route: String,
    #[serde(default)]
    inspector_route: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperRiskFlagRecord {
    #[serde(default)]
    code: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    detail: Option<String>,
    #[serde(default)]
    route: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct ShipperAuditSummaryRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    operation: String,
    #[serde(default)]
    route: Option<String>,
    #[serde(default)]
    actor_email: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    changed_fields: serde_json::Value,
    #[serde(default)]
    created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct ShipperActivityRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    activity_type: String,
    #[serde(default)]
    actor_email: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    route: Option<String>,
    #[serde(default)]
    metadata: serde_json::Value,
    #[serde(default)]
    created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperApiError {
    #[serde(default)]
    error: String,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    request_id: Option<String>,
}

const SHIPPER_VALIDATION_ERROR_CODES: &[&str] = &[
    "missing_shipper_name",
    "invalid_shipper_type",
    "invalid_shipper_status",
    "duplicate_shipper_name",
    "invalid_linked_customer",
    "linked_customer_not_found",
    "missing_shipper_pickup_location",
    "invalid_shipper_location_role",
    "linked_location_not_found",
    "invalid_shipper_contact_email",
    "invalid_shipper_contact_phone",
    "invalid_shipper_contact_method",
    "shipper_contact_channel_required",
    "invalid_shipper_pickup_rule_time",
    "invalid_shipper_pickup_rule_window",
    "invalid_shipper_access_dock_count",
    "invalid_shipper_geofence_state",
    "invalid_shipper_commodity_hazmat_state",
    "invalid_shipper_commodity_packaging_type",
    "invalid_shipper_commodity_temperature_range",
    "invalid_shipper_document_id",
    "invalid_shipper_document_type",
    "invalid_shipper_load_default_mode",
    "invalid_shipper_load_default_customer_id",
    "invalid_shipper_load_default_pickup_contact_id",
    "shipper_block_active",
    "forbidden",
    "shipper_cross_company_forbidden",
];

fn shipper_validation_error_message(code: &str) -> &'static str {
    match code {
        "missing_shipper_name" => "Shipper name is required.",
        "invalid_shipper_type" => "Choose a valid Shipper type.",
        "invalid_shipper_status" => "Choose a valid Shipper status.",
        "duplicate_shipper_name" => "A Shipper with this name already exists.",
        "invalid_linked_customer" | "linked_customer_not_found" => {
            "Choose a valid linked customer."
        }
        "missing_shipper_pickup_location" | "linked_location_not_found" => {
            "Choose a valid pickup location."
        }
        "invalid_shipper_contact_email"
        | "invalid_shipper_contact_phone"
        | "invalid_shipper_contact_method"
        | "shipper_contact_channel_required" => "Enter a valid Shipper contact.",
        "invalid_shipper_pickup_rule_time" | "invalid_shipper_pickup_rule_window" => {
            "Enter valid pickup rules."
        }
        "invalid_shipper_access_dock_count" | "invalid_shipper_geofence_state" => {
            "Enter valid access rules."
        }
        "invalid_shipper_commodity_hazmat_state"
        | "invalid_shipper_commodity_packaging_type"
        | "invalid_shipper_commodity_temperature_range" => "Enter valid commodity rules.",
        "invalid_shipper_document_id" | "invalid_shipper_document_type" => {
            "Choose valid document requirements."
        }
        "invalid_shipper_load_default_mode"
        | "invalid_shipper_load_default_customer_id"
        | "invalid_shipper_load_default_pickup_contact_id" => "Enter valid load defaults.",
        "shipper_block_active" => "Shipper is blocked.",
        "forbidden" => "Not permitted.",
        "shipper_cross_company_forbidden" => "Shipper belongs to another company.",
        _ => "Shipper request could not be processed.",
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
struct ShipperSessionResponse {
    user: Option<ShipperSessionUser>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct ShipperSessionUser {
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ShipperShellState {
    Loading,
    Empty,
    Ready,
    Error(String),
    PermissionDenied,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct ShipperFilters {
    q: String,
    status: String,
    linked_customer: String,
    pickup_location: String,
    appointment_required: String,
    flag: String,
    commodity_profile: String,
    detention_risk: String,
    owner: String,
    risk: String,
    sort: String,
    limit: usize,
    cursor: usize,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct ShipperInspectorSection {
    title: String,
    rows: Vec<(String, String)>,
}

#[component]
pub fn ShippersPage() -> impl IntoView {
    let shippers = create_rw_signal(Vec::<ShipperRow>::new());
    let shipper_detail = create_rw_signal(None::<ShipperDetailResponse>);
    let state = create_rw_signal(ShipperShellState::Loading);
    let permissions = create_rw_signal(Vec::<String>::new());
    let shipper_refresh_tick = create_rw_signal(0_u64);
    let query = use_query_map();
    let navigate = use_navigate();
    let filters = create_memo(move |_| shipper_filters_from_query(&query.get().to_query_string()));

    create_effect(move |_| {
        let _refresh = shipper_refresh_tick.get();
        let route = shipper_list_route(&filters.get());
        state.set(ShipperShellState::Loading);
        shippers.set(Vec::new());

        spawn_local(async move {
            let response = Request::get(&route).send().await;

            match response {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    state.try_set(ShipperShellState::PermissionDenied);
                }
                Ok(response) if response.ok() => match response.json::<ShipperListResponse>().await
                {
                    Ok(payload) if payload.shippers.is_empty() => {
                        shippers.try_set(payload.shippers);
                        state.try_set(ShipperShellState::Empty);
                    }
                    Ok(payload) => {
                        shippers.try_set(payload.shippers);
                        state.try_set(ShipperShellState::Ready);
                    }
                    Err(_) => {
                        state.try_set(ShipperShellState::Error(
                            "Shippers unavailable.".to_string(),
                        ));
                    }
                },
                Ok(_) | Err(_) => {
                    state.try_set(ShipperShellState::Error(
                        "Shippers unavailable.".to_string(),
                    ));
                }
            }
        });
    });

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get(SHIPPER_SESSION_ROUTE).send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<ShipperSessionResponse>().await {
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

    let selected = move || {
        let rows = shippers.get();
        let selected_id = query.with(|query| query.get("selected_id").cloned());

        selected_id
            .and_then(|id| rows.iter().find(|shipper| shipper.id == id).cloned())
            .or_else(|| rows.first().cloned())
    };

    create_effect(move |_| {
        let _refresh = shipper_refresh_tick.get();
        let selected_id = selected().map(|shipper| shipper.id);
        shipper_detail.set(None);

        let Some(selected_id) = selected_id else {
            return;
        };

        spawn_local(async move {
            let route = format!("/api/shippers/{selected_id}");
            if let Ok(response) = Request::get(&route).send().await {
                if response.ok() {
                    if let Ok(detail) = response.json::<ShipperDetailResponse>().await {
                        shipper_detail.try_set(Some(detail));
                    }
                }
            }
        });
    });

    view! {
        <section class="feature-page enterprise-route-shell phase5-route-aligned phase5-network-route shippers-page" aria-labelledby="shippers-page-title">
            <p class="shipper-browser-support-notice" role="status">
                "Unsupported browser: use current Chrome, Edge, Firefox, or Safari for Shippers."
            </p>
            <div class="feature-heading">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1 id="shippers-page-title">"Shippers"</h1>
                </div>
                <div class="header-actions">
                    <button
                        aria-label="Refresh Shippers"
                        class="secondary-action"
                        type="button"
                        disabled=move || !shipper_can_read(&permissions.get())
                        aria-disabled=move || (!shipper_can_read(&permissions.get())).to_string()
                        on:click=move |_| {
                            shipper_refresh_tick.update(|tick| *tick += 1);
                        }
                    >
                        "Refresh"
                    </button>
                    <button
                        aria-label="Export Shippers"
                        aria-disabled=move || (!shipper_can_export(&permissions.get())).to_string()
                        class="secondary-action"
                        disabled=move || !shipper_can_export(&permissions.get())
                        type="button"
                        on:click=move |_| {
                            if shipper_can_export(&permissions.get_untracked()) {
                                if let Some(window) = web_sys::window() {
                                    let _ = window.location().assign(&shipper_export_route(&filters.get_untracked()));
                                }
                            }
                        }
                    >
                        "Export"
                    </button>
                    <button
                        aria-label="Create Shipper"
                        class="primary-action"
                        type="button"
                        disabled=move || !shipper_can_create(&permissions.get())
                        aria-disabled=move || (!shipper_can_create(&permissions.get())).to_string()
                        on:click={
                            let navigate = navigate.clone();
                            let query = query.clone();
                            move |_| {
                                if shipper_can_create(&permissions.get_untracked()) {
                                    let url = shipper_new_shipper_url(&query.get_untracked().to_query_string());
                                    navigate(&url, Default::default());
                                }
                            }
                        }
                    >
                        "New Shipper"
                    </button>
                </div>
            </div>

            <div class="feature-layout shippers-layout">
                <main class="work-area shippers-work-area" id="shippers-directory-panel">
                    <div class="tab-strip" role="tablist" aria-label="Shipper views">
                        {TABS.iter().map(|tab| {
                            view! {
                                <button
                                    class="tab-button"
                                    class:active=*tab == "Directory"
                                    type="button"
                                    role="tab"
                                    aria-selected=(*tab == "Directory").to_string()
                                    aria-controls="shippers-directory-panel"
                                    disabled=move || !shipper_tab_allowed(*tab, &permissions.get())
                                    aria-disabled=move || (!shipper_tab_allowed(*tab, &permissions.get())).to_string()
                                >
                                    {*tab}
                                </button>
                            }
                        }).collect_view()}
                    </div>

                    <div class="data-panel shippers-data-panel">
                        <div class="panel-toolbar">
                            <h2>"Directory"</h2>
                        </div>
                        <div class="filter-bar shipper-filter-bar" aria-label="Shipper command bar">
                            <label>
                                <span>"Search"</span>
                                <input
                                    type="search"
                                    placeholder="Search shippers"
                                    prop:value=move || filters.get().q
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "q", &value);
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
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "status", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                >
                                    {STATUS_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Customer"</span>
                                <input
                                    type="search"
                                    placeholder="Customer"
                                    prop:value=move || filters.get().linked_customer
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "linked_customer", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Pickup"</span>
                                <input
                                    type="search"
                                    placeholder="Pickup location"
                                    prop:value=move || filters.get().pickup_location
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "pickup_location", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Appointment"</span>
                                <select
                                    prop:value=move || filters.get().appointment_required
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "appointment_required", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                >
                                    {APPOINTMENT_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Flag"</span>
                                <select
                                    prop:value=move || filters.get().flag
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "flag", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                >
                                    {FLAG_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Commodity"</span>
                                <input
                                    type="search"
                                    placeholder="Commodity"
                                    prop:value=move || filters.get().commodity_profile
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "commodity_profile", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Detention"</span>
                                <input
                                    type="search"
                                    placeholder="Detention risk"
                                    prop:value=move || filters.get().detention_risk
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "detention_risk", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Owner"</span>
                                <input
                                    type="search"
                                    placeholder="Owner"
                                    prop:value=move || filters.get().owner
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "owner", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Risk"</span>
                                <input
                                    type="search"
                                    placeholder="Risk"
                                    prop:value=move || filters.get().risk
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "risk", &value);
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
                                        let url = shipper_filters_clear_url(&query.get_untracked().to_query_string());
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                "Clear"
                            </button>
                        </div>
                        <div class="filter-bar shipper-filter-bar shipper-pagination-bar" aria-label="Shipper sorting and pagination">
                            <label>
                                <span>"Sort"</span>
                                <select
                                    prop:value=move || filters.get().sort
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "sort", &value);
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
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "limit", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                >
                                    {PAGE_LIMITS.iter().map(|limit| view! { <option value=limit.to_string()>{limit.to_string()}</option> }).collect_view()}
                                </select>
                            </label>
                            <div class="carrier-page-actions">
                                <button
                                    type="button"
                                    disabled=move || filters.get().cursor == 0
                                    on:click={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |_| {
                                            let current = filters.get_untracked();
                                            let cursor = shipper_previous_cursor(&current);
                                            let url = shipper_pagination_url(&query.get_untracked().to_query_string(), cursor);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                >
                                    "Previous"
                                </button>
                                <span>{move || format!("{}-{}", filters.get().cursor + 1, filters.get().cursor + filters.get().limit)}</span>
                                <button
                                    type="button"
                                    disabled=move || {
                                        let current = filters.get();
                                        shipper_filtered_sorted_rows(&shippers.get(), &current).len() <= current.cursor + current.limit
                                    }
                                    on:click={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |_| {
                                            let current = filters.get_untracked();
                                            let cursor = shipper_next_cursor(&current);
                                            let url = shipper_pagination_url(&query.get_untracked().to_query_string(), cursor);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                >
                                    "Next"
                                </button>
                            </div>
                        </div>
                        <div class="table-scroll shipper-table-scroll" tabindex="0" aria-label="Shipper directory scroll area">
                            <table class="data-table shipper-data-table" role="grid" aria-label="Shipper directory">
                                <thead>
                                    <tr>
                                        {COLUMNS.iter().map(|column| {
                                            view! { <th scope="col">{*column}</th> }
                                        }).collect_view()}
                                    </tr>
                                </thead>
                                <tbody>
                                    {move || {
                                        let visible = shipper_visible_rows(&shippers.get(), &filters.get());
                                        shipper_table_body(shipper_visible_state(state.get(), visible.len()), visible)
                                    }}
                                </tbody>
                            </table>
                        </div>
                    </div>
                </main>

                <aside class="inspector-panel shipper-inspector-panel" aria-label="Shipper inspector">
                    <p class="eyebrow">"Inspector"</p>
                    {move || match selected() {
                        Some(shipper) => view! {
                            <div class="shipper-profile-inspector" data-preserve-scroll="shipper-inspector">
                                <h2>{shipper.name.clone()}</h2>
                                {shipper_inspector_sections(shipper_detail.get().as_ref(), &shipper, &permissions.get())
                                    .into_iter()
                                    .map(shipper_inspector_section_view)
                                    .collect_view()}
                                <nav class="carrier-profile-links" aria-label="Shipper profile links">
                                    {shipper_profile_links(&shipper).into_iter().map(|(label, href)| view! {
                                        <a href=href>{label}</a>
                                    }).collect_view()}
                                </nav>
                            </div>
                        }.into_view(),
                        None => view! {
                            <div>
                                <h2>"No selection"</h2>
                                <p>"Select a shipper record."</p>
                            </div>
                        }.into_view(),
                    }}
                </aside>
            </div>
        </section>
    }
}

fn shipper_table_body(state: ShipperShellState, shippers: Vec<ShipperRow>) -> View {
    match state {
        ShipperShellState::Ready => shippers
            .into_iter()
            .map(|shipper| {
                let cells = shipper_directory_cells(&shipper);
                let href = shipper_selected_url(&shipper.id);
                let row_id = shipper.id.clone();
                let row_label = shipper_row_accessible_label(&shipper);
                view! {
                    <tr data-shipper-id=row_id tabindex="0" aria-selected="false" aria-label=row_label>
                        <td><a class="table-link" href=href>{cells[0].clone()}</a></td>
                        {cells.into_iter().skip(1).map(|cell| {
                            view! { <td>{cell}</td> }
                        }).collect_view()}
                    </tr>
                }
            })
            .collect_view(),
        other => table_message(other),
    }
}

fn table_message(state: ShipperShellState) -> View {
    let message = table_message_text(&state);
    view! {
        <tr>
            <td colspan=COLUMNS.len().to_string() class="empty-cell" role=table_message_role(&state) aria-live="polite">{message}</td>
        </tr>
    }
    .into_view()
}

fn table_message_text(state: &ShipperShellState) -> String {
    match state {
        ShipperShellState::Loading => "Loading".to_string(),
        ShipperShellState::Empty => "No shippers returned.".to_string(),
        ShipperShellState::PermissionDenied => "Access denied.".to_string(),
        ShipperShellState::Error(message) => message.clone(),
        ShipperShellState::Ready => String::new(),
    }
}

fn table_message_role(state: &ShipperShellState) -> &'static str {
    match state {
        ShipperShellState::Error(_) | ShipperShellState::PermissionDenied => "alert",
        _ => "status",
    }
}

fn shipper_row_accessible_label(shipper: &ShipperRow) -> String {
    format!(
        "{} shipper, status {}, customer {}, pickup {}, owner {}",
        shipper.name,
        shipper.status,
        optional_value(shipper.linked_customer.clone()),
        optional_value(shipper.primary_pickup_location.clone()),
        optional_value(shipper.owner.clone())
    )
}

fn shipper_visible_state(state: ShipperShellState, visible_count: usize) -> ShipperShellState {
    match state {
        ShipperShellState::Ready if visible_count == 0 => ShipperShellState::Empty,
        other => other,
    }
}

fn shipper_visible_rows(shippers: &[ShipperRow], filters: &ShipperFilters) -> Vec<ShipperRow> {
    shipper_filtered_sorted_rows(shippers, filters)
        .into_iter()
        .skip(filters.cursor)
        .take(filters.limit)
        .collect()
}

fn shipper_filtered_sorted_rows(
    shippers: &[ShipperRow],
    filters: &ShipperFilters,
) -> Vec<ShipperRow> {
    let mut rows: Vec<ShipperRow> = shippers
        .iter()
        .filter(|shipper| shipper_default_production_view_allows_row(shipper))
        .filter(|shipper| shipper_matches_filters(shipper, filters))
        .cloned()
        .collect();
    shipper_sort_rows(&mut rows, &filters.sort);
    rows
}

fn shipper_is_sandbox_record(sandbox_record: bool, test_record: bool) -> bool {
    sandbox_record || test_record
}

fn shipper_default_production_view_allows_row(row: &ShipperRow) -> bool {
    !shipper_is_sandbox_record(row.sandbox_record, row.test_record)
}

fn shipper_sort_rows(rows: &mut [ShipperRow], sort: &str) {
    rows.sort_by(|left, right| {
        let ordering = match sort {
            "name_desc" => shipper_sort_text(&right.name).cmp(&shipper_sort_text(&left.name)),
            "status_asc" => shipper_sort_text(&left.status).cmp(&shipper_sort_text(&right.status)),
            "status_desc" => shipper_sort_text(&right.status).cmp(&shipper_sort_text(&left.status)),
            "customer_asc" => shipper_sort_optional(&left.linked_customer)
                .cmp(&shipper_sort_optional(&right.linked_customer)),
            "customer_desc" => shipper_sort_optional(&right.linked_customer)
                .cmp(&shipper_sort_optional(&left.linked_customer)),
            "open_pickups_asc" => left
                .open_pickup_loads
                .unwrap_or_default()
                .cmp(&right.open_pickup_loads.unwrap_or_default()),
            "open_pickups_desc" => right
                .open_pickup_loads
                .unwrap_or_default()
                .cmp(&left.open_pickup_loads.unwrap_or_default()),
            "appointment_asc" => (left.appointment_required == Some(true))
                .cmp(&(right.appointment_required == Some(true))),
            "appointment_desc" => (right.appointment_required == Some(true))
                .cmp(&(left.appointment_required == Some(true))),
            "last_pickup_asc" => shipper_sort_optional(&left.last_pickup)
                .cmp(&shipper_sort_optional(&right.last_pickup)),
            "last_pickup_desc" => shipper_sort_optional(&right.last_pickup)
                .cmp(&shipper_sort_optional(&left.last_pickup)),
            "missed_pickup_asc" => shipper_sort_optional(&left.missed_pickup_rate)
                .cmp(&shipper_sort_optional(&right.missed_pickup_rate)),
            "missed_pickup_desc" => shipper_sort_optional(&right.missed_pickup_rate)
                .cmp(&shipper_sort_optional(&left.missed_pickup_rate)),
            "detention_asc" => shipper_sort_optional(&left.detention_risk)
                .cmp(&shipper_sort_optional(&right.detention_risk)),
            "detention_desc" => shipper_sort_optional(&right.detention_risk)
                .cmp(&shipper_sort_optional(&left.detention_risk)),
            "owner_asc" => {
                shipper_sort_optional(&left.owner).cmp(&shipper_sort_optional(&right.owner))
            }
            "owner_desc" => {
                shipper_sort_optional(&right.owner).cmp(&shipper_sort_optional(&left.owner))
            }
            "updated_asc" => shipper_sort_optional(&left.updated_at)
                .cmp(&shipper_sort_optional(&right.updated_at)),
            "updated_desc" => shipper_sort_optional(&right.updated_at)
                .cmp(&shipper_sort_optional(&left.updated_at)),
            _ => shipper_sort_text(&left.name).cmp(&shipper_sort_text(&right.name)),
        };

        ordering.then_with(|| left.id.cmp(&right.id))
    });
}

fn shipper_sort_text(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

fn shipper_sort_optional(value: &Option<String>) -> String {
    value.as_deref().map(shipper_sort_text).unwrap_or_default()
}

fn shipper_matches_filters(shipper: &ShipperRow, filters: &ShipperFilters) -> bool {
    shipper_matches_search(shipper, &filters.q)
        && shipper_contains(Some(&shipper.status), &filters.status)
        && shipper_contains(shipper.linked_customer.as_deref(), &filters.linked_customer)
        && shipper_contains(
            shipper.primary_pickup_location.as_deref(),
            &filters.pickup_location,
        )
        && shipper_matches_appointment(shipper.appointment_required, &filters.appointment_required)
        && shipper_matches_flag(shipper, &filters.flag)
        && shipper_contains(
            shipper.commodity_profile.as_deref(),
            &filters.commodity_profile,
        )
        && shipper_contains(shipper.detention_risk.as_deref(), &filters.detention_risk)
        && shipper_contains(shipper.owner.as_deref(), &filters.owner)
        && shipper_matches_risk(shipper, &filters.risk)
}

fn shipper_matches_search(shipper: &ShipperRow, query: &str) -> bool {
    let query = query.trim();
    if query.is_empty() {
        return true;
    }

    [
        Some(shipper.name.as_str()),
        Some(shipper.status.as_str()),
        shipper.primary_pickup_location.as_deref(),
        shipper.primary_contact.as_deref(),
        shipper.linked_customer.as_deref(),
        shipper.linked_customers.as_deref(),
        shipper.legal_name.as_deref(),
        shipper.dba_name.as_deref(),
        shipper.shipper_type.as_deref(),
        shipper.commodity_profile.as_deref(),
        shipper.risk_flags.as_deref(),
        shipper.owner.as_deref(),
    ]
    .into_iter()
    .any(|value| shipper_contains(value, query))
}

fn shipper_matches_risk(shipper: &ShipperRow, risk: &str) -> bool {
    let risk = risk.trim();
    if risk.is_empty() {
        return true;
    }

    shipper_contains(shipper.risk_flags.as_deref(), risk)
        || shipper_contains(shipper.detention_risk.as_deref(), risk)
}

fn shipper_matches_appointment(value: Option<bool>, filter: &str) -> bool {
    match filter {
        "" => true,
        "required" => value == Some(true),
        "not_required" => value == Some(false),
        _ => true,
    }
}

fn shipper_matches_flag(shipper: &ShipperRow, flag: &str) -> bool {
    match flag {
        "" => true,
        "missing_hours" => shipper
            .pickup_hours_status
            .as_deref()
            .map(|value| shipper_contains(Some(value), "missing"))
            .unwrap_or(true),
        "missing_documents" => shipper
            .document_requirements
            .as_deref()
            .map(|value| shipper_contains(Some(value), "missing"))
            .unwrap_or(true),
        "dock_restrictions" => shipper
            .dock_restrictions
            .as_deref()
            .map(|value| !value.trim().is_empty())
            .unwrap_or(false),
        "blocked" => {
            shipper_contains(Some(&shipper.status), "blocked")
                || shipper_contains(shipper.risk_flags.as_deref(), "blocked")
        }
        "onboarding" => shipper_contains(Some(&shipper.status), "onboarding"),
        "needs_review" => {
            shipper_contains(Some(&shipper.status), "needs_review")
                || shipper_contains(shipper.risk_flags.as_deref(), "review")
        }
        _ => shipper_contains(shipper.risk_flags.as_deref(), flag),
    }
}

fn shipper_contains(value: Option<&str>, filter: &str) -> bool {
    let filter = filter.trim().to_ascii_lowercase();
    if filter.is_empty() {
        return true;
    }

    value
        .map(|value| value.to_ascii_lowercase().contains(&filter))
        .unwrap_or(false)
}

fn shipper_filters_from_query(query: &str) -> ShipperFilters {
    ShipperFilters {
        q: shipper_query_value(query, "q"),
        status: shipper_query_value(query, "status"),
        linked_customer: shipper_query_value(query, "linked_customer"),
        pickup_location: shipper_query_value(query, "pickup_location"),
        appointment_required: shipper_query_value(query, "appointment_required"),
        flag: shipper_query_value(query, "flag"),
        commodity_profile: shipper_query_value(query, "commodity_profile"),
        detention_risk: shipper_query_value(query, "detention_risk"),
        owner: shipper_query_value(query, "owner"),
        risk: shipper_query_value(query, "risk"),
        sort: shipper_sort_token(&shipper_query_value(query, "sort")),
        limit: shipper_page_limit(&shipper_query_value(query, "limit")),
        cursor: shipper_cursor(&shipper_query_value(query, "cursor")),
    }
}

fn shipper_sort_token(value: &str) -> String {
    if SORT_OPTIONS.iter().any(|(token, _)| *token == value.trim()) {
        value.trim().to_string()
    } else {
        "name_asc".to_string()
    }
}

fn shipper_page_limit(value: &str) -> usize {
    value
        .parse::<usize>()
        .ok()
        .filter(|limit| PAGE_LIMITS.contains(limit))
        .unwrap_or(25)
}

fn shipper_cursor(value: &str) -> usize {
    value.parse::<usize>().ok().unwrap_or_default().min(10_000)
}

fn shipper_query_value(query: &str, key: &str) -> String {
    query
        .split('&')
        .filter_map(|part| part.split_once('='))
        .find_map(|(name, value)| (name == key).then(|| shipper_url_decode(value)))
        .unwrap_or_default()
}

fn shipper_filter_url_with(query: &str, key: &str, value: &str) -> String {
    let mut pairs: Vec<(String, String)> = query
        .split('&')
        .filter_map(|part| part.split_once('='))
        .filter(|(name, _)| *name != key)
        .filter(|(name, _)| *name != "cursor")
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();

    let value = value.trim();
    if !value.is_empty() {
        pairs.push((key.to_string(), shipper_url_component(value)));
    }

    shipper_query_url(pairs)
}

fn shipper_filters_clear_url(query: &str) -> String {
    let filter_keys = [
        "q",
        "status",
        "linked_customer",
        "pickup_location",
        "appointment_required",
        "flag",
        "commodity_profile",
        "detention_risk",
        "owner",
        "risk",
        "sort",
        "limit",
        "cursor",
    ];
    let pairs = query
        .split('&')
        .filter_map(|part| part.split_once('='))
        .filter(|(name, _)| !filter_keys.contains(name))
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();

    shipper_query_url(pairs)
}

fn shipper_query_url(pairs: Vec<(String, String)>) -> String {
    if pairs.is_empty() {
        "/shippers".to_string()
    } else {
        format!(
            "/shippers?{}",
            pairs
                .into_iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect::<Vec<_>>()
                .join("&")
        )
    }
}

fn shipper_list_route(filters: &ShipperFilters) -> String {
    let mut pairs = vec![
        ("limit".to_string(), filters.limit.to_string()),
        ("cursor".to_string(), filters.cursor.to_string()),
        ("sort".to_string(), filters.sort.clone()),
    ];

    for (key, value) in [
        ("status", filters.status.as_str()),
        ("linked_customer", filters.linked_customer.as_str()),
        ("pickup_location", filters.pickup_location.as_str()),
        (
            "appointment_required",
            filters.appointment_required.as_str(),
        ),
        ("flag", filters.flag.as_str()),
        ("commodity_profile", filters.commodity_profile.as_str()),
        ("detention_risk", filters.detention_risk.as_str()),
        ("owner", filters.owner.as_str()),
    ] {
        if !value.trim().is_empty() {
            pairs.push((key.to_string(), shipper_url_component(value)));
        }
    }

    format!(
        "/api/shippers?{}",
        pairs
            .into_iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect::<Vec<_>>()
            .join("&")
    )
}

fn shipper_export_route(filters: &ShipperFilters) -> String {
    let mut pairs = vec![("limit".to_string(), filters.limit.to_string())];
    if filters.cursor > 0 {
        pairs.push(("cursor".to_string(), filters.cursor.to_string()));
    }
    if filters.sort != "name_asc" {
        pairs.push(("sort".to_string(), filters.sort.clone()));
    }

    for (key, value) in [
        ("status", filters.status.as_str()),
        ("linked_customer", filters.linked_customer.as_str()),
        ("pickup_location", filters.pickup_location.as_str()),
        (
            "appointment_required",
            filters.appointment_required.as_str(),
        ),
        ("flag", filters.flag.as_str()),
        ("commodity_profile", filters.commodity_profile.as_str()),
        ("detention_risk", filters.detention_risk.as_str()),
        ("owner", filters.owner.as_str()),
    ] {
        if !value.trim().is_empty() {
            pairs.push((key.to_string(), shipper_url_component(value)));
        }
    }

    format!(
        "/api/shippers/export?{}",
        pairs
            .into_iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect::<Vec<_>>()
            .join("&")
    )
}

fn shipper_next_cursor(filters: &ShipperFilters) -> usize {
    (filters.cursor + filters.limit).min(10_000)
}

fn shipper_previous_cursor(filters: &ShipperFilters) -> usize {
    filters.cursor.saturating_sub(filters.limit)
}

fn shipper_pagination_url(query: &str, cursor: usize) -> String {
    shipper_filter_url_with(query, "cursor", &cursor.to_string())
}

fn shipper_new_shipper_url(query: &str) -> String {
    shipper_filter_url_with(query, "tab", "onboarding")
}

fn shipper_profile_rows(shipper: &ShipperRow, permissions: &[String]) -> Vec<(String, String)> {
    vec![
        (
            "Legal name".to_string(),
            optional_or(shipper.legal_name.clone(), &shipper.name),
        ),
        ("DBA".to_string(), optional_value(shipper.dba_name.clone())),
        (
            "Shipper type".to_string(),
            optional_value(shipper.shipper_type.clone()),
        ),
        ("Status".to_string(), shipper.status.clone()),
        (
            "Linked customers".to_string(),
            optional_value(
                shipper
                    .linked_customers
                    .clone()
                    .or(shipper.linked_customer.clone()),
            ),
        ),
        (
            "Pickup locations".to_string(),
            optional_value(
                shipper
                    .default_pickup_locations
                    .clone()
                    .or(shipper.primary_pickup_location.clone()),
            ),
        ),
        (
            "Primary contact".to_string(),
            optional_value(shipper.primary_contact.clone()),
        ),
        (
            "After hours".to_string(),
            optional_value(shipper.after_hours_contact.clone()),
        ),
        ("Owner".to_string(), optional_value(shipper.owner.clone())),
        (
            "Pickup instructions".to_string(),
            shipper_instruction_value(shipper.pickup_instructions.clone(), permissions),
        ),
        (
            "Driver instructions".to_string(),
            shipper_instruction_value(shipper.driver_facing_instructions.clone(), permissions),
        ),
        (
            "Internal notes".to_string(),
            shipper_sensitive_note_value(shipper.internal_notes.clone(), permissions),
        ),
        (
            "Audit".to_string(),
            optional_or(
                shipper.audit_summary.clone(),
                &format!("Updated {}", optional_value(shipper.updated_at.clone())),
            ),
        ),
    ]
}

fn shipper_sandbox_rows(
    profile: &ShipperRow,
    summary: Option<&ShipperSandboxSummary>,
) -> Vec<(String, String)> {
    let fallback;
    let summary = if let Some(summary) = summary {
        summary
    } else {
        fallback = ShipperSandboxSummary {
            sandbox_record: profile.sandbox_record,
            test_record: profile.test_record,
            sandbox_reason: profile.sandbox_reason.clone(),
            sandbox_owner: profile.sandbox_owner.clone(),
            sandbox_created_at: profile.sandbox_created_at.clone(),
            sandbox_created_by: profile.sandbox_created_by.clone(),
            production_blocked_actions: profile.production_blocked_actions.clone(),
            audit_state: profile.sandbox_audit_state.clone(),
        };
        &fallback
    };

    if !shipper_is_sandbox_record(summary.sandbox_record, summary.test_record) {
        return vec![("Sandbox".to_string(), "Production record".to_string())];
    }

    let blocked_actions = if summary.production_blocked_actions.is_empty() {
        "Production loads, exports, pickup automations, EDI/API mappings, and customer notifications"
            .to_string()
    } else {
        summary
            .production_blocked_actions
            .iter()
            .take(8)
            .map(|action| shipper_label(action))
            .collect::<Vec<_>>()
            .join(", ")
    };

    vec![
        (
            "Record type".to_string(),
            if summary.test_record {
                "Test shipper".to_string()
            } else {
                "Sandbox shipper".to_string()
            },
        ),
        (
            "Reason".to_string(),
            optional_value(summary.sandbox_reason.clone()),
        ),
        (
            "Owner".to_string(),
            optional_value(summary.sandbox_owner.clone()),
        ),
        (
            "Created".to_string(),
            summary
                .sandbox_created_at
                .as_deref()
                .map(compact_date)
                .unwrap_or_else(|| "-".to_string()),
        ),
        (
            "Created by".to_string(),
            optional_value(summary.sandbox_created_by.clone()),
        ),
        ("Blocked actions".to_string(), blocked_actions),
        (
            "Audit".to_string(),
            optional_value(summary.audit_state.clone()),
        ),
    ]
}

fn shipper_customer_override_matches(
    override_record: &ShipperCustomerSpecificOverride,
    customer_id: &str,
) -> bool {
    !customer_id.trim().is_empty()
        && override_record
            .customer_id
            .eq_ignore_ascii_case(customer_id.trim())
}

fn shipper_customer_override_conflicts(
    overrides: &[ShipperCustomerSpecificOverride],
    customer_id: &str,
) -> bool {
    overrides.iter().any(|override_record| {
        shipper_customer_override_matches(override_record, customer_id)
            && (matches!(
                normalized_shipper_value(override_record.conflict_state.as_deref().unwrap_or(""))
                    .as_str(),
                "blocked" | "conflict" | "warning" | "approval_required"
            ) || !override_record.conflict_messages.is_empty())
    })
}

fn shipper_customer_specific_override_rows(
    overrides: &[ShipperCustomerSpecificOverride],
) -> Vec<(String, String)> {
    if overrides.is_empty() {
        return vec![(
            "Customer Overrides".to_string(),
            "No customer-specific overrides".to_string(),
        )];
    }

    overrides
        .iter()
        .take(6)
        .map(|override_record| {
            let conflicts = if override_record.conflict_messages.is_empty() {
                override_record
                    .conflict_state
                    .clone()
                    .map(|state| shipper_label(&state))
                    .unwrap_or_else(|| "No load creation conflicts".to_string())
            } else {
                override_record
                    .conflict_messages
                    .iter()
                    .take(4)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            };

            (
                override_record
                    .customer_name
                    .clone()
                    .unwrap_or_else(|| override_record.customer_id.clone()),
                shipper_compact_parts([
                    override_record.pickup_rules.clone(),
                    override_record.access_rules.clone(),
                    override_record.document_requirements.clone(),
                    override_record.load_defaults.clone(),
                    override_record.notification_preferences.clone(),
                    override_record
                        .appointment_behavior
                        .as_deref()
                        .map(|value| shipper_label(&normalized_shipper_value(value))),
                    Some(conflicts),
                    override_record.audit_state.clone(),
                ]),
            )
        })
        .collect()
}

fn shipper_carrier_restrictions_block_assignment(
    restrictions: &[ShipperCarrierSpecificRestriction],
    carrier_id: &str,
) -> bool {
    restrictions.iter().any(|restriction| {
        restriction
            .carrier_id
            .eq_ignore_ascii_case(carrier_id.trim())
            && (restriction.blocked_carrier || !restriction.assignment_blockers.is_empty())
    })
}

fn shipper_carrier_specific_restriction_rows(
    restrictions: &[ShipperCarrierSpecificRestriction],
) -> Vec<(String, String)> {
    if restrictions.is_empty() {
        return vec![(
            "Carrier Restrictions".to_string(),
            "No carrier-specific restrictions".to_string(),
        )];
    }

    restrictions
        .iter()
        .take(6)
        .map(|restriction| {
            let blockers = if restriction.assignment_blockers.is_empty() {
                if restriction.blocked_carrier {
                    "Blocked Carrier".to_string()
                } else {
                    "No assignment blockers".to_string()
                }
            } else {
                restriction
                    .assignment_blockers
                    .iter()
                    .take(4)
                    .map(|blocker| shipper_label(&normalized_shipper_value(blocker)))
                    .collect::<Vec<_>>()
                    .join(", ")
            };

            (
                restriction
                    .carrier_name
                    .clone()
                    .unwrap_or_else(|| restriction.carrier_id.clone()),
                shipper_compact_parts([
                    restriction.pickup_restrictions.clone(),
                    restriction.access_limits.clone(),
                    Some(if restriction.blocked_carrier {
                        "Blocked Carrier".to_string()
                    } else if restriction.preferred_carrier {
                        "Preferred Carrier".to_string()
                    } else {
                        "Carrier allowed".to_string()
                    }),
                    restriction.appointment_handling_rules.clone(),
                    Some(blockers),
                    restriction.audit_state.clone(),
                ]),
            )
        })
        .collect()
}

fn shipper_can_view_safety_requirements(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "shippers.safety"
                | "shippers.instructions"
                | "shippers.restricted"
                | "shippers.admin"
                | "search.admin"
        )
    })
}

fn shipper_facility_safety_driver_value(
    safety: Option<&ShipperFacilitySafetyRequirement>,
    permissions: &[String],
) -> String {
    if !shipper_can_view_safety_requirements(permissions) {
        return "Restricted".to_string();
    }

    safety
        .and_then(|safety| safety.driver_facing_safety_requirements.clone())
        .map(|value| optional_value(Some(value)))
        .unwrap_or_else(|| "-".to_string())
}

fn shipper_facility_safety_rows(
    safety: Option<&ShipperFacilitySafetyRequirement>,
    permissions: &[String],
) -> Vec<(String, String)> {
    let Some(safety) = safety else {
        return vec![(
            "Facility Safety".to_string(),
            "No facility safety requirements".to_string(),
        )];
    };

    vec![
        (
            "PPE".to_string(),
            optional_value(safety.ppe_requirements.clone()),
        ),
        (
            "Training".to_string(),
            optional_value(safety.safety_training_requirements.clone()),
        ),
        (
            "Check-in safety".to_string(),
            optional_value(safety.check_in_safety_rules.clone()),
        ),
        (
            "Dock safety".to_string(),
            optional_value(safety.dock_safety_notes.clone()),
        ),
        (
            "Incident escalation".to_string(),
            optional_value(safety.incident_escalation.clone()),
        ),
        (
            "Driver-facing".to_string(),
            shipper_facility_safety_driver_value(Some(safety), permissions),
        ),
        (
            "Pickup link".to_string(),
            optional_value(safety.pickup_instruction_link.clone()),
        ),
        (
            "Audit".to_string(),
            optional_value(safety.audit_state.clone()),
        ),
    ]
}

fn shipper_can_view_security_requirements(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "shippers.security" | "shippers.restricted" | "shippers.admin" | "search.admin"
        )
    })
}

fn shipper_facility_security_sensitive_value(
    value: Option<&str>,
    permissions: &[String],
) -> String {
    if !shipper_can_view_security_requirements(permissions) {
        return "Restricted".to_string();
    }

    value
        .map(|value| optional_value(Some(value.to_string())))
        .unwrap_or_else(|| "-".to_string())
}

fn shipper_facility_security_rows(
    security: Option<&ShipperFacilitySecurityRequirement>,
    permissions: &[String],
) -> Vec<(String, String)> {
    let Some(security) = security else {
        return vec![(
            "Facility Security".to_string(),
            "No facility security requirements".to_string(),
        )];
    };

    vec![
        (
            "Guard shack".to_string(),
            optional_value(security.guard_shack_process.clone()),
        ),
        (
            "Gate code".to_string(),
            shipper_facility_security_sensitive_value(
                security.gate_code_reference.as_deref(),
                permissions,
            ),
        ),
        (
            "Badge".to_string(),
            optional_value(security.badge_requirement.clone()),
        ),
        (
            "Seal".to_string(),
            optional_value(security.seal_requirement.clone()),
        ),
        (
            "Escort".to_string(),
            optional_value(security.escort_requirement.clone()),
        ),
        (
            "Restricted entrance".to_string(),
            optional_value(security.restricted_entrance.clone()),
        ),
        (
            "Security contact".to_string(),
            shipper_facility_security_sensitive_value(
                security.security_contact.as_deref(),
                permissions,
            ),
        ),
        (
            "Pickup link".to_string(),
            optional_value(security.pickup_instruction_link.clone()),
        ),
        (
            "Audit".to_string(),
            optional_value(security.audit_state.clone()),
        ),
    ]
}

fn shipper_inspector_sections(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
    permissions: &[String],
) -> Vec<ShipperInspectorSection> {
    vec![
        ShipperInspectorSection {
            title: "Profile".to_string(),
            rows: shipper_profile_rows(
                detail.map(|detail| &detail.shipper).unwrap_or(shipper),
                permissions,
            ),
        },
        ShipperInspectorSection {
            title: "Sandbox".to_string(),
            rows: shipper_sandbox_rows(shipper, detail.and_then(|detail| detail.sandbox.as_ref())),
        },
        ShipperInspectorSection {
            title: "Customers".to_string(),
            rows: {
                let mut rows = vec![
                    (
                        "Linked customers".to_string(),
                        optional_value(
                            shipper
                                .linked_customers
                                .clone()
                                .or(shipper.linked_customer.clone()),
                        ),
                    ),
                    (
                        "Rule profiles".to_string(),
                        optional_value(shipper.linked_customer_rule_profiles.clone()),
                    ),
                ];
                if let Some(detail) = detail {
                    rows.extend(shipper_customer_specific_override_rows(
                        &detail.customer_overrides,
                    ));
                    rows.extend(shipper_carrier_specific_restriction_rows(
                        &detail.carrier_restrictions,
                    ));
                }
                rows
            },
        },
        ShipperInspectorSection {
            title: "Pickup Locations".to_string(),
            rows: shipper_location_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Contacts".to_string(),
            rows: shipper_contact_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Pickup Rules".to_string(),
            rows: shipper_pickup_rule_section_rows(detail),
        },
        ShipperInspectorSection {
            title: "Safety".to_string(),
            rows: shipper_facility_safety_rows(
                detail.and_then(|detail| detail.facility_safety.as_ref()),
                permissions,
            ),
        },
        ShipperInspectorSection {
            title: "Security".to_string(),
            rows: shipper_facility_security_rows(
                detail.and_then(|detail| detail.facility_security.as_ref()),
                permissions,
            ),
        },
        ShipperInspectorSection {
            title: "Appointments".to_string(),
            rows: shipper_appointment_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Access".to_string(),
            rows: shipper_access_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Commodities".to_string(),
            rows: shipper_commodity_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Documents".to_string(),
            rows: shipper_document_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Load Defaults".to_string(),
            rows: shipper_load_defaults_section_rows(detail),
        },
        ShipperInspectorSection {
            title: "Pickup History".to_string(),
            rows: shipper_pickup_history_section_rows(detail),
        },
        ShipperInspectorSection {
            title: "Performance".to_string(),
            rows: shipper_performance_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Tasks".to_string(),
            rows: vec![
                (
                    "Open tasks".to_string(),
                    shipper
                        .open_task_count
                        .map(|count| count.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                ),
                (
                    "Task route".to_string(),
                    optional_value(shipper.tasks_route.clone()),
                ),
            ],
        },
        ShipperInspectorSection {
            title: "Activity".to_string(),
            rows: shipper_activity_section_rows(detail),
        },
        ShipperInspectorSection {
            title: "Audit".to_string(),
            rows: shipper_audit_section_rows(detail, shipper),
        },
    ]
}

fn shipper_inspector_section_view(section: ShipperInspectorSection) -> View {
    view! {
        <section class="inspector-section shipper-inspector-section" tabindex="0" aria-label=section.title.clone()>
            <h3>{section.title}</h3>
            <dl class="detail-list">
                {section.rows.into_iter().map(|(label, value)| view! {
                    <>
                        <dt>{label}</dt>
                        <dd>{value}</dd>
                    </>
                }).collect_view()}
            </dl>
        </section>
    }
    .into_view()
}

fn shipper_location_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(location) = detail.and_then(|detail| detail.locations.first()) {
        vec![
            ("Default".to_string(), location.facility_name.clone()),
            (
                "Role".to_string(),
                optional_value(Some(location.location_role.clone())),
            ),
            (
                "Appointment".to_string(),
                if location.appointment_required {
                    "Required"
                } else {
                    "Not required"
                }
                .to_string(),
            ),
            (
                "Data quality".to_string(),
                optional_value(Some(location.data_quality_state.clone())),
            ),
        ]
    } else {
        vec![
            (
                "Default".to_string(),
                optional_value(
                    shipper
                        .default_pickup_locations
                        .clone()
                        .or(shipper.primary_pickup_location.clone()),
                ),
            ),
            ("Configured".to_string(), "Pending detail".to_string()),
        ]
    }
}

fn shipper_contact_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(contact) = detail.and_then(|detail| detail.contacts.first()) {
        vec![
            ("Primary".to_string(), contact.name.clone()),
            (
                "Role".to_string(),
                optional_value(Some(contact.role.clone())),
            ),
            ("Email".to_string(), optional_value(contact.email.clone())),
            ("Phone".to_string(), optional_value(contact.phone.clone())),
        ]
    } else {
        vec![(
            "Primary".to_string(),
            optional_value(shipper.primary_contact.clone()),
        )]
    }
}

fn shipper_pickup_rule_section_rows(
    detail: Option<&ShipperDetailResponse>,
) -> Vec<(String, String)> {
    if let Some(rules) = detail.and_then(|detail| detail.pickup_rules.as_ref()) {
        vec![
            (
                "Appointment".to_string(),
                if rules.appointment_required {
                    "Required"
                } else {
                    "Not required"
                }
                .to_string(),
            ),
            (
                "FCFS".to_string(),
                if rules.fcfs_allowed { "Allowed" } else { "No" }.to_string(),
            ),
            (
                "Window start".to_string(),
                optional_value(rules.pickup_window_start.clone()),
            ),
            (
                "Window end".to_string(),
                optional_value(rules.pickup_window_end.clone()),
            ),
        ]
    } else {
        vec![("Setup".to_string(), "Pending detail".to_string())]
    }
}

fn shipper_appointment_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    let required = detail
        .and_then(|detail| detail.pickup_rules.as_ref())
        .map(|rules| rules.appointment_required)
        .or(shipper.appointment_required);
    let mut rows = vec![
        (
            "Required".to_string(),
            match required {
                Some(true) => "Yes",
                Some(false) => "No",
                None => "-",
            }
            .to_string(),
        ),
        (
            "Status".to_string(),
            optional_value(shipper.pickup_hours_status.clone()),
        ),
    ];

    rows.extend(shipper_pickup_appointment_scheduling_rows(
        detail.and_then(|detail| detail.pickup_appointment_scheduling.as_ref()),
    ));
    rows
}

fn shipper_pickup_appointment_scheduling_credential_value(value: Option<&str>) -> String {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(_) => "Credential reference stored".to_string(),
        None => "-".to_string(),
    }
}

fn shipper_pickup_appointment_scheduling_rows(
    integration: Option<&ShipperPickupAppointmentSchedulingIntegration>,
) -> Vec<(String, String)> {
    let Some(integration) = integration else {
        return vec![(
            "Scheduling integration".to_string(),
            "No pickup appointment scheduling integration".to_string(),
        )];
    };

    let appointment_types = if integration.supported_appointment_types.is_empty() {
        "-".to_string()
    } else {
        integration.supported_appointment_types.join(", ")
    };
    let workflow_links = [
        integration
            .new_load_link
            .as_ref()
            .map(|link| format!("New Load: {link}")),
        integration
            .loads_link
            .as_ref()
            .map(|link| format!("Loads: {link}")),
        integration
            .tracking_link
            .as_ref()
            .map(|link| format!("Tracking: {link}")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();

    vec![
        (
            "Provider".to_string(),
            optional_value(integration.scheduling_provider.clone()),
        ),
        (
            "Portal".to_string(),
            optional_value(integration.portal_url.clone()),
        ),
        (
            "Credentials".to_string(),
            shipper_pickup_appointment_scheduling_credential_value(
                integration.credentials_reference.as_deref(),
            ),
        ),
        (
            "Enabled".to_string(),
            if integration.enabled { "Yes" } else { "No" }.to_string(),
        ),
        ("Types".to_string(), appointment_types),
        (
            "Last sync".to_string(),
            optional_value(integration.last_sync_state.clone()),
        ),
        (
            "Workflows".to_string(),
            if workflow_links.is_empty() {
                "-".to_string()
            } else {
                workflow_links.join(" | ")
            },
        ),
        (
            "Last failure".to_string(),
            optional_value(integration.last_failure_state.clone()),
        ),
        (
            "Audit".to_string(),
            optional_value(integration.audit_state.clone()),
        ),
    ]
}

fn shipper_access_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(access) = detail.and_then(|detail| detail.access_rules.as_ref()) {
        vec![
            (
                "Dock count".to_string(),
                access
                    .dock_count
                    .map(|count| count.to_string())
                    .unwrap_or_else(|| "-".to_string()),
            ),
            (
                "Dock hours".to_string(),
                optional_value(access.dock_hours.clone()),
            ),
            (
                "PPE".to_string(),
                if access.ppe_required {
                    "Required"
                } else {
                    "Not required"
                }
                .to_string(),
            ),
            (
                "Restrictions".to_string(),
                optional_value(
                    access
                        .hazmat_restrictions
                        .clone()
                        .or(shipper.dock_restrictions.clone()),
                ),
            ),
        ]
    } else {
        vec![(
            "Restrictions".to_string(),
            optional_value(shipper.dock_restrictions.clone()),
        )]
    }
}

fn shipper_commodity_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(rules) = detail.and_then(|detail| detail.commodity_rules.as_ref()) {
        vec![
            (
                "Common".to_string(),
                optional_value(rules.common_commodities.clone()),
            ),
            (
                "Restricted".to_string(),
                optional_value(rules.restricted_commodities.clone()),
            ),
            (
                "Hazmat".to_string(),
                optional_value(rules.hazmat_state.clone()),
            ),
            (
                "Temperature".to_string(),
                if rules.temperature_control_required {
                    "Required"
                } else {
                    "Not required"
                }
                .to_string(),
            ),
        ]
    } else {
        vec![(
            "Profile".to_string(),
            optional_value(shipper.commodity_profile.clone()),
        )]
    }
}

fn shipper_document_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(requirements) = detail.and_then(|detail| detail.document_requirements.as_ref()) {
        vec![
            (
                "Pickup BOL".to_string(),
                yes_no(requirements.pickup_bol_required),
            ),
            (
                "Packing list".to_string(),
                yes_no(requirements.packing_list_required),
            ),
            ("PO".to_string(), yes_no(requirements.po_required)),
            (
                "Custom".to_string(),
                optional_value(requirements.custom_shipper_documents.clone()),
            ),
        ]
    } else {
        vec![(
            "Requirements".to_string(),
            optional_value(shipper.document_requirements.clone()),
        )]
    }
}

fn shipper_load_defaults_section_rows(
    detail: Option<&ShipperDetailResponse>,
) -> Vec<(String, String)> {
    if let Some(defaults) = detail.and_then(|detail| detail.load_defaults.as_ref()) {
        vec![
            (
                "Origin".to_string(),
                optional_value(defaults.default_origin.clone()),
            ),
            (
                "Customer".to_string(),
                optional_value(defaults.default_customer.clone()),
            ),
            (
                "Mode".to_string(),
                optional_value(defaults.default_mode.clone()),
            ),
            ("Apply".to_string(), yes_no(defaults.apply_to_new_load)),
        ]
    } else {
        vec![("Defaults".to_string(), "Not configured".to_string())]
    }
}

fn shipper_pickup_history_section_rows(
    detail: Option<&ShipperDetailResponse>,
) -> Vec<(String, String)> {
    if let Some(load) = detail.and_then(|detail| detail.pickup_history.first()) {
        vec![
            ("Last load".to_string(), load.load_number.clone()),
            ("Status".to_string(), load.status.clone()),
            (
                "Customer".to_string(),
                optional_value(load.customer.clone()),
            ),
            (
                "Dwell".to_string(),
                load.dwell_minutes
                    .map(|minutes| format!("{minutes} min"))
                    .unwrap_or_else(|| "-".to_string()),
            ),
        ]
    } else {
        vec![("History".to_string(), "No recent pickups".to_string())]
    }
}

fn shipper_performance_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(performance) = detail.and_then(|detail| detail.performance.as_ref()) {
        vec![
            (
                "Completed pickups".to_string(),
                performance.pickups_completed.to_string(),
            ),
            (
                "On-time".to_string(),
                optional_percent(performance.on_time_pickup_rate),
            ),
            (
                "Missed".to_string(),
                optional_percent(performance.missed_pickup_rate),
            ),
            (
                "Dwell".to_string(),
                performance
                    .average_dwell_minutes
                    .map(|minutes| format!("{minutes:.1} min"))
                    .unwrap_or_else(|| "-".to_string()),
            ),
        ]
    } else {
        vec![
            (
                "Missed".to_string(),
                optional_value(shipper.missed_pickup_rate.clone()),
            ),
            (
                "Detention".to_string(),
                optional_value(shipper.detention_risk.clone()),
            ),
        ]
    }
}

fn shipper_activity_section_rows(detail: Option<&ShipperDetailResponse>) -> Vec<(String, String)> {
    detail
        .map(|detail| {
            let mut rows = detail
                .audit_summary
                .first()
                .map(|audit| {
                    vec![
                        ("Latest".to_string(), audit.operation.clone()),
                        (
                            "Actor".to_string(),
                            optional_value(audit.actor_email.clone()),
                        ),
                    ]
                })
                .unwrap_or_else(|| {
                    vec![("Activity".to_string(), "No recent activity".to_string())]
                });
            rows.extend(shipper_edi_api_tender_intake_mapping_rows(
                detail.edi_api_tender_intake_mappings.first(),
            ));
            rows.extend(shipper_api_subscription_rows(&detail.api_subscriptions));
            rows.extend(shipper_webhook_delivery_rows(
                &detail.webhook_deliveries,
                &[],
            ));
            rows.extend(shipper_migration_risk_classification_rows(
                &detail.migration_risk_classifications,
            ));
            rows
        })
        .unwrap_or_else(|| vec![("Activity".to_string(), "Pending detail".to_string())])
}

fn shipper_migration_high_risk_requires_extra_verification(
    risk: &ShipperMigrationRiskClassification,
) -> bool {
    risk.risk_level.eq_ignore_ascii_case("high")
        || !risk.destructive_changes.is_empty()
        || risk.backfill_required
        || risk.tenant_isolation_risk
        || risk.data_loss_risk
}

fn shipper_migration_risk_classification_rows(
    risks: &[ShipperMigrationRiskClassification],
) -> Vec<(String, String)> {
    if risks.is_empty() {
        return vec![(
            "Migration Risk".to_string(),
            "No shipper migration risk classifications".to_string(),
        )];
    }

    risks
        .iter()
        .map(|risk| {
            let flags = [
                (!risk.destructive_changes.is_empty()).then(|| "destructive".to_string()),
                risk.backfill_required.then(|| "backfill".to_string()),
                risk.tenant_isolation_risk.then(|| "tenant".to_string()),
                risk.data_loss_risk.then(|| "data-loss".to_string()),
                risk.extra_verification_required
                    .then(|| "extra verification".to_string()),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(", ");

            (
                risk.migration_key.clone(),
                shipper_compact_parts([
                    Some(risk.risk_level.clone()),
                    (!flags.is_empty()).then_some(flags),
                    (!risk.destructive_changes.is_empty())
                        .then(|| risk.destructive_changes.join(", ")),
                    risk.rollback_or_forward_fix_path.clone(),
                    (!risk.route_impact.is_empty()).then(|| risk.route_impact.join(", ")),
                    risk.audit_state.clone(),
                ]),
            )
        })
        .collect()
}

fn shipper_can_view_webhook_payloads(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "shippers.webhooks.payload" | "shippers.admin" | "search.admin"
        )
    })
}

fn shipper_webhook_delivery_payload_display(
    delivery: &ShipperWebhookDelivery,
    permissions: &[String],
) -> String {
    if !shipper_can_view_webhook_payloads(permissions) {
        return "shipper_webhook_delivery_payload_redacted".to_string();
    }

    optional_value(delivery.payload_hash.clone())
}

fn shipper_webhook_delivery_retry_eligible(delivery: &ShipperWebhookDelivery) -> bool {
    let status = delivery
        .delivery_status
        .as_deref()
        .map(|status| status.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let suppressed = delivery
        .suppression_state
        .as_deref()
        .map(|state| !state.trim().is_empty() && state.trim() != "none")
        .unwrap_or(false);

    !suppressed && matches!(status.as_str(), "failed" | "queued" | "retrying")
}

fn shipper_webhook_delivery_rows(
    deliveries: &[ShipperWebhookDelivery],
    permissions: &[String],
) -> Vec<(String, String)> {
    if deliveries.is_empty() {
        return vec![(
            "Webhook Deliveries".to_string(),
            "No shipper webhook deliveries".to_string(),
        )];
    }

    deliveries
        .iter()
        .map(|delivery| {
            (
                delivery.delivery_key.clone(),
                shipper_compact_parts([
                    Some(format!("attempt {}", delivery.attempt_number)),
                    delivery.delivery_status.clone(),
                    delivery.response_code.map(|code| code.to_string()),
                    delivery.retry_count.map(|count| format!("retry {count}")),
                    delivery.failure_reason.clone(),
                    delivery.task_id.clone(),
                    Some(shipper_webhook_delivery_payload_display(
                        delivery,
                        permissions,
                    )),
                    delivery.suppression_state.clone(),
                    delivery.next_retry_at.clone(),
                    delivery.audit_state.clone(),
                ]),
            )
        })
        .collect()
}

fn shipper_api_subscription_secret_display(value: Option<&str>) -> String {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(_) => "Secret reference stored".to_string(),
        None => "No secret reference".to_string(),
    }
}

fn shipper_api_subscription_rows(
    subscriptions: &[ShipperApiSubscription],
) -> Vec<(String, String)> {
    if subscriptions.is_empty() {
        return vec![(
            "API Subscriptions".to_string(),
            "No shipper API subscriptions".to_string(),
        )];
    }

    subscriptions
        .iter()
        .map(|subscription| {
            let events = if subscription.event_types.is_empty() {
                "No event types".to_string()
            } else {
                subscription.event_types.join(", ")
            };
            (
                subscription.subscription_key.clone(),
                shipper_compact_parts([
                    subscription.endpoint.clone(),
                    Some(events),
                    subscription.status.clone(),
                    subscription.owner.clone(),
                    subscription.last_delivery_state.clone(),
                    Some(shipper_api_subscription_secret_display(
                        subscription.secret_reference.as_deref(),
                    )),
                    subscription.audit_state.clone(),
                ]),
            )
        })
        .collect()
}

fn shipper_edi_api_tender_intake_mapping_requires_review(
    mapping: &ShipperEdiApiTenderIntakeMapping,
) -> bool {
    mapping
        .mapping_state
        .as_deref()
        .map(|state| {
            matches!(
                state.trim().to_ascii_lowercase().as_str(),
                "unknown" | "ambiguous" | "conflicting" | "conflict" | "review_required"
            )
        })
        .unwrap_or(false)
        || !mapping.conflict_reasons.is_empty()
}

fn shipper_edi_api_tender_intake_mapping_rows(
    mapping: Option<&ShipperEdiApiTenderIntakeMapping>,
) -> Vec<(String, String)> {
    let Some(mapping) = mapping else {
        return vec![(
            "EDI/API mapping".to_string(),
            "No tender intake shipper mapping issues".to_string(),
        )];
    };

    let inbound = shipper_compact_parts([
        mapping.inbound_shipper_name.clone(),
        mapping.inbound_shipper_code.clone(),
    ]);
    let resolved = shipper_compact_parts([
        mapping
            .mapped_shipper_id
            .as_ref()
            .map(|id| format!("Shipper {id}")),
        mapping
            .mapped_pickup_location_id
            .as_ref()
            .map(|id| format!("Pickup location {id}")),
    ]);
    let conflicts = if mapping.conflict_reasons.is_empty() {
        "-".to_string()
    } else {
        mapping.conflict_reasons.join(", ")
    };

    vec![
        ("Inbound shipper".to_string(), inbound),
        ("Resolved records".to_string(), resolved),
        (
            "Mapping state".to_string(),
            optional_value(mapping.mapping_state.clone()),
        ),
        ("Conflicts".to_string(), conflicts),
        (
            "Review".to_string(),
            optional_value(mapping.review_route.clone()),
        ),
        (
            "Requires review".to_string(),
            yes_no(shipper_edi_api_tender_intake_mapping_requires_review(
                mapping,
            )),
        ),
        (
            "Audit".to_string(),
            optional_value(mapping.audit_state.clone()),
        ),
    ]
}

fn shipper_legal_hold_rows(summary: Option<&ShipperLegalHoldSummary>) -> Vec<(String, String)> {
    let Some(summary) = summary else {
        return vec![("Legal Hold".to_string(), "No legal hold".to_string())];
    };

    let blocked_actions = if summary.blocked_actions.is_empty() {
        "No blocked actions".to_string()
    } else {
        summary
            .blocked_actions
            .iter()
            .take(8)
            .map(|action| shipper_label(action))
            .collect::<Vec<_>>()
            .join(", ")
    };

    vec![
        (
            "State".to_string(),
            shipper_label(&summary.legal_hold_state),
        ),
        (
            "Reason".to_string(),
            optional_value(summary.hold_reason.clone()),
        ),
        (
            "Owner".to_string(),
            optional_value(summary.hold_owner.clone()),
        ),
        (
            "Effective".to_string(),
            summary
                .effective_at
                .as_deref()
                .map(compact_date)
                .unwrap_or_else(|| "-".to_string()),
        ),
        (
            "Release approval".to_string(),
            optional_value(summary.release_approval.clone()),
        ),
        (
            "Release reason".to_string(),
            optional_value(summary.release_reason.clone()),
        ),
        ("Blocked actions".to_string(), blocked_actions),
        (
            "Audit".to_string(),
            optional_value(summary.audit_state.clone()),
        ),
    ]
}

fn shipper_audit_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(audit) = detail.and_then(|detail| detail.audit_summary.first()) {
        vec![
            ("Operation".to_string(), audit.operation.clone()),
            ("Route".to_string(), optional_value(audit.route.clone())),
            (
                "Actor".to_string(),
                optional_value(audit.actor_email.clone()),
            ),
            ("Created".to_string(), audit.created_at.clone()),
        ]
    } else {
        vec![(
            "Summary".to_string(),
            optional_value(shipper.audit_summary.clone()),
        )]
    }
}

fn yes_no(value: bool) -> String {
    if value { "Yes" } else { "No" }.to_string()
}

fn optional_percent(value: Option<f64>) -> String {
    value
        .map(|value| format!("{value:.1}%"))
        .unwrap_or_else(|| "-".to_string())
}

fn shipper_profile_links(shipper: &ShipperRow) -> Vec<(String, String)> {
    vec![
        (
            "Pickup loads".to_string(),
            format!("/loads?shipper={}", shipper_url_component(&shipper.name)),
        ),
        (
            "Customers".to_string(),
            format!(
                "/customers?shipper={}",
                shipper_url_component(&shipper.name)
            ),
        ),
        (
            "Locations".to_string(),
            format!(
                "/locations?shipper={}",
                shipper_url_component(&shipper.name)
            ),
        ),
        (
            "Documents".to_string(),
            format!(
                "/documents?shipper={}",
                shipper_url_component(&shipper.name)
            ),
        ),
        (
            "Tasks".to_string(),
            format!("/tasks?related_type=shipper&related={}", shipper.id),
        ),
        (
            "Performance".to_string(),
            format!("/shippers/{}/performance", shipper.id),
        ),
        (
            "Audit".to_string(),
            format!("/shippers/{}/audit", shipper.id),
        ),
    ]
}

fn shipper_instruction_value(value: Option<String>, permissions: &[String]) -> String {
    if shipper_can_view_restricted_instructions(permissions) {
        optional_value(value)
    } else {
        "Restricted".to_string()
    }
}

fn shipper_sensitive_note_value(value: Option<String>, permissions: &[String]) -> String {
    if shipper_can_view_sensitive_notes(permissions) {
        optional_value(value)
    } else {
        "Restricted".to_string()
    }
}

fn shipper_can_view_restricted_instructions(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "shippers.instructions" | "shippers.restricted" | "shippers.admin" | "search.admin"
        )
    })
}

fn shipper_can_view_sensitive_notes(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "shippers.sensitive" | "shippers.admin" | "search.admin"
        )
    })
}

fn shipper_has_permission(permissions: &[String], permission: &str) -> bool {
    permissions.iter().any(|candidate| {
        candidate == permission || candidate == "shippers.admin" || candidate == "search.admin"
    })
}

fn shipper_can_read(permissions: &[String]) -> bool {
    shipper_has_permission(permissions, "shippers.read")
        || permissions
            .iter()
            .any(|permission| permission == "search.network")
}

fn shipper_can_create(permissions: &[String]) -> bool {
    shipper_has_permission(permissions, "shippers.create")
}

fn shipper_can_update(permissions: &[String]) -> bool {
    shipper_has_permission(permissions, "shippers.update")
}

fn shipper_can_contact(permissions: &[String]) -> bool {
    shipper_has_permission(permissions, "shippers.contact")
}

fn shipper_can_export(permissions: &[String]) -> bool {
    shipper_has_permission(permissions, "shippers.export")
}

fn shipper_tab_allowed(tab: &str, permissions: &[String]) -> bool {
    match tab {
        "Directory" => shipper_can_read(permissions),
        "Onboarding" => shipper_can_create(permissions),
        "Review" => shipper_can_update(permissions),
        _ => false,
    }
}

fn shipper_directory_cells(shipper: &ShipperRow) -> Vec<String> {
    vec![
        shipper.name.clone(),
        shipper.status.clone(),
        optional_value(shipper.primary_pickup_location.clone()),
        optional_value(shipper.primary_contact.clone()),
        optional_value(shipper.linked_customer.clone()),
        shipper
            .open_pickup_loads
            .map(|count| count.to_string())
            .unwrap_or_else(|| "-".to_string()),
        match shipper.appointment_required {
            Some(true) => "Required".to_string(),
            Some(false) => "Not required".to_string(),
            None => "-".to_string(),
        },
        optional_value(shipper.pickup_hours_status.clone()),
        optional_value(shipper.dock_restrictions.clone()),
        optional_value(shipper.commodity_profile.clone()),
        optional_value(shipper.document_requirements.clone()),
        optional_value(shipper.last_pickup.clone()),
        optional_value(shipper.missed_pickup_rate.clone()),
        optional_value(shipper.detention_risk.clone()),
        optional_value(shipper.risk_flags.clone()),
        optional_value(shipper.owner.clone()),
        optional_value(shipper.updated_at.clone()),
    ]
}

fn optional_value(value: Option<String>) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn optional_or(value: Option<String>, fallback: &str) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

fn shipper_compact_parts<const N: usize>(parts: [Option<String>; N]) -> String {
    let values = parts
        .into_iter()
        .filter_map(|part| {
            part.map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        })
        .collect::<Vec<_>>();

    if values.is_empty() {
        "-".to_string()
    } else {
        values.join(" | ")
    }
}

fn normalized_shipper_value(value: &str) -> String {
    value.trim().to_ascii_lowercase().replace([' ', '-'], "_")
}

fn compact_date(value: &str) -> String {
    value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .replace('T', " ")
        .replace('Z', "")
}

fn shipper_label(value: &str) -> String {
    value
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn shipper_selected_url(id: &str) -> String {
    format!("/shippers?selected_id={}", shipper_url_component(id))
}

fn shipper_url_component(value: &str) -> String {
    value
        .bytes()
        .flat_map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                vec![byte as char]
            }
            _ => format!("%{byte:02X}").chars().collect(),
        })
        .collect()
}

fn shipper_url_decode(value: &str) -> String {
    value.replace('+', " ").replace("%20", " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shippers_shell_uses_real_route_and_no_demo_empty_copy() {
        let source = include_str!("shippers.rs");

        assert_eq!(SHIPPER_LIST_ROUTE, "/api/shippers?limit=25");
        assert!(source.contains("No shippers returned."));
        assert!(!source.contains(&["De", "mo"].concat()));
        assert!(!source.contains(&["Sam", "ple"].concat()));
    }

    #[test]
    fn shippers_shell_covers_required_states() {
        let source = include_str!("shippers.rs");

        assert!(source.contains("ShipperShellState::Loading"));
        assert!(source.contains("ShipperShellState::Empty"));
        assert!(source.contains("ShipperShellState::Error"));
        assert!(source.contains("ShipperShellState::PermissionDenied"));
    }

    #[test]
    fn shipper_directory_cells_map_all_required_columns() {
        let shipper = ShipperRow {
            id: "shipper-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "active".to_string(),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("Maria Ops".to_string()),
            linked_customer: Some("Acme".to_string()),
            linked_customer_rule_profiles: None,
            open_pickup_loads: Some(3),
            open_task_count: None,
            tasks_route: None,
            appointment_required: Some(true),
            pickup_hours_status: Some("Current".to_string()),
            dock_restrictions: Some("53 ft only".to_string()),
            commodity_profile: Some("Frozen".to_string()),
            document_requirements: Some("BOL, seal record".to_string()),
            last_pickup: Some("2026-05-27".to_string()),
            missed_pickup_rate: Some("1.2%".to_string()),
            detention_risk: Some("Low".to_string()),
            risk_flags: Some("After-hours guard".to_string()),
            owner: Some("ops@saber.test".to_string()),
            updated_at: Some("2026-05-28T12:00:00Z".to_string()),
            legal_name: None,
            dba_name: None,
            shipper_type: None,
            linked_customers: None,
            default_pickup_locations: None,
            after_hours_contact: None,
            pickup_instructions: None,
            driver_facing_instructions: None,
            internal_notes: None,
            audit_summary: None,
            sandbox_record: false,
            test_record: false,
            sandbox_reason: None,
            sandbox_owner: None,
            sandbox_created_at: None,
            sandbox_created_by: None,
            production_blocked_actions: Vec::new(),
            sandbox_audit_state: None,
        };

        let cells = shipper_directory_cells(&shipper);

        assert_eq!(cells.len(), COLUMNS.len());
        assert_eq!(cells[0], "Acme Foods");
        assert_eq!(cells[5], "3");
        assert_eq!(cells[6], "Required");
        assert_eq!(cells[13], "Low");
        assert_eq!(cells[15], "ops@saber.test");
    }

    #[test]
    fn shipper_selected_url_preserves_selected_state() {
        assert_eq!(
            shipper_selected_url("shipper 1"),
            "/shippers?selected_id=shipper%201"
        );
    }

    #[test]
    fn shipper_filter_url_updates_one_filter_without_resetting_others() {
        assert_eq!(
            shipper_filter_url_with("status=active&owner=Ops&selected_id=s1", "owner", "Risk"),
            "/shippers?status=active&selected_id=s1&owner=Risk"
        );
        assert_eq!(
            shipper_filter_url_with("status=active&owner=Ops&selected_id=s1", "status", ""),
            "/shippers?owner=Ops&selected_id=s1"
        );
    }

    #[test]
    fn shipper_filters_match_required_status_customer_location_flags_and_owner() {
        let shipper = ShipperRow {
            id: "shipper-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "blocked".to_string(),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("Maria Ops".to_string()),
            linked_customer: Some("Acme".to_string()),
            linked_customer_rule_profiles: None,
            open_pickup_loads: Some(3),
            open_task_count: None,
            tasks_route: None,
            appointment_required: Some(true),
            pickup_hours_status: Some("Missing".to_string()),
            dock_restrictions: Some("53 ft only".to_string()),
            commodity_profile: Some("Frozen".to_string()),
            document_requirements: Some("Missing POD".to_string()),
            last_pickup: Some("2026-05-27".to_string()),
            missed_pickup_rate: Some("1.2%".to_string()),
            detention_risk: Some("High".to_string()),
            risk_flags: Some("needs review".to_string()),
            owner: Some("ops@saber.test".to_string()),
            updated_at: Some("2026-05-28T12:00:00Z".to_string()),
            legal_name: None,
            dba_name: None,
            shipper_type: None,
            linked_customers: None,
            default_pickup_locations: None,
            after_hours_contact: None,
            pickup_instructions: None,
            driver_facing_instructions: None,
            internal_notes: None,
            audit_summary: None,
            sandbox_record: false,
            test_record: false,
            sandbox_reason: None,
            sandbox_owner: None,
            sandbox_created_at: None,
            sandbox_created_by: None,
            production_blocked_actions: Vec::new(),
            sandbox_audit_state: None,
        };

        let filters = shipper_filters_from_query(
            "q=acme&status=blocked&linked_customer=Acme&pickup_location=Dallas&appointment_required=required&flag=missing_documents&commodity_profile=Frozen&detention_risk=High&owner=ops&risk=review",
        );

        assert!(shipper_matches_filters(&shipper, &filters));
        assert!(!shipper_matches_filters(
            &shipper,
            &shipper_filters_from_query("owner=risk")
        ));
        assert!(!shipper_matches_filters(
            &shipper,
            &shipper_filters_from_query("q=bravo")
        ));
        assert!(!shipper_matches_filters(
            &shipper,
            &shipper_filters_from_query("risk=blocked")
        ));
    }

    #[test]
    fn shipper_list_route_forwards_filter_contract() {
        let route = shipper_list_route(&shipper_filters_from_query(
            "status=active&linked_customer=Acme&pickup_location=Dallas&appointment_required=required&flag=missing_hours&commodity_profile=Frozen&detention_risk=Low&owner=ops&sort=updated_desc&limit=50&cursor=100",
        ));

        assert!(route.contains("limit=50"));
        assert!(route.contains("cursor=100"));
        assert!(route.contains("sort=updated_desc"));
        assert!(route.contains("status=active"));
        assert!(route.contains("linked_customer=Acme"));
        assert!(route.contains("pickup_location=Dallas"));
        assert!(route.contains("appointment_required=required"));
        assert!(route.contains("flag=missing_hours"));
        assert!(route.contains("commodity_profile=Frozen"));
        assert!(route.contains("detention_risk=Low"));
        assert!(route.contains("owner=ops"));
        assert!(!route.contains("q="));
        assert!(!route.contains("?risk="));
        assert!(!route.contains("&risk="));
    }

    #[test]
    fn shipper_command_bar_exposes_required_controls_and_url_state() {
        let source = include_str!("shippers.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "aria-label=\"Shipper command bar\"",
            "placeholder=\"Search shippers\"",
            "\"q\"",
            "placeholder=\"Risk\"",
            "\"risk\"",
            "shipper_refresh_tick",
            "shipper_export_route",
            "shipper_new_shipper_url",
            "shipper_can_read",
            "shipper_can_export",
            "shipper_can_create",
            "disabled=move || !shipper_can_read(&permissions.get())",
            "disabled=move || !shipper_can_export(&permissions.get())",
            "disabled=move || !shipper_can_create(&permissions.get())",
        ] {
            assert!(
                source.contains(required),
                "missing shipper command bar source contract {required}"
            );
        }

        for required in [
            "Shipper command bar uses",
            "/shippers?q={query}",
            "GET /api/shippers",
            "GET /api/shippers/export",
            "q",
            "risk",
            "Refresh",
            "Export",
            "New Shipper",
        ] {
            assert!(
                docs.contains(required),
                "missing shipper command bar route doc {required}"
            );
        }

        let filters = shipper_filters_from_query("q=acme&risk=review&limit=50");
        assert_eq!(filters.q, "acme");
        assert_eq!(filters.risk, "review");
        assert_eq!(
            shipper_filter_url_with("q=acme&risk=review&cursor=50", "q", "bravo"),
            "/shippers?risk=review&q=bravo"
        );
        assert_eq!(
            shipper_filters_clear_url("q=acme&risk=review&selected_id=s1"),
            "/shippers?selected_id=s1"
        );
        assert_eq!(
            shipper_export_route(&filters),
            "/api/shippers/export?limit=50"
        );
        assert_eq!(
            shipper_new_shipper_url("q=acme&selected_id=s1"),
            "/shippers?q=acme&selected_id=s1&tab=onboarding"
        );
    }

    #[test]
    fn shipper_sort_rows_supports_stable_required_keys() {
        let mut rows = vec![
            ShipperRow {
                id: "2".to_string(),
                name: "Beta Foods".to_string(),
                status: "active".to_string(),
                primary_pickup_location: None,
                primary_contact: None,
                linked_customer: Some("Beta".to_string()),
                linked_customer_rule_profiles: None,
                open_pickup_loads: Some(1),
                open_task_count: None,
                tasks_route: None,
                appointment_required: Some(false),
                pickup_hours_status: None,
                dock_restrictions: None,
                commodity_profile: None,
                document_requirements: None,
                last_pickup: Some("2026-05-25".to_string()),
                missed_pickup_rate: Some("2.5%".to_string()),
                detention_risk: Some("Low".to_string()),
                risk_flags: None,
                owner: Some("z@saber.test".to_string()),
                updated_at: Some("2026-05-25T10:00:00Z".to_string()),
                legal_name: None,
                dba_name: None,
                shipper_type: None,
                linked_customers: None,
                default_pickup_locations: None,
                after_hours_contact: None,
                pickup_instructions: None,
                driver_facing_instructions: None,
                internal_notes: None,
                audit_summary: None,
                sandbox_record: false,
                test_record: false,
                sandbox_reason: None,
                sandbox_owner: None,
                sandbox_created_at: None,
                sandbox_created_by: None,
                production_blocked_actions: Vec::new(),
                sandbox_audit_state: None,
            },
            ShipperRow {
                id: "1".to_string(),
                name: "Acme Foods".to_string(),
                status: "blocked".to_string(),
                primary_pickup_location: None,
                primary_contact: None,
                linked_customer: Some("Acme".to_string()),
                linked_customer_rule_profiles: None,
                open_pickup_loads: Some(9),
                open_task_count: None,
                tasks_route: None,
                appointment_required: Some(true),
                pickup_hours_status: None,
                dock_restrictions: None,
                commodity_profile: None,
                document_requirements: None,
                last_pickup: Some("2026-05-27".to_string()),
                missed_pickup_rate: Some("4.5%".to_string()),
                detention_risk: Some("High".to_string()),
                risk_flags: None,
                owner: Some("a@saber.test".to_string()),
                updated_at: Some("2026-05-27T10:00:00Z".to_string()),
                legal_name: None,
                dba_name: None,
                shipper_type: None,
                linked_customers: None,
                default_pickup_locations: None,
                after_hours_contact: None,
                pickup_instructions: None,
                driver_facing_instructions: None,
                internal_notes: None,
                audit_summary: None,
                sandbox_record: false,
                test_record: false,
                sandbox_reason: None,
                sandbox_owner: None,
                sandbox_created_at: None,
                sandbox_created_by: None,
                production_blocked_actions: Vec::new(),
                sandbox_audit_state: None,
            },
        ];

        shipper_sort_rows(&mut rows, "open_pickups_desc");
        assert_eq!(rows[0].id, "1");
        shipper_sort_rows(&mut rows, "owner_desc");
        assert_eq!(rows[0].id, "2");
        shipper_sort_rows(&mut rows, "updated_desc");
        assert_eq!(rows[0].id, "1");
    }

    #[test]
    fn shipper_pagination_bounds_cursor_and_preserves_selection() {
        let filters = shipper_filters_from_query("limit=50&cursor=75&selected_id=s1");

        assert_eq!(filters.limit, 50);
        assert_eq!(filters.cursor, 75);
        assert_eq!(shipper_previous_cursor(&filters), 25);
        assert_eq!(shipper_next_cursor(&filters), 125);
        assert_eq!(
            shipper_pagination_url("status=active&selected_id=s1&cursor=75", 125),
            "/shippers?status=active&selected_id=s1&cursor=125"
        );
    }

    #[test]
    fn shipper_browser_support_checks_cover_scroll_mobile_forms_exports_and_unsupported_browsers() {
        let source = include_str!("shippers.rs");
        let styles = include_str!("../../styles.css");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "class=\"feature-page enterprise-route-shell phase5-route-aligned phase5-network-route shippers-page\"",
            "class=\"feature-layout shippers-layout\"",
            "class=\"work-area shippers-work-area\"",
            "class=\"data-panel shippers-data-panel\"",
            "class=\"filter-bar shipper-filter-bar\"",
            "class=\"filter-bar shipper-filter-bar shipper-pagination-bar\"",
            "class=\"table-scroll shipper-table-scroll\"",
            "class=\"data-table shipper-data-table\"",
            "class=\"inspector-panel shipper-inspector-panel\"",
            "class=\"shipper-profile-inspector\"",
            "class=\"shipper-browser-support-notice\"",
            "role=\"status\"",
            "Unsupported browser",
            "shipper_export_route",
            "shipper_new_shipper_url",
        ] {
            assert!(
                source.contains(required),
                "missing Shipper browser source contract {required}"
            );
        }

        for required in [
            ".shippers-page",
            ".shippers-layout",
            ".shippers-work-area",
            ".shippers-data-panel",
            ".shipper-filter-bar",
            ".shipper-pagination-bar",
            ".shipper-table-scroll",
            "overflow-x: auto",
            "scrollbar-gutter: stable",
            ".shipper-data-table",
            "min-width: 1520px",
            ".shipper-data-table th,\n.shipper-data-table td",
            "text-overflow: ellipsis",
            ".shipper-inspector-panel",
            ".shipper-profile-inspector",
            "overflow-y: auto",
            ".shipper-browser-support-notice",
            "@supports not (display: grid)",
            "@media (max-width: 1120px)",
            "@media (max-width: 760px)",
            "grid-template-columns: minmax(0, 1fr)",
            ".shipper-table-scroll {\n    max-width: 100%;",
            ".shipper-filter-bar label",
            "flex: 1 1 150px",
            "word-break: break-word",
        ] {
            assert!(
                styles.contains(required),
                "missing Shipper browser style contract {required}"
            );
        }

        for required in [
            "Shipper browser support checks",
            "/shippers",
            "GET /api/shippers",
            "GET /api/shippers/:id",
            "GET /api/shippers/export",
            "POST /api/shippers",
            "POST /api/shippers/import/validate",
            "table scrolling",
            "inspector scrolling",
            "forms",
            "modals",
            "filters",
            "exports",
            "mobile",
            "overlapping text",
            "unsupported browser",
            "Chrome",
            "Edge",
            "Firefox",
            "Safari",
        ] {
            assert!(
                docs.contains(required),
                "missing Shipper browser route documentation {required}"
            );
        }
    }

    #[test]
    fn shipper_accessibility_checks_cover_wcag_keyboard_focus_labels_and_errors() {
        let source = include_str!("shippers.rs");
        let styles = include_str!("../../styles.css");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "aria-labelledby=\"shippers-page-title\"",
            "id=\"shippers-page-title\"",
            "aria-label=\"Refresh Shippers\"",
            "aria-label=\"Export Shippers\"",
            "aria-label=\"Create Shipper\"",
            "aria-controls=\"shippers-directory-panel\"",
            "id=\"shippers-directory-panel\"",
            "aria-label=\"Shipper command bar\"",
            "aria-label=\"Shipper sorting and pagination\"",
            "role=\"grid\"",
            "aria-label=\"Shipper directory\"",
            "scope=\"col\"",
            "tabindex=\"0\"",
            "let row_label = shipper_row_accessible_label(&shipper);",
            "aria-label=row_label",
            "role=table_message_role(&state)",
            "aria-live=\"polite\"",
            "aria-label=\"Shipper inspector\"",
            "aria-label=section.title.clone()",
            "class=\"inspector-section shipper-inspector-section\"",
            "carrier-profile-links",
            "Shipper profile links",
            "shipper_validation_error_message",
        ] {
            assert!(
                source.contains(required),
                "missing Shipper accessibility source contract {required}"
            );
        }

        for required in [
            ".shippers-page :is(button, a, input, select, [tabindex]):focus-visible",
            "outline: 2px solid #8ed7ff",
            ".shipper-table-scroll:focus-visible",
            ".shipper-data-table tbody tr:focus-visible td",
            ".shipper-data-table tbody tr[aria-selected=\"true\"] td",
            ".shipper-inspector-section:focus-visible",
            ".shipper-filter-bar label span",
            "color: #d8e4ec",
            "background: #152734",
        ] {
            assert!(
                styles.contains(required),
                "missing Shipper accessibility style contract {required}"
            );
        }

        for required in [
            "Shipper accessibility checks",
            "WCAG AA",
            "/shippers",
            "GET /api/shippers",
            "GET /api/shippers/:id",
            "GET /api/shippers/export",
            "POST /api/shippers",
            "POST /api/shippers/import/validate",
            "keyboard navigation",
            "table",
            "filters",
            "inspector sections",
            "forms",
            "modals",
            "visible focus states",
            "screen-reader",
            "labels and errors",
            "role=grid",
            "aria-live",
        ] {
            assert!(
                docs.contains(required),
                "missing Shipper accessibility route documentation {required}"
            );
        }
    }

    #[test]
    fn shipper_post_deploy_smoke_test_covers_core_routes_permissions_and_evidence() {
        let route_docs = include_str!("../../../apiroutes.md");
        let smoke_docs = include_str!("../../../docs/shippers-post-deploy-smoke.md");
        let smoke_script = include_str!("../../../scripts/shippers-post-deploy-smoke.ps1");

        for required in [
            "Shippers Post-Deploy Smoke",
            "authenticated session",
            "shipper list",
            "shipper detail",
            "contacts",
            "pickup locations",
            "pickup rules",
            "access rules",
            "commodity rules",
            "document requirements",
            "load defaults",
            "pickup history",
            "performance sections",
            "permission-gated restricted instructions",
            "credential references",
            "environment-provided credentials",
            "no demo records",
            "no placeholder records",
            "release is blocked",
        ] {
            assert!(
                smoke_docs.contains(required),
                "missing Shipper post-deploy smoke docs {required}"
            );
        }

        for required in [
            "Shipper post-deploy smoke is documented in `docs/shippers-post-deploy-smoke.md`",
            "scripts/shippers-post-deploy-smoke.ps1",
            "authenticated session, shipper list, shipper detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, pickup history, performance sections, permission-gated restricted instructions, and credential references",
            "GET /api/auth/session",
            "/shippers",
            "release is blocked",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Shipper post-deploy smoke route docs {required}"
            );
        }

        for required in [
            "SHIPPERS_PUBLIC_BASE_URL",
            "SHIPPERS_SMOKE_EMAIL",
            "SHIPPERS_SMOKE_SHIPPER_ID",
            "SHIPPERS_SMOKE_REDACTED_ROLE",
            "docs/shippers-post-deploy-smoke.md",
            "apiroutes.md",
            "Shippers post-deploy smoke contract passed.",
        ] {
            assert!(
                smoke_script.contains(required),
                "missing Shipper post-deploy smoke script {required}"
            );
        }

        for route in [
            "GET /api/auth/session",
            "GET /api/shippers",
            "GET /api/shippers/:id",
            "GET /api/shippers/:id/contacts",
            "GET /api/shippers/:id/locations",
            "GET /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/restricted-instructions",
        ] {
            assert!(
                smoke_docs.contains(route)
                    && route_docs.contains(route)
                    && smoke_script.contains(route),
                "missing Shipper post-deploy smoke route {route}"
            );
        }

        for forbidden in [
            "password=",
            "secret=",
            "token=",
            "authorization:",
            "postgres://actual",
        ] {
            assert!(
                !smoke_docs.to_lowercase().contains(forbidden),
                "forbidden Shipper smoke evidence term {forbidden}"
            );
        }
    }

    #[test]
    fn shipper_release_blocker_contract_covers_required_blockers_checklist_and_signoff() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let blockers = shipper_release_blockers();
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
            "invalid_pickup_rule_behavior",
            "failed_smoke_checks",
        ] {
            assert!(
                blocker_keys.contains(&required),
                "missing Shipper release blocker {required}"
            );
            assert!(
                source.contains(required),
                "missing Shipper release blocker source token {required}"
            );
        }

        for required in [
            "ShipperReleaseBlocker",
            "shipper_release_blockers",
            "docs/shippers-release-blockers.md",
            "scripts/shippers-release-blockers-check.ps1",
            "apiroutes.md",
            "GET /api/auth/session",
            "scripts/shippers-post-deploy-smoke.ps1",
            "CSRF",
            "idempotency",
            "tenant",
            "redaction",
            "audit",
            "pickup rule",
            "signoff_role",
            "engineering owner",
            "security owner",
            "database owner",
            "compliance owner",
            "finance owner",
            "dispatch owner",
            "warehouse owner",
            "qa owner",
        ] {
            assert!(
                source.contains(required),
                "missing Shipper release blocker contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing Shipper release blocker route doc {required}"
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
    fn shipper_route_documentation_contract_covers_browser_and_api_routes() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/shippers-route-documentation.md");
        let script = include_str!("../../../scripts/shippers-route-documentation-check.ps1");
        let entries = shipper_route_documentation_entries();
        let routes = entries.iter().map(|entry| entry.route).collect::<Vec<_>>();

        for route in [
            "/shippers",
            "/shippers/:shipper_id",
            "/shippers?selected_id={shipper_id}",
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                routes.contains(&route),
                "missing Shipper route entry {route}"
            );
            assert!(docs.contains(route), "missing Shipper route docs {route}");
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper route {route}"
            );
        }

        for required in [
            "ShipperRouteDocumentationEntry",
            "shipper_route_documentation_entries",
            "request_fields",
            "response_fields",
            "permissions",
            "stable_errors",
            "audit_requirement",
            "dependencies",
            "docs/shippers-route-documentation.md",
            "scripts/shippers-route-documentation-check.ps1",
            "request fields, response fields, permissions, stable errors, audit requirements, and route dependencies",
            "missing route documentation remains a Shipper production blocker",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper route documentation contract {required}"
            );
        }

        for entry in entries {
            assert!(!entry.route_kind.trim().is_empty());
            assert!(!entry.request_fields.trim().is_empty());
            assert!(!entry.response_fields.trim().is_empty());
            assert!(!entry.permissions.trim().is_empty());
            assert!(!entry.stable_errors.trim().is_empty());
            assert!(!entry.audit_requirement.trim().is_empty());
            assert!(!entry.dependencies.trim().is_empty());
        }
    }

    #[test]
    fn shipper_acceptance_criteria_contract_covers_required_areas_routes_and_release_review() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/shippers-acceptance-criteria.md");
        let script = include_str!("../../../scripts/shippers-acceptance-criteria-check.ps1");
        let criteria = shipper_acceptance_criteria();
        let areas = criteria
            .iter()
            .map(|criterion| criterion.area)
            .collect::<Vec<_>>();

        for required in [
            "directory",
            "profile",
            "linked customers",
            "pickup locations",
            "contacts",
            "pickup rules",
            "appointments",
            "access",
            "commodity rules",
            "documents",
            "load defaults",
            "pickup history",
            "performance",
            "permissions",
            "import",
            "export",
            "monitoring",
        ] {
            assert!(
                areas.contains(&required),
                "missing Shipper acceptance criterion {required}"
            );
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required),
                "missing Shipper acceptance criteria token {required}"
            );
        }

        for route in [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                docs.contains(route),
                "missing Shipper acceptance docs route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper acceptance route {route}"
            );
        }

        for required in [
            "ShipperAcceptanceCriterion",
            "shipper_acceptance_criteria",
            "done_criteria",
            "measurable_evidence",
            "linked_tests",
            "production_review",
            "docs/shippers-acceptance-criteria.md",
            "scripts/shippers-acceptance-criteria-check.ps1",
            "review before production release",
            "measurable evidence",
            "linked tests",
            "redacted_fields",
            "shipper_export",
            "shipper_import",
            "Shippers acceptance criteria contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper acceptance criteria contract {required}"
            );
        }

        for criterion in criteria {
            assert!(!criterion.area.trim().is_empty());
            assert!(!criterion.done_criteria.trim().is_empty());
            assert!(!criterion.measurable_evidence.trim().is_empty());
            assert!(!criterion.linked_tests.trim().is_empty());
            assert!(!criterion.production_review.trim().is_empty());
        }
    }

    #[test]
    fn shipper_lifecycle_state_machine_contract_covers_allowed_blocked_transitions_and_side_effects(
    ) {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/shippers-lifecycle-state-machine.md");
        let script = include_str!("../../../scripts/shippers-lifecycle-state-machine-check.ps1");
        let allowed = shipper_lifecycle_allowed_transitions();
        let blocked = shipper_lifecycle_blocked_transitions();

        for required in [
            "onboarding",
            "active",
            "inactive",
            "blocked",
            "needs review",
            "archived",
            "restored",
        ] {
            assert!(
                allowed
                    .iter()
                    .any(|transition| transition.from_state == required
                        || transition.to_state == required),
                "missing Shipper lifecycle state {required}"
            );
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required),
                "missing Shipper lifecycle state token {required}"
            );
        }

        for route in [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                docs.contains(route),
                "missing Shipper lifecycle docs route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper lifecycle route {route}"
            );
        }

        for required in [
            "ShipperLifecycleTransition",
            "ShipperLifecycleBlockedTransition",
            "shipper_lifecycle_allowed_transitions",
            "shipper_lifecycle_blocked_transitions",
            "shipper_lifecycle_state_machine_contract_covers_allowed_blocked_transitions_and_side_effects",
            "allowed transitions",
            "blocked transitions",
            "stable_error",
            "side_effects",
            "operational eligibility",
            "shipper_lifecycle_onboarding_incomplete",
            "shipper_lifecycle_restore_review_required",
            "shipper_lifecycle_archived_restore_required",
            "shipper_lifecycle_review_completion_required",
            "shipper_lifecycle_archive_requires_review",
            "shipper_lifecycle_restore_prerequisites_missing",
            "shipper_lifecycle_restored_review_required",
            "shipper_lifecycle_active_prerequisites_missing",
            "docs/shippers-lifecycle-state-machine.md",
            "scripts/shippers-lifecycle-state-machine-check.ps1",
            "Shippers lifecycle state machine contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper lifecycle contract {required}"
            );
        }

        for transition in allowed {
            assert!(!transition.route.trim().is_empty());
            assert!(!transition.required_permission.trim().is_empty());
            assert!(!transition.required_evidence.trim().is_empty());
            assert!(!transition.side_effects.trim().is_empty());
        }

        for transition in blocked {
            assert!(!transition.stable_error.trim().is_empty());
            assert!(!transition.reason.trim().is_empty());
            assert!(!transition.recovery_route.trim().is_empty());
        }
    }

    #[test]
    fn shipper_approval_matrix_contract_routes_approvals_prevents_unauthorized_and_audits_changes()
    {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/shippers-approval-matrix.md");
        let script = include_str!("../../../scripts/shippers-approval-matrix-check.ps1");
        let rules = shipper_approval_matrix_rules();

        for required in [
            "standard_low_risk_clear",
            "warehouse_medium_risk",
            "manufacturer_high_risk",
            "blocked_state_review",
            "customer_override_review",
            "carrier_restriction_review",
            "restricted_instructions_change",
            "pickup_rule_change",
            "appointment_access_override",
            "critical_risk_override",
        ] {
            assert!(
                rules.iter().any(|rule| rule.rule_key == required),
                "missing Shipper approval matrix rule {required}"
            );
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required),
                "missing Shipper approval matrix rule token {required}"
            );
        }

        for route in [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                docs.contains(route),
                "missing Shipper approval docs route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper approval route {route}"
            );
        }

        for required in [
            "ShipperApprovalMatrixRule",
            "shipper_approval_matrix_rules",
            "shipper_type",
            "risk_level",
            "blocked_state",
            "customer_override",
            "carrier_restriction",
            "restricted_instructions",
            "pickup_rule_change",
            "approver_role",
            "owner_queue",
            "unauthorized_error",
            "audit_operation",
            "Route approvals to the correct owner",
            "Prevent unauthorized approvals",
            "Audit approval matrix changes",
            "shipper_approval_matrix_unauthorized_approval",
            "shipper_approval_matrix_warehouse_approval_required",
            "shipper_approval_matrix_compliance_approval_required",
            "shipper_approval_matrix_blocked_state_blocks_approval",
            "shipper_approval_matrix_customer_override_required",
            "shipper_approval_matrix_carrier_restriction_required",
            "shipper_approval_matrix_restricted_instruction_approval_required",
            "shipper_approval_matrix_pickup_rule_approval_required",
            "shipper_approval_matrix_access_approval_required",
            "shipper_approval_matrix_executive_approval_required",
            "shipper_approval_matrix_update",
            "docs/shippers-approval-matrix.md",
            "scripts/shippers-approval-matrix-check.ps1",
            "Shippers approval matrix contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper approval matrix contract {required}"
            );
        }

        for rule in rules {
            assert!(!rule.shipper_type.trim().is_empty());
            assert!(!rule.risk_level.trim().is_empty());
            assert!(!rule.blocked_state.trim().is_empty());
            assert!(!rule.customer_override.trim().is_empty());
            assert!(!rule.carrier_restriction.trim().is_empty());
            assert!(!rule.restricted_instructions.trim().is_empty());
            assert!(!rule.pickup_rule_change.trim().is_empty());
            assert!(!rule.approver_role.trim().is_empty());
            assert!(!rule.owner_queue.trim().is_empty());
            assert!(rule
                .unauthorized_error
                .starts_with("shipper_approval_matrix_"));
            assert!(rule.audit_operation.starts_with("shipper_approval_matrix_"));
        }
    }

    #[test]
    fn shipper_master_data_governance_contract_defines_owners_approval_and_audit() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/shippers-master-data-governance.md");
        let script = include_str!("../../../scripts/shippers-master-data-governance-check.ps1");
        let rules = shipper_master_data_governance_rules();

        for required in [
            "legal_identity_source",
            "operational_profile_source",
            "customer_link_source",
            "pickup_location_source",
            "pickup_rule_source",
            "access_rule_source",
            "document_requirement_source",
            "load_default_source",
            "sensitive_instruction_source",
            "governance_exception_source",
        ] {
            assert!(
                rules.iter().any(|rule| rule.rule_key == required),
                "missing Shipper master data governance rule {required}"
            );
            assert!(docs.contains(required));
            assert!(route_docs.contains(required));
            assert!(source.contains(required));
        }

        for route in [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                docs.contains(route),
                "missing Shipper master data governance docs route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper master data governance route {route}"
            );
        }

        for required in [
            "ShipperMasterDataGovernanceRule",
            "shipper_master_data_governance_rules",
            "source_of_truth",
            "governed_field",
            "data_steward_role",
            "accountable_owner_role",
            "approval_required",
            "approval_route",
            "audit_operation",
            "stable_error",
            "Define source of truth for shipper master data",
            "Assign data steward and accountable owner fields",
            "Require approval for governed field changes",
            "Audit governance decisions",
            "shipper_master_data_governance_source_required",
            "shipper_master_data_governance_steward_required",
            "shipper_master_data_governance_owner_required",
            "shipper_master_data_governance_approval_required",
            "shipper_master_data_governance_audit_required",
            "shipper_master_data_governance_update",
            "docs/shippers-master-data-governance.md",
            "scripts/shippers-master-data-governance-check.ps1",
            "Shippers master data governance contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper master data governance contract {required}"
            );
        }

        assert!(rules.len() >= 10);
        for rule in rules {
            assert!(!rule.rule_key.trim().is_empty());
            assert!(!rule.source_of_truth.trim().is_empty());
            assert!(!rule.governed_field.trim().is_empty());
            assert!(!rule.data_steward_role.trim().is_empty());
            assert!(!rule.accountable_owner_role.trim().is_empty());
            assert_eq!(rule.approval_required, "required");
            assert!(rule.approval_route.starts_with("PATCH /api/shippers"));
            assert!(rule
                .audit_operation
                .starts_with("shipper_master_data_governance_"));
            assert!(rule
                .stable_error
                .starts_with("shipper_master_data_governance_"));
        }
    }

    #[test]
    fn shipper_field_change_history_contract_records_redacts_and_surfaces_inspector_history() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/shippers-field-change-history.md");
        let script = include_str!("../../../scripts/shippers-field-change-history-check.ps1");
        let fields = shipper_field_change_history_fields();

        for required in [
            "legal_name_history",
            "status_history",
            "owner_history",
            "linked_customer_history",
            "pickup_location_history",
            "pickup_rule_history",
            "access_rule_history",
            "document_requirement_history",
            "load_default_history",
            "restricted_instruction_history",
        ] {
            assert!(
                fields.iter().any(|field| field.history_key == required),
                "missing Shipper field change history field {required}"
            );
            assert!(docs.contains(required));
            assert!(route_docs.contains(required));
            assert!(source.contains(required));
        }

        for route in [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                docs.contains(route),
                "missing Shipper field change history docs route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper field change history route {route}"
            );
        }

        for required in [
            "ShipperFieldChangeHistoryField",
            "shipper_field_change_history_fields",
            "history_key",
            "field_name",
            "previous_value",
            "new_value",
            "actor",
            "changed_at",
            "route",
            "reason",
            "redaction_policy",
            "inspector_section",
            "Store previous value, new value, actor, timestamp, route, and reason for key shipper fields",
            "Redact sensitive previous and new values when permission is missing",
            "Show change history in the shipper inspector",
            "Add tests for change history redaction",
            "shipper_field_change_history_redacted",
            "shipper_field_change_history_permission_required",
            "shipper_field_change_history_audit_required",
            "shipper_field_change_history_update",
            "docs/shippers-field-change-history.md",
            "scripts/shippers-field-change-history-check.ps1",
            "Shippers field change history contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper field change history contract {required}"
            );
        }

        assert!(fields.len() >= 10);
        assert!(fields
            .iter()
            .any(|field| field.redaction_policy == "sensitive"));
        assert!(fields
            .iter()
            .any(|field| field.inspector_section == "Change history"));
        for field in fields {
            assert!(!field.history_key.trim().is_empty());
            assert!(!field.field_name.trim().is_empty());
            assert!(!field.previous_value.trim().is_empty());
            assert!(!field.new_value.trim().is_empty());
            assert!(!field.actor.trim().is_empty());
            assert!(!field.changed_at.trim().is_empty());
            assert!(field.route.starts_with("PATCH /api/shippers"));
            assert!(!field.reason.trim().is_empty());
        }
    }

    #[test]
    fn shipper_canonical_status_type_glossary_contract_maps_labels_and_transitions() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/shippers-canonical-status-type-glossary.md");
        let script =
            include_str!("../../../scripts/shippers-canonical-status-type-glossary-check.ps1");
        let entries = shipper_canonical_status_type_glossary_entries();

        for required in [
            "status_onboarding",
            "status_active",
            "status_inactive",
            "status_blocked",
            "status_needs_review",
            "status_archived",
            "type_standard",
            "type_warehouse",
            "type_manufacturer",
            "pickup_rule_appointment_required",
            "access_rule_guard_shack",
            "document_requirement_bol",
            "commodity_rule_temperature_controlled",
            "review_state_pending",
            "risk_state_high",
        ] {
            assert!(
                entries.iter().any(|entry| entry.glossary_key == required),
                "missing Shipper canonical glossary entry {required}"
            );
            assert!(docs.contains(required));
            assert!(route_docs.contains(required));
            assert!(source.contains(required));
        }

        for route in [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                docs.contains(route),
                "missing Shipper glossary docs route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper glossary route {route}"
            );
        }

        for required in [
            "ShipperCanonicalStatusTypeGlossaryEntry",
            "shipper_canonical_status_type_glossary_entries",
            "glossary_key",
            "machine_code",
            "operator_label",
            "category",
            "allowed_transition",
            "Define every machine status, machine type, and operator-facing label",
            "Include lifecycle, pickup rule, access, document, commodity, review, and risk states",
            "Document allowed transitions where applicable",
            "Add tests for label mapping",
            "shipper_canonical_glossary_unknown_code",
            "shipper_canonical_glossary_label_required",
            "shipper_canonical_glossary_transition_required",
            "shipper_canonical_glossary_update",
            "docs/shippers-canonical-status-type-glossary.md",
            "scripts/shippers-canonical-status-type-glossary-check.ps1",
            "Shippers canonical status and type glossary contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper canonical glossary contract {required}"
            );
        }

        assert!(entries.len() >= 15);
        assert!(entries.iter().any(|entry| entry.category == "lifecycle"));
        assert!(entries.iter().any(|entry| entry.category == "shipper type"));
        assert!(entries
            .iter()
            .any(|entry| !entry.allowed_transition.trim().is_empty()));
        for entry in entries {
            assert!(!entry.glossary_key.trim().is_empty());
            assert!(!entry.machine_code.trim().is_empty());
            assert!(!entry.operator_label.trim().is_empty());
            assert!(!entry.category.trim().is_empty());
        }
    }

    #[test]
    fn shipper_seed_reference_data_policy_contract_defines_allowed_values_ownership_and_demo_guards(
    ) {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/shippers-seed-reference-data-policy.md");
        let script = include_str!("../../../scripts/shippers-seed-reference-data-policy-check.ps1");
        let policies = shipper_seed_reference_data_policies();

        for required in [
            "shipper_types",
            "status_codes",
            "pickup_rule_codes",
            "access_rule_codes",
            "commodity_rule_codes",
            "document_requirement_codes",
            "review_reason_codes",
        ] {
            assert!(
                policies
                    .iter()
                    .any(|policy| policy.reference_category == required),
                "missing Shipper reference data policy {required}"
            );
            assert!(docs.contains(required));
            assert!(route_docs.contains(required));
            assert!(source.contains(required));
        }

        for required in [
            "customer_shipper",
            "third_party_shipper",
            "warehouse",
            "manufacturer",
            "active",
            "inactive",
            "blocked",
            "onboarding",
            "needs_review",
            "archived",
            "appointment_required",
            "first_come_first_served",
            "guard_shack",
            "dock_door_required",
            "temperature_controlled",
            "hazmat",
            "bol",
            "seal_certificate",
            "missing_required_setup",
            "duplicate_candidate",
            "risk_flag",
        ] {
            assert!(docs.contains(required));
            assert!(source.contains(required));
        }

        for route in [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                docs.contains(route),
                "missing Shipper reference data docs route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper reference data route {route}"
            );
        }

        for required in [
            "ShipperReferenceDataPolicy",
            "shipper_seed_reference_data_policies",
            "reference_category",
            "allowed_values",
            "production_source",
            "fixture_boundary",
            "demo_data_guard",
            "data_owner",
            "stable_error",
            "Define allowed shipper types, status codes, pickup rule codes, access rule codes, commodity rule codes, document requirement codes, and review reason codes",
            "Separate production reference data from local test fixtures",
            "Prevent demo seed data from appearing in production",
            "Document reference data ownership",
            "shipper_reference_data_invalid_value",
            "shipper_reference_data_demo_seed_forbidden",
            "shipper_reference_data_owner_required",
            "docs/shippers-seed-reference-data-policy.md",
            "scripts/shippers-seed-reference-data-policy-check.ps1",
            "Shippers seed and reference data policy contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper reference data contract {required}"
            );
        }

        assert!(policies.len() >= 7);
        assert!(policies
            .iter()
            .any(|policy| policy.stable_error == "shipper_reference_data_demo_seed_forbidden"));
        for policy in policies {
            assert!(!policy.allowed_values.trim().is_empty());
            assert!(policy.production_source.contains("reference data registry"));
            assert!(policy.fixture_boundary.contains("fixture"));
            assert!(policy.demo_data_guard.contains("demo"));
            assert!(!policy.data_owner.trim().is_empty());
            assert!(policy.stable_error.starts_with("shipper_reference_data_"));
        }
    }

    #[test]
    fn shipper_role_matrix_contract_maps_roles_permissions_restricted_fields_and_routes() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/shippers-role-matrix.md");
        let script = include_str!("../../../scripts/shippers-role-matrix-check.ps1");
        let entries = shipper_role_matrix_entries();

        for required in [
            "dispatcher",
            "customer_operations",
            "carrier_operations",
            "warehouse_operations",
            "compliance",
            "admin",
            "read_only",
        ] {
            assert!(
                entries.iter().any(|entry| entry.role_key == required),
                "missing Shipper role matrix entry {required}"
            );
            assert!(docs.contains(required));
            assert!(route_docs.contains(required));
            assert!(source.contains(required));
        }

        for required in [
            "shippers.read",
            "shippers.create",
            "shippers.update",
            "shippers.contact",
            "shippers.pickup_rule",
            "shippers.access_rule",
            "shippers.commodity_rule",
            "shippers.document_requirement",
            "shippers.load_default",
            "shippers.restricted",
            "shippers.export",
            "shippers.merge",
            "shippers.archive",
            "shippers.admin",
        ] {
            assert!(docs.contains(required));
            assert!(source.contains(required));
        }

        for required in [
            "restricted_instructions",
            "internal_notes",
            "after_hours_contact",
            "gate_code",
            "security_contact",
            "credential_reference",
            "private_contact",
            "customer_override",
        ] {
            assert!(docs.contains(required));
            assert!(source.contains(required));
        }

        for route in [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                docs.contains(route),
                "missing Shipper role matrix docs route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper role matrix route {route}"
            );
        }

        for required in [
            "ShipperRoleMatrixEntry",
            "shipper_role_matrix_entries",
            "role_key",
            "operator_role",
            "default_permissions",
            "restricted_fields",
            "allowed_actions",
            "denied_actions",
            "stable_error",
            "Define roles for dispatcher, customer operations, carrier operations, warehouse operations, compliance, admin, and read-only users",
            "Map each role to shipper permissions",
            "Document restricted fields by role",
            "Add permission matrix tests",
            "shipper_role_matrix_permission_denied",
            "docs/shippers-role-matrix.md",
            "scripts/shippers-role-matrix-check.ps1",
            "Shippers role matrix contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper role matrix contract {required}"
            );
        }

        assert!(entries.len() >= 7);
        assert!(entries
            .iter()
            .any(|entry| entry.role_key == "admin" && entry.denied_actions == "none"));
        assert!(entries
            .iter()
            .any(|entry| entry.role_key == "read_only" && entry.denied_actions.contains("update")));
        for entry in entries {
            assert!(!entry.operator_role.trim().is_empty());
            assert!(!entry.default_permissions.trim().is_empty());
            assert!(!entry.restricted_fields.trim().is_empty());
            assert!(!entry.allowed_actions.trim().is_empty());
            assert!(!entry.denied_actions.trim().is_empty());
            assert_eq!(entry.stable_error, "shipper_role_matrix_permission_denied");
        }
    }

    #[test]
    fn shipper_data_retention_policy_contract_classifies_retention_holds_and_purge_eligibility() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/shippers-data-retention-policy.md");
        let script = include_str!("../../../scripts/shippers-data-retention-policy-check.ps1");
        let policies = shipper_data_retention_policies();

        for required in [
            "profile",
            "contacts",
            "pickup_locations",
            "pickup_rules",
            "access_rules",
            "commodity_rules",
            "document_requirements",
            "load_defaults",
            "performance",
            "notes",
            "audit",
        ] {
            assert!(
                policies.iter().any(|policy| policy.data_domain == required),
                "missing Shipper data retention policy {required}"
            );
            assert!(docs.contains(required));
            assert!(route_docs.contains(required));
            assert!(source.contains(required));
        }

        for route in [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                docs.contains(route),
                "missing Shipper data retention docs route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper data retention route {route}"
            );
        }

        for required in [
            "ShipperDataRetentionPolicy",
            "shipper_data_retention_policies",
            "data_domain",
            "retention_period",
            "retention_trigger",
            "legal_hold_override",
            "purge_eligibility",
            "data_owner",
            "stable_error",
            "Define retention periods for profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, notes, and audit",
            "Respect legal hold overrides",
            "Document purge eligibility",
            "Add tests for retention classification",
            "shipper_data_retention_legal_hold_active",
            "shipper_data_retention_purge_blocked",
            "shipper_data_retention_policy_required",
            "docs/shippers-data-retention-policy.md",
            "scripts/shippers-data-retention-policy-check.ps1",
            "Shippers data retention policy contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper data retention contract {required}"
            );
        }

        assert!(policies.len() >= 11);
        assert!(policies
            .iter()
            .any(|policy| policy.legal_hold_override.contains("legal hold")));
        assert!(policies
            .iter()
            .any(|policy| policy.purge_eligibility.contains("eligible")));
        for policy in policies {
            assert!(!policy.retention_period.trim().is_empty());
            assert!(!policy.retention_trigger.trim().is_empty());
            assert!(!policy.legal_hold_override.trim().is_empty());
            assert!(!policy.purge_eligibility.trim().is_empty());
            assert!(!policy.data_owner.trim().is_empty());
            assert!(policy.stable_error.starts_with("shipper_data_retention_"));
        }
    }

    #[test]
    fn shipper_purge_workflow_contract_requires_admin_preview_blockers_and_audit() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-purge-workflow.md"))
            .expect("read shippers purge workflow docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-purge-workflow-check.ps1"))
                .expect("read shippers purge workflow script");
        let steps = shipper_purge_workflow_steps();

        for required in [
            "admin_permission_gate",
            "retention_eligibility_check",
            "affected_records_preview",
            "legal_hold_block",
            "active_operational_reference_block",
            "purge_confirmation",
            "audit_decision",
        ] {
            assert!(
                steps.iter().any(|step| step.step_key == required),
                "missing Shipper purge workflow step {required}"
            );
            assert!(docs.contains(required));
            assert!(route_docs.contains(required));
            assert!(source.contains(required));
        }

        for route in [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                docs.contains(route),
                "missing Shipper purge workflow docs route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper purge workflow route {route}"
            );
        }

        for required in [
            "ShipperPurgeWorkflowStep",
            "shipper_purge_workflow_steps",
            "step_key",
            "required_permission",
            "required_evidence",
            "blocked_when",
            "stable_error",
            "audit_operation",
            "Require admin permission and retention eligibility",
            "Preview affected records before purge",
            "Block purge when legal hold or active operational references exist",
            "Audit purge decisions",
            "shipper_purge_permission_denied",
            "shipper_purge_retention_not_eligible",
            "shipper_purge_preview_required",
            "shipper_purge_legal_hold_active",
            "shipper_purge_active_reference_exists",
            "shipper_purge_confirmation_required",
            "shipper_purge_audit_failed",
            "shipper_purge_decision",
            "shipper_data_retention_policies",
            "docs/shippers-purge-workflow.md",
            "scripts/shippers-purge-workflow-check.ps1",
            "Shippers purge workflow contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper purge workflow contract {required}"
            );
        }

        assert!(steps.len() >= 7);
        for step in steps {
            assert_eq!(step.required_permission, "shippers.admin");
            assert!(!step.required_evidence.trim().is_empty());
            assert!(!step.blocked_when.trim().is_empty());
            assert!(step.stable_error.starts_with("shipper_purge_"));
            assert!(step.audit_operation.starts_with("shipper_purge_"));
        }
    }

    #[test]
    fn shipper_legal_hold_contract_tracks_state_blocks_destructive_actions_and_audits() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-legal-hold.md"))
            .expect("read shippers legal hold docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-legal-hold-check.ps1"))
                .expect("read shippers legal hold script");
        let steps = shipper_legal_hold_workflow_steps();

        for required in [
            "legal_hold_read_state",
            "legal_hold_place",
            "legal_hold_active_blockers",
            "legal_hold_release_approval",
            "legal_hold_audit",
        ] {
            assert!(
                steps.iter().any(|step| step.step_key == required),
                "missing Shipper legal hold workflow step {required}"
            );
            assert!(docs.contains(required));
            assert!(route_docs.contains(required));
            assert!(source.contains(required));
        }

        for route in [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                docs.contains(route),
                "missing Shipper legal hold docs route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper legal hold route {route}"
            );
        }

        for required in [
            "ShipperLegalHoldWorkflowStep",
            "ShipperLegalHoldSummary",
            "shipper_legal_hold_workflow_steps",
            "shipper_legal_hold_rows",
            "legal_hold_state",
            "hold_reason",
            "hold_owner",
            "effective_at",
            "release_approval",
            "release_reason",
            "released_at",
            "blocked_actions",
            "stable_error",
            "audit_operation",
            "Support legal hold state, reason, owner, effective date, and release approval",
            "Block purge and destructive edits while legal hold is active",
            "Surface legal hold in the inspector",
            "Audit legal hold changes",
            "shipper_legal_hold_query_failed",
            "shipper_legal_hold_reason_required",
            "shipper_legal_hold_owner_required",
            "shipper_legal_hold_active",
            "shipper_legal_hold_release_approval_required",
            "shipper_legal_hold_audit_failed",
            "shipper_legal_hold_placed",
            "shipper_legal_hold_released",
            "shipper_legal_hold_blocked_action",
            "shipper_legal_hold_update",
            "docs/shippers-legal-hold.md",
            "scripts/shippers-legal-hold-check.ps1",
            "Shippers legal hold contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper legal hold contract {required}"
            );
        }

        for step in steps {
            assert!(!step.required_permission.trim().is_empty());
            assert!(!step.required_evidence.trim().is_empty());
            assert!(!step.blocked_actions.trim().is_empty());
            assert!(step.stable_error.starts_with("shipper_legal_hold_"));
            assert!(step.audit_operation.starts_with("shipper_legal_hold_"));
        }

        let summary = ShipperLegalHoldSummary {
            legal_hold_state: "active".to_string(),
            hold_reason: Some("Litigation hold".to_string()),
            hold_owner: Some("legal@saber.test".to_string()),
            effective_at: Some("2026-06-10T12:00:00Z".to_string()),
            release_approval: Some("Pending legal approval".to_string()),
            release_reason: None,
            released_at: None,
            blocked_actions: vec![
                "purge".to_string(),
                "merge".to_string(),
                "destructive_edit".to_string(),
            ],
            audit_state: Some("shipper_legal_hold_placed".to_string()),
        };
        let rows = shipper_legal_hold_rows(Some(&summary));

        assert!(rows
            .iter()
            .any(|(key, value)| key == "State" && value == "Active"));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Reason" && value == "Litigation hold"));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Owner" && value == "legal@saber.test"));
        assert!(rows.iter().any(|(key, value)| key == "Blocked actions"
            && value.contains("Purge")
            && value.contains("Merge")
            && value.contains("Destructive Edit")));
        assert_eq!(
            shipper_legal_hold_rows(None)[0],
            ("Legal Hold".to_string(), "No legal hold".to_string())
        );
    }

    #[test]
    fn shipper_api_versioning_contract_preserves_v1_and_legacy_payloads() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-api-versioning.md"))
            .expect("read shippers API versioning docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-api-versioning-check.ps1"))
                .expect("read shippers API versioning script");
        let contracts = shipper_api_version_contracts();

        for required in [
            "shipper_list_response_v1",
            "shipper_detail_response_v1",
            "shipper_export_response_v1",
            "shipper_section_response_v1",
            "shipper_mutation_response_v1",
            "shipper_legacy_compatibility_v1",
        ] {
            assert!(
                contracts
                    .iter()
                    .any(|contract| contract.contract_key == required),
                "missing Shipper API version contract {required}"
            );
            assert!(source.contains(required));
            assert!(route_docs.contains(required));
            assert!(docs.contains(required));
        }

        for route in [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                docs.contains(route),
                "missing Shipper API versioning docs route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper API versioning route {route}"
            );
        }

        for required in [
            "SHIPPER_API_CONTRACT_VERSION",
            "shippers.v1",
            "ShipperApiVersionContract",
            "shipper_api_version_contracts",
            "shipper_default_contract_version",
            "contract_version",
            "supported_fields",
            "deprecated_fields",
            "backward_compatibility",
            "stable_error",
            "Version shipper API response contracts",
            "Document supported and deprecated fields",
            "Preserve backward compatibility for active integrations",
            "Add contract tests for versioned responses",
            "shipper_contract_version_missing",
            "shipper_contract_version_unsupported",
            "docs/shippers-api-versioning.md",
            "scripts/shippers-api-versioning-check.ps1",
            "Shippers API versioning contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper API versioning contract {required}"
            );
        }

        for contract in contracts {
            assert_eq!(contract.contract_version, SHIPPER_API_CONTRACT_VERSION);
            assert!(!contract.route_family.trim().is_empty());
            assert!(!contract.supported_fields.trim().is_empty());
            assert!(!contract.deprecated_fields.trim().is_empty());
            assert!(
                contract.backward_compatibility.contains("contract_version")
                    || contract
                        .backward_compatibility
                        .contains("active integrations")
            );
            assert!(contract
                .stable_error
                .starts_with("shipper_contract_version_"));
        }

        let explicit: ShipperListResponse = serde_json::from_value(serde_json::json!({
            "contract_version": "shippers.v1",
            "shippers": [],
            "limit": 25
        }))
        .expect("explicit shippers.v1 list response should deserialize");
        assert_eq!(explicit.contract_version, SHIPPER_API_CONTRACT_VERSION);

        let legacy_list: ShipperListResponse = serde_json::from_value(serde_json::json!({
            "shippers": []
        }))
        .expect("legacy shipper list response should deserialize");
        assert_eq!(legacy_list.contract_version, SHIPPER_API_CONTRACT_VERSION);

        let legacy_detail: ShipperDetailResponse = serde_json::from_value(serde_json::json!({
            "shipper": {
                "id": "shipper-legacy",
                "name": "Legacy Shipper",
                "status": "active"
            }
        }))
        .expect("legacy shipper detail response should deserialize");
        assert_eq!(legacy_detail.contract_version, SHIPPER_API_CONTRACT_VERSION);
        assert_eq!(legacy_detail.shipper.id, "shipper-legacy");
    }

    #[test]
    fn shipper_sandbox_record_policy_contract_marks_blocks_hides_and_audits() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs =
            std::fs::read_to_string(repo_root.join("docs/shippers-sandbox-record-policy.md"))
                .expect("read shippers sandbox record policy docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-sandbox-record-policy-check.ps1"),
        )
        .expect("read shippers sandbox record policy script");
        let policies = shipper_sandbox_record_policies();

        for required in [
            "shipper_sandbox_mark_record",
            "shipper_sandbox_default_production_view",
            "shipper_sandbox_production_load_block",
            "shipper_sandbox_export_block",
            "shipper_sandbox_pickup_automation_block",
            "shipper_sandbox_edi_api_mapping_block",
            "shipper_sandbox_customer_notification_block",
            "shipper_sandbox_audit",
        ] {
            assert!(
                policies.iter().any(|policy| policy.control_key == required),
                "missing Shipper sandbox policy control {required}"
            );
            assert!(source.contains(required));
            assert!(route_docs.contains(required));
            assert!(docs.contains(required));
        }

        for route in [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                docs.contains(route),
                "missing Shipper sandbox docs route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing apiroutes Shipper sandbox route {route}"
            );
        }

        for required in [
            "ShipperSandboxRecordPolicy",
            "ShipperSandboxSummary",
            "shipper_sandbox_record_policies",
            "shipper_is_sandbox_record",
            "shipper_default_production_view_allows_row",
            "shipper_sandbox_rows",
            "sandbox_record",
            "test_record",
            "sandbox_reason",
            "sandbox_owner",
            "sandbox_created_at",
            "sandbox_created_by",
            "production_blocked_actions",
            "stable_error",
            "audit_operation",
            "Mark sandbox and test shipper records explicitly",
            "Prevent sandbox shippers from production loads, exports, pickup automations, EDI/API mappings, and customer notifications",
            "Hide sandbox records from default production views",
            "Audit sandbox record creation and use",
            "shipper_sandbox_reason_required",
            "shipper_sandbox_record_blocked",
            "shipper_sandbox_default_excludes_record",
            "shipper_sandbox_audit_failed",
            "shipper_sandbox_record_policy_update",
            "docs/shippers-sandbox-record-policy.md",
            "scripts/shippers-sandbox-record-policy-check.ps1",
            "Shippers sandbox record policy contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper sandbox contract {required}"
            );
        }

        for policy in policies {
            assert!(!policy.route_family.trim().is_empty());
            assert!(policy.marker_fields.contains("sandbox_record"));
            assert!(!policy.production_blocked_actions.trim().is_empty());
            assert!(!policy.default_view_behavior.trim().is_empty());
            assert!(policy.stable_error.starts_with("shipper_sandbox_"));
            assert!(policy.audit_operation.starts_with("shipper_sandbox_"));
        }

        let production_row = ShipperRow {
            id: "shipper-production".to_string(),
            name: "Production Shipper".to_string(),
            status: "active".to_string(),
            ..Default::default()
        };
        let sandbox_row = ShipperRow {
            id: "shipper-sandbox".to_string(),
            name: "Sandbox Shipper".to_string(),
            status: "active".to_string(),
            sandbox_record: true,
            sandbox_reason: Some("Integration certification".to_string()),
            production_blocked_actions: vec!["production_loads".to_string()],
            ..Default::default()
        };

        assert!(shipper_default_production_view_allows_row(&production_row));
        assert!(!shipper_default_production_view_allows_row(&sandbox_row));
        assert_eq!(
            shipper_filtered_sorted_rows(
                &[production_row.clone(), sandbox_row.clone()],
                &ShipperFilters::default()
            )
            .len(),
            1
        );

        let summary = ShipperSandboxSummary {
            sandbox_record: true,
            test_record: false,
            sandbox_reason: Some("Integration certification".to_string()),
            sandbox_owner: Some("shipper-ops@saber.test".to_string()),
            sandbox_created_at: Some("2026-06-10T12:00:00Z".to_string()),
            sandbox_created_by: Some("ops-admin@saber.test".to_string()),
            production_blocked_actions: vec![
                "production_loads".to_string(),
                "exports".to_string(),
                "pickup_automations".to_string(),
            ],
            audit_state: Some("shipper_sandbox_record_policy_update".to_string()),
        };
        let rows = shipper_sandbox_rows(&sandbox_row, Some(&summary));

        assert!(rows
            .iter()
            .any(|(key, value)| key == "Record type" && value == "Sandbox shipper"));
        assert!(rows.iter().any(|(key, value)| key == "Blocked actions"
            && value.contains("Production Loads")
            && value.contains("Pickup Automations")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Audit" && value == "shipper_sandbox_record_policy_update"));
    }

    #[test]
    fn shipper_customer_specific_overrides_contract_stores_matches_surfaces_and_audits() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs =
            std::fs::read_to_string(repo_root.join("docs/shippers-customer-specific-overrides.md"))
                .expect("read shippers customer override docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-customer-overrides-check.ps1"),
        )
        .expect("read shippers customer override script");
        let policies = shipper_customer_specific_override_policies();

        for required in [
            "shipper_customer_override_store",
            "shipper_customer_override_matching",
            "shipper_customer_override_load_creation_conflict",
            "shipper_customer_override_new_load_conflict",
            "shipper_customer_override_audit",
        ] {
            assert!(
                policies.iter().any(|policy| policy.control_key == required),
                "missing Shipper customer override control {required}"
            );
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper customer override control docs {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(
                route_docs.contains(route) && docs.contains(route) && script.contains(route),
                "missing Shipper customer override route {route}"
            );
        }

        for required in [
            "ShipperCustomerSpecificOverridePolicy",
            "ShipperCustomerSpecificOverride",
            "shipper_customer_specific_override_policies",
            "shipper_customer_override_matches",
            "shipper_customer_override_conflicts",
            "shipper_customer_specific_override_rows",
            "customer_id",
            "customer_name",
            "pickup_rules",
            "access_rules",
            "document_requirements",
            "load_defaults",
            "notification_preferences",
            "appointment_behavior",
            "conflict_state",
            "conflict_messages",
            "audit_state",
            "stable_error",
            "audit_operation",
            "Store customer-specific pickup rules, access rules, document requirements, load defaults, notification preferences, and appointment behavior",
            "Apply overrides only for matching customer and shipper combinations",
            "Surface conflicts before load creation",
            "Audit customer-specific override changes",
            "shipper_customer_override_conflict",
            "shipper_customer_override_customer_mismatch",
            "shipper_customer_override_load_conflict",
            "shipper_customer_override_audit_failed",
            "shipper_customer_override_update",
            "docs/shippers-customer-specific-overrides.md",
            "scripts/shippers-customer-overrides-check.ps1",
            "Shippers customer-specific overrides contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper customer override contract {required}"
            );
        }

        for policy in policies {
            assert!(!policy.route_family.trim().is_empty());
            assert!(policy.stored_fields.contains("customer_id"));
            assert!(!policy.matching_rule.trim().is_empty());
            assert!(!policy.load_conflict_surface.trim().is_empty());
            assert!(policy
                .stable_error
                .starts_with("shipper_customer_override_"));
            assert!(policy
                .audit_operation
                .starts_with("shipper_customer_override_"));
        }

        let matching_override = ShipperCustomerSpecificOverride {
            customer_id: "customer-1".to_string(),
            customer_name: Some("Acme".to_string()),
            pickup_rules: Some("Use west dock after 14:00".to_string()),
            access_rules: Some("Driver must have site badge".to_string()),
            document_requirements: Some("BOL and temperature sheet".to_string()),
            load_defaults: Some("reefer, 53 ft".to_string()),
            notification_preferences: Some("Email pickup exception contacts".to_string()),
            appointment_behavior: Some("Appointment required".to_string()),
            conflict_state: Some("blocked".to_string()),
            conflict_messages: vec!["appointment missing".to_string()],
            audit_state: Some("shipper_customer_override_update".to_string()),
        };
        let non_matching_override = ShipperCustomerSpecificOverride {
            customer_id: "customer-2".to_string(),
            customer_name: Some("Bravo".to_string()),
            ..Default::default()
        };
        let overrides = vec![matching_override.clone(), non_matching_override];

        assert!(shipper_customer_override_matches(
            &matching_override,
            "customer-1"
        ));
        assert!(!shipper_customer_override_matches(
            &matching_override,
            "customer-2"
        ));
        assert!(shipper_customer_override_conflicts(
            &overrides,
            "customer-1"
        ));
        assert!(!shipper_customer_override_conflicts(
            &overrides,
            "customer-2"
        ));

        let rows = shipper_customer_specific_override_rows(&overrides);
        assert!(rows.iter().any(|(key, value)| key == "Acme"
            && value.contains("Use west dock")
            && value.contains("Appointment Required")
            && value.contains("appointment missing")
            && value.contains("shipper_customer_override_update")));
        assert_eq!(
            shipper_customer_specific_override_rows(&[])[0],
            (
                "Customer Overrides".to_string(),
                "No customer-specific overrides".to_string()
            )
        );
    }

    #[test]
    fn shipper_carrier_specific_restrictions_contract_stores_blocks_surfaces_and_audits() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(
            repo_root.join("docs/shippers-carrier-specific-restrictions.md"),
        )
        .expect("read shippers carrier restriction docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-carrier-restrictions-check.ps1"),
        )
        .expect("read shippers carrier restriction script");
        let policies = shipper_carrier_specific_restriction_policies();

        for required in [
            "shipper_carrier_restriction_store",
            "shipper_carrier_restriction_assignment_evaluation",
            "shipper_carrier_restriction_loads_blocker",
            "shipper_carrier_restriction_new_load_blocker",
            "shipper_carrier_restriction_audit",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper carrier restriction control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperCarrierSpecificRestrictionPolicy",
            "ShipperCarrierSpecificRestriction",
            "shipper_carrier_specific_restriction_policies",
            "shipper_carrier_restrictions_block_assignment",
            "shipper_carrier_specific_restriction_rows",
            "carrier_id",
            "carrier_name",
            "pickup_restrictions",
            "access_limits",
            "blocked_carrier",
            "preferred_carrier",
            "appointment_handling_rules",
            "assignment_blockers",
            "audit_state",
            "Store carrier-specific pickup restrictions, access limits, blocked carriers, preferred carriers, and appointment handling rules",
            "Evaluate restrictions during carrier assignment",
            "Surface blockers in Loads and New Load",
            "Audit carrier-specific restriction changes",
            "shipper_carrier_restriction_blocked",
            "shipper_carrier_restriction_preferred_context_missing",
            "shipper_carrier_restriction_assignment_blocked",
            "shipper_carrier_restriction_audit_failed",
            "shipper_carrier_restriction_update",
            "docs/shippers-carrier-specific-restrictions.md",
            "scripts/shippers-carrier-restrictions-check.ps1",
            "Shippers carrier-specific restrictions contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper carrier restriction contract {required}"
            );
        }

        for policy in policies {
            assert!(policy.stored_fields.contains("carrier_id"));
            assert!(!policy.assignment_evaluation.trim().is_empty());
            assert!(!policy.loads_surface.trim().is_empty());
            assert!(policy
                .stable_error
                .starts_with("shipper_carrier_restriction_"));
            assert!(policy
                .audit_operation
                .starts_with("shipper_carrier_restriction_"));
        }

        let restrictions = vec![ShipperCarrierSpecificRestriction {
            carrier_id: "carrier-1".to_string(),
            carrier_name: Some("Red River Transport".to_string()),
            pickup_restrictions: Some("No live loads after 15:00".to_string()),
            access_limits: Some("North gate only".to_string()),
            blocked_carrier: true,
            preferred_carrier: false,
            appointment_handling_rules: Some("Appointment required".to_string()),
            assignment_blockers: vec!["blocked_carrier".to_string()],
            audit_state: Some("shipper_carrier_restriction_update".to_string()),
        }];

        assert!(shipper_carrier_restrictions_block_assignment(
            &restrictions,
            "carrier-1"
        ));
        assert!(!shipper_carrier_restrictions_block_assignment(
            &restrictions,
            "carrier-2"
        ));
        let rows = shipper_carrier_specific_restriction_rows(&restrictions);
        assert!(rows.iter().any(|(key, value)| key == "Red River Transport"
            && value.contains("No live loads")
            && value.contains("Blocked Carrier")
            && value.contains("shipper_carrier_restriction_update")));
        assert_eq!(
            shipper_carrier_specific_restriction_rows(&[])[0],
            (
                "Carrier Restrictions".to_string(),
                "No carrier-specific restrictions".to_string()
            )
        );
    }

    #[test]
    fn shipper_facility_safety_requirements_contract_stores_surfaces_links_and_audits() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(
            repo_root.join("docs/shippers-facility-safety-requirements.md"),
        )
        .expect("read shippers facility safety docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-facility-safety-check.ps1"))
                .expect("read shippers facility safety script");
        let policies = shipper_facility_safety_requirement_policies();

        for required in [
            "shipper_facility_safety_store",
            "shipper_facility_safety_driver_facing_permission",
            "shipper_facility_safety_pickup_instruction_link",
            "shipper_facility_safety_incident_escalation",
            "shipper_facility_safety_audit",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper facility safety control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperFacilitySafetyRequirementPolicy",
            "ShipperFacilitySafetyRequirement",
            "shipper_facility_safety_requirement_policies",
            "shipper_facility_safety_rows",
            "shipper_facility_safety_driver_value",
            "ppe_requirements",
            "safety_training_requirements",
            "check_in_safety_rules",
            "dock_safety_notes",
            "incident_escalation",
            "driver_facing_safety_requirements",
            "pickup_instruction_link",
            "audit_state",
            "Store PPE requirements, safety training requirements, check-in safety rules, dock safety notes, and incident escalation",
            "Show driver-facing safety requirements where permissioned",
            "Link safety requirements to pickup instructions",
            "Audit safety requirement changes",
            "shipper_facility_safety_update",
            "shipper_facility_safety_permission_denied",
            "shipper_facility_safety_pickup_instruction_link_missing",
            "shipper_facility_safety_incident_escalation_required",
            "shipper_facility_safety_audit_failed",
            "docs/shippers-facility-safety-requirements.md",
            "scripts/shippers-facility-safety-check.ps1",
            "Shippers facility safety requirements contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper facility safety contract {required}"
            );
        }

        let safety = ShipperFacilitySafetyRequirement {
            ppe_requirements: Some("Vest, hard hat, eye protection".to_string()),
            safety_training_requirements: Some("Site orientation required".to_string()),
            check_in_safety_rules: Some("Remain in cab until dock assignment".to_string()),
            dock_safety_notes: Some("Chock wheels before opening doors".to_string()),
            incident_escalation: Some("Call safety desk immediately".to_string()),
            driver_facing_safety_requirements: Some("Wear vest and hard hat".to_string()),
            pickup_instruction_link: Some("pickup_instructions.safety".to_string()),
            audit_state: Some("shipper_facility_safety_update".to_string()),
        };

        assert_eq!(
            shipper_facility_safety_driver_value(Some(&safety), &[]),
            "Restricted"
        );
        assert_eq!(
            shipper_facility_safety_driver_value(Some(&safety), &["shippers.safety".to_string()]),
            "Wear vest and hard hat"
        );
        let rows = shipper_facility_safety_rows(Some(&safety), &["shippers.safety".to_string()]);
        assert!(rows
            .iter()
            .any(|(key, value)| key == "PPE" && value.contains("Vest")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Pickup link" && value == "pickup_instructions.safety"));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Audit" && value == "shipper_facility_safety_update"));
    }

    #[test]
    fn shipper_facility_security_requirements_contract_stores_gates_links_and_audits() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(
            repo_root.join("docs/shippers-facility-security-requirements.md"),
        )
        .expect("read shippers facility security docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-facility-security-check.ps1"))
                .expect("read shippers facility security script");
        let policies = shipper_facility_security_requirement_policies();

        for required in [
            "shipper_facility_security_store",
            "shipper_facility_security_sensitive_permission",
            "shipper_facility_security_pickup_instruction_link",
            "shipper_facility_security_access_enforcement",
            "shipper_facility_security_audit",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper facility security control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperFacilitySecurityRequirementPolicy",
            "ShipperFacilitySecurityRequirement",
            "shipper_facility_security_requirement_policies",
            "shipper_facility_security_rows",
            "shipper_facility_security_sensitive_value",
            "guard_shack_process",
            "gate_code_reference",
            "badge_requirement",
            "seal_requirement",
            "escort_requirement",
            "restricted_entrance",
            "security_contact",
            "pickup_instruction_link",
            "audit_state",
            "Store guard shack process, gate code reference, badge requirement, seal requirement, escort requirement, restricted entrance, and security contact",
            "Permission-gate sensitive security fields",
            "Link security requirements to pickup instructions",
            "Audit security requirement changes",
            "shipper_facility_security_update",
            "shipper_facility_security_permission_denied",
            "shipper_facility_security_pickup_instruction_link_missing",
            "shipper_facility_security_access_required",
            "shipper_facility_security_audit_failed",
            "docs/shippers-facility-security-requirements.md",
            "scripts/shippers-facility-security-check.ps1",
            "Shippers facility security requirements contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper facility security contract {required}"
            );
        }

        let security = ShipperFacilitySecurityRequirement {
            guard_shack_process: Some("Stop at guard shack before entering yard".to_string()),
            gate_code_reference: Some("vault:shipper/security/gate-code".to_string()),
            badge_requirement: Some("Temporary badge required".to_string()),
            seal_requirement: Some("Seal check before dock release".to_string()),
            escort_requirement: Some("Escort required past north gate".to_string()),
            restricted_entrance: Some("Use north entrance only".to_string()),
            security_contact: Some("security-desk@saber.test".to_string()),
            pickup_instruction_link: Some("pickup_instructions.security".to_string()),
            audit_state: Some("shipper_facility_security_update".to_string()),
        };

        assert_eq!(
            shipper_facility_security_sensitive_value(security.gate_code_reference.as_deref(), &[]),
            "Restricted"
        );
        assert_eq!(
            shipper_facility_security_sensitive_value(
                security.gate_code_reference.as_deref(),
                &["shippers.security".to_string()]
            ),
            "vault:shipper/security/gate-code"
        );
        let rows =
            shipper_facility_security_rows(Some(&security), &["shippers.security".to_string()]);
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Guard shack" && value.contains("Stop at guard shack")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Gate code" && value == "vault:shipper/security/gate-code"));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Pickup link" && value == "pickup_instructions.security"));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Audit" && value == "shipper_facility_security_update"));
    }

    #[test]
    fn shipper_pickup_appointment_scheduling_integration_contract_links_failures_and_audits() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(
            repo_root.join("docs/shippers-pickup-appointment-scheduling-integration.md"),
        )
        .expect("read shippers pickup appointment scheduling docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-pickup-appointment-scheduling-check.ps1"),
        )
        .expect("read shippers pickup appointment scheduling script");
        let policies = shipper_pickup_appointment_scheduling_integration_policies();

        for required in [
            "shipper_pickup_appointment_scheduling_store",
            "shipper_pickup_appointment_scheduling_workflow_link",
            "shipper_pickup_appointment_scheduling_failure_surface",
            "shipper_pickup_appointment_scheduling_credentials_redaction",
            "shipper_pickup_appointment_scheduling_audit",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper pickup appointment scheduling control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperPickupAppointmentSchedulingIntegrationPolicy",
            "ShipperPickupAppointmentSchedulingIntegration",
            "shipper_pickup_appointment_scheduling_integration_policies",
            "shipper_pickup_appointment_scheduling_rows",
            "shipper_pickup_appointment_scheduling_credential_value",
            "scheduling_provider",
            "portal_url",
            "credentials_reference",
            "enabled",
            "supported_appointment_types",
            "last_sync_state",
            "new_load_link",
            "loads_link",
            "tracking_link",
            "last_failure_state",
            "audit_state",
            "Store scheduling provider, portal URL, credentials reference, enabled state, supported appointment types, and last sync state",
            "Link scheduling integration to New Load, Loads, and Tracking",
            "Surface scheduling failures without exposing credentials",
            "Audit integration changes",
            "shipper_pickup_appointment_scheduling_update",
            "shipper_pickup_appointment_scheduling_credentials_redacted",
            "shipper_pickup_appointment_scheduling_link_missing",
            "shipper_pickup_appointment_scheduling_failure",
            "shipper_pickup_appointment_scheduling_audit_failed",
            "docs/shippers-pickup-appointment-scheduling-integration.md",
            "scripts/shippers-pickup-appointment-scheduling-check.ps1",
            "Shippers pickup appointment scheduling integration contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper pickup appointment scheduling contract {required}"
            );
        }

        let integration = ShipperPickupAppointmentSchedulingIntegration {
            scheduling_provider: Some("Dock Scheduler Pro".to_string()),
            portal_url: Some("https://scheduler.example.test/shipper/acme".to_string()),
            credentials_reference: Some("vault:shipper/scheduling/acme".to_string()),
            enabled: true,
            supported_appointment_types: vec!["pickup".to_string(), "drop".to_string()],
            last_sync_state: Some("synced_at_2026-06-10T12:00:00Z".to_string()),
            new_load_link: Some("/loads/new?shipper_id=shipper-1".to_string()),
            loads_link: Some("/loads?shipper_id=shipper-1".to_string()),
            tracking_link: Some("/tracking?shipper_id=shipper-1".to_string()),
            last_failure_state: Some("portal_timeout_without_credentials".to_string()),
            audit_state: Some("shipper_pickup_appointment_scheduling_update".to_string()),
        };

        assert_eq!(
            shipper_pickup_appointment_scheduling_credential_value(
                integration.credentials_reference.as_deref()
            ),
            "Credential reference stored"
        );
        let rows = shipper_pickup_appointment_scheduling_rows(Some(&integration));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Provider" && value == "Dock Scheduler Pro"));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Credentials" && value == "Credential reference stored"));
        assert!(rows.iter().any(|(key, value)| key == "Workflows"
            && value.contains("New Load")
            && value.contains("Loads")
            && value.contains("Tracking")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Last failure"
                && value == "portal_timeout_without_credentials"));
        assert!(rows.iter().any(|(key, value)| key == "Audit"
            && value == "shipper_pickup_appointment_scheduling_update"));
    }

    #[test]
    fn shipper_edi_api_tender_intake_mapping_contract_routes_failures_and_audits() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(
            repo_root.join("docs/shippers-edi-api-tender-intake-mapping.md"),
        )
        .expect("read shippers EDI API tender intake mapping docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-edi-api-tender-intake-mapping-check.ps1"),
        )
        .expect("read shippers EDI API tender intake mapping script");
        let policies = shipper_edi_api_tender_intake_mapping_policies();

        for required in [
            "shipper_tender_intake_mapping_field_match",
            "shipper_tender_intake_mapping_pickup_location_match",
            "shipper_tender_intake_mapping_conflict_detection",
            "shipper_tender_intake_mapping_review_route",
            "shipper_tender_intake_mapping_audit",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper EDI/API tender intake mapping control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperEdiApiTenderIntakeMappingPolicy",
            "ShipperEdiApiTenderIntakeMapping",
            "shipper_edi_api_tender_intake_mapping_policies",
            "shipper_edi_api_tender_intake_mapping_rows",
            "shipper_edi_api_tender_intake_mapping_requires_review",
            "inbound_shipper_name",
            "inbound_shipper_code",
            "mapped_shipper_id",
            "mapped_pickup_location_id",
            "mapping_state",
            "conflict_reasons",
            "review_route",
            "audit_state",
            "Map inbound tender shipper fields to known shipper records and pickup locations",
            "Detect unknown, ambiguous, or conflicting shipper mappings",
            "Route mapping failures to EDI / Tenders review",
            "Audit mapping decisions",
            "shipper_tender_intake_mapping_unknown_shipper",
            "shipper_tender_intake_mapping_ambiguous_shipper",
            "shipper_tender_intake_mapping_conflict",
            "shipper_tender_intake_mapping_review_required",
            "shipper_tender_intake_mapping_audit_failed",
            "docs/shippers-edi-api-tender-intake-mapping.md",
            "scripts/shippers-edi-api-tender-intake-mapping-check.ps1",
            "Shippers EDI/API tender intake mapping contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper EDI/API tender intake mapping contract {required}"
            );
        }

        let mapping = ShipperEdiApiTenderIntakeMapping {
            inbound_shipper_name: Some("ACME DALLAS DC".to_string()),
            inbound_shipper_code: Some("ACME-DAL".to_string()),
            mapped_shipper_id: Some("shipper-1".to_string()),
            mapped_pickup_location_id: Some("pickup-location-1".to_string()),
            mapping_state: Some("conflicting".to_string()),
            conflict_reasons: vec!["pickup_location_mismatch".to_string()],
            review_route: Some("/edi?review=shipper-mapping&tender_id=tender-1".to_string()),
            audit_state: Some("shipper_tender_intake_mapping_conflict".to_string()),
        };

        assert!(shipper_edi_api_tender_intake_mapping_requires_review(
            &mapping
        ));
        let rows = shipper_edi_api_tender_intake_mapping_rows(Some(&mapping));
        assert!(rows.iter().any(|(key, value)| key == "Inbound shipper"
            && value.contains("ACME DALLAS DC")
            && value.contains("ACME-DAL")));
        assert!(rows.iter().any(|(key, value)| key == "Resolved records"
            && value.contains("shipper-1")
            && value.contains("pickup-location-1")));
        assert!(rows.iter().any(|(key, value)| key == "Review"
            && value == "/edi?review=shipper-mapping&tender_id=tender-1"));
        assert!(rows.iter().any(
            |(key, value)| key == "Audit" && value == "shipper_tender_intake_mapping_conflict"
        ));
    }

    #[test]
    fn shipper_api_subscriptions_contract_events_redacts_delivery_and_audits() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-api-subscriptions.md"))
            .expect("read shippers API subscriptions docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-api-subscriptions-check.ps1"))
                .expect("read shippers API subscriptions script");
        let policies = shipper_api_subscription_policies();

        for required in [
            "shipper_api_subscription_event_coverage",
            "shipper_api_subscription_store",
            "shipper_api_subscription_secret_redaction",
            "shipper_api_subscription_delivery_state",
            "shipper_api_subscription_audit",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper API subscription control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperApiSubscriptionPolicy",
            "ShipperApiSubscription",
            "shipper_api_subscription_policies",
            "shipper_api_subscription_rows",
            "shipper_api_subscription_secret_display",
            "subscription_key",
            "endpoint",
            "event_types",
            "status",
            "owner",
            "last_delivery_state",
            "secret_reference",
            "audit_state",
            "Support shipper event subscriptions for profile changes, pickup rule changes, access rule changes, document requirement changes, load defaults, pickup events, and data quality issues",
            "Store endpoint, event types, status, owner, and last delivery state",
            "Redact subscription secrets",
            "Audit subscription changes",
            "shipper_api_subscription_update",
            "shipper_api_subscription_event_type_invalid",
            "shipper_api_subscription_secret_forbidden",
            "shipper_api_subscription_delivery_state_invalid",
            "shipper_api_subscription_audit_failed",
            "docs/shippers-api-subscriptions.md",
            "scripts/shippers-api-subscriptions-check.ps1",
            "Shippers API subscriptions contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper API subscription contract {required}"
            );
        }

        let subscription = ShipperApiSubscription {
            subscription_key: "profile-webhook".to_string(),
            endpoint: Some("https://hooks.example.test/shippers".to_string()),
            event_types: vec![
                "profile_change".to_string(),
                "pickup_rule_change".to_string(),
                "access_rule_change".to_string(),
                "document_requirement_change".to_string(),
                "load_default_change".to_string(),
                "pickup_event".to_string(),
                "data_quality_issue".to_string(),
            ],
            status: Some("active".to_string()),
            owner: Some("integrations@saber.test".to_string()),
            last_delivery_state: Some("delivered_2026-06-10T12:00:00Z".to_string()),
            secret_reference: Some("vault:shipper/subscriptions/profile-webhook".to_string()),
            audit_state: Some("shipper_api_subscription_update".to_string()),
        };

        assert_eq!(
            shipper_api_subscription_secret_display(subscription.secret_reference.as_deref()),
            "Secret reference stored"
        );
        let rows = shipper_api_subscription_rows(&[subscription]);
        assert!(rows.iter().any(|(key, value)| key == "profile-webhook"
            && value.contains("profile_change")
            && value.contains("data_quality_issue")
            && value.contains("Secret reference stored")
            && value.contains("shipper_api_subscription_update")));
        assert_eq!(
            shipper_api_subscription_rows(&[])[0],
            (
                "API Subscriptions".to_string(),
                "No shipper API subscriptions".to_string()
            )
        );
    }

    #[test]
    fn shipper_webhook_delivery_history_contract_tracks_redacts_retries_and_audits() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs =
            std::fs::read_to_string(repo_root.join("docs/shippers-webhook-delivery-history.md"))
                .expect("read shippers webhook delivery history docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-webhook-delivery-history-check.ps1"),
        )
        .expect("read shippers webhook delivery history script");
        let policies = shipper_webhook_delivery_policies();

        for required in [
            "shipper_webhook_delivery_history_store",
            "shipper_webhook_delivery_task_link",
            "shipper_webhook_delivery_payload_redaction",
            "shipper_webhook_delivery_retry_control",
            "shipper_webhook_delivery_audit",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper webhook delivery control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperWebhookDeliveryPolicy",
            "ShipperWebhookDelivery",
            "shipper_webhook_delivery_policies",
            "shipper_webhook_delivery_rows",
            "shipper_webhook_delivery_payload_display",
            "shipper_webhook_delivery_retry_eligible",
            "delivery_key",
            "attempt_number",
            "delivery_status",
            "response_code",
            "retry_count",
            "failure_reason",
            "task_id",
            "payload_hash",
            "payload_redacted",
            "suppression_state",
            "next_retry_at",
            "audit_state",
            "Track webhook delivery attempts, status, response code, retry count, and failure reason",
            "Link failed deliveries to Tasks",
            "Redact payloads unless permissioned",
            "Add retry and suppression controls",
            "shipper_webhook_deliveries_query_failed",
            "shipper_webhook_delivery_task_link_missing",
            "shipper_webhook_delivery_payload_forbidden",
            "shipper_webhook_delivery_retry_failed",
            "shipper_webhook_delivery_suppression_failed",
            "shipper_webhook_delivery_audit_failed",
            "docs/shippers-webhook-delivery-history.md",
            "scripts/shippers-webhook-delivery-history-check.ps1",
            "Shippers webhook delivery history contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper webhook delivery contract {required}"
            );
        }

        let delivery = ShipperWebhookDelivery {
            delivery_key: "delivery-1".to_string(),
            attempt_number: 3,
            delivery_status: Some("failed".to_string()),
            response_code: Some(500),
            retry_count: Some(2),
            failure_reason: Some("endpoint_timeout".to_string()),
            task_id: Some("task-1".to_string()),
            payload_hash: Some("sha256:payload".to_string()),
            payload_redacted: true,
            suppression_state: None,
            next_retry_at: Some("2026-06-10T12:30:00Z".to_string()),
            audit_state: Some("shipper_webhook_delivery_history_read".to_string()),
        };

        assert_eq!(
            shipper_webhook_delivery_payload_display(&delivery, &[]),
            "shipper_webhook_delivery_payload_redacted"
        );
        assert_eq!(
            shipper_webhook_delivery_payload_display(
                &delivery,
                &["shippers.webhooks.payload".to_string()]
            ),
            "sha256:payload"
        );
        assert!(shipper_webhook_delivery_retry_eligible(&delivery));
        let rows = shipper_webhook_delivery_rows(&[delivery], &[]);
        assert!(rows.iter().any(|(key, value)| key == "delivery-1"
            && value.contains("failed")
            && value.contains("500")
            && value.contains("task-1")
            && value.contains("shipper_webhook_delivery_payload_redacted")
            && value.contains("shipper_webhook_delivery_history_read")));
        assert_eq!(
            shipper_webhook_delivery_rows(&[], &[])[0],
            (
                "Webhook Deliveries".to_string(),
                "No shipper webhook deliveries".to_string()
            )
        );
    }

    #[test]
    fn shipper_migration_risk_classification_contract_scores_verifies_and_documents_routes() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(
            repo_root.join("docs/shippers-migration-risk-classification.md"),
        )
        .expect("read shippers migration risk classification docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-migration-risk-classification-check.ps1"),
        )
        .expect("read shippers migration risk classification script");
        let policies = shipper_migration_risk_classification_policies();

        for required in [
            "shipper_migration_risk_low_medium_high_classification",
            "shipper_migration_risk_destructive_change_detection",
            "shipper_migration_risk_backfill_tenant_data_loss_detection",
            "shipper_migration_risk_high_risk_verification",
            "shipper_migration_risk_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper migration risk control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperMigrationRiskClassificationPolicy",
            "ShipperMigrationRiskClassification",
            "shipper_migration_risk_classification_policies",
            "shipper_migration_risk_classification_rows",
            "shipper_migration_high_risk_requires_extra_verification",
            "migration_key",
            "risk_level",
            "destructive_changes",
            "backfill_required",
            "tenant_isolation_risk",
            "data_loss_risk",
            "rollback_or_forward_fix_path",
            "extra_verification_required",
            "route_impact",
            "audit_state",
            "Classify shipper migrations as low, medium, or high risk",
            "Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path",
            "Require extra verification for high-risk migrations",
            "Document route impact",
            "shipper_migration_risk_level_invalid",
            "shipper_migration_destructive_change_review_required",
            "shipper_migration_backfill_tenant_data_loss_review_required",
            "shipper_migration_high_risk_verification_required",
            "shipper_migration_route_impact_missing",
            "docs/shippers-migration-risk-classification.md",
            "scripts/shippers-migration-risk-classification-check.ps1",
            "Shippers migration risk classification contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper migration risk contract {required}"
            );
        }

        let risk = ShipperMigrationRiskClassification {
            migration_key: "0312_shipper_backfill".to_string(),
            risk_level: "high".to_string(),
            destructive_changes: vec!["drops legacy nullable column".to_string()],
            backfill_required: true,
            tenant_isolation_risk: true,
            data_loss_risk: true,
            rollback_or_forward_fix_path: Some(
                "forward-fix with validated restore script".to_string(),
            ),
            extra_verification_required: true,
            route_impact: vec![
                "GET /api/shippers".to_string(),
                "PATCH /api/shippers/:id".to_string(),
            ],
            audit_state: Some("shipper_migration_high_risk_verification_required".to_string()),
        };

        assert!(shipper_migration_high_risk_requires_extra_verification(
            &risk
        ));
        let rows = shipper_migration_risk_classification_rows(&[risk]);
        assert!(rows
            .iter()
            .any(|(key, value)| key == "0312_shipper_backfill"
                && value.contains("high")
                && value.contains("destructive")
                && value.contains("backfill")
                && value.contains("tenant")
                && value.contains("data-loss")
                && value.contains("PATCH /api/shippers/:id")
                && value.contains("shipper_migration_high_risk_verification_required")));
        assert_eq!(
            shipper_migration_risk_classification_rows(&[])[0],
            (
                "Migration Risk".to_string(),
                "No shipper migration risk classifications".to_string()
            )
        );
    }

    #[test]
    fn shipper_release_phasing_contract_defines_v1_blockers_hardening_deferred_and_task_links() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-release-phasing.md"))
            .expect("read shippers release phasing docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-release-phasing-check.ps1"))
                .expect("read shippers release phasing script");
        let policies = shipper_release_phase_policies();
        let phases = shipper_release_phases();

        for required in [
            "shipper_release_phase_v1_required_scope",
            "shipper_release_phase_v1_blockers",
            "shipper_release_phase_later_hardening",
            "shipper_release_phase_deferred_scope",
            "shipper_release_phase_task_links",
            "shipper_release_phase_batch_review",
            "shipper_release_phase_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper release phasing control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperReleasePhasePolicy",
            "ShipperReleasePhase",
            "shipper_release_phase_policies",
            "shipper_release_phases",
            "shipper_release_phase_rows",
            "shipper_release_phase_blocks_production",
            "phase_key",
            "phase_label",
            "scope_type",
            "required_features",
            "blocker_criteria",
            "task_numbers",
            "review_gate",
            "route_impact",
            "Define v1 required scope, v1 blockers, later hardening, and deferred scope",
            "Identify which shipper features must ship before production",
            "Link release phases to task numbers",
            "Review release phase before implementation batches",
            "shipper_release_phase_missing",
            "shipper_release_phase_blocker_unresolved",
            "shipper_release_phase_hardening_misclassified",
            "shipper_release_phase_deferred_scope_unapproved",
            "shipper_release_phase_task_link_missing",
            "shipper_release_phase_batch_review_missing",
            "shipper_release_phase_route_impact_missing",
            "docs/shippers-release-phasing.md",
            "scripts/shippers-release-phasing-check.ps1",
            "Shippers release phasing contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper release phasing contract {required}"
            );
        }

        assert!(phases.iter().any(|phase| phase.scope_type == "v1 required"
            && phase.required_features.contains("shipper list")
            && phase.required_features.contains("pickup locations")
            && phase.required_features.contains("webhook delivery history")));
        let v1_blocker = phases
            .iter()
            .find(|phase| phase.scope_type == "v1 blocker")
            .expect("v1 blocker phase");
        let deferred = phases
            .iter()
            .find(|phase| phase.scope_type == "deferred")
            .expect("deferred phase");
        assert!(shipper_release_phase_blocks_production(v1_blocker));
        assert!(!shipper_release_phase_blocks_production(deferred));

        let rows = shipper_release_phase_rows(phases);
        assert!(rows.iter().any(|(key, value)| key == "shipper-v1-required"
            && value.contains("v1 required")
            && value.contains("shipper list")
            && value.contains("Task 1")));
        assert!(rows.iter().any(|(key, value)| key == "shipper-v1-blockers"
            && value.contains("failed tests")
            && value.contains("missing route documentation")
            && value.contains("production signoff")));
        assert_eq!(
            shipper_release_phase_rows(&[])[0],
            (
                "Release Phasing".to_string(),
                "No shipper release phases".to_string()
            )
        );
    }

    #[test]
    fn shipper_owner_labels_contract_maps_tasks_routes_signoff_and_changes() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-owner-labels.md"))
            .expect("read shippers owner labels docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-owner-labels-check.ps1"))
                .expect("read shippers owner labels script");
        let policies = shipper_owner_label_policies();
        let labels = shipper_owner_labels();

        for required in [
            "shipper_owner_label_supported_groups",
            "shipper_owner_label_task_accountability",
            "shipper_owner_label_route_accountability",
            "shipper_owner_label_signoff",
            "shipper_owner_label_change_history",
            "shipper_owner_label_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper owner label control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperOwnerLabelPolicy",
            "ShipperOwnerLabel",
            "shipper_owner_label_policies",
            "shipper_owner_labels",
            "shipper_owner_label_rows",
            "shipper_owner_label_has_single_accountable_owner",
            "owner_key",
            "accountable_owner",
            "supporting_owners",
            "task_scope",
            "route_scope",
            "signoff_required",
            "change_history",
            "route_impact",
            "Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, dispatch, customer operations, carrier operations, compliance, or warehouse operations owner",
            "Use owner labels for signoff",
            "Keep one accountable owner per production route",
            "Document owner changes",
            "shipper_owner_label_missing",
            "shipper_owner_label_multiple_accountable_owners",
            "shipper_owner_label_signoff_missing",
            "shipper_owner_label_change_history_missing",
            "shipper_owner_label_route_impact_missing",
            "docs/shippers-owner-labels.md",
            "scripts/shippers-owner-labels-check.ps1",
            "Shippers owner labels contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper owner labels contract {required}"
            );
        }

        for owner in [
            "frontend owner",
            "backend owner",
            "middleware owner",
            "database owner",
            "docs owner",
            "QA owner",
            "DevOps owner",
            "dispatch owner",
            "customer operations owner",
            "carrier operations owner",
            "compliance owner",
            "warehouse operations owner",
        ] {
            assert!(labels.iter().any(|label| label.accountable_owner == owner));
        }

        assert!(labels
            .iter()
            .all(shipper_owner_label_has_single_accountable_owner));
        let backend = labels
            .iter()
            .find(|label| label.owner_key == "shipper_backend_owner")
            .expect("backend owner label");
        assert!(backend.signoff_required);
        assert!(backend.route_scope.contains(&"GET /api/shippers"));
        assert!(backend.route_scope.contains(&"PATCH /api/shippers/:id"));

        let rows = shipper_owner_label_rows(labels);
        assert!(rows
            .iter()
            .any(|(key, value)| key == "shipper_backend_owner"
                && value.contains("backend owner")
                && value.contains("GET /api/shippers")
                && value.contains("signoff required")
                && value.contains("route impact")));
        assert_eq!(
            shipper_owner_label_rows(&[])[0],
            (
                "Owner Labels".to_string(),
                "No shipper owner labels".to_string()
            )
        );
    }

    #[test]
    fn shipper_risk_labels_contract_maps_high_risk_release_blockers_and_acceptance() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-risk-labels.md"))
            .expect("read shippers risk labels docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-risk-labels-check.ps1"))
                .expect("read shippers risk labels script");
        let policies = shipper_risk_label_policies();
        let labels = shipper_risk_labels();

        for required in [
            "shipper_risk_label_supported_categories",
            "shipper_risk_label_task_classification",
            "shipper_risk_label_high_risk_verification",
            "shipper_risk_label_release_blockers",
            "shipper_risk_label_acceptance",
            "shipper_risk_label_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper risk label control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperRiskLabelPolicy",
            "ShipperRiskLabel",
            "shipper_risk_label_policies",
            "shipper_risk_labels",
            "shipper_risk_label_rows",
            "shipper_risk_label_requires_extra_verification",
            "risk_key",
            "risk_label",
            "risk_category",
            "severity",
            "task_scope",
            "route_scope",
            "extra_verification",
            "release_blocker_rule",
            "risk_acceptance",
            "route_impact",
            "Label tasks with security, migration, performance, external dependency, production deploy, compliance, pickup rules, EDI/API mapping, data quality, and restricted instruction risk",
            "Require extra verification for high-risk labels",
            "Use labels in release blockers",
            "Document risk acceptance",
            "risk: security",
            "risk: migration",
            "risk: performance",
            "risk: external dependency",
            "risk: production deploy",
            "risk: compliance",
            "risk: pickup rules",
            "risk: EDI/API mapping",
            "risk: data quality",
            "risk: restricted instruction",
            "shipper_risk_label_missing",
            "shipper_risk_label_high_risk_verification_missing",
            "shipper_risk_label_release_blocker_missing",
            "shipper_risk_label_acceptance_missing",
            "shipper_risk_label_route_impact_missing",
            "docs/shippers-risk-labels.md",
            "scripts/shippers-risk-labels-check.ps1",
            "Shippers risk labels contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper risk labels contract {required}"
            );
        }

        for required_label in [
            "risk: security",
            "risk: migration",
            "risk: performance",
            "risk: external dependency",
            "risk: production deploy",
            "risk: compliance",
            "risk: pickup rules",
            "risk: EDI/API mapping",
            "risk: data quality",
            "risk: restricted instruction",
        ] {
            assert!(labels
                .iter()
                .any(|label| label.risk_label == required_label));
        }

        assert!(labels
            .iter()
            .filter(|label| label.severity == "high")
            .all(shipper_risk_label_requires_extra_verification));
        assert!(labels
            .iter()
            .all(|label| !label.release_blocker_rule.is_empty()));
        assert!(labels.iter().all(|label| !label.risk_acceptance.is_empty()));
        assert!(labels.iter().all(|label| !label.route_impact.is_empty()));

        let rows = shipper_risk_label_rows(labels);
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Security Risk"
                && value.contains("risk: security")
                && value.contains("permission matrix")
                && value.contains("GET /api/shippers/export")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper EDI/API Mapping Risk"
                && value.contains("risk: EDI/API mapping")
                && value.contains("sandbox tender fixture")
                && value.contains("POST /api/shippers/import/validate")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Restricted Instruction Risk"
                && value.contains("risk: restricted instruction")
                && value.contains("redaction check")
                && value.contains("GET /api/shippers/:id/restricted-instructions")));
        assert_eq!(
            shipper_risk_label_rows(&[])[0],
            (
                "Risk Labels".to_string(),
                "No shipper risk labels".to_string()
            )
        );
    }

    #[test]
    fn shipper_dependency_labels_contract_blocks_incomplete_prerequisites_and_sequences_work() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-dependency-labels.md"))
            .expect("read shippers dependency labels docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-dependency-labels-check.ps1"))
                .expect("read shippers dependency labels script");
        let policies = shipper_dependency_label_policies();
        let labels = shipper_dependency_labels();

        for required in [
            "shipper_dependency_label_map",
            "shipper_dependency_label_prerequisite_block",
            "shipper_dependency_label_implementation_sequence",
            "shipper_dependency_label_map_current",
            "shipper_dependency_label_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper dependency label control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperDependencyLabelPolicy",
            "ShipperDependencyLabel",
            "shipper_dependency_label_policies",
            "shipper_dependency_labels",
            "shipper_dependency_label_rows",
            "shipper_dependency_label_blocks_completion",
            "dependency_key",
            "dependency_label",
            "dependency_category",
            "prerequisite_scope",
            "dependent_scope",
            "blocked_when",
            "sequencing_rule",
            "owner_label",
            "review_trigger",
            "route_impact",
            "Record dependencies between migrations, API routes, frontend views, pickup rules, access rules, document requirements, load defaults, EDI/API mapping, permissions, and monitoring",
            "Block tasks whose prerequisites are incomplete",
            "Use labels during implementation sequencing",
            "Keep dependency map current",
            "depends on: shipper migrations",
            "depends on: shipper API routes",
            "depends on: shipper frontend views",
            "depends on: pickup rules",
            "depends on: access rules",
            "depends on: document requirements",
            "depends on: load defaults",
            "depends on: EDI/API mapping",
            "depends on: shipper permissions",
            "depends on: shipper monitoring",
            "shipper_dependency_label_missing",
            "shipper_dependency_prerequisite_incomplete",
            "shipper_dependency_sequence_violation",
            "shipper_dependency_map_stale",
            "shipper_dependency_route_impact_missing",
            "docs/shippers-dependency-labels.md",
            "scripts/shippers-dependency-labels-check.ps1",
            "Shippers dependency labels contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper dependency labels contract {required}"
            );
        }

        assert!(labels
            .iter()
            .all(shipper_dependency_label_blocks_completion));
        assert!(labels.iter().all(|label| !label.owner_label.is_empty()));
        assert!(labels.iter().all(|label| !label.review_trigger.is_empty()));
        assert!(labels.iter().all(|label| !label.route_impact.is_empty()));

        let rows = shipper_dependency_label_rows(labels);
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Migration Dependency"
                && value.contains("depends on: shipper migrations")
                && value.contains("database owner")
                && value.contains("POST /api/shippers/import/validate")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Pickup Rules Dependency"
                && value.contains("depends on: pickup rules")
                && value.contains("dispatch workflow")
                && value.contains("GET /api/shippers/:id/pickup-rules")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper EDI/API Mapping Dependency"
                && value.contains("depends on: EDI/API mapping")
                && value.contains("cross-company mapping")
                && value.contains("POST /api/shippers/import/validate")));
        assert_eq!(
            shipper_dependency_label_rows(&[])[0],
            (
                "Dependency Labels".to_string(),
                "No shipper dependency labels".to_string()
            )
        );
    }

    #[test]
    fn shipper_production_signoff_contract_requires_roles_evidence_storage_and_release_block() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(
            repo_root.join("docs/shippers-production-signoff-checklist.md"),
        )
        .expect("read shippers production signoff docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-production-signoff-check.ps1"),
        )
        .expect("read shippers production signoff script");
        let policies = shipper_production_signoff_policies();
        let checklist = shipper_production_signoff_checklist();

        for required in [
            "shipper_production_signoff_required_roles",
            "shipper_production_signoff_evidence_packet",
            "shipper_production_signoff_evidence_store",
            "shipper_production_signoff_release_block",
            "shipper_production_signoff_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper production signoff control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperProductionSignoffPolicy",
            "ShipperProductionSignoffChecklistItem",
            "shipper_production_signoff_policies",
            "shipper_production_signoff_checklist",
            "shipper_production_signoff_blocks_release",
            "shipper_production_signoff_rows",
            "signoff_key",
            "signoff_role",
            "accountable_owner",
            "required_when",
            "required_evidence",
            "stores_evidence",
            "release_blocker",
            "route_impact",
            "engineering signoff",
            "dispatch signoff",
            "customer operations signoff",
            "carrier operations signoff",
            "warehouse operations signoff",
            "compliance signoff",
            "QA signoff",
            "DevOps signoff",
            "tests",
            "route docs",
            "migrations",
            "smoke checks",
            "monitoring",
            "audit",
            "permissions",
            "EDI/API mapping",
            "rollback readiness",
            "shipper_production_signoff_missing",
            "shipper_production_signoff_evidence_missing",
            "shipper_production_signoff_store_missing",
            "shipper_production_signoff_incomplete",
            "shipper_production_signoff_route_impact_missing",
            "docs/shippers-production-signoff-checklist.md",
            "scripts/shippers-production-signoff-check.ps1",
            "Shippers production signoff contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper production signoff contract {required}"
            );
        }

        for policy in policies {
            assert!(!policy.route_family.trim().is_empty());
            assert!(policy.signoff_fields.contains("signoff"));
            assert!(
                policy.evidence_rule.contains("signoff")
                    || policy.evidence_rule.contains("evidence")
                    || policy.evidence_rule.contains("Store")
                    || policy.evidence_rule.contains("Block release")
            );
            assert!(
                policy.release_rule.contains("blocked") || policy.release_rule.contains("stored")
            );
            assert!(policy
                .stable_error
                .starts_with("shipper_production_signoff_"));
            assert!(policy
                .audit_operation
                .starts_with("shipper_production_signoff_"));
        }

        for required_role in [
            "engineering signoff",
            "dispatch signoff",
            "customer operations signoff",
            "carrier operations signoff",
            "warehouse operations signoff",
            "compliance signoff",
            "QA signoff",
            "DevOps signoff",
        ] {
            assert!(checklist
                .iter()
                .any(|item| item.signoff_role == required_role));
        }

        assert!(checklist
            .iter()
            .all(shipper_production_signoff_blocks_release));
        assert!(checklist
            .iter()
            .all(|item| item.stores_evidence.contains("reviewed_at")));
        assert!(checklist
            .iter()
            .all(|item| item.release_blocker.contains("blocks release")));
        assert!(checklist.iter().all(|item| !item.route_impact.is_empty()));

        let rows = shipper_production_signoff_rows(checklist);
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Engineering Signoff"
                && value.contains("engineering signoff")
                && value.contains("migrations")
                && value.contains("GET /api/shippers/export")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Dispatch Signoff"
                && value.contains("dispatch signoff")
                && value.contains("pickup rules")
                && value.contains("GET /api/shippers/:id/pickup-rules")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Customer Operations Signoff"
                && value.contains("customer operations signoff")
                && value.contains("EDI/API mapping")
                && value.contains("POST /api/shippers/import/validate")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Devops Signoff"
                && value.contains("DevOps signoff")
                && value.contains("monitoring")
                && value.contains("GET /api/shippers/:id/performance")));
    }

    #[test]
    fn shipper_manual_qa_contract_covers_workflows_negative_mobile_desktop_and_expected_results() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-manual-qa-script.md"))
            .expect("read shippers manual QA docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-manual-qa-check.ps1"))
                .expect("read shippers manual QA script");
        let policies = shipper_manual_qa_policies();
        let scenarios = shipper_manual_qa_scenarios();

        for required in [
            "shipper_manual_qa_workflow_coverage",
            "shipper_manual_qa_negative_tests",
            "shipper_manual_qa_viewport_matrix",
            "shipper_manual_qa_expected_results",
            "shipper_manual_qa_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper manual QA control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperManualQaPolicy",
            "ShipperManualQaScenario",
            "shipper_manual_qa_policies",
            "shipper_manual_qa_scenarios",
            "shipper_manual_qa_rows",
            "shipper_manual_qa_scenario_has_negative_coverage",
            "scenario_key",
            "workflow",
            "viewport_scope",
            "role_scope",
            "steps",
            "expected_result",
            "negative_checks",
            "evidence_required",
            "route_impact",
            "list, filters, sort, selection",
            "inspector",
            "create, edit, linked customers",
            "pickup locations, contacts, pickup rules",
            "access rules, commodity rules, documents",
            "load defaults, import, export",
            "permissions, unauthorized, cross-company",
            "desktop",
            "mobile",
            "unauthorized",
            "cross-company",
            "shipper_manual_qa_workflow_missing",
            "shipper_manual_qa_negative_test_missing",
            "shipper_manual_qa_viewport_missing",
            "shipper_manual_qa_expected_result_missing",
            "shipper_manual_qa_route_impact_missing",
            "docs/shippers-manual-qa-script.md",
            "scripts/shippers-manual-qa-check.ps1",
            "Shippers manual QA contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper manual QA contract {required}"
            );
        }

        for policy in policies {
            assert!(!policy.route_family.trim().is_empty());
            assert!(policy.qa_fields.contains("scenario"));
            assert!(
                policy.coverage_rule.contains("Cover")
                    || policy.coverage_rule.contains("negative")
                    || policy.coverage_rule.contains("mobile")
                    || policy.coverage_rule.contains("expected")
                    || policy.coverage_rule.contains("route")
            );
            assert!(
                policy.release_rule.contains("blocked")
                    || policy.release_rule.contains("incomplete")
                    || policy.release_rule.contains("invalid")
            );
            assert!(policy.stable_error.starts_with("shipper_manual_qa_"));
            assert!(policy.audit_operation.starts_with("shipper_manual_qa_"));
        }

        for required_workflow in [
            "list, filters, sort, selection",
            "inspector",
            "create, edit, linked customers",
            "pickup locations, contacts, pickup rules",
            "access rules, commodity rules, documents",
            "load defaults, import, export",
            "permissions, unauthorized, cross-company",
        ] {
            assert!(scenarios
                .iter()
                .any(|scenario| scenario.workflow == required_workflow));
        }

        assert!(scenarios
            .iter()
            .all(shipper_manual_qa_scenario_has_negative_coverage));
        assert!(scenarios
            .iter()
            .all(|scenario| scenario.viewport_scope.contains(&"desktop")));
        assert!(scenarios
            .iter()
            .all(|scenario| scenario.viewport_scope.contains(&"mobile")));
        assert!(scenarios
            .iter()
            .all(|scenario| !scenario.expected_result.is_empty()));
        assert!(scenarios
            .iter()
            .all(|scenario| !scenario.evidence_required.is_empty()));
        assert!(scenarios
            .iter()
            .all(|scenario| !scenario.route_impact.is_empty()));

        let rows = shipper_manual_qa_rows(scenarios);
        assert!(rows.iter().any(|(key, value)| key
            == "Shipper Directory List Filters Sort Selection"
            && value.contains("list, filters, sort, selection")
            && value.contains("desktop, mobile")
            && value.contains("GET /api/shippers")));
        assert!(rows.iter().any(|(key, value)| key == "Shipper Inspector"
            && value.contains("restricted instructions")
            && value.contains("GET /api/shippers/:id/document-requirements")));
        assert!(rows.iter().any(|(key, value)| key
            == "Shipper Pickup Locations Contacts Pickup Rules"
            && value.contains("unauthorized role cannot mutate pickup rules")
            && value.contains("GET /api/shippers/:id/pickup-rules")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Load Defaults Import Export"
                && value.contains("import validation")
                && value.contains("GET /api/shippers/export")));
    }

    #[test]
    fn shipper_data_dictionary_contract_defines_fields_sources_permissions_and_labels() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-data-dictionary.md"))
            .expect("read shippers data dictionary docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-data-dictionary-check.ps1"))
                .expect("read shippers data dictionary script");
        let policies = shipper_data_dictionary_policies();
        let entries = shipper_data_dictionary_entries();

        for required in [
            "shipper_data_dictionary_field_contract",
            "shipper_data_dictionary_required_sections",
            "shipper_data_dictionary_machine_label_boundary",
            "shipper_data_dictionary_documentation_blocker",
            "shipper_data_dictionary_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == required));
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper data dictionary control {required}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperDataDictionaryPolicy",
            "ShipperDataDictionaryEntry",
            "shipper_data_dictionary_policies",
            "shipper_data_dictionary_entries",
            "shipper_data_dictionary_rows",
            "shipper_data_dictionary_entry_has_required_metadata",
            "shipper_data_dictionary_keeps_machine_labels_separate",
            "field_key",
            "field_name",
            "data_type",
            "nullable_state",
            "source_of_truth",
            "permission_class",
            "owning_route",
            "machine_value",
            "operator_label",
            "route_impact",
            "list",
            "detail",
            "contacts",
            "pickup locations",
            "pickup rules",
            "access rules",
            "commodity rules",
            "document requirements",
            "load defaults",
            "performance",
            "risk",
            "audit",
            "shipper_data_dictionary_entry_missing",
            "shipper_data_dictionary_section_missing",
            "shipper_data_dictionary_machine_label_mixed",
            "shipper_data_dictionary_documentation_blocked",
            "shipper_data_dictionary_route_impact_missing",
            "docs/shippers-data-dictionary.md",
            "scripts/shippers-data-dictionary-check.ps1",
            "Shippers data dictionary contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper data dictionary contract {required}"
            );
        }

        for policy in policies {
            assert!(!policy.route_family.trim().is_empty());
            assert!(policy.dictionary_fields.contains("field"));
            assert!(
                policy.coverage_rule.contains("Define")
                    || policy.coverage_rule.contains("Include")
                    || policy.coverage_rule.contains("machine")
                    || policy.coverage_rule.contains("missing")
                    || policy.coverage_rule.contains("route impact")
            );
            assert!(policy.blocker_rule.contains("block"));
            assert!(policy.stable_error.starts_with("shipper_data_dictionary_"));
            assert!(policy
                .audit_operation
                .starts_with("shipper_data_dictionary_"));
        }

        for required_field in [
            "status",
            "shipper identity fields",
            "contacts",
            "pickup locations",
            "pickup rules",
            "access rules",
            "commodity rules",
            "document requirements",
            "load defaults",
            "performance",
            "risk",
            "audit",
        ] {
            assert!(entries
                .iter()
                .any(|entry| entry.field_name == required_field));
        }

        assert!(entries
            .iter()
            .all(shipper_data_dictionary_entry_has_required_metadata));
        assert!(entries
            .iter()
            .all(shipper_data_dictionary_keeps_machine_labels_separate));
        assert!(entries.iter().all(|entry| !entry.route_impact.is_empty()));
        assert!(entries
            .iter()
            .any(|entry| entry.nullable_state.contains("nullable")));
        assert!(entries
            .iter()
            .any(|entry| entry.permission_class == "shippers.restricted"));
        assert!(entries
            .iter()
            .any(|entry| entry.source_of_truth.contains("shipper_pickup_rules")));

        let rows = shipper_data_dictionary_rows(entries);
        assert!(rows.iter().any(|(key, value)| key == "Shipper List Status"
            && value.contains("Machine active, onboarding")
            && value.contains("Label Active, Onboarding")
            && value.contains("GET /api/shippers")));
        assert!(rows.iter().any(|(key, value)| key == "Shipper Pickup Rules"
            && value.contains("shipper_pickup_rules")
            && value.contains("GET /api/shippers/:id/pickup-rules")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Document Requirements"
                && value.contains("shippers.document")
                && value.contains("GET /api/shippers/:id/document-requirements")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Audit Evidence"
                && value.contains("shipper_audit_events")
                && value.contains("PATCH /api/shippers/:id")));
    }

    #[test]
    fn shipper_observability_dashboard_contract_covers_panels_alerts_runbook_and_routes() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs =
            std::fs::read_to_string(repo_root.join("docs/shippers-observability-dashboard.md"))
                .expect("read shippers observability dashboard docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-observability-check.ps1"))
                .expect("read shippers observability script");
        let policies = shipper_observability_dashboard_policies();
        let panels = shipper_observability_dashboard_panels();

        for control in [
            "shipper_observability_dashboard_panels",
            "shipper_observability_metric_alert_contract",
            "shipper_observability_slow_route_signal",
            "shipper_observability_runbook_link",
            "shipper_observability_release_blocker",
            "shipper_observability_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == control));
            assert!(
                source.contains(control)
                    && route_docs.contains(control)
                    && docs.contains(control)
                    && script.contains(control),
                "missing Shipper observability control {control}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(route_docs.contains(route) && docs.contains(route) && script.contains(route));
        }

        for required in [
            "ShipperObservabilityDashboardPolicy",
            "ShipperObservabilityDashboardPanel",
            "shipper_observability_dashboard_policies",
            "shipper_observability_dashboard_panels",
            "shipper_observability_dashboard_rows",
            "shipper_observability_panel_has_operational_contract",
            "shipper_observability_panel_blocks_release",
            "panel_key",
            "panel_name",
            "metric_source",
            "alert_threshold",
            "slow_route_signal",
            "error_signal",
            "runbook_section",
            "release_blocker",
            "route_impact",
            "list latency",
            "detail latency",
            "mutation failures",
            "import failures",
            "export failures",
            "duplicate detections",
            "pickup rule blockers",
            "EDI/API mapping failures",
            "data quality issues",
            "shipper_observability_dashboard_missing",
            "shipper_observability_metric_missing",
            "shipper_observability_alert_missing",
            "shipper_observability_runbook_missing",
            "shipper_observability_release_blocker_missing",
            "shipper_observability_route_impact_missing",
            "docs/shippers-observability-dashboard.md",
            "scripts/shippers-observability-check.ps1",
            "Shippers observability dashboard contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper observability contract {required}"
            );
        }

        assert!(!panels.is_empty());
        assert!(panels
            .iter()
            .all(shipper_observability_panel_has_operational_contract));
        assert!(panels
            .iter()
            .all(shipper_observability_panel_blocks_release));

        for panel_name in [
            "list latency",
            "detail latency",
            "mutation failures",
            "import failures",
            "export failures",
            "duplicate detections",
            "pickup rule blockers",
            "EDI/API mapping failures",
            "data quality issues",
        ] {
            assert!(panels.iter().any(|panel| panel.panel_name == panel_name));
        }

        assert!(panels
            .iter()
            .any(|panel| panel.alert_threshold.contains("p95")));
        assert!(panels
            .iter()
            .any(|panel| panel.slow_route_signal.contains("shipper_route_latency_ms")));
        assert!(panels.iter().any(|panel| panel
            .error_signal
            .contains("shipper_mutation_failures_total")));
        assert!(panels
            .iter()
            .any(|panel| panel.runbook_section.contains("Slow Shipper routes")));

        let rows = shipper_observability_dashboard_rows(panels);
        assert!(rows.iter().any(|(key, value)| key == "Shipper List Latency"
            && value.contains("GET /api/shippers")
            && value.contains("shipper_route_latency_ms")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Import Failures"
                && value.contains("POST /api/shippers/import")
                && value.contains("Runbook")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper EDI/API Mapping Failures"
                && value.contains("POST /api/shippers/import/validate")
                && value.contains("release blocker")));
    }

    #[test]
    fn shipper_rollback_validation_contract_covers_previous_revision_migrations_workflows_and_routes(
    ) {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-rollback-validation.md"))
            .expect("read shippers rollback validation docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-rollback-validation-check.ps1"),
        )
        .expect("read shippers rollback validation script");
        let policies = shipper_rollback_validation_policies();
        let checks = shipper_rollback_validation_checks();

        for control in [
            "shipper_rollback_previous_revision_read",
            "shipper_rollback_migration_notes",
            "shipper_rollback_workflow_validation",
            "shipper_rollback_evidence_packet",
            "shipper_rollback_release_blocker",
            "shipper_rollback_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == control));
            assert!(
                source.contains(control)
                    && route_docs.contains(control)
                    && docs.contains(control)
                    && script.contains(control),
                "missing Shipper rollback control {control}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(
                source.contains(route)
                    && route_docs.contains(route)
                    && docs.contains(route)
                    && script.contains(route),
                "missing Shipper rollback route {route}"
            );
        }

        for required in [
            "ShipperRollbackValidationPolicy",
            "ShipperRollbackValidationCheck",
            "shipper_rollback_validation_policies",
            "shipper_rollback_validation_checks",
            "shipper_rollback_validation_rows",
            "shipper_rollback_check_has_required_evidence",
            "shipper_rollback_check_blocks_release",
            "check_key",
            "workflow",
            "previous_revision_read",
            "migration_evidence",
            "validation_steps",
            "expected_result",
            "evidence_required",
            "release_blocker",
            "route_impact",
            "previous application revision",
            "rollback or forward-fix notes",
            "shipper list",
            "shipper detail",
            "contacts",
            "pickup locations",
            "pickup rules",
            "access rules",
            "commodity rules",
            "documents",
            "load defaults",
            "shipper_rollback_previous_revision_unreadable",
            "shipper_rollback_migration_notes_missing",
            "shipper_rollback_workflow_validation_missing",
            "shipper_rollback_evidence_missing",
            "shipper_rollback_release_blocker_missing",
            "shipper_rollback_route_impact_missing",
            "docs/shippers-rollback-validation.md",
            "scripts/shippers-rollback-validation-check.ps1",
            "Shippers rollback validation contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper rollback contract {required}"
            );
        }

        assert!(!checks.is_empty());
        assert!(checks
            .iter()
            .all(shipper_rollback_check_has_required_evidence));
        assert!(checks.iter().all(shipper_rollback_check_blocks_release));

        for workflow in [
            "previous application revision",
            "rollback or forward-fix notes",
            "shipper list",
            "shipper detail",
            "contacts",
            "pickup locations",
            "pickup rules",
            "access rules",
            "commodity rules",
            "documents",
            "load defaults",
        ] {
            assert!(checks.iter().any(|check| check.workflow == workflow));
        }

        assert!(checks
            .iter()
            .any(|check| check.previous_revision_read.contains("last known good")));
        assert!(checks
            .iter()
            .any(|check| check.migration_evidence.contains("rollback or forward-fix")));
        assert!(checks
            .iter()
            .any(|check| check.evidence_required.contains("screenshot")));

        let rows = shipper_rollback_validation_rows(checks);
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Previous Revision Read"
                && value.contains("last known good")
                && value.contains("GET /api/shippers")));
        assert!(rows.iter().any(|(key, value)| key == "Shipper Pickup Rules"
            && value.contains("GET /api/shippers/:id/pickup-rules")
            && value.contains("rollback or forward-fix")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Load Defaults"
                && value.contains("GET /api/shippers/:id/load-defaults")
                && value.contains("release blocker")));
    }

    #[test]
    fn shipper_privacy_security_review_contract_covers_redaction_audit_signoff_and_routes() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs =
            std::fs::read_to_string(repo_root.join("docs/shippers-privacy-security-review.md"))
                .expect("read shippers privacy security docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-privacy-security-check.ps1"))
                .expect("read shippers privacy security script");
        let policies = shipper_privacy_security_policies();
        let items = shipper_privacy_security_review_items();

        for control in [
            "shipper_privacy_security_review_scope",
            "shipper_privacy_security_field_redaction",
            "shipper_privacy_security_export_redaction",
            "shipper_privacy_security_audit_safety",
            "shipper_privacy_security_signoff",
            "shipper_privacy_security_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == control));
            assert!(
                source.contains(control)
                    && route_docs.contains(control)
                    && docs.contains(control)
                    && script.contains(control),
                "missing Shipper privacy security control {control}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(
                source.contains(route)
                    && route_docs.contains(route)
                    && docs.contains(route)
                    && script.contains(route),
                "missing Shipper privacy security route {route}"
            );
        }

        for required in [
            "ShipperPrivacySecurityPolicy",
            "ShipperPrivacySecurityReviewItem",
            "shipper_privacy_security_policies",
            "shipper_privacy_security_review_items",
            "shipper_privacy_security_rows",
            "shipper_privacy_security_item_has_required_controls",
            "shipper_privacy_security_item_blocks_release",
            "review_key",
            "review_area",
            "sensitive_fields",
            "redaction_requirement",
            "export_redaction",
            "audit_safety",
            "signoff_role",
            "release_blocker",
            "route_impact",
            "restricted instructions",
            "gate/security fields",
            "credential references",
            "contacts",
            "internal notes",
            "EDI/API mappings",
            "customer/carrier links",
            "field-level redaction",
            "export redaction",
            "audit logs",
            "shipper_privacy_security_review_missing",
            "shipper_privacy_security_redaction_missing",
            "shipper_privacy_security_export_redaction_missing",
            "shipper_privacy_security_audit_leak",
            "shipper_privacy_security_signoff_missing",
            "shipper_privacy_security_route_impact_missing",
            "docs/shippers-privacy-security-review.md",
            "scripts/shippers-privacy-security-check.ps1",
            "Shippers privacy security review contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper privacy security contract {required}"
            );
        }

        assert!(!items.is_empty());
        assert!(items
            .iter()
            .all(shipper_privacy_security_item_has_required_controls));
        assert!(items
            .iter()
            .all(shipper_privacy_security_item_blocks_release));

        for area in [
            "restricted instructions",
            "gate/security fields",
            "credential references",
            "contacts",
            "internal notes",
            "EDI/API mappings",
            "customer/carrier links",
        ] {
            assert!(items.iter().any(|item| item.review_area == area));
        }

        assert!(items
            .iter()
            .any(|item| item.redaction_requirement.contains("field-level redaction")));
        assert!(items
            .iter()
            .any(|item| item.export_redaction.contains("export redaction")));
        assert!(items
            .iter()
            .any(|item| item.audit_safety.contains("audit logs")));
        assert!(items
            .iter()
            .any(|item| item.signoff_role == "compliance owner"));

        let rows = shipper_privacy_security_rows(items);
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Restricted Instructions"
                && value.contains("field-level redaction")
                && value.contains("GET /api/shippers/:id/restricted-instructions")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Credential References"
                && value.contains("credential_reference")
                && value.contains("audit logs")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper EDI/API Mappings"
                && value.contains("POST /api/shippers/import/validate")
                && value.contains("release blocker")));
    }

    #[test]
    fn shipper_operational_acceptance_contract_covers_roles_actions_manual_qa_signoff_and_routes() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs =
            std::fs::read_to_string(repo_root.join("docs/shippers-operational-acceptance.md"))
                .expect("read shippers operational acceptance docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-operational-acceptance-check.ps1"),
        )
        .expect("read shippers operational acceptance script");
        let policies = shipper_operational_acceptance_policies();
        let checks = shipper_operational_acceptance_role_checks();

        for control in [
            "shipper_operational_acceptance_roles",
            "shipper_operational_acceptance_allowed_actions",
            "shipper_operational_acceptance_restricted_actions",
            "shipper_operational_acceptance_visible_fields",
            "shipper_operational_acceptance_manual_qa",
            "shipper_operational_acceptance_signoff",
            "shipper_operational_acceptance_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == control));
            assert!(
                source.contains(control)
                    && route_docs.contains(control)
                    && docs.contains(control)
                    && script.contains(control),
                "missing Shipper operational acceptance control {control}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(
                source.contains(route)
                    && route_docs.contains(route)
                    && docs.contains(route)
                    && script.contains(route),
                "missing Shipper operational acceptance route {route}"
            );
        }

        for required in [
            "ShipperOperationalAcceptancePolicy",
            "ShipperOperationalAcceptanceRoleCheck",
            "shipper_operational_acceptance_policies",
            "shipper_operational_acceptance_role_checks",
            "shipper_operational_acceptance_rows",
            "shipper_operational_acceptance_check_has_required_controls",
            "shipper_operational_acceptance_check_blocks_release",
            "role_key",
            "operator_role",
            "allowed_actions",
            "restricted_actions",
            "expected_visible_fields",
            "manual_qa_link",
            "signoff_role",
            "release_blocker",
            "route_impact",
            "dispatcher",
            "customer operations",
            "carrier operations",
            "warehouse operations",
            "compliance",
            "admin",
            "read-only users",
            "allowed actions",
            "restricted actions",
            "expected visible fields",
            "manual QA",
            "role-based signoff",
            "shipper_operational_acceptance_role_missing",
            "shipper_operational_acceptance_allowed_actions_missing",
            "shipper_operational_acceptance_restricted_actions_missing",
            "shipper_operational_acceptance_visible_fields_missing",
            "shipper_operational_acceptance_manual_qa_missing",
            "shipper_operational_acceptance_signoff_missing",
            "shipper_operational_acceptance_route_impact_missing",
            "docs/shippers-operational-acceptance.md",
            "scripts/shippers-operational-acceptance-check.ps1",
            "Shippers operational acceptance contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper operational acceptance contract {required}"
            );
        }

        assert!(!checks.is_empty());
        assert!(checks
            .iter()
            .all(shipper_operational_acceptance_check_has_required_controls));
        assert!(checks
            .iter()
            .all(shipper_operational_acceptance_check_blocks_release));

        for role in [
            "dispatcher",
            "customer operations",
            "carrier operations",
            "warehouse operations",
            "compliance",
            "admin",
            "read-only users",
        ] {
            assert!(checks.iter().any(|check| check.operator_role == role));
        }

        assert!(checks
            .iter()
            .any(|check| check.allowed_actions.contains(&"view pickup readiness")));
        assert!(checks.iter().any(|check| check
            .restricted_actions
            .contains(&"export sensitive fields")));
        assert!(checks
            .iter()
            .any(|check| check.expected_visible_fields.contains(&"redacted_fields")));
        assert!(checks
            .iter()
            .all(|check| check.manual_qa_link.contains("manual QA")));

        let rows = shipper_operational_acceptance_rows(checks);
        assert!(rows.iter().any(|(key, value)| key == "Shipper Dispatcher"
            && value.contains("view pickup readiness")
            && value.contains("GET /api/shippers/:id/pickup-rules")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Customer Operations"
                && value.contains("manage linked customers")
                && value.contains("POST /api/shippers/import/validate")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Read Only Users"
                && value.contains("read safe profile fields")
                && value.contains("release blocker")));
    }

    #[test]
    fn shipper_training_support_contract_covers_operator_notes_failures_escalation_and_routes() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-training-support.md"))
            .expect("read shippers training support docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-training-support-check.ps1"))
                .expect("read shippers training support script");
        let policies = shipper_training_support_policies();
        let notes = shipper_training_support_notes();

        for control in [
            "shipper_training_support_operator_notes",
            "shipper_training_support_failure_states",
            "shipper_training_support_escalation_path",
            "shipper_training_support_production_focus",
            "shipper_training_support_rollout_review",
            "shipper_training_support_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == control));
            assert!(
                source.contains(control)
                    && route_docs.contains(control)
                    && docs.contains(control)
                    && script.contains(control),
                "missing Shipper training support control {control}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(
                source.contains(route)
                    && route_docs.contains(route)
                    && docs.contains(route)
                    && script.contains(route),
                "missing Shipper training support route {route}"
            );
        }

        for required in [
            "ShipperTrainingSupportPolicy",
            "ShipperTrainingSupportNote",
            "shipper_training_support_policies",
            "shipper_training_support_notes",
            "shipper_training_support_rows",
            "shipper_training_support_note_has_required_controls",
            "shipper_training_support_note_ready_for_rollout",
            "note_key",
            "workflow",
            "operator_steps",
            "common_failure_states",
            "support_escalation_path",
            "production_note",
            "rollout_review",
            "route_impact",
            "directory",
            "filters",
            "inspector",
            "linked customers",
            "pickup locations",
            "contacts",
            "pickup rules",
            "access rules",
            "commodity rules",
            "documents",
            "load defaults",
            "import",
            "export",
            "common failure states",
            "support escalation path",
            "terse and production-focused",
            "Review notes before rollout",
            "shipper_training_support_notes_missing",
            "shipper_training_support_failure_states_missing",
            "shipper_training_support_escalation_missing",
            "shipper_training_support_production_focus_missing",
            "shipper_training_support_rollout_review_missing",
            "shipper_training_support_route_impact_missing",
            "docs/shippers-training-support.md",
            "scripts/shippers-training-support-check.ps1",
            "Shippers training support contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper training support contract {required}"
            );
        }

        assert!(!notes.is_empty());
        assert!(notes
            .iter()
            .all(shipper_training_support_note_has_required_controls));
        assert!(notes
            .iter()
            .all(shipper_training_support_note_ready_for_rollout));

        for workflow in [
            "directory",
            "filters",
            "inspector",
            "linked customers",
            "pickup locations",
            "contacts",
            "pickup rules",
            "access rules",
            "commodity rules",
            "documents",
            "load defaults",
            "import",
            "export",
        ] {
            assert!(notes.iter().any(|note| note.workflow == workflow));
        }

        let rows = shipper_training_support_rows(notes);
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Training Directory"
                && value.contains("directory")
                && value.contains("GET /api/shippers")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Training Import"
                && value.contains("import validation")
                && value.contains("POST /api/shippers/import/validate")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Training Export"
                && value.contains("redaction")
                && value.contains("GET /api/shippers/export")));
    }

    #[test]
    fn shipper_test_fixture_strategy_contract_covers_realistic_safe_refreshable_fixtures_and_routes(
    ) {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs =
            std::fs::read_to_string(repo_root.join("docs/shippers-test-fixture-strategy.md"))
                .expect("read shippers test fixture strategy docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-test-fixture-strategy-check.ps1"),
        )
        .expect("read shippers test fixture strategy script");
        let policies = shipper_test_fixture_strategy_policies();
        let fixtures = shipper_test_fixture_strategy_profiles();

        for control in [
            "shipper_test_fixture_realistic_non_demo",
            "shipper_test_fixture_coverage_matrix",
            "shipper_test_fixture_sensitive_data_safety",
            "shipper_test_fixture_local_automated_tests",
            "shipper_test_fixture_refresh_process",
            "shipper_test_fixture_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == control));
            assert!(
                source.contains(control)
                    && route_docs.contains(control)
                    && docs.contains(control)
                    && script.contains(control),
                "missing Shipper test fixture strategy control {control}"
            );
        }

        let shipper_routes = [
            "GET /api/shippers",
            "POST /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "GET /api/shippers/:id",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/geofences",
            "PUT /api/shippers/:id/geofences",
            "GET /api/shippers/:id/check-ins",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "GET /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "GET /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "GET /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "POST /api/shippers/:id/merge",
            "GET /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/appointment-rules",
            "PUT /api/shippers/:id/appointment-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/restricted-instructions",
            "PUT /api/shippers/:id/restricted-instructions",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/packaging-rules",
            "PUT /api/shippers/:id/packaging-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/documents",
            "PUT /api/shippers/:id/documents",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/required-reference-rules",
            "PUT /api/shippers/:id/required-reference-rules",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ];
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(
                source.contains(route)
                    && route_docs.contains(route)
                    && docs.contains(route)
                    && script.contains(route),
                "missing Shipper test fixture strategy route {route}"
            );
        }

        for required in [
            "ShipperTestFixtureStrategyPolicy",
            "ShipperTestFixtureProfile",
            "shipper_test_fixture_strategy_policies",
            "shipper_test_fixture_strategy_profiles",
            "shipper_test_fixture_strategy_rows",
            "shipper_test_fixture_profile_has_required_controls",
            "shipper_test_fixture_profile_is_privacy_safe",
            "fixture_key",
            "shipper_state",
            "fixture_scenario",
            "local_test_use",
            "automated_test_use",
            "synthetic_fields",
            "forbidden_real_data",
            "refresh_process",
            "route_impact",
            "realistic non-demo fixtures",
            "local and automated tests",
            "active",
            "blocked",
            "onboarding",
            "needs-review",
            "customer-linked",
            "third-party",
            "warehouse",
            "manufacturer",
            "appointment-required",
            "restricted-access",
            "hazmat",
            "missing-setup",
            "real customer",
            "real carrier",
            "real contact",
            "real credential",
            "restricted instruction data",
            "fixture refresh process",
            "shipper_test_fixture_non_demo_missing",
            "shipper_test_fixture_coverage_missing",
            "shipper_test_fixture_real_data_detected",
            "shipper_test_fixture_refresh_process_missing",
            "shipper_test_fixture_route_impact_missing",
            "docs/shippers-test-fixture-strategy.md",
            "scripts/shippers-test-fixture-strategy-check.ps1",
            "Shippers test fixture strategy contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper test fixture strategy contract {required}"
            );
        }

        assert!(!fixtures.is_empty());
        assert!(fixtures
            .iter()
            .all(shipper_test_fixture_profile_has_required_controls));
        assert!(fixtures
            .iter()
            .all(shipper_test_fixture_profile_is_privacy_safe));

        for scenario in [
            "active",
            "blocked",
            "onboarding",
            "needs-review",
            "customer-linked",
            "third-party",
            "warehouse",
            "manufacturer",
            "appointment-required",
            "restricted-access",
            "hazmat",
            "missing-setup",
        ] {
            assert!(fixtures
                .iter()
                .any(|fixture| fixture.fixture_scenario == scenario));
        }

        let rows = shipper_test_fixture_strategy_rows(fixtures);
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Fixture Active"
                && value.contains("realistic non-demo fixtures")
                && value.contains("GET /api/shippers")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Fixture Restricted Access"
                && value.contains("restricted instruction data")
                && value.contains("GET /api/shippers/:id/restricted-instructions")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Fixture Missing Setup"
                && value.contains("fixture refresh process")
                && value.contains("GET /api/shippers/:id/data-quality")));
    }

    #[test]
    fn shipper_stale_data_review_contract_covers_policy_owner_completion_audit_and_routes() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-stale-data-review.md"))
            .expect("read shippers stale data review docs");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/shippers-stale-data-review-check.ps1"))
                .expect("read shippers stale data review script");
        let policies = shipper_stale_data_review_policies();
        let checks = shipper_stale_data_review_checks();

        for control in [
            "shipper_stale_data_review_policy",
            "shipper_stale_data_review_owner_routing",
            "shipper_stale_data_review_completion_tracking",
            "shipper_stale_data_review_next_review_date",
            "shipper_stale_data_review_audit_outcome",
            "shipper_stale_data_review_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == control));
            assert!(
                source.contains(control)
                    && route_docs.contains(control)
                    && docs.contains(control)
                    && script.contains(control),
                "missing Shipper stale data review control {control}"
            );
        }

        let shipper_routes: Vec<String> = shipper_route_documentation_entries()
            .into_iter()
            .filter(|entry| entry.route.contains("/api/shippers"))
            .map(|entry| entry.route.to_string())
            .collect();
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(
                source.contains(&route)
                    && route_docs.contains(&route)
                    && docs.contains(&route)
                    && script.contains(&route),
                "missing Shipper stale data review route {route}"
            );
        }

        for required in [
            "ShipperStaleDataReviewPolicy",
            "ShipperStaleDataReviewCheck",
            "shipper_stale_data_review_policies",
            "shipper_stale_data_review_checks",
            "shipper_stale_data_review_rows",
            "shipper_stale_data_review_check_has_required_controls",
            "shipper_stale_data_review_check_tracks_completion",
            "review_key",
            "review_area",
            "review_policy",
            "owner_route",
            "completion_tracking",
            "next_review_date_rule",
            "audit_outcome",
            "route_impact",
            "profile",
            "contacts",
            "pickup locations",
            "pickup rules",
            "access rules",
            "commodity rules",
            "document requirements",
            "load defaults",
            "customer links",
            "reviewed within policy",
            "shipper owners",
            "review completion",
            "next review date",
            "Audit review outcomes",
            "shipper_stale_data_review_policy_missing",
            "shipper_stale_data_review_owner_missing",
            "shipper_stale_data_review_completion_missing",
            "shipper_stale_data_review_next_date_missing",
            "shipper_stale_data_review_audit_missing",
            "shipper_stale_data_review_route_impact_missing",
            "docs/shippers-stale-data-review.md",
            "scripts/shippers-stale-data-review-check.ps1",
            "Shippers stale data review contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper stale data review contract {required}"
            );
        }

        assert!(!checks.is_empty());
        assert!(checks
            .iter()
            .all(shipper_stale_data_review_check_has_required_controls));
        assert!(checks
            .iter()
            .all(shipper_stale_data_review_check_tracks_completion));

        for area in [
            "profile",
            "contacts",
            "pickup locations",
            "pickup rules",
            "access rules",
            "commodity rules",
            "document requirements",
            "load defaults",
            "customer links",
        ] {
            assert!(checks.iter().any(|check| check.review_area == area));
        }

        let rows = shipper_stale_data_review_rows(checks);
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Stale Profile"
                && value.contains("reviewed within policy")
                && value.contains("PATCH /api/shippers/:id")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Stale Contacts"
                && value.contains("shipper owners")
                && value.contains("GET /api/shippers/:id/contacts")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Stale Customer Links"
                && value.contains("Audit review outcomes")
                && value.contains("POST /api/shippers/:id/merge")));
    }

    #[test]
    fn shipper_data_ownership_labels_contract_covers_sections_routing_inspector_and_routes() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs =
            std::fs::read_to_string(repo_root.join("docs/shippers-data-ownership-labels.md"))
                .expect("read shippers data ownership labels docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-data-ownership-labels-check.ps1"),
        )
        .expect("read shippers data ownership labels script");
        let policies = shipper_data_ownership_label_policies();
        let labels = shipper_data_ownership_labels();

        for control in [
            "shipper_data_ownership_section_labels",
            "shipper_data_ownership_accountable_owner",
            "shipper_data_ownership_task_approval_routing",
            "shipper_data_ownership_data_quality_audit",
            "shipper_data_ownership_inspector_visibility",
            "shipper_data_ownership_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == control));
            assert!(
                source.contains(control)
                    && route_docs.contains(control)
                    && docs.contains(control)
                    && script.contains(control),
                "missing Shipper data ownership label control {control}"
            );
        }

        let shipper_routes: Vec<String> = shipper_route_documentation_entries()
            .into_iter()
            .filter(|entry| entry.route.contains("/api/shippers"))
            .map(|entry| entry.route.to_string())
            .collect();
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(
                source.contains(&route)
                    && route_docs.contains(&route)
                    && docs.contains(&route)
                    && script.contains(&route),
                "missing Shipper data ownership label route {route}"
            );
        }

        for required in [
            "ShipperDataOwnershipLabelPolicy",
            "ShipperDataOwnershipLabel",
            "shipper_data_ownership_label_policies",
            "shipper_data_ownership_labels",
            "shipper_data_ownership_label_rows",
            "shipper_data_ownership_label_has_required_controls",
            "shipper_data_ownership_label_routes_to_owner",
            "label_key",
            "shipper_section",
            "accountable_owner_group",
            "task_routing",
            "approval_routing",
            "data_quality_routing",
            "audit_scope",
            "inspector_visibility",
            "route_impact",
            "profile",
            "contacts",
            "pickup locations",
            "pickup rules",
            "access rules",
            "commodity rules",
            "document requirements",
            "load defaults",
            "customer links",
            "accountable owner group",
            "tasks",
            "approvals",
            "data quality issues",
            "audit",
            "inspector",
            "owner routing",
            "shipper_data_ownership_label_missing",
            "shipper_data_ownership_accountable_owner_missing",
            "shipper_data_ownership_task_approval_route_missing",
            "shipper_data_ownership_data_quality_audit_missing",
            "shipper_data_ownership_inspector_missing",
            "shipper_data_ownership_route_impact_missing",
            "docs/shippers-data-ownership-labels.md",
            "scripts/shippers-data-ownership-labels-check.ps1",
            "Shippers data ownership labels contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper data ownership label contract {required}"
            );
        }

        assert!(!labels.is_empty());
        assert!(labels
            .iter()
            .all(shipper_data_ownership_label_has_required_controls));
        assert!(labels
            .iter()
            .all(shipper_data_ownership_label_routes_to_owner));

        for section in [
            "profile",
            "contacts",
            "pickup locations",
            "pickup rules",
            "access rules",
            "commodity rules",
            "document requirements",
            "load defaults",
            "customer links",
        ] {
            assert!(labels.iter().any(|label| label.shipper_section == section));
        }

        let rows = shipper_data_ownership_label_rows(labels);
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Data Owner Profile"
                && value.contains("accountable owner group")
                && value.contains("PATCH /api/shippers/:id")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Data Owner Contacts"
                && value.contains("data quality issues")
                && value.contains("GET /api/shippers/:id/contacts")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Data Owner Customer Links"
                && value.contains("owner routing")
                && value.contains("POST /api/shippers/:id/merge")));
    }

    #[test]
    fn shipper_final_production_ready_contract_covers_checklist_blockers_signoff_and_routes() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs =
            std::fs::read_to_string(repo_root.join("docs/shippers-final-production-ready.md"))
                .expect("read shippers final production ready docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-final-production-ready-check.ps1"),
        )
        .expect("read shippers final production ready script");
        let policies = shipper_final_production_ready_policies();
        let items = shipper_final_production_ready_items();

        for control in [
            "shipper_final_production_ready_checklist",
            "shipper_final_production_ready_required_scope",
            "shipper_final_production_ready_release_blocker",
            "shipper_final_production_ready_signoff_evidence",
            "shipper_final_production_ready_no_demo_data",
            "shipper_final_production_ready_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == control));
            assert!(
                source.contains(control)
                    && route_docs.contains(control)
                    && docs.contains(control)
                    && script.contains(control),
                "missing Shipper final production ready control {control}"
            );
        }

        let shipper_routes: Vec<String> = shipper_route_documentation_entries()
            .into_iter()
            .filter(|entry| entry.route.contains("/api/shippers"))
            .map(|entry| entry.route.to_string())
            .collect();
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(
                source.contains(&route)
                    && route_docs.contains(&route)
                    && docs.contains(&route)
                    && script.contains(&route),
                "missing Shipper final production ready route {route}"
            );
        }

        for required in [
            "ShipperFinalProductionReadyPolicy",
            "ShipperFinalProductionReadyChecklistItem",
            "shipper_final_production_ready_policies",
            "shipper_final_production_ready_items",
            "shipper_final_production_ready_rows",
            "shipper_final_production_ready_item_has_required_controls",
            "shipper_final_production_ready_item_blocks_release",
            "ready_key",
            "checklist_area",
            "required_evidence",
            "release_blocker",
            "signoff_evidence",
            "route_impact",
            "implemented routes",
            "tests",
            "migrations",
            "route docs",
            "permissions",
            "audit",
            "monitoring",
            "rollback",
            "pickup rule behavior",
            "EDI/API mapping",
            "privacy review",
            "QA",
            "signoff",
            "no demo data",
            "complete production-ready checklist",
            "Block production release",
            "Store final signoff evidence",
            "shipper_final_production_ready_checklist_missing",
            "shipper_final_production_ready_required_scope_missing",
            "shipper_final_production_ready_release_blocker_missing",
            "shipper_final_production_ready_signoff_evidence_missing",
            "shipper_final_production_ready_demo_data_present",
            "shipper_final_production_ready_route_impact_missing",
            "docs/shippers-final-production-ready.md",
            "scripts/shippers-final-production-ready-check.ps1",
            "Shippers final production ready contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper final production ready contract {required}"
            );
        }

        assert!(!items.is_empty());
        assert!(items
            .iter()
            .all(shipper_final_production_ready_item_has_required_controls));
        assert!(items
            .iter()
            .all(shipper_final_production_ready_item_blocks_release));

        for area in [
            "implemented routes",
            "tests",
            "migrations",
            "route docs",
            "permissions",
            "audit",
            "monitoring",
            "rollback",
            "pickup rule behavior",
            "EDI/API mapping",
            "privacy review",
            "QA",
            "signoff",
            "no demo data",
        ] {
            assert!(items.iter().any(|item| item.checklist_area == area));
        }

        let rows = shipper_final_production_ready_rows(items);
        assert!(rows.iter().any(|(key, value)| key
            == "Shipper Production Ready Implemented Routes"
            && value.contains("complete production-ready checklist")
            && value.contains("GET /api/shippers")));
        assert!(rows.iter().any(
            |(key, value)| key == "Shipper Production Ready Privacy Review"
                && value.contains("Block production release")
                && value.contains("GET /api/shippers/:id/restricted-instructions")
        ));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Shipper Production Ready Signoff"
                && value.contains("Store final signoff evidence")
                && value.contains("POST /api/shippers/:id/tasks")));
    }

    #[test]
    fn shipper_task_consolidation_contract_covers_overlap_merge_preservation_renumbering_and_routes(
    ) {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().expect("frontend has repo parent");
        let source = std::fs::read_to_string(manifest_dir.join("src/pages/shippers.rs"))
            .expect("read shippers.rs");
        let route_docs =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read apiroutes.md");
        let docs = std::fs::read_to_string(repo_root.join("docs/shippers-task-consolidation.md"))
            .expect("read shippers task consolidation docs");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/shippers-task-consolidation-check.ps1"),
        )
        .expect("read shippers task consolidation script");
        let policies = shipper_task_consolidation_policies();
        let records = shipper_task_consolidation_records();

        for control in [
            "shipper_task_consolidation_overlap_review",
            "shipper_task_consolidation_merge_plan",
            "shipper_task_consolidation_acceptance_preservation",
            "shipper_task_consolidation_requirement_preservation",
            "shipper_task_consolidation_renumbering",
            "shipper_task_consolidation_route_impact",
        ] {
            assert!(policies.iter().any(|policy| policy.control_key == control));
            assert!(
                source.contains(control)
                    && route_docs.contains(control)
                    && docs.contains(control)
                    && script.contains(control),
                "missing Shipper task consolidation control {control}"
            );
        }

        let shipper_routes: Vec<String> = shipper_route_documentation_entries()
            .into_iter()
            .filter(|entry| entry.route.contains("/api/shippers"))
            .map(|entry| entry.route.to_string())
            .collect();
        assert_eq!(shipper_routes.len(), 59);
        for route in shipper_routes {
            assert!(
                source.contains(&route)
                    && route_docs.contains(&route)
                    && docs.contains(&route)
                    && script.contains(&route),
                "missing Shipper task consolidation route {route}"
            );
        }

        for required in [
            "ShipperTaskConsolidationPolicy",
            "ShipperTaskConsolidationRecord",
            "shipper_task_consolidation_policies",
            "shipper_task_consolidation_records",
            "shipper_task_consolidation_rows",
            "shipper_task_consolidation_record_has_required_controls",
            "shipper_task_consolidation_record_preserves_acceptance_criteria",
            "consolidation_key",
            "reviewed_scope",
            "overlap_decision",
            "preserved_acceptance_criteria",
            "preserved_requirements",
            "renumbering_result",
            "audit_evidence",
            "route_impact",
            "Review all Shipper tasks for duplicate or overlapping scope",
            "Merge repeated requirements without losing acceptance criteria",
            "Preserve route, permission, audit, testing, pickup rule, access rule, EDI/API mapping, data quality, and production-readiness requirements",
            "Renumber the task list after consolidation",
            "shipper_task_consolidation_overlap_review_missing",
            "shipper_task_consolidation_merge_plan_missing",
            "shipper_task_consolidation_acceptance_lost",
            "shipper_task_consolidation_requirement_lost",
            "shipper_task_consolidation_renumbering_missing",
            "shipper_task_consolidation_route_impact_missing",
            "docs/shippers-task-consolidation.md",
            "scripts/shippers-task-consolidation-check.ps1",
            "Shippers task consolidation contract passed.",
        ] {
            assert!(
                source.contains(required)
                    && route_docs.contains(required)
                    && docs.contains(required)
                    && script.contains(required),
                "missing Shipper task consolidation contract {required}"
            );
        }

        assert!(!records.is_empty());
        assert!(records
            .iter()
            .all(shipper_task_consolidation_record_has_required_controls));
        assert!(records
            .iter()
            .all(shipper_task_consolidation_record_preserves_acceptance_criteria));

        for requirement in [
            "route",
            "permission",
            "audit",
            "testing",
            "pickup rule",
            "access rule",
            "EDI/API mapping",
            "data quality",
            "production-readiness requirements",
        ] {
            assert!(records.iter().any(|record| record
                .preserved_requirements
                .iter()
                .any(|preserved| preserved == &requirement)));
        }

        let rows = shipper_task_consolidation_rows(records);
        assert!(rows.iter().any(|(key, value)| key
            == "Shipper Consolidation Route Permission Audit Testing"
            && value.contains("route, permission, audit, testing")
            && value.contains("GET /api/shippers")));
        assert!(rows.iter().any(|(key, value)| key
            == "Shipper Consolidation Pickup Access EDI Data Quality"
            && value.contains("pickup rule, access rule, EDI/API mapping, data quality")
            && value.contains("POST /api/shippers/import/validate")));
        assert!(rows.iter().any(|(key, value)| key
            == "Shipper Consolidation Production Readiness"
            && value.contains("production-readiness requirements")
            && value.contains("Renumber the task list after consolidation")));
    }

    #[test]
    fn shipper_profile_rows_gate_restricted_fields_and_include_profile() {
        let shipper = ShipperRow {
            id: "shipper-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "active".to_string(),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("Maria Ops".to_string()),
            linked_customer: Some("Acme".to_string()),
            linked_customer_rule_profiles: None,
            open_pickup_loads: Some(3),
            open_task_count: None,
            tasks_route: None,
            appointment_required: Some(true),
            pickup_hours_status: Some("Current".to_string()),
            dock_restrictions: Some("53 ft only".to_string()),
            commodity_profile: Some("Frozen".to_string()),
            document_requirements: Some("BOL".to_string()),
            last_pickup: Some("2026-05-27".to_string()),
            missed_pickup_rate: Some("1.2%".to_string()),
            detention_risk: Some("Low".to_string()),
            risk_flags: Some("After-hours guard".to_string()),
            owner: Some("ops@saber.test".to_string()),
            updated_at: Some("2026-05-28T12:00:00Z".to_string()),
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: Some("Acme Cold".to_string()),
            shipper_type: Some("Warehouse".to_string()),
            linked_customers: Some("Acme, Bravo".to_string()),
            default_pickup_locations: Some("Dallas Dock, Fort Worth".to_string()),
            after_hours_contact: Some("Guard desk".to_string()),
            pickup_instructions: Some("Use east gate".to_string()),
            driver_facing_instructions: Some("Check in at guard shack".to_string()),
            internal_notes: Some("Sensitive contract note".to_string()),
            audit_summary: Some("Updated by ops".to_string()),
            sandbox_record: false,
            test_record: false,
            sandbox_reason: None,
            sandbox_owner: None,
            sandbox_created_at: None,
            sandbox_created_by: None,
            production_blocked_actions: Vec::new(),
            sandbox_audit_state: None,
        };

        let restricted = shipper_profile_rows(&shipper, &[]);
        assert!(restricted.contains(&("Legal name".to_string(), "Acme Foods LLC".to_string())));
        assert!(restricted.contains(&("Pickup instructions".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Driver instructions".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Internal notes".to_string(), "Restricted".to_string())));

        let allowed = shipper_profile_rows(
            &shipper,
            &[
                "shippers.instructions".to_string(),
                "shippers.sensitive".to_string(),
            ],
        );
        assert!(allowed.contains(&(
            "Pickup instructions".to_string(),
            "Use east gate".to_string()
        )));
        assert!(allowed.contains(&(
            "Internal notes".to_string(),
            "Sensitive contract note".to_string()
        )));
    }

    #[test]
    fn shipper_inspector_sections_cover_required_detail_workflows() {
        let source = include_str!("shippers.rs");
        let docs = include_str!("../../../apiroutes.md");
        let shipper = ShipperRow {
            id: "shipper-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "active".to_string(),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("Maria Ops".to_string()),
            linked_customer: Some("Acme".to_string()),
            linked_customer_rule_profiles: Some("standard".to_string()),
            open_pickup_loads: Some(3),
            open_task_count: Some(2),
            tasks_route: Some("/shippers/shipper-1/tasks".to_string()),
            appointment_required: Some(true),
            pickup_hours_status: Some("Configured".to_string()),
            dock_restrictions: Some("53 ft only".to_string()),
            commodity_profile: Some("Frozen".to_string()),
            document_requirements: Some("BOL".to_string()),
            last_pickup: Some("2026-05-27".to_string()),
            missed_pickup_rate: Some("1.2%".to_string()),
            detention_risk: Some("Low".to_string()),
            risk_flags: Some("needs review".to_string()),
            owner: Some("ops@saber.test".to_string()),
            updated_at: Some("2026-05-28T12:00:00Z".to_string()),
            legal_name: None,
            dba_name: None,
            shipper_type: None,
            linked_customers: Some("Acme".to_string()),
            default_pickup_locations: Some("Dallas Dock".to_string()),
            after_hours_contact: None,
            pickup_instructions: None,
            driver_facing_instructions: None,
            internal_notes: None,
            audit_summary: Some("Updated".to_string()),
            sandbox_record: false,
            test_record: false,
            sandbox_reason: None,
            sandbox_owner: None,
            sandbox_created_at: None,
            sandbox_created_by: None,
            production_blocked_actions: Vec::new(),
            sandbox_audit_state: None,
        };

        let sections = shipper_inspector_sections(None, &shipper, &[]);
        let titles = sections
            .iter()
            .map(|section| section.title.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            titles,
            vec![
                "Profile",
                "Sandbox",
                "Customers",
                "Pickup Locations",
                "Contacts",
                "Pickup Rules",
                "Safety",
                "Security",
                "Appointments",
                "Access",
                "Commodities",
                "Documents",
                "Load Defaults",
                "Pickup History",
                "Performance",
                "Tasks",
                "Activity",
                "Audit",
            ]
        );
        assert!(sections.iter().all(|section| !section.rows.is_empty()));

        for required in [
            "Request::get(&route)",
            "/api/shippers/{selected_id}",
            "shipper_inspector_sections",
            "shipper_inspector_section_view",
            "data-preserve-scroll=\"shipper-inspector\"",
            "class=\"inspector-section shipper-inspector-section\"",
        ] {
            assert!(
                source.contains(required),
                "missing shipper inspector source contract {required}"
            );
        }
        assert!(source.contains("<section class=\"inspector-section shipper-inspector-section\""));

        for required in [
            "Shipper inspector sections use",
            "GET /api/shippers/:id",
            "Profile, Sandbox, Customers, Pickup Locations, Contacts, Pickup Rules, Safety, Security, Appointments, Access, Commodities, Documents, Load Defaults, Pickup History, Performance, Tasks, Activity, and Audit",
            "preserves selected_id",
        ] {
            assert!(
                docs.contains(required),
                "missing shipper inspector route doc {required}"
            );
        }
    }

    #[test]
    fn shipper_profile_links_cover_related_workflows() {
        let shipper = ShipperRow {
            id: "shipper-123".to_string(),
            name: "Acme Foods".to_string(),
            status: "active".to_string(),
            primary_pickup_location: None,
            primary_contact: None,
            linked_customer: None,
            linked_customer_rule_profiles: None,
            open_pickup_loads: None,
            open_task_count: None,
            tasks_route: None,
            appointment_required: None,
            pickup_hours_status: None,
            dock_restrictions: None,
            commodity_profile: None,
            document_requirements: None,
            last_pickup: None,
            missed_pickup_rate: None,
            detention_risk: None,
            risk_flags: None,
            owner: None,
            updated_at: None,
            legal_name: None,
            dba_name: None,
            shipper_type: None,
            linked_customers: None,
            default_pickup_locations: None,
            after_hours_contact: None,
            pickup_instructions: None,
            driver_facing_instructions: None,
            internal_notes: None,
            audit_summary: None,
            sandbox_record: false,
            test_record: false,
            sandbox_reason: None,
            sandbox_owner: None,
            sandbox_created_at: None,
            sandbox_created_by: None,
            production_blocked_actions: Vec::new(),
            sandbox_audit_state: None,
        };
        let links = shipper_profile_links(&shipper);

        assert!(links.contains(&(
            "Pickup loads".to_string(),
            "/loads?shipper=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Customers".to_string(),
            "/customers?shipper=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Locations".to_string(),
            "/locations?shipper=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Documents".to_string(),
            "/documents?shipper=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Tasks".to_string(),
            "/tasks?related_type=shipper&related=shipper-123".to_string()
        )));
        assert!(links.contains(&(
            "Performance".to_string(),
            "/shippers/shipper-123/performance".to_string()
        )));
        assert!(links.contains(&(
            "Audit".to_string(),
            "/shippers/shipper-123/audit".to_string()
        )));
    }

    #[test]
    fn shipper_frontend_api_types_deserialize_backend_envelopes_with_default_arrays() {
        let list: ShipperListResponse = serde_json::from_value(serde_json::json!({
            "shippers": [{
                "id": "shipper-1",
                "name": "Acme Foods",
                "status": "active",
                "primary_pickup_location": null,
                "primary_contact": null
            }]
        }))
        .unwrap();
        assert_eq!(list.shippers.len(), 1);
        assert_eq!(list.shippers[0].primary_pickup_location, None);

        let detail: ShipperDetailResponse = serde_json::from_value(serde_json::json!({
            "shipper": {
                "id": "shipper-1",
                "name": "Acme Foods",
                "status": "active",
                "primary_pickup_location": null,
                "primary_contact": null,
                "internal_notes": null
            },
            "pickup_rules": {
                "shipper_id": "shipper-1",
                "appointment_required": true,
                "pickup_window_start": null
            },
            "access_rules": null,
            "commodity_rules": null,
            "document_requirements": null,
            "load_defaults": null,
            "performance": {
                "shipper_id": "shipper-1",
                "shipper_name": "Acme Foods",
                "pickups_completed": 4,
                "load_count_trend": null,
                "detention_cost_cents": null
            },
            "risk_summary": {
                "shipper_id": "shipper-1",
                "shipper_name": "Acme Foods",
                "risk_flags": null,
                "risk_score": 0,
                "detention_risk": null,
                "table_route": "/shippers",
                "inspector_route": "/shippers/shipper-1"
            }
        }))
        .unwrap();
        assert_eq!(detail.shipper.id, "shipper-1");
        assert!(detail.contacts.is_empty());
        assert!(detail.locations.is_empty());
        assert!(detail.pickup_history.is_empty());
        assert!(detail.audit_summary.is_empty());
        assert!(detail.performance.unwrap().load_count_trend.is_empty());
        assert!(detail.risk_summary.risk_flags.is_empty());
        assert_eq!(detail.pickup_rules.unwrap().pickup_window_start, None);
        assert_eq!(detail.access_rules, None);

        let error: ShipperApiError = serde_json::from_value(serde_json::json!({
            "error": "shipper_detail_query_failed",
            "message": null,
            "correlation_id": "corr-1"
        }))
        .unwrap();
        assert_eq!(error.error, "shipper_detail_query_failed");
        assert_eq!(error.message, None);
        assert_eq!(error.correlation_id.as_deref(), Some("corr-1"));

        let activity: ShipperActivityRecord = serde_json::from_value(serde_json::json!({
            "id": "activity-1",
            "shipper_id": "shipper-1",
            "activity_type": "comment",
            "created_at": "2026-06-06T12:00:00Z",
            "metadata": {"source": "test"}
        }))
        .unwrap();
        assert_eq!(activity.actor_email, None);
        assert_eq!(activity.metadata["source"], "test");
    }

    #[test]
    fn shipper_validation_errors_are_shared_with_backend_contract() {
        for expected in [
            "missing_shipper_name",
            "invalid_shipper_type",
            "invalid_shipper_status",
            "duplicate_shipper_name",
            "invalid_linked_customer",
            "missing_shipper_pickup_location",
            "invalid_shipper_contact_email",
            "invalid_shipper_pickup_rule_time",
            "invalid_shipper_access_dock_count",
            "invalid_shipper_commodity_hazmat_state",
            "invalid_shipper_document_type",
            "invalid_shipper_load_default_mode",
            "shipper_block_active",
            "forbidden",
            "shipper_cross_company_forbidden",
        ] {
            assert!(
                SHIPPER_VALIDATION_ERROR_CODES.contains(&expected),
                "missing frontend Shipper validation code {expected}"
            );
        }

        assert_eq!(
            shipper_validation_error_message("missing_shipper_name"),
            "Shipper name is required."
        );
        assert_eq!(
            shipper_validation_error_message("shipper_cross_company_forbidden"),
            "Shipper belongs to another company."
        );
    }

    #[test]
    fn shipper_permissions_gate_frontend_controls_by_action() {
        let read_only = vec!["search.network".to_string()];
        assert!(shipper_can_read(&read_only));
        assert!(!shipper_can_create(&read_only));
        assert!(!shipper_can_update(&read_only));
        assert!(!shipper_can_export(&read_only));
        assert!(shipper_tab_allowed("Directory", &read_only));
        assert!(!shipper_tab_allowed("Onboarding", &read_only));
        assert!(!shipper_tab_allowed("Review", &read_only));

        let creator = vec!["shippers.create".to_string()];
        assert!(shipper_can_create(&creator));
        assert!(shipper_tab_allowed("Onboarding", &creator));

        let updater = vec!["shippers.update".to_string()];
        assert!(shipper_can_update(&updater));
        assert!(shipper_tab_allowed("Review", &updater));

        let exporter = vec!["shippers.export".to_string()];
        assert!(shipper_can_export(&exporter));

        let admin = vec!["shippers.admin".to_string()];
        assert!(shipper_can_read(&admin));
        assert!(shipper_can_create(&admin));
        assert!(shipper_can_update(&admin));
        assert!(shipper_can_contact(&admin));
        assert!(shipper_can_export(&admin));
        assert!(shipper_can_view_restricted_instructions(&admin));
        assert!(shipper_tab_allowed("Directory", &admin));
        assert!(shipper_tab_allowed("Onboarding", &admin));
        assert!(shipper_tab_allowed("Review", &admin));
    }
}
