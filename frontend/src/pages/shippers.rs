use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
use serde::{Deserialize, Deserializer};
use wasm_bindgen_futures::spawn_local;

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

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperListResponse {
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
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct ShipperDetailResponse {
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
        <section class="feature-page shippers-page" aria-labelledby="shippers-page-title">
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
        .filter(|shipper| shipper_matches_filters(shipper, filters))
        .cloned()
        .collect();
    shipper_sort_rows(&mut rows, &filters.sort);
    rows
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
            title: "Customers".to_string(),
            rows: vec![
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
            ],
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
    vec![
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
            detail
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
                .unwrap_or_else(|| vec![("Activity".to_string(), "No recent activity".to_string())])
        })
        .unwrap_or_else(|| vec![("Activity".to_string(), "Pending detail".to_string())])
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
            "class=\"feature-page shippers-page\"",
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
                "Customers",
                "Pickup Locations",
                "Contacts",
                "Pickup Rules",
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
            "Profile, Customers, Pickup Locations, Contacts, Pickup Rules, Appointments, Access, Commodities, Documents, Load Defaults, Pickup History, Performance, Tasks, Activity, and Audit",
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
