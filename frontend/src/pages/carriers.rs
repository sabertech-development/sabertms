use gloo_net::http::{Request, Response};
use leptos::*;
use leptos_router::{use_navigate, use_params_map, use_query_map};
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

const CARRIER_LIST_ROUTE: &str = "/api/carriers?q=&limit=25";
const CARRIER_API_CONTRACT_VERSION: &str = "carriers.v1";
const TABS: &[&str] = &["Carriers", "Compliance", "Onboarding", "Import"];
const COLUMNS: &[&str] = &[
    "Carrier",
    "Status",
    "MC",
    "DOT",
    "Contact",
    "Safety",
    "Insurance",
    "Compliance",
    "Preferred Lanes",
    "Equipment",
    "Assignment",
    "Capacity",
    "Open Loads",
    "Last Load",
    "On-Time",
    "Claims",
    "Tracking",
    "Owner",
    "Risk",
    "Updated",
];
const INSPECTOR: &[&str] = &["Carrier", "Authority", "Insurance", "Contacts", "Documents"];
const CARRIER_SESSION_ROUTE: &str = "/api/auth/session";
const CARRIER_STATUS_FILTERS: &[(&str, &str)] = &[
    ("", "All statuses"),
    ("active", "Active"),
    ("inactive", "Inactive"),
    ("onboarding", "Onboarding"),
    ("compliance_hold", "Compliance hold"),
    ("insurance_expired", "Insurance expired"),
    ("blocked", "Blocked"),
    ("do_not_use", "Do not use"),
];
const CARRIER_FLAG_FILTERS: &[(&str, &str)] = &[
    ("", "All flags"),
    ("preferred", "Preferred"),
    ("poor_tracking", "Poor tracking"),
    ("missing_documents", "Missing documents"),
    ("do_not_use", "Do not use"),
];
const CARRIER_SAFETY_FILTERS: &[(&str, &str)] = &[
    ("", "All safety"),
    ("satisfactory", "Satisfactory"),
    ("review", "Review"),
    ("conditional", "Conditional"),
    ("unsatisfactory", "Unsatisfactory"),
];
const CARRIER_COMPLIANCE_FILTERS: &[(&str, &str)] = &[
    ("", "All compliance"),
    ("eligible", "Eligible"),
    ("clear", "Clear"),
    ("failed", "Failed"),
    ("review", "Review"),
    ("hold", "Hold"),
];
const CARRIER_INSURANCE_FILTERS: &[(&str, &str)] = &[
    ("", "All insurance"),
    ("clear", "Clear"),
    ("valid", "Valid"),
    ("review", "Review"),
    ("expired", "Expired"),
    ("hold", "Hold"),
];
const CARRIER_RISK_FILTERS: &[(&str, &str)] = &[
    ("", "All risk"),
    ("preferred", "Preferred"),
    ("poor_tracking", "Poor tracking"),
    ("claims", "Claims"),
    ("missing_documents", "Missing documents"),
    ("do_not_use", "Do not use"),
];
const CARRIER_SORT_OPTIONS: &[(&str, &str)] = &[
    ("name_asc", "Carrier A-Z"),
    ("name_desc", "Carrier Z-A"),
    ("status_asc", "Status A-Z"),
    ("status_desc", "Status Z-A"),
    ("mc_asc", "MC A-Z"),
    ("mc_desc", "MC Z-A"),
    ("safety_asc", "Safety A-Z"),
    ("safety_desc", "Safety Z-A"),
    ("insurance_asc", "Insurance A-Z"),
    ("insurance_desc", "Insurance Z-A"),
    ("compliance_asc", "Compliance A-Z"),
    ("compliance_desc", "Compliance Z-A"),
    ("last_load_asc", "Last load A-Z"),
    ("last_load_desc", "Last load Z-A"),
    ("on_time_asc", "On-time low-high"),
    ("on_time_desc", "On-time high-low"),
    ("tracking_asc", "Tracking A-Z"),
    ("tracking_desc", "Tracking Z-A"),
    ("owner_asc", "Owner A-Z"),
    ("owner_desc", "Owner Z-A"),
    ("updated_asc", "Updated oldest"),
    ("updated_desc", "Updated newest"),
];
const CARRIER_PAGE_LIMITS: &[usize] = &[25, 50, 75, 100];
const CARRIER_SUPPORTED_BROWSERS: &[&str] = &[
    "Chrome stable",
    "Edge stable",
    "Firefox ESR",
    "Safari current",
    "iOS Safari current",
    "Android Chrome stable",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierBrowserSupportCheck {
    workflow: &'static str,
    supported_browsers: &'static [&'static str],
    desktop_expectation: &'static str,
    mobile_expectation: &'static str,
    unsupported_browser_behavior: &'static str,
    overlap_prevention: &'static str,
    release_blocker: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierBrowserSupportReleaseBlocker {
    workflow: &'static str,
    owner: &'static str,
    condition: &'static str,
    response: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierAccessibilityCheck {
    check_key: &'static str,
    wcag_target: &'static str,
    surface: &'static str,
    keyboard_expectation: &'static str,
    focus_expectation: &'static str,
    screen_reader_expectation: &'static str,
    release_blocker: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierAccessibilityReleaseBlocker {
    check_key: &'static str,
    owner: &'static str,
    condition: &'static str,
    response: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierProductionRunbookSection {
    incident_key: &'static str,
    title: &'static str,
    owner: &'static str,
    diagnosis_steps: &'static [&'static str],
    rollback_or_forward_fix_steps: &'static [&'static str],
    smoke_checks: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierPostDeploySmokeCheck {
    check_key: &'static str,
    route: &'static str,
    owner: &'static str,
    expectation: &'static str,
    evidence: &'static str,
    release_blocker: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierReleaseBlocker {
    blocker_key: &'static str,
    owner: &'static str,
    condition: &'static str,
    required_evidence: &'static str,
    signoff_role: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierRouteDocumentationEntry {
    route: &'static str,
    route_kind: &'static str,
    request_fields: &'static str,
    response_fields: &'static str,
    permissions: &'static str,
    stable_errors: &'static str,
    audit_requirement: &'static str,
    dependencies: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierAcceptanceCriterion {
    area: &'static str,
    done_criteria: &'static str,
    measurable_evidence: &'static str,
    linked_tests: &'static str,
    production_review: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierLifecycleTransition {
    from_state: &'static str,
    to_state: &'static str,
    route: &'static str,
    required_permission: &'static str,
    required_evidence: &'static str,
    side_effects: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierLifecycleBlockedTransition {
    from_state: &'static str,
    to_state: &'static str,
    stable_error: &'static str,
    reason: &'static str,
    recovery_route: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierApprovalMatrixRule {
    rule_key: &'static str,
    carrier_type: &'static str,
    risk_level: &'static str,
    compliance_state: &'static str,
    insurance_state: &'static str,
    customer_restriction: &'static str,
    payment_profile_state: &'static str,
    approver_role: &'static str,
    owner_queue: &'static str,
    unauthorized_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierMasterDataGovernanceRule {
    data_domain: &'static str,
    source_of_truth: &'static str,
    data_steward: &'static str,
    accountable_owner: &'static str,
    governed_fields: &'static str,
    approval_route: &'static str,
    approval_required_for: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierCanonicalStatus {
    machine_status: &'static str,
    operator_label: &'static str,
    status_category: &'static str,
    allowed_transitions: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierReferenceDataPolicy {
    reference_category: &'static str,
    allowed_values: &'static str,
    production_source: &'static str,
    fixture_boundary: &'static str,
    demo_data_guard: &'static str,
    data_owner: &'static str,
    stable_error: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierRoleMatrixEntry {
    role_key: &'static str,
    operator_role: &'static str,
    default_permissions: &'static str,
    restricted_fields: &'static str,
    allowed_actions: &'static str,
    denied_actions: &'static str,
    stable_error: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierDataRetentionPolicy {
    data_domain: &'static str,
    retention_period: &'static str,
    retention_trigger: &'static str,
    legal_hold_override: &'static str,
    purge_eligibility: &'static str,
    data_owner: &'static str,
    stable_error: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierPurgeWorkflowStep {
    step_key: &'static str,
    required_permission: &'static str,
    required_evidence: &'static str,
    blocked_when: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierApiVersionContract {
    contract_key: &'static str,
    route_family: &'static str,
    contract_version: &'static str,
    supported_fields: &'static str,
    deprecated_fields: &'static str,
    backward_compatibility: &'static str,
    stable_error: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierSandboxRecordPolicy {
    control_key: &'static str,
    route_family: &'static str,
    marker_fields: &'static str,
    production_blocked_actions: &'static str,
    default_view_behavior: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierCustomerSpecificRestrictionPolicy {
    control_key: &'static str,
    route_family: &'static str,
    stored_fields: &'static str,
    assignment_evaluation: &'static str,
    loads_surface: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierBlockedCustomerPolicy {
    control_key: &'static str,
    route_family: &'static str,
    stored_fields: &'static str,
    assignment_policy: &'static str,
    override_policy: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierPreferredCustomerPolicy {
    control_key: &'static str,
    route_family: &'static str,
    stored_fields: &'static str,
    assignment_surface: &'static str,
    planning_linkage: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct CarrierPreferredCustomer {
    customer_id: String,
    customer_name: Option<String>,
    preference_state: String,
    customer_specific_notes: Option<String>,
    lane_planning_notes: Option<String>,
    capacity_planning_notes: Option<String>,
    effective_at: Option<String>,
    expiration_at: Option<String>,
    assignment_priority: Option<String>,
    audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct CarrierBlockedCustomer {
    customer_id: String,
    customer_name: Option<String>,
    block_reason: String,
    effective_at: Option<String>,
    expiration_at: Option<String>,
    approver: Option<String>,
    #[serde(default)]
    override_allowed: bool,
    #[serde(default)]
    override_reason_required: bool,
    override_policy: Option<String>,
    #[serde(default)]
    assignment_blockers: Vec<String>,
    audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct CarrierCustomerSpecificRestriction {
    customer_id: String,
    customer_name: Option<String>,
    restriction_state: String,
    restriction_reason: Option<String>,
    approval_requirement: Option<String>,
    compliance_requirement: Option<String>,
    service_rules: Option<String>,
    effective_at: Option<String>,
    expiration_at: Option<String>,
    #[serde(default)]
    assignment_blockers: Vec<String>,
    #[serde(default)]
    override_allowed: bool,
    audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct CarrierSandboxSummary {
    #[serde(default)]
    sandbox_record: bool,
    #[serde(default)]
    test_record: bool,
    sandbox_reason: Option<String>,
    sandbox_owner: Option<String>,
    sandbox_created_at: Option<String>,
    sandbox_created_by: Option<String>,
    #[serde(default)]
    production_blocked_actions: Vec<String>,
    audit_state: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CarrierLegalHoldWorkflowStep {
    step_key: &'static str,
    required_permission: &'static str,
    required_evidence: &'static str,
    blocked_actions: &'static str,
    stable_error: &'static str,
    audit_operation: &'static str,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct CarrierLegalHoldSummary {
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

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct CarrierFieldChangeHistoryRecord {
    field_name: String,
    previous_value: Option<String>,
    new_value: Option<String>,
    actor: Option<String>,
    timestamp: Option<String>,
    route: Option<String>,
    reason: Option<String>,
    #[serde(default)]
    value_redacted: bool,
    correlation_id: Option<String>,
    idempotency_key: Option<String>,
}

fn carrier_browser_support_checks() -> &'static [CarrierBrowserSupportCheck] {
    &[
        CarrierBrowserSupportCheck {
            workflow: "table_scrolling",
            supported_browsers: CARRIER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Carrier table keeps horizontal overflow inside .table-wrap with stable row height",
            mobile_expectation:
                "Carrier table remains horizontally scrollable without trapping page scroll",
            unsupported_browser_behavior:
                "Render authenticated empty/error states only; do not expose demo rows or hidden actions",
            overlap_prevention:
                "Wide carrier cells must scroll or wrap inside the table container without covering controls",
            release_blocker: true,
        },
        CarrierBrowserSupportCheck {
            workflow: "inspector_scrolling",
            supported_browsers: CARRIER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Carrier inspector and detail sections own vertical scrolling for long profiles",
            mobile_expectation:
                "Inspector stacks below the table and remains reachable through normal page scroll",
            unsupported_browser_behavior:
                "Inspector may render reduced read-only fields but must not expose restricted values",
            overlap_prevention:
                "Inspector labels, values, routes, and action links wrap without overlapping headers or controls",
            release_blocker: true,
        },
        CarrierBrowserSupportCheck {
            workflow: "forms",
            supported_browsers: CARRIER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Carrier create, import, compliance, insurance, onboarding, lane, document, and contact forms keep validation errors visible",
            mobile_expectation: "Carrier form controls wrap to full-width rows and remain tappable",
            unsupported_browser_behavior:
                "Unsupported form capabilities fail closed with safe route errors and no hidden mutation",
            overlap_prevention: "Labels, inputs, selects, buttons, and validation copy must not overlap",
            release_blocker: true,
        },
        CarrierBrowserSupportCheck {
            workflow: "modals",
            supported_browsers: CARRIER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Carrier confirmations and modal-style action bodies remain scroll-contained",
            mobile_expectation:
                "Modal-style carrier confirmations become full-width scrollable sheets when needed",
            unsupported_browser_behavior:
                "Unsupported modal behavior must not leave destructive actions executable while hidden",
            overlap_prevention: "Dialog text and buttons must wrap without covering each other",
            release_blocker: true,
        },
        CarrierBrowserSupportCheck {
            workflow: "filters",
            supported_browsers: CARRIER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Carrier filter bars preserve route-backed query state and keyboard order",
            mobile_expectation: "Filters wrap into usable rows without horizontal page overflow",
            unsupported_browser_behavior:
                "Unsupported filter widgets fall back to safe route state or clear values",
            overlap_prevention: "Filter labels, inputs, selects, and buttons must not overlap",
            release_blocker: true,
        },
        CarrierBrowserSupportCheck {
            workflow: "exports",
            supported_browsers: CARRIER_SUPPORTED_BROWSERS,
            desktop_expectation: "Carrier export control remains permission-gated and reachable",
            mobile_expectation: "Export control remains visible or safely disabled in wrapped tools",
            unsupported_browser_behavior:
                "Unsupported export behavior must not bypass permission, redaction, or audit gates",
            overlap_prevention: "Export button must not overlap refresh, filters, or pagination",
            release_blocker: true,
        },
        CarrierBrowserSupportCheck {
            workflow: "mobile_usability",
            supported_browsers: CARRIER_SUPPORTED_BROWSERS,
            desktop_expectation: "Desktop layout keeps carrier table and inspector side by side",
            mobile_expectation:
                "Mobile viewport keeps table, inspector, forms, filters, tabs, and export controls usable",
            unsupported_browser_behavior:
                "Unsupported mobile engines get safe read-only or unavailable states",
            overlap_prevention:
                "No carrier text, buttons, tabs, filters, rows, badges, or inspector content may overlap",
            release_blocker: true,
        },
        CarrierBrowserSupportCheck {
            workflow: "overlap_prevention",
            supported_browsers: CARRIER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Long carrier names, MC/DOT values, owners, equipment, lanes, status, and risk text wrap or truncate safely",
            mobile_expectation:
                "Narrow widths keep controls stacked and text contained inside its parent",
            unsupported_browser_behavior:
                "Unsupported text layout must fail safe without hiding security, permission, or validation errors",
            overlap_prevention:
                "Text and controls must remain readable and non-overlapping at supported widths",
            release_blocker: true,
        },
        CarrierBrowserSupportCheck {
            workflow: "unsupported_browser_behavior",
            supported_browsers: CARRIER_SUPPORTED_BROWSERS,
            desktop_expectation:
                "Supported browsers complete carrier table, inspector, forms, modals, filters, and export checks",
            mobile_expectation:
                "Supported mobile browsers complete read, filter, inspector, and safe action checks",
            unsupported_browser_behavior:
                "Unsupported browsers must not show demo data, cross-company data, stack traces, credentials, restricted carrier values, or executable hidden mutations",
            overlap_prevention:
                "Unsupported fallback copy must remain contained and must not cover controls",
            release_blocker: true,
        },
    ]
}

fn carrier_browser_support_release_blockers() -> &'static [CarrierBrowserSupportReleaseBlocker] {
    &[
        CarrierBrowserSupportReleaseBlocker {
            workflow: "table_scrolling",
            owner: "frontend owner",
            condition: "carrier table scroll fails, traps page scroll, or overlaps controls in any supported browser",
            response: "block release until table layout is fixed or the affected browser is explicitly removed from support",
        },
        CarrierBrowserSupportReleaseBlocker {
            workflow: "inspector_scrolling",
            owner: "frontend owner",
            condition: "carrier inspector content is unreachable, stale, overlapping, or not scroll-contained",
            response: "block release until inspector scrolling and selection behavior are verified",
        },
        CarrierBrowserSupportReleaseBlocker {
            workflow: "forms",
            owner: "frontend owner",
            condition: "carrier form controls, errors, CSRF, idempotency, or validation behavior fail in a supported browser",
            response: "block release until form behavior is fixed and retested",
        },
        CarrierBrowserSupportReleaseBlocker {
            workflow: "modals",
            owner: "frontend owner",
            condition: "carrier modal or confirmation content hides actions, traps scroll, or allows hidden destructive actions",
            response: "block release until modal behavior is scroll-contained and safe",
        },
        CarrierBrowserSupportReleaseBlocker {
            workflow: "filters",
            owner: "frontend owner",
            condition: "carrier filters are unreachable, lose route state, or overlap at supported widths",
            response: "block release until filters preserve route state and wrap correctly",
        },
        CarrierBrowserSupportReleaseBlocker {
            workflow: "exports",
            owner: "operations owner",
            condition: "carrier export control is unreachable, unredacted, or permission bypass is possible",
            response: "block release until export behavior is reachable, redacted, audited, and permission-gated",
        },
        CarrierBrowserSupportReleaseBlocker {
            workflow: "mobile_usability",
            owner: "frontend owner",
            condition: "mobile carrier table, inspector, forms, filters, tabs, or export controls are unusable",
            response: "block release until mobile checks pass or the browser is removed from support",
        },
        CarrierBrowserSupportReleaseBlocker {
            workflow: "overlap_prevention",
            owner: "frontend owner",
            condition: "carrier text, controls, tables, inspector values, badges, or action rows overlap in any supported browser",
            response: "block release until layout constraints, wrapping, or scroll containers prevent incoherent overlap",
        },
        CarrierBrowserSupportReleaseBlocker {
            workflow: "unsupported_browser_behavior",
            owner: "security owner",
            condition: "unsupported browser fallback exposes unsafe carrier data, stack traces, credentials, or hidden mutations",
            response: "block release until fallback behavior fails closed",
        },
    ]
}

fn carrier_accessibility_checks() -> &'static [CarrierAccessibilityCheck] {
    &[
        CarrierAccessibilityCheck {
            check_key: "wcag_aa",
            wcag_target: "WCAG 2.2 AA",
            surface: "Carriers workspace",
            keyboard_expectation:
                "All route-owned carrier controls are reachable without pointer input",
            focus_expectation:
                "Visible focus states are required for tabs, filters, table rows, links, buttons, forms, and modals",
            screen_reader_expectation:
                "Page regions, table, inspector, errors, and disabled controls expose accessible names or text",
            release_blocker: true,
        },
        CarrierAccessibilityCheck {
            check_key: "keyboard_table_navigation",
            wcag_target: "WCAG 2.2 AA",
            surface: "Carrier directory table",
            keyboard_expectation:
                "Rows expose grid semantics and focusable selected-row navigation through the carrier link",
            focus_expectation: "Focused rows and table links must have visible focus states",
            screen_reader_expectation:
                "Table has an accessible name, column headers, selected state, and empty/error row text",
            release_blocker: true,
        },
        CarrierAccessibilityCheck {
            check_key: "keyboard_filter_navigation",
            wcag_target: "WCAG 2.2 AA",
            surface: "Carrier filters and pagination",
            keyboard_expectation:
                "Filter inputs, selects, clear, previous, next, sort, and rows controls follow DOM order",
            focus_expectation:
                "Each filter, select, and pagination button keeps a visible focus state",
            screen_reader_expectation:
                "Each filter control has visible label text and preserves route-backed state",
            release_blocker: true,
        },
        CarrierAccessibilityCheck {
            check_key: "keyboard_inspector_tabs",
            wcag_target: "WCAG 2.2 AA",
            surface: "Carrier inspector sections and related links",
            keyboard_expectation:
                "Inspector section links and related workflow links are keyboard reachable anchors with stable targets",
            focus_expectation: "Focused inspector and related-record links remain visible",
            screen_reader_expectation:
                "Inspector navigation has an aria-label and section headings describe content",
            release_blocker: true,
        },
        CarrierAccessibilityCheck {
            check_key: "keyboard_forms",
            wcag_target: "WCAG 2.2 AA",
            surface: "Carrier forms",
            keyboard_expectation:
                "Create, import, contact, compliance, insurance, authority, lane, rate, packet, onboarding, approval, and block forms remain keyboard reachable",
            focus_expectation:
                "Focused form controls and disabled controls have visible states and plain-English reasons",
            screen_reader_expectation:
                "Form labels, validation errors, permission errors, CSRF errors, and idempotency errors are screen-reader usable",
            release_blocker: true,
        },
        CarrierAccessibilityCheck {
            check_key: "keyboard_modals",
            wcag_target: "WCAG 2.2 AA",
            surface: "Carrier confirmations and modal-style flows",
            keyboard_expectation:
                "Modal controls are reachable in order and destructive actions are not hidden from keyboard users",
            focus_expectation: "Modal focus states remain visible in scroll-contained bodies",
            screen_reader_expectation:
                "Modal title, body, error, and action labels are available without relying on color alone",
            release_blocker: true,
        },
        CarrierAccessibilityCheck {
            check_key: "visible_focus_states",
            wcag_target: "WCAG 2.2 AA",
            surface: "Carriers visual controls",
            keyboard_expectation:
                "Keyboard focus must be testable on tabs, filters, table rows, links, buttons, forms, and modals",
            focus_expectation: "Focus rings must be visible and not depend on subtle color shifts alone",
            screen_reader_expectation: "Focused controls must retain accessible names",
            release_blocker: true,
        },
        CarrierAccessibilityCheck {
            check_key: "screen_reader_labels",
            wcag_target: "WCAG 2.2 AA",
            surface: "Carrier labels",
            keyboard_expectation:
                "Labels stay associated with inputs, selects, table headers, tabs, and inspector sections",
            focus_expectation: "Label focus context remains visible near the active control",
            screen_reader_expectation:
                "Labels are visible text or aria labels, not placeholder-only names",
            release_blocker: true,
        },
        CarrierAccessibilityCheck {
            check_key: "screen_reader_errors",
            wcag_target: "WCAG 2.2 AA",
            surface: "Carrier errors and validation",
            keyboard_expectation:
                "Errors remain reachable after failed detail, import, export, compliance, onboarding, and mutation workflows",
            focus_expectation: "Error surfaces do not hide the focused control or next action",
            screen_reader_expectation:
                "Errors use plain English, stable labels, status text, and route-safe correlation context",
            release_blocker: true,
        },
    ]
}

fn carrier_accessibility_release_blockers() -> &'static [CarrierAccessibilityReleaseBlocker] {
    &[
        CarrierAccessibilityReleaseBlocker {
            check_key: "wcag_aa",
            owner: "frontend owner",
            condition: "Carriers workspace misses WCAG AA target evidence",
            response: "block release until WCAG AA evidence is recorded or the failing workflow is removed from production scope",
        },
        CarrierAccessibilityReleaseBlocker {
            check_key: "keyboard_table_navigation",
            owner: "frontend owner",
            condition: "carrier table rows, links, selected state, or empty/error rows are not keyboard or screen-reader usable",
            response: "block release until table semantics and focus behavior are verified",
        },
        CarrierAccessibilityReleaseBlocker {
            check_key: "keyboard_filter_navigation",
            owner: "frontend owner",
            condition: "carrier filters, sort, pagination, or clear controls are unreachable or lose accessible labels",
            response: "block release until filters preserve keyboard order and labels",
        },
        CarrierAccessibilityReleaseBlocker {
            check_key: "keyboard_inspector_tabs",
            owner: "frontend owner",
            condition: "carrier inspector sections, anchors, or related links are unreachable or unlabeled",
            response: "block release until inspector navigation is keyboard and screen-reader usable",
        },
        CarrierAccessibilityReleaseBlocker {
            check_key: "keyboard_forms",
            owner: "frontend owner",
            condition: "carrier forms, permission errors, validation errors, disabled reasons, CSRF, or idempotency flows are not accessible",
            response: "block release until form labels and errors are verified",
        },
        CarrierAccessibilityReleaseBlocker {
            check_key: "keyboard_modals",
            owner: "frontend owner",
            condition: "carrier modal-style flows trap focus, hide actions, or omit accessible title/error text",
            response: "block release until modal controls and focus behavior are verified",
        },
        CarrierAccessibilityReleaseBlocker {
            check_key: "visible_focus_states",
            owner: "frontend owner",
            condition: "focus states are missing or too subtle on carrier route-owned controls",
            response: "block release until visible focus states are restored",
        },
        CarrierAccessibilityReleaseBlocker {
            check_key: "screen_reader_labels",
            owner: "frontend owner",
            condition: "carrier labels rely on placeholders only or controls lack accessible names",
            response: "block release until labels are screen-reader usable",
        },
        CarrierAccessibilityReleaseBlocker {
            check_key: "screen_reader_errors",
            owner: "frontend owner",
            condition: "carrier errors are not plain-English, reachable, or screen-reader usable",
            response: "block release until error surfaces expose accessible text",
        },
    ]
}

fn carrier_production_runbook_sections() -> &'static [CarrierProductionRunbookSection] {
    &[
        CarrierProductionRunbookSection {
            incident_key: "carrier_route_failures",
            title: "Carrier route failures",
            owner: "backend owner",
            diagnosis_steps: &[
                "Check authentication, company scope, permissions, CSRF, idempotency, stable error codes, and route documentation",
                "Group carrier route observations by route, operation, correlation id, status, and company-safe label",
                "Confirm whether list, detail, contacts, documents, lanes, compliance, insurance, authority, rates, onboarding, approval, block, restore, import, export, duplicate, merge, claims, or performance routes are affected",
            ],
            rollback_or_forward_fix_steps: &[
                "Prefer forward-fix for isolated validation, permission, redaction, or query-shape regressions",
                "Rollback only to a schema-compatible revision after confirming carrier migrations and audit tables remain compatible",
                "Keep carrier mutation actions disabled until auth, company scope, permissions, idempotency, CSRF, and audit evidence recover",
            ],
            smoke_checks: &[
                "GET /api/auth/session returns an authenticated operator with carrier permissions",
                "GET /api/carriers returns company-scoped rows or an empty carrier list without demo data",
                "GET /api/carriers/:id returns detail for an in-company carrier and not_found for a guessed id",
            ],
        },
        CarrierProductionRunbookSection {
            incident_key: "onboarding_failures",
            title: "Carrier onboarding failures",
            owner: "carrier operations owner",
            diagnosis_steps: &[
                "Review carrier_onboarding_blockers_total, packet state, approval state, task links, document links, and onboarding audit evidence",
                "Confirm onboarding actions preserve CSRF, idempotency, company scope, permission, changed fields, and correlation id",
                "Check whether blockers are isolated to packet, compliance, payment, tracking, owner assignment, or approval prerequisites",
            ],
            rollback_or_forward_fix_steps: &[
                "Do not approve carrier go-live until packet, compliance, approval, and task blockers are resolved",
                "Forward-fix packet, task, document, approval, or audit regressions before retrying onboarding actions",
                "Rollback only when the current revision causes repeatable onboarding failures and schema compatibility is confirmed",
            ],
            smoke_checks: &[
                "GET /api/carriers/:id/onboarding returns checklist, blockers, documents, approvals, and tasks",
                "POST /api/carriers/:id/onboarding/actions rejects invalid actions with stable errors",
                "Successful onboarding action writes audit evidence and preserves assignment blockers when prerequisites fail",
            ],
        },
        CarrierProductionRunbookSection {
            incident_key: "compliance_hold_issues",
            title: "Compliance hold issues",
            owner: "compliance owner",
            diagnosis_steps: &[
                "Review carrier_compliance_holds_total, compliance state, authority state, safety state, document links, hold reason, and audit evidence",
                "Confirm compliance reads and writes are company-scoped and permission-gated",
                "Check whether compliance hold spike correlates with authority verification, onboarding action, block restore, document link, or status update changes",
            ],
            rollback_or_forward_fix_steps: &[
                "Do not clear compliance hold without authorized compliance approval and audit reason",
                "Forward-fix compliance validation, document link, authority, assignment, or audit regressions before re-enabling dispatch",
                "Rollback only after confirming no incompatible compliance or authority migration is involved",
            ],
            smoke_checks: &[
                "GET /api/carriers/:id/compliance returns compliance summary and blockers",
                "PUT /api/carriers/:id/compliance rejects invalid state and missing hold reason with stable errors",
                "Compliance update writes before/after audit evidence and keeps assignment eligibility accurate",
            ],
        },
        CarrierProductionRunbookSection {
            incident_key: "insurance_hold_issues",
            title: "Insurance hold issues",
            owner: "compliance owner",
            diagnosis_steps: &[
                "Review carrier_insurance_holds_total, policy rows, expiration dates, certificate document ids, hold reason, and verification audit evidence",
                "Confirm restricted insurance and document fields are not exposed to unpermissioned operators",
                "Check whether expired insurance spike comes from stale source data, failed document upload, or verification validation changes",
            ],
            rollback_or_forward_fix_steps: &[
                "Do not clear insurance hold without current insurance evidence or approved override",
                "Forward-fix insurance validation, certificate links, redaction, or audit evidence before re-enabling assignment",
                "Rollback only when the failure is revision-specific and insurance table compatibility is confirmed",
            ],
            smoke_checks: &[
                "GET /api/carriers/:id/insurance returns policies, missing, expired, expiring, and hold state",
                "PUT /api/carriers/:id/insurance rejects invalid policy type, date, coverage, and missing hold reason",
                "Insurance verification writes audit evidence and blocks assignment when required evidence is missing",
            ],
        },
        CarrierProductionRunbookSection {
            incident_key: "assignment_eligibility_failures",
            title: "Assignment eligibility failures",
            owner: "dispatch owner",
            diagnosis_steps: &[
                "Review carrier_assignment_eligibility_failures_total, status, approval, insurance, authority, compliance, setup state, and assignment blockers",
                "Confirm blocked carriers cannot be selected by dispatch without approved override evidence",
                "Check whether eligibility failures changed after restore, compliance, insurance, authority, onboarding, lane, or status updates",
            ],
            rollback_or_forward_fix_steps: &[
                "Keep dispatch assignment blocked until eligibility blockers are explained and owned",
                "Forward-fix status mapping, approval, insurance, authority, compliance, setup, or override regressions before manual overrides",
                "Rollback only after confirming assignment blocker semantics remain compatible with current load workflows",
            ],
            smoke_checks: &[
                "GET /api/carriers lists assignment state and blockers for active and blocked carriers",
                "GET /api/carriers/:id exposes assignment eligibility in the inspector profile",
                "Restore, block, compliance, insurance, and authority workflows recompute assignment eligibility correctly",
            ],
        },
        CarrierProductionRunbookSection {
            incident_key: "import_failures",
            title: "Carrier import failures",
            owner: "operations owner",
            diagnosis_steps: &[
                "Review carrier_import_failures_total, validation errors, parser errors, duplicate MC/DOT/SCAC/name checks, idempotency conflicts, and audit failures",
                "Confirm input format, row count, required fields, duplicate keys, validation token, CSRF token, idempotency key, and company scope",
                "Check that validation-only routes report created_count zero before any approved import execution",
            ],
            rollback_or_forward_fix_steps: &[
                "Do not retry bulk imports until validation-only smoke passes with the corrected file",
                "Forward-fix parser, duplicate lookup, validation-token, idempotency, or audit regressions before accepting another batch",
                "Rollback only when the current revision causes repeatable import failures and schema compatibility is confirmed",
            ],
            smoke_checks: &[
                "POST /api/carriers/import/validate rejects malformed rows with stable errors",
                "POST /api/carriers/import/validate accepts a minimal valid row set without creating records",
                "POST /api/carriers/import creates only approved valid rows and writes import audit evidence",
            ],
        },
        CarrierProductionRunbookSection {
            incident_key: "export_failures",
            title: "Carrier export failures",
            owner: "operations owner",
            diagnosis_steps: &[
                "Review carrier_export_rows_total, export row counts, permission state, idempotency replay, redaction policy, and audit errors",
                "Confirm export filters are company-scoped and row volume is approved",
                "Verify tax id, banking profile, rate, claim, risk note, and restricted carrier fields remain redacted when permission is missing",
            ],
            rollback_or_forward_fix_steps: &[
                "Disable or permission-gate export while redaction, audit, idempotency, or volume controls are suspect",
                "Forward-fix export filters, redaction, idempotency, or audit dependencies before retrying",
                "Rollback only when export failures are revision-specific and current schema remains compatible",
            ],
            smoke_checks: &[
                "GET /api/carriers/export returns scoped CSV for a permitted operator",
                "GET /api/carriers/export is denied or redacted for an operator without export or restricted-field permission",
                "Export audit evidence records actor, filters, row count, redacted fields, idempotency key, and correlation id",
            ],
        },
        CarrierProductionRunbookSection {
            incident_key: "performance_hydration_failures",
            title: "Performance hydration failures",
            owner: "backend owner",
            diagnosis_steps: &[
                "Review carrier_detail_query_latency_ms, carrier performance budgets, query-plan verification, scorecard inputs, and financial permission state",
                "Confirm performance hydration stays company-scoped and bounded for loads, tenders, tracking, rates, claims, and lanes",
                "Check whether failures are isolated to scorecard calculation, financial redaction, history joins, or route permissions",
            ],
            rollback_or_forward_fix_steps: &[
                "Forward-fix slow or failing scorecard sections by bounding query windows and preserving redaction",
                "Disable permissioned performance links until hydration and financial redaction recover",
                "Rollback only when the failure is revision-specific and performance evidence tables remain compatible",
            ],
            smoke_checks: &[
                "GET /api/carriers/:id/performance returns scorecard sections for an in-company carrier",
                "Unpermissioned operators receive restricted financial metrics without raw rates, margin, or costs",
                "Performance route rejects guessed or cross-company carrier ids with not_found",
            ],
        },
    ]
}

fn carrier_post_deploy_smoke_checks() -> &'static [CarrierPostDeploySmokeCheck] {
    &[
        CarrierPostDeploySmokeCheck {
            check_key: "authenticated_session",
            route: "GET /api/auth/session",
            owner: "qa owner",
            expectation: "authenticated operator session returns company scope and carrier permissions",
            evidence: "status, company-safe label, permission summary, and correlation id only",
            release_blocker: true,
        },
        CarrierPostDeploySmokeCheck {
            check_key: "carrier_list",
            route: "GET /api/carriers",
            owner: "qa owner",
            expectation:
                "carrier list returns company-scoped rows or empty list without demo records or stack traces",
            evidence: "status, row count, filters, next cursor state, and no-placeholder confirmation",
            release_blocker: true,
        },
        CarrierPostDeploySmokeCheck {
            check_key: "carrier_detail",
            route: "GET /api/carriers/:id",
            owner: "qa owner",
            expectation:
                "carrier detail hydrates an in-company carrier and rejects guessed or cross-company ids",
            evidence:
                "status, selected carrier id, visible section names, stable not_found or forbidden result, and correlation id",
            release_blocker: true,
        },
        CarrierPostDeploySmokeCheck {
            check_key: "carrier_operational_sections",
            route: "GET /api/carriers/:id/contacts, GET /api/carriers/:id/compliance, GET /api/carriers/:id/insurance, GET /api/carriers/:id/documents, GET /api/carriers/:id/lanes, GET /api/carriers/:id/onboarding, GET /api/carriers/:id/performance",
            owner: "qa owner",
            expectation:
                "contacts, compliance, insurance, documents, lanes, onboarding, and performance sections hydrate company-scoped arrays or safe empty states without fallback rows",
            evidence:
                "section status, item counts, blocker counts, selected carrier id, route list, and correlation id",
            release_blocker: true,
        },
        CarrierPostDeploySmokeCheck {
            check_key: "permission_gated_rate_tax_banking_and_risk_note_fields",
            route: "GET /api/carriers/:id, GET /api/carriers/:id/rates, GET /api/carriers/export",
            owner: "finance owner",
            expectation:
                "rate, tax, banking, and risk-note fields are visible only to permissioned operators and redacted otherwise",
            evidence:
                "permission set, redacted-field list, route, status, export redaction state, docs/carriers-post-deploy-smoke.md, scripts/carriers-post-deploy-smoke.ps1, and no restricted values in unpermissioned evidence",
            release_blocker: true,
        },
    ]
}

fn carrier_release_blockers() -> &'static [CarrierReleaseBlocker] {
    &[
        CarrierReleaseBlocker {
            blocker_key: "failed_tests",
            owner: "engineering owner",
            condition:
                "carrier unit, contract, formatting, smoke, accessibility, browser support, performance, or production readiness checks fail",
            required_evidence:
                "failing command, route or workflow, owner, remediation plan, rerun evidence, and correlation id when available",
            signoff_role: "engineering owner",
        },
        CarrierReleaseBlocker {
            blocker_key: "missing_route_docs",
            owner: "engineering owner",
            condition:
                "implemented carrier browser or API route is missing from apiroutes.md with permissions, stable errors, audit requirements, and route dependencies",
            required_evidence:
                "updated apiroutes.md entry, source route reference, docs/carriers-release-blockers.md, and scripts/carriers-release-blockers-check.ps1 rerun",
            signoff_role: "engineering owner",
        },
        CarrierReleaseBlocker {
            blocker_key: "broken_auth",
            owner: "security owner",
            condition:
                "authenticated session, CSRF, idempotency, permission, or stable authorization error behavior fails",
            required_evidence:
                "GET /api/auth/session result, affected route, status, stable error code, and sanitized correlation evidence",
            signoff_role: "security owner",
        },
        CarrierReleaseBlocker {
            blocker_key: "tenant_isolation_failure",
            owner: "security owner",
            condition:
                "carrier list, detail, contacts, documents, compliance, insurance, lanes, import, export, merge, audit, or performance route leaks cross-company data",
            required_evidence:
                "company-scope check, attempted cross-company id or filter, stable error, and sanitized correlation evidence",
            signoff_role: "security owner",
        },
        CarrierReleaseBlocker {
            blocker_key: "unsafe_migrations",
            owner: "database owner",
            condition:
                "carrier migration lacks manifest coverage, rollback classification, restore-point evidence, or schema compatibility review",
            required_evidence:
                "migration manifest, rollback classification, restore-point note, and schema compatibility signoff",
            signoff_role: "database owner",
        },
        CarrierReleaseBlocker {
            blocker_key: "demo_data",
            owner: "qa owner",
            condition:
                "carrier screens, API responses, imports, exports, performance evidence, or smoke evidence contain demo records, placeholder rows, or fake fallback rows",
            required_evidence:
                "affected route, row count, no-placeholder rerun evidence, and owner remediation note",
            signoff_role: "qa owner",
        },
        CarrierReleaseBlocker {
            blocker_key: "missing_audit",
            owner: "compliance owner",
            condition:
                "carrier create, update, contact, document, compliance, insurance, authority, lane, rate, onboarding, approval, block, restore, import, export, duplicate review, merge, or claims action lacks audit evidence",
            required_evidence:
                "route, actor, company-safe label, before/after state where allowed, reason, idempotency key when applicable, and correlation id",
            signoff_role: "compliance owner",
        },
        CarrierReleaseBlocker {
            blocker_key: "broken_permissions",
            owner: "security owner",
            condition:
                "carrier controls, API routes, rate fields, tax fields, banking fields, risk notes, export, merge, restore, block, onboarding, compliance, insurance, or profile actions ignore permissions",
            required_evidence:
                "permission matrix row, visible control state, API status, stable error, and redaction evidence",
            signoff_role: "security owner",
        },
        CarrierReleaseBlocker {
            blocker_key: "broken_export_redaction",
            owner: "finance owner",
            condition:
                "carrier export, detail, rates, tax, banking, risk-note, claim, or performance evidence exposes restricted values without permission",
            required_evidence:
                "permission set, redacted-field list, export route, row count, and no restricted values in sanitized evidence",
            signoff_role: "finance owner",
        },
        CarrierReleaseBlocker {
            blocker_key: "broken_assignment_eligibility",
            owner: "dispatch owner",
            condition:
                "carrier assignment eligibility allows blocked, compliance-hold, insurance-hold, unapproved, inactive, do-not-use, or setup-incomplete carrier assignment without approved override evidence",
            required_evidence:
                "carrier id, assignment state, blocker list, related status/compliance/insurance/authority/onboarding evidence, override evidence when allowed, route, and correlation id",
            signoff_role: "dispatch owner",
        },
        CarrierReleaseBlocker {
            blocker_key: "failed_smoke_checks",
            owner: "qa owner",
            condition:
                "post-deploy smoke fails authenticated session, carrier list, carrier detail, contacts, compliance, insurance, documents, lanes, onboarding, performance, or permission-gated restricted field checks",
            required_evidence:
                "scripts/carriers-post-deploy-smoke.ps1 result, failed check key, route, status, role, redaction state, and correlation evidence",
            signoff_role: "qa owner",
        },
    ]
}

fn carrier_route_documentation_entries() -> &'static [CarrierRouteDocumentationEntry] {
    &[
        CarrierRouteDocumentationEntry {
            route: "/carriers",
            route_kind: "browser",
            request_fields: "q, status, equipment, region, safety, compliance, insurance, owner, flag, risk, limit, cursor, sort, selected_id",
            response_fields: "carrier directory rows, filters, pagination, selected inspector, safe empty/loading/error states",
            permissions: "authenticated session with carrier read permissions from GET /api/auth/session",
            stable_errors: "API errors render carrier_operator_error_message labels without stack traces",
            audit_requirement: "read-only browser navigation; no audit required",
            dependencies: "GET /api/auth/session, GET /api/carriers, GET /api/carriers/:id, GET /api/carriers/export",
        },
        CarrierRouteDocumentationEntry {
            route: "/carriers/:carrier_id",
            route_kind: "browser",
            request_fields: "carrier_id path parameter",
            response_fields: "carrier profile, contacts, documents, compliance, insurance, authority, lanes, rates, onboarding, performance, tasks, duplicate, merge, claims, audit links",
            permissions: "authenticated session with carrier read permissions; restricted rate, tax, banking, and risk-note fields require field permissions",
            stable_errors: "not_found, forbidden, missing_company_scope, carrier_query_failed",
            audit_requirement: "read-only browser selection; mutations inside linked workflows audit their API route",
            dependencies: "GET /api/auth/session, GET /api/carriers/:id and section-specific carrier routes",
        },
        CarrierRouteDocumentationEntry {
            route: "/carriers/:carrier_id/performance",
            route_kind: "browser",
            request_fields: "carrier_id path parameter",
            response_fields: "carrier scorecard, lane performance, tracking quality, tender/load/claim/rate metrics, permission-redacted financial metrics",
            permissions: "authenticated session with carrier read permissions; financial metrics require rate or finance permissions",
            stable_errors: "not_found, forbidden, missing_company_scope, carrier_performance_query_failed",
            audit_requirement: "read-only browser navigation; no audit required",
            dependencies: "GET /api/auth/session, GET /api/carriers/:id/performance",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers",
            route_kind: "api",
            request_fields: "q, status, equipment, region, safety, compliance, insurance, owner, flag, risk, limit, cursor, sort",
            response_fields: "carriers[], next_cursor, limit, sort, assignment state, compliance/insurance summaries, redacted restricted fields",
            permissions: "authenticated session, company scope, search.network or carrier read permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, carrier_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carriers, contacts, carrier_compliance, carrier_insurance, carrier_authority, carrier_lanes, carrier_performance, carrier_audit_events",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/export",
            route_kind: "api",
            request_fields: "q, status, equipment, region, safety, compliance, insurance, owner, flag, risk, limit, cursor, sort, idempotency key",
            response_fields: "CSV export with scoped carrier rows and redacted restricted fields",
            permissions: "authenticated session, company scope, carrier export permission, restricted field permissions for unredacted values",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, carrier_export_query_failed, carrier_export_audit_failed",
            audit_requirement: "carrier_export audit with actor, filters, row count, redacted fields, idempotency key, and correlation id",
            dependencies: "GET /api/carriers, search_audit_log, carrier redaction policy, idempotency store",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers",
            route_kind: "api",
            request_fields: "profile fields, identifiers, contacts, owner, status, equipment, service profile, idempotency key, CSRF",
            response_fields: "created carrier, changed_fields, assignment state, audit evidence",
            permissions: "carrier create/admin permission with company scope and CSRF",
            stable_errors: "missing_carrier_name, missing_carrier_identifier_or_exemption, duplicate_carrier_identifier, forbidden, carrier_create_failed, carrier_create_audit_failed",
            audit_requirement: "carrier_create audit with before/after-safe profile, actor, company, idempotency key, and correlation id",
            dependencies: "carriers, duplicate lookup, carrier_audit_events, CSRF, idempotency store",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers/import",
            route_kind: "api",
            request_fields: "validated import token, rows, duplicate policy, idempotency key, CSRF",
            response_fields: "created_carrier_ids, accepted_count, rejected_count, warning_count, audit result",
            permissions: "carrier import/admin permission with company scope and CSRF",
            stable_errors: "carrier_import_validation_required, carrier_import_duplicate, carrier_import_failed, carrier_import_audit_failed",
            audit_requirement: "carrier_import audit with row counts, duplicate policy, validation token, and idempotency key",
            dependencies: "POST /api/carriers/import/validate, carriers, duplicate lookup, carrier_audit_events, idempotency store",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers/import/validate",
            route_kind: "api",
            request_fields: "CSV rows, header map, validation options",
            response_fields: "validation_token, accepted_count, rejected_count, warning_count, row_errors, created_count=0",
            permissions: "carrier import/admin permission with company scope",
            stable_errors: "carrier_import_invalid_header, carrier_import_invalid_row, carrier_import_validation_failed",
            audit_requirement: "validation-only route; no mutation audit required",
            dependencies: "carrier parser, duplicate lookup, validation token store",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id",
            route_kind: "api",
            request_fields: "carrier id path parameter",
            response_fields: "carrier detail with contacts, documents, compliance, insurance, authority, lanes, packet, performance, rates, tasks, history, duplicates, claims, redaction state",
            permissions: "carrier read permission; restricted rate, tax, banking, and risk-note fields require field permissions",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carriers plus all carrier section read models",
        },
        CarrierRouteDocumentationEntry {
            route: "PATCH /api/carriers/:id",
            route_kind: "api",
            request_fields: "profile, status, owner, identifiers, service fields, expected updated timestamp, idempotency key, CSRF",
            response_fields: "updated carrier, changed_fields, assignment eligibility summary",
            permissions: "carrier update/admin permission with company scope and CSRF",
            stable_errors: "not_found, carrier_update_no_changes, invalid_carrier_status, carrier_permission_denied, carrier_update_failed, carrier_update_audit_failed",
            audit_requirement: "carrier_update audit with changed fields, before/after-safe values, idempotency key, and correlation id",
            dependencies: "carriers, carrier_audit_events, CSRF, idempotency store, assignment eligibility recalculation",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/contacts",
            route_kind: "api",
            request_fields: "carrier id path parameter",
            response_fields: "contacts[] with dispatch, billing, after-hours, inactive, and preference flags",
            permissions: "carrier read permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_contacts_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carrier existence check, carrier_contacts",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers/:id/contacts",
            route_kind: "api",
            request_fields: "name, email, phone, role, preferred method, inactive flag, idempotency key, CSRF",
            response_fields: "created contact",
            permissions: "carrier update/admin permission with CSRF",
            stable_errors: "not_found, invalid_carrier_contact, carrier_permission_denied, carrier_contact_create_failed, carrier_contact_create_audit_failed",
            audit_requirement: "carrier_contact_create audit",
            dependencies: "carrier existence check, carrier_contacts, carrier_audit_events, idempotency store",
        },
        CarrierRouteDocumentationEntry {
            route: "PATCH /api/carriers/:id/contacts/:contact_id",
            route_kind: "api",
            request_fields: "contact id, contact fields, inactive flag, idempotency key, CSRF",
            response_fields: "updated contact and changed_fields",
            permissions: "carrier update/admin permission with CSRF",
            stable_errors: "not_found, invalid_carrier_contact, carrier_permission_denied, carrier_contact_update_failed, carrier_contact_update_audit_failed",
            audit_requirement: "carrier_contact_update audit",
            dependencies: "carrier existence check, carrier_contacts, carrier_audit_events, idempotency store",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/documents",
            route_kind: "api",
            request_fields: "carrier id path parameter",
            response_fields: "documents[] with type, status, expiration, verification, permission-safe links",
            permissions: "carrier read permission; sensitive document links require document permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_documents_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carrier_documents, documents, carrier existence check",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers/:id/documents",
            route_kind: "api",
            request_fields: "document id, type, status, expiration, verification state, notes, idempotency key, CSRF",
            response_fields: "document link",
            permissions: "carrier document/update permission with CSRF",
            stable_errors: "not_found, invalid_carrier_document, carrier_document_create_failed, carrier_document_create_audit_failed",
            audit_requirement: "carrier_document_create audit",
            dependencies: "carrier_documents, documents, carrier_audit_events, idempotency store",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/compliance",
            route_kind: "api",
            request_fields: "carrier id path parameter",
            response_fields: "compliance state, blockers, authority links, document evidence, hold reason",
            permissions: "carrier read or compliance permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_compliance_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carrier_compliance, carrier_authority, carrier_documents, carrier_audit_events",
        },
        CarrierRouteDocumentationEntry {
            route: "PUT /api/carriers/:id/compliance",
            route_kind: "api",
            request_fields: "compliance state, hold reason, authority evidence, notes, idempotency key, CSRF",
            response_fields: "updated compliance summary and assignment eligibility",
            permissions: "carrier compliance/admin permission with CSRF",
            stable_errors: "not_found, invalid_carrier_compliance_state, missing_carrier_compliance_hold_reason, carrier_compliance_update_failed, carrier_compliance_audit_failed",
            audit_requirement: "carrier_compliance_update audit with before/after compliance state",
            dependencies: "carrier_compliance, carrier_authority, carrier_documents, carrier_audit_events, assignment eligibility recalculation",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/insurance",
            route_kind: "api",
            request_fields: "carrier id path parameter",
            response_fields: "insurance policies, missing/expired/expiring state, certificate links, hold reason",
            permissions: "carrier read or insurance permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_insurance_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carrier_insurance, carrier_documents, carrier_audit_events",
        },
        CarrierRouteDocumentationEntry {
            route: "PUT /api/carriers/:id/insurance",
            route_kind: "api",
            request_fields: "policy rows, coverage, dates, certificate ids, hold reason, idempotency key, CSRF",
            response_fields: "updated insurance summary and assignment eligibility",
            permissions: "carrier insurance/admin permission with CSRF",
            stable_errors: "not_found, invalid_carrier_insurance_policy, missing_carrier_insurance_hold_reason, carrier_insurance_update_failed, carrier_insurance_audit_failed",
            audit_requirement: "carrier_insurance_update audit",
            dependencies: "carrier_insurance, carrier_documents, carrier_audit_events, assignment eligibility recalculation",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/authority",
            route_kind: "api",
            request_fields: "carrier id path parameter",
            response_fields: "authority status, MC/DOT evidence, safety state, revocation state",
            permissions: "carrier read or compliance permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_authority_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carrier_authority, carrier_compliance, carrier_documents",
        },
        CarrierRouteDocumentationEntry {
            route: "PUT /api/carriers/:id/authority",
            route_kind: "api",
            request_fields: "authority status, identifiers, safety evidence, document links, idempotency key, CSRF",
            response_fields: "updated authority summary and compliance state",
            permissions: "carrier compliance/admin permission with CSRF",
            stable_errors: "not_found, invalid_carrier_authority_state, carrier_authority_update_failed, carrier_authority_audit_failed",
            audit_requirement: "carrier_authority_update audit",
            dependencies: "carrier_authority, carrier_compliance, carrier_audit_events, idempotency store",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/lanes",
            route_kind: "api",
            request_fields: "carrier id path parameter",
            response_fields: "lanes[] with origin, destination, equipment, preference, rate and assignment state",
            permissions: "carrier read permission; restricted rates require rate permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_lanes_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carrier_lanes, locations, carrier_rate_agreements",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers/:id/lanes",
            route_kind: "api",
            request_fields: "origin, destination, equipment, preference, rate summary, notes, idempotency key, CSRF",
            response_fields: "created lane",
            permissions: "carrier update/admin permission with CSRF; rate fields require rate permission",
            stable_errors: "not_found, invalid_carrier_lane, duplicate_carrier_lane, carrier_lane_create_failed, carrier_lane_create_audit_failed",
            audit_requirement: "carrier_lane_create audit",
            dependencies: "carrier_lanes, carrier_audit_events, idempotency store",
        },
        CarrierRouteDocumentationEntry {
            route: "PATCH /api/carriers/:id/lanes/:lane_id",
            route_kind: "api",
            request_fields: "lane id, lane fields, inactive flag, idempotency key, CSRF",
            response_fields: "updated lane and changed_fields",
            permissions: "carrier update/admin permission with CSRF; rate fields require rate permission",
            stable_errors: "not_found, invalid_carrier_lane, carrier_lane_update_failed, carrier_lane_update_audit_failed",
            audit_requirement: "carrier_lane_update audit",
            dependencies: "carrier_lanes, carrier_audit_events, idempotency store",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/performance",
            route_kind: "api",
            request_fields: "carrier id path parameter, optional period/window",
            response_fields: "scorecard, loads, tenders, tracking, claims, lane metrics, financial redaction state",
            permissions: "carrier read permission; financial metrics require rate or finance permissions",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_performance_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "loads, tenders, tracking, claims, carrier_rate_agreements, carrier_performance_snapshots",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/rates",
            route_kind: "api",
            request_fields: "carrier id path parameter",
            response_fields: "rate agreements, lane rates, accessorials, permission-redacted financial fields",
            permissions: "carrier read plus rate permission for restricted values",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_rates_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carrier_rate_agreements, carrier_lanes, rate redaction policy",
        },
        CarrierRouteDocumentationEntry {
            route: "PUT /api/carriers/:id/rates",
            route_kind: "api",
            request_fields: "rate agreements, effective dates, accessorials, notes, idempotency key, CSRF",
            response_fields: "updated rates and changed_fields",
            permissions: "carrier rate/admin permission with CSRF",
            stable_errors: "not_found, invalid_carrier_rate, carrier_rate_financial_forbidden, carrier_rates_update_failed, carrier_rates_audit_failed",
            audit_requirement: "carrier_rates_update audit with restricted values redacted when required",
            dependencies: "carrier_rate_agreements, carrier_audit_events, idempotency store",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/packet",
            route_kind: "api",
            request_fields: "carrier id path parameter",
            response_fields: "packet checklist, required documents, payment setup, tracking setup, blockers",
            permissions: "carrier read or onboarding permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_packet_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carrier_packet, carrier_documents, carrier_onboarding, tasks",
        },
        CarrierRouteDocumentationEntry {
            route: "PUT /api/carriers/:id/packet",
            route_kind: "api",
            request_fields: "packet checklist fields, payment/tracking setup flags, document links, idempotency key, CSRF",
            response_fields: "updated packet summary and onboarding blockers",
            permissions: "carrier onboarding/admin permission with CSRF",
            stable_errors: "not_found, invalid_carrier_packet, carrier_packet_update_failed, carrier_packet_audit_failed",
            audit_requirement: "carrier_packet_update audit",
            dependencies: "carrier_packet, carrier_documents, carrier_onboarding, carrier_audit_events",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/onboarding",
            route_kind: "api",
            request_fields: "carrier id path parameter",
            response_fields: "onboarding checklist, blockers, approvals, documents, tasks",
            permissions: "carrier read or onboarding permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_onboarding_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carrier_onboarding, carrier_packet, carrier_documents, carrier_tasks, carrier_approval",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers/:id/onboarding/actions",
            route_kind: "api",
            request_fields: "action key, reason, owner, due date, idempotency key, CSRF",
            response_fields: "updated onboarding state, blockers, audit evidence",
            permissions: "carrier onboarding/admin permission with CSRF",
            stable_errors: "not_found, invalid_carrier_onboarding_action, carrier_onboarding_action_failed, carrier_onboarding_audit_failed",
            audit_requirement: "carrier_onboarding_action audit",
            dependencies: "carrier_onboarding, carrier_packet, carrier_approval, carrier_tasks, carrier_audit_events",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/approval",
            route_kind: "api",
            request_fields: "carrier id path parameter",
            response_fields: "approval state, approver, decision, prerequisites, blocker summary",
            permissions: "carrier read or approval permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_approval_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carrier_approval, carrier_onboarding, carrier_compliance, carrier_insurance",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers/:id/approval",
            route_kind: "api",
            request_fields: "decision, reason, approver, conditions, idempotency key, CSRF",
            response_fields: "updated approval and assignment eligibility",
            permissions: "carrier approval/admin permission with CSRF",
            stable_errors: "not_found, invalid_carrier_approval_decision, carrier_approval_failed, carrier_approval_audit_failed",
            audit_requirement: "carrier_approval_decision audit",
            dependencies: "carrier_approval, carrier_onboarding, carrier_audit_events, assignment eligibility recalculation",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/block",
            route_kind: "api",
            request_fields: "carrier id path parameter",
            response_fields: "block state, reason, owner, assignment impact, restore eligibility",
            permissions: "carrier read or block permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_block_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carrier_blocks, carrier status, assignment eligibility",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers/:id/block",
            route_kind: "api",
            request_fields: "reason, owner, effective date, review date, idempotency key, CSRF",
            response_fields: "blocked carrier state and assignment blockers",
            permissions: "carrier block/admin permission with CSRF",
            stable_errors: "not_found, missing_carrier_block_reason, carrier_block_failed, carrier_block_audit_failed",
            audit_requirement: "carrier_block audit",
            dependencies: "carrier_blocks, carriers, carrier_audit_events, assignment eligibility recalculation",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers/:id/block/restore",
            route_kind: "api",
            request_fields: "restore reason, approval evidence, idempotency key, CSRF",
            response_fields: "restored block state and assignment eligibility",
            permissions: "carrier block/admin permission with CSRF",
            stable_errors: "not_found, missing_carrier_restore_reason, carrier_block_restore_failed, carrier_block_restore_audit_failed",
            audit_requirement: "carrier_block_restore audit",
            dependencies: "carrier_blocks, carriers, carrier_audit_events, assignment eligibility recalculation",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers/:id/restore",
            route_kind: "api",
            request_fields: "restore reason, status target, idempotency key, CSRF",
            response_fields: "restored carrier state and assignment blockers",
            permissions: "carrier restore/admin permission with CSRF",
            stable_errors: "not_found, missing_carrier_restore_reason, carrier_restore_failed, carrier_restore_audit_failed",
            audit_requirement: "carrier_restore audit",
            dependencies: "carriers, carrier_blocks, carrier_audit_events, assignment eligibility recalculation",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/load-history",
            route_kind: "api",
            request_fields: "carrier id, limit, cursor, date window",
            response_fields: "load history rows, counts, next cursor, redacted financial fields",
            permissions: "carrier read permission; restricted financial fields require finance permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_load_history_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "loads, load events, carrier id links, redaction policy",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/tender-history",
            route_kind: "api",
            request_fields: "carrier id, limit, cursor, date window",
            response_fields: "tender history rows, accept/reject metrics, next cursor",
            permissions: "carrier read permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_tender_history_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "tenders, loads, carrier id links",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/communication-history",
            route_kind: "api",
            request_fields: "carrier id, limit, cursor, type filter",
            response_fields: "communication rows with channel, timestamp, owner, task/document links",
            permissions: "carrier read permission; sensitive notes require permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_communication_history_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carrier communications, tasks, documents, redaction policy",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/tasks",
            route_kind: "api",
            request_fields: "carrier id, status, owner, limit, cursor",
            response_fields: "tasks[] linked to carrier conditions and onboarding blockers",
            permissions: "carrier read or tasks read permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_tasks_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "tasks, carrier_onboarding, carrier compliance/insurance/block state",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers/:id/tasks",
            route_kind: "api",
            request_fields: "title, owner, due date, source condition, notes, idempotency key, CSRF",
            response_fields: "created task linked to carrier",
            permissions: "carrier update or tasks create permission with CSRF",
            stable_errors: "not_found, missing_carrier_task_title, carrier_task_create_failed, carrier_task_audit_failed",
            audit_requirement: "carrier_task_create audit",
            dependencies: "tasks, carrier_tasks, carrier_audit_events, idempotency store",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/duplicate-candidates",
            route_kind: "api",
            request_fields: "carrier id, match threshold",
            response_fields: "duplicate candidates with MC/DOT/SCAC/name match reasons and merge risk",
            permissions: "carrier read or duplicate review permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_duplicate_candidates_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carriers, duplicate lookup indexes, carrier_audit_events",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers/:id/duplicate-review",
            route_kind: "api",
            request_fields: "duplicate carrier id, decision, reason, idempotency key, CSRF",
            response_fields: "duplicate review decision and audit evidence",
            permissions: "carrier duplicate review/admin permission with CSRF",
            stable_errors: "not_found, invalid_carrier_duplicate_review, carrier_duplicate_review_failed, carrier_duplicate_review_audit_failed",
            audit_requirement: "carrier_duplicate_review audit",
            dependencies: "duplicate lookup, carrier_duplicate_reviews, carrier_audit_events, idempotency store",
        },
        CarrierRouteDocumentationEntry {
            route: "POST /api/carriers/:id/merge",
            route_kind: "api",
            request_fields: "survivor id, duplicate id, merge confirmation, reason, idempotency key, CSRF",
            response_fields: "merge result, survivor carrier id, moved sections, audit evidence",
            permissions: "carrier merge/admin permission with CSRF",
            stable_errors: "not_found, invalid_carrier_merge, carrier_merge_failed, carrier_merge_audit_failed",
            audit_requirement: "carrier_merge audit with irreversible marker and moved section summary",
            dependencies: "carriers, contacts, documents, lanes, rates, tasks, claims, duplicate reviews, carrier_audit_events",
        },
        CarrierRouteDocumentationEntry {
            route: "GET /api/carriers/:id/claims-incidents",
            route_kind: "api",
            request_fields: "carrier id, status, limit, cursor",
            response_fields: "claims and incidents with owner, status, dates, permission-redacted financial values",
            permissions: "carrier read; claim amount requires claims or finance permission",
            stable_errors: "authentication_required, forbidden, missing_company_scope, database_unconfigured, not_found, carrier_claims_incidents_query_failed",
            audit_requirement: "read-only route; no audit required",
            dependencies: "carrier_claims_incidents, loads, documents, tasks, redaction policy",
        },
        CarrierRouteDocumentationEntry {
            route: "PUT /api/carriers/:id/claims-incidents",
            route_kind: "api",
            request_fields: "claim/incident rows, status, owner, amount, dates, linked records, notes, idempotency key, CSRF",
            response_fields: "updated claims/incidents and changed_fields",
            permissions: "carrier claims/admin permission with CSRF; amount fields require finance permission",
            stable_errors: "not_found, invalid_carrier_claim_incident, carrier_claim_financial_forbidden, carrier_claims_incidents_update_failed, carrier_claims_incidents_audit_failed",
            audit_requirement: "carrier_claims_incidents_update audit with redacted financial values when required",
            dependencies: "carrier_claims_incidents, loads, documents, tasks, carrier_audit_events, idempotency store",
        },
    ]
}

fn carrier_acceptance_criteria() -> &'static [CarrierAcceptanceCriterion] {
    &[
        CarrierAcceptanceCriterion {
            area: "directory",
            done_criteria: "Carrier directory renders real company-scoped rows, route-backed filters, pagination, sort order, safe empty states, assignment blockers, and no demo records",
            measurable_evidence: "GET /api/carriers status, row count, active filters, selected page limit, no-placeholder confirmation, assignment blocker sample, accessibility evidence, and browser support evidence",
            linked_tests: "carrier_route_documentation_contract_covers_browser_and_api_routes; carrier_browser_support_contract_covers_scroll_forms_modals_filters_exports_mobile_and_unsupported_browsers; scripts/carriers-route-documentation-check.ps1",
            production_review: "QA owner reviews directory evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "profile",
            done_criteria: "Carrier profile detail hydrates the selected company-scoped carrier and rejects missing, guessed, or cross-company ids",
            measurable_evidence: "GET /api/carriers/:id status, selected carrier id, visible profile fields, stable not_found evidence, restricted-field redaction evidence, and correlation id",
            linked_tests: "carrier_inspector_exposes_required_flat_sections_and_routes; carrier_post_deploy_smoke_contract_verifies_session_list_detail_sections_and_permissioned_fields",
            production_review: "Engineering owner reviews profile evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "contacts",
            done_criteria: "Carrier contacts list, create, and update workflows validate contact fields, respect inactive and after-hours routing flags, and write audit evidence for mutations",
            measurable_evidence: "GET /api/carriers/:id/contacts, POST /api/carriers/:id/contacts, PATCH /api/carriers/:id/contacts/:contact_id, contact count, validation sample, changed_fields, idempotency key, and audit evidence",
            linked_tests: "carrier_route_documentation_contract_covers_browser_and_api_routes; carrier_release_blocker_contract_covers_required_blockers_checklist_and_signoff",
            production_review: "Operations owner reviews contact evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "compliance",
            done_criteria: "Carrier compliance state loads and saves authority, safety, document, and hold evidence while preserving assignment blockers",
            measurable_evidence: "GET /api/carriers/:id/compliance, PUT /api/carriers/:id/compliance, hold reason sample, blocker count, changed_fields, carrier_compliance_update audit evidence, and assignment eligibility result",
            linked_tests: "carrier_production_runbook_contract_covers_failures_diagnosis_fix_paths_and_smoke_checks; carrier_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Compliance owner reviews compliance evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "insurance",
            done_criteria: "Carrier insurance policies load and save coverage, expiration, certificate, and hold state while blocking assignment when evidence is missing or expired",
            measurable_evidence: "GET /api/carriers/:id/insurance, PUT /api/carriers/:id/insurance, policy count, expired/missing count, certificate link evidence, changed_fields, carrier_insurance_update audit evidence, and assignment eligibility result",
            linked_tests: "carrier_production_runbook_contract_covers_failures_diagnosis_fix_paths_and_smoke_checks; carrier_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Compliance owner reviews insurance evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "documents",
            done_criteria: "Carrier document routes load and create required document links, status, verification, expiration, and permission-safe document references without cross-company data",
            measurable_evidence: "GET /api/carriers/:id/documents, POST /api/carriers/:id/documents, document count, required/expired count, changed_fields, carrier_document_create audit evidence, and redacted link evidence",
            linked_tests: "carrier_route_documentation_contract_covers_browser_and_api_routes; carrier_accessibility_contract_targets_wcag_aa_keyboard_focus_labels_and_screen_reader_errors",
            production_review: "Compliance owner reviews document evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "lanes",
            done_criteria: "Carrier lanes load, create, and update lane coverage, equipment, preference, and rate summaries while keeping rate fields permission-gated",
            measurable_evidence: "GET /api/carriers/:id/lanes, POST /api/carriers/:id/lanes, PATCH /api/carriers/:id/lanes/:lane_id, lane count, duplicate validation sample, changed_fields, audit evidence, and rate redaction evidence",
            linked_tests: "carrier_route_documentation_contract_covers_browser_and_api_routes; carrier_release_blocker_contract_covers_required_blockers_checklist_and_signoff",
            production_review: "Operations owner reviews lane evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "equipment",
            done_criteria: "Carrier equipment coverage is visible in directory, profile, lane, assignment, compliance, and onboarding evidence with canonical equipment codes and no free-text assignment bypass",
            measurable_evidence: "GET /api/carriers, GET /api/carriers/:id, GET /api/carriers/:id/lanes, equipment code list, lane equipment count, assignment eligibility evidence, and validation sample",
            linked_tests: "carrier_route_documentation_contract_covers_browser_and_api_routes; carrier_post_deploy_smoke_contract_verifies_session_list_detail_sections_and_permissioned_fields",
            production_review: "Operations owner reviews equipment evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "performance",
            done_criteria: "Carrier performance hydrates bounded scorecard sections for loads, tenders, tracking, claims, lanes, and rates with financial values redacted without permission",
            measurable_evidence: "GET /api/carriers/:id/performance status, scorecard section count, p95/p99 budget evidence, query-plan evidence, restricted financial redaction evidence, and not_found sample",
            linked_tests: "carrier_performance_budget_contract_covers_all_routes_and_query_plans; carrier_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Engineering owner reviews performance evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "rates",
            done_criteria: "Carrier rate agreements load and save effective rates, lane rates, accessorials, and notes with restricted financial values permission-gated and audited",
            measurable_evidence: "GET /api/carriers/:id/rates, PUT /api/carriers/:id/rates, agreement count, permission set, redacted_fields, changed_fields, and carrier_rates_update audit evidence",
            linked_tests: "carrier_release_blocker_contract_covers_required_blockers_checklist_and_signoff; carrier_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Finance owner reviews rates and redaction evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "onboarding",
            done_criteria: "Carrier onboarding checklist, packet, approval, actions, documents, tasks, and blockers load and update without approving carriers that fail prerequisites",
            measurable_evidence: "GET /api/carriers/:id/onboarding, POST /api/carriers/:id/onboarding/actions, GET /api/carriers/:id/packet, PUT /api/carriers/:id/packet, GET /api/carriers/:id/approval, POST /api/carriers/:id/approval, blocker count, task count, audit evidence, and assignment eligibility result",
            linked_tests: "carrier_production_runbook_contract_covers_failures_diagnosis_fix_paths_and_smoke_checks; carrier_post_deploy_smoke_contract_verifies_session_list_detail_sections_and_permissioned_fields",
            production_review: "Carrier operations owner reviews onboarding evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "permissions",
            done_criteria: "Carrier browser controls and API routes enforce read, create, update, export, compliance, insurance, rate, finance, claims, merge, block, restore, onboarding, and admin permissions consistently",
            measurable_evidence: "permission matrix row, visible control state, API status, stable error code, denied-action evidence, redacted field list, export redaction state, and no restricted values in unpermissioned evidence",
            linked_tests: "carrier_release_blocker_contract_covers_required_blockers_checklist_and_signoff; carrier_post_deploy_smoke_contract_verifies_session_list_detail_sections_and_permissioned_fields",
            production_review: "Security owner reviews permission evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "import",
            done_criteria: "Carrier import validation reports accepted, rejected, warning, parser, duplicate, and error counts without creating records, and import execution requires a validated token",
            measurable_evidence: "POST /api/carriers/import/validate result, created_count=0, validation token state, duplicate MC/DOT/SCAC/name evidence, POST /api/carriers/import result, idempotency evidence, and carrier_import audit evidence",
            linked_tests: "carrier_production_runbook_contract_covers_failures_diagnosis_fix_paths_and_smoke_checks; carrier_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Engineering owner reviews import evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "export",
            done_criteria: "Carrier export returns scoped CSV for permitted operators, redacts rate, tax, banking, risk-note, claim, and restricted profile fields, caps row volume, and audits filters and row counts",
            measurable_evidence: "GET /api/carriers/export status, row count, active filters, redacted_fields, permission set, idempotency key, carrier_export audit evidence, and no restricted values in sanitized evidence",
            linked_tests: "carrier_release_blocker_contract_covers_required_blockers_checklist_and_signoff; carrier_route_documentation_contract_covers_browser_and_api_routes",
            production_review: "Finance owner and security owner review export evidence before production release",
        },
        CarrierAcceptanceCriterion {
            area: "monitoring",
            done_criteria: "Carrier production metrics, alerts, runbook, post-deploy smoke, route docs, release blockers, acceptance criteria, browser support, accessibility, and performance gates exist and have owners",
            measurable_evidence: "monitoring alert owner, runbook section, smoke script result, release blocker result, route documentation result, docs/carriers-acceptance-criteria.md result, performance budget result, accessibility/browser support result, and correlation-safe evidence",
            linked_tests: "carrier_production_runbook_contract_covers_failures_diagnosis_fix_paths_and_smoke_checks; carrier_post_deploy_smoke_contract_verifies_session_list_detail_sections_and_permissioned_fields; scripts/carriers-acceptance-criteria-check.ps1",
            production_review: "Engineering owner and QA owner review monitoring evidence before production release",
        },
    ]
}

fn carrier_lifecycle_allowed_transitions() -> &'static [CarrierLifecycleTransition] {
    &[
        CarrierLifecycleTransition {
            from_state: "onboarding",
            to_state: "active",
            route: "POST /api/carriers/:id/approval",
            required_permission: "carrier approval/admin permission",
            required_evidence:
                "approved packet, compliance clear, insurance clear, authority valid, payment/tracking setup, and no assignment blockers",
            side_effects:
                "set approved status, clear onboarding blockers, recalculate assignment eligibility, emit carrier_approval_decision audit",
        },
        CarrierLifecycleTransition {
            from_state: "onboarding",
            to_state: "inactive",
            route: "PATCH /api/carriers/:id",
            required_permission: "carrier update/admin permission",
            required_evidence: "operator reason and no active dispatch assignment",
            side_effects:
                "set inactive status, block assignment, preserve onboarding evidence, emit carrier_update audit",
        },
        CarrierLifecycleTransition {
            from_state: "active",
            to_state: "inactive",
            route: "PATCH /api/carriers/:id",
            required_permission: "carrier update/admin permission",
            required_evidence: "operator reason and open-load impact review",
            side_effects:
                "set inactive status, remove from default assignment pools, emit carrier_update audit",
        },
        CarrierLifecycleTransition {
            from_state: "inactive",
            to_state: "active",
            route: "POST /api/carriers/:id/restore",
            required_permission: "carrier restore/admin permission",
            required_evidence:
                "restore reason, compliance clear, insurance clear, authority valid, and approval evidence",
            side_effects:
                "restore active status, recalculate assignment eligibility, emit carrier_restore audit",
        },
        CarrierLifecycleTransition {
            from_state: "active",
            to_state: "blocked",
            route: "POST /api/carriers/:id/block",
            required_permission: "carrier block/admin permission",
            required_evidence: "block reason, owner, effective date, and review date",
            side_effects:
                "set blocked status, block assignment, create blocker evidence, emit carrier_block audit",
        },
        CarrierLifecycleTransition {
            from_state: "blocked",
            to_state: "restored",
            route: "POST /api/carriers/:id/block/restore",
            required_permission: "carrier block/admin permission",
            required_evidence: "restore reason, approval evidence, and blocker resolution evidence",
            side_effects:
                "clear block state, preserve block history, recalculate assignment eligibility, emit carrier_block_restore audit",
        },
        CarrierLifecycleTransition {
            from_state: "restored",
            to_state: "active",
            route: "POST /api/carriers/:id/restore",
            required_permission: "carrier restore/admin permission",
            required_evidence: "final restore reason and clear compliance, insurance, authority, and onboarding evidence",
            side_effects:
                "set active status, reopen default assignment eligibility, emit carrier_restore audit",
        },
        CarrierLifecycleTransition {
            from_state: "active",
            to_state: "compliance hold",
            route: "PUT /api/carriers/:id/compliance",
            required_permission: "carrier compliance/admin permission",
            required_evidence: "hold reason and compliance owner",
            side_effects:
                "set compliance hold, block assignment, emit carrier_compliance_update audit",
        },
        CarrierLifecycleTransition {
            from_state: "compliance hold",
            to_state: "active",
            route: "PUT /api/carriers/:id/compliance",
            required_permission: "carrier compliance/admin permission",
            required_evidence: "resolved compliance evidence and authorized approval reason",
            side_effects:
                "clear compliance hold, recalculate assignment eligibility, emit carrier_compliance_update audit",
        },
        CarrierLifecycleTransition {
            from_state: "active",
            to_state: "insurance hold",
            route: "PUT /api/carriers/:id/insurance",
            required_permission: "carrier insurance/admin permission",
            required_evidence: "hold reason, expired or missing policy evidence, and insurance owner",
            side_effects:
                "set insurance hold, block assignment, emit carrier_insurance_update audit",
        },
        CarrierLifecycleTransition {
            from_state: "insurance hold",
            to_state: "active",
            route: "PUT /api/carriers/:id/insurance",
            required_permission: "carrier insurance/admin permission",
            required_evidence: "current policy evidence, certificate evidence, and authorized approval reason",
            side_effects:
                "clear insurance hold, recalculate assignment eligibility, emit carrier_insurance_update audit",
        },
        CarrierLifecycleTransition {
            from_state: "active",
            to_state: "do-not-use",
            route: "POST /api/carriers/:id/block",
            required_permission: "carrier block/admin permission",
            required_evidence: "do-not-use reason, executive or compliance approval, and review owner",
            side_effects:
                "set do-not-use status, permanently block assignment until reviewed, emit carrier_block audit",
        },
        CarrierLifecycleTransition {
            from_state: "do-not-use",
            to_state: "restored",
            route: "POST /api/carriers/:id/block/restore",
            required_permission: "carrier block/admin permission",
            required_evidence: "do-not-use restore approval, risk review, and compliance/insurance clearance",
            side_effects:
                "clear do-not-use state into restored review, keep assignment blocked until final restore, emit carrier_block_restore audit",
        },
        CarrierLifecycleTransition {
            from_state: "inactive",
            to_state: "archived",
            route: "PATCH /api/carriers/:id",
            required_permission: "carrier archive/admin permission",
            required_evidence: "archive reason, no active loads, no open claims, and retention review",
            side_effects:
                "set archived status, remove from active views, block assignment, emit carrier_update audit",
        },
        CarrierLifecycleTransition {
            from_state: "archived",
            to_state: "restored",
            route: "POST /api/carriers/:id/restore",
            required_permission: "carrier restore/admin permission",
            required_evidence: "restore reason, retention review, compliance/insurance recheck, docs/carriers-lifecycle-state-machine.md, and scripts/carriers-lifecycle-state-machine-check.ps1",
            side_effects:
                "set restored status, keep assignment blocked pending active transition, emit carrier_restore audit",
        },
    ]
}

fn carrier_lifecycle_blocked_transitions() -> &'static [CarrierLifecycleBlockedTransition] {
    &[
        CarrierLifecycleBlockedTransition {
            from_state: "onboarding",
            to_state: "active",
            stable_error: "carrier_lifecycle_onboarding_incomplete",
            reason: "packet, approval, compliance, insurance, authority, payment, or tracking prerequisite is incomplete",
            recovery_route: "GET /api/carriers/:id/onboarding",
        },
        CarrierLifecycleBlockedTransition {
            from_state: "blocked",
            to_state: "active",
            stable_error: "carrier_lifecycle_restore_review_required",
            reason: "blocked carriers must enter restored review before active assignment",
            recovery_route: "POST /api/carriers/:id/block/restore",
        },
        CarrierLifecycleBlockedTransition {
            from_state: "do-not-use",
            to_state: "active",
            stable_error: "carrier_lifecycle_do_not_use_review_required",
            reason: "do-not-use carriers require risk review and restored state before active assignment",
            recovery_route: "POST /api/carriers/:id/block/restore",
        },
        CarrierLifecycleBlockedTransition {
            from_state: "archived",
            to_state: "active",
            stable_error: "carrier_lifecycle_archived_restore_required",
            reason: "archived carriers must be restored and rechecked before active assignment",
            recovery_route: "POST /api/carriers/:id/restore",
        },
        CarrierLifecycleBlockedTransition {
            from_state: "compliance hold",
            to_state: "active",
            stable_error: "carrier_lifecycle_compliance_hold_unresolved",
            reason: "compliance hold cannot clear without resolved compliance evidence and audit reason",
            recovery_route: "PUT /api/carriers/:id/compliance",
        },
        CarrierLifecycleBlockedTransition {
            from_state: "insurance hold",
            to_state: "active",
            stable_error: "carrier_lifecycle_insurance_hold_unresolved",
            reason: "insurance hold cannot clear without current policy and certificate evidence",
            recovery_route: "PUT /api/carriers/:id/insurance",
        },
        CarrierLifecycleBlockedTransition {
            from_state: "active",
            to_state: "archived",
            stable_error: "carrier_lifecycle_archive_requires_inactive",
            reason: "active carriers must be made inactive and checked for open loads or claims before archive",
            recovery_route: "PATCH /api/carriers/:id",
        },
        CarrierLifecycleBlockedTransition {
            from_state: "inactive",
            to_state: "active",
            stable_error: "carrier_lifecycle_active_prerequisites_missing",
            reason: "inactive carriers need restore reason plus clear compliance, insurance, authority, and approval evidence",
            recovery_route: "POST /api/carriers/:id/restore",
        },
    ]
}

fn carrier_approval_matrix_rules() -> &'static [CarrierApprovalMatrixRule] {
    &[
        CarrierApprovalMatrixRule {
            rule_key: "standard_low_risk_clear",
            carrier_type: "standard",
            risk_level: "low",
            compliance_state: "clear",
            insurance_state: "clear",
            customer_restriction: "none",
            payment_profile_state: "verified",
            approver_role: "carrier operations owner",
            owner_queue: "carrier-operations-approval",
            unauthorized_error: "carrier_approval_matrix_unauthorized_approval",
            audit_operation: "carrier_approval_matrix_decision",
        },
        CarrierApprovalMatrixRule {
            rule_key: "new_carrier_medium_risk",
            carrier_type: "new",
            risk_level: "medium",
            compliance_state: "clear",
            insurance_state: "clear",
            customer_restriction: "none",
            payment_profile_state: "verified",
            approver_role: "carrier sales manager",
            owner_queue: "carrier-sales-approval",
            unauthorized_error: "carrier_approval_matrix_unauthorized_approval",
            audit_operation: "carrier_approval_matrix_decision",
        },
        CarrierApprovalMatrixRule {
            rule_key: "compliance_review_required",
            carrier_type: "any",
            risk_level: "any",
            compliance_state: "review",
            insurance_state: "clear",
            customer_restriction: "none",
            payment_profile_state: "verified",
            approver_role: "compliance owner",
            owner_queue: "carrier-compliance-approval",
            unauthorized_error: "carrier_approval_matrix_compliance_approval_required",
            audit_operation: "carrier_approval_matrix_compliance_decision",
        },
        CarrierApprovalMatrixRule {
            rule_key: "compliance_hold_blocked",
            carrier_type: "any",
            risk_level: "any",
            compliance_state: "hold",
            insurance_state: "any",
            customer_restriction: "any",
            payment_profile_state: "any",
            approver_role: "compliance owner",
            owner_queue: "carrier-compliance-approval",
            unauthorized_error: "carrier_approval_matrix_compliance_hold_blocks_approval",
            audit_operation: "carrier_approval_matrix_blocked_decision",
        },
        CarrierApprovalMatrixRule {
            rule_key: "insurance_review_required",
            carrier_type: "any",
            risk_level: "any",
            compliance_state: "clear",
            insurance_state: "review",
            customer_restriction: "none",
            payment_profile_state: "verified",
            approver_role: "insurance owner",
            owner_queue: "carrier-insurance-approval",
            unauthorized_error: "carrier_approval_matrix_insurance_approval_required",
            audit_operation: "carrier_approval_matrix_insurance_decision",
        },
        CarrierApprovalMatrixRule {
            rule_key: "insurance_hold_blocked",
            carrier_type: "any",
            risk_level: "any",
            compliance_state: "any",
            insurance_state: "hold",
            customer_restriction: "any",
            payment_profile_state: "any",
            approver_role: "insurance owner",
            owner_queue: "carrier-insurance-approval",
            unauthorized_error: "carrier_approval_matrix_insurance_hold_blocks_approval",
            audit_operation: "carrier_approval_matrix_blocked_decision",
        },
        CarrierApprovalMatrixRule {
            rule_key: "customer_restricted_carrier",
            carrier_type: "any",
            risk_level: "medium",
            compliance_state: "clear",
            insurance_state: "clear",
            customer_restriction: "restricted",
            payment_profile_state: "verified",
            approver_role: "customer operations owner",
            owner_queue: "customer-carrier-restriction-approval",
            unauthorized_error: "carrier_approval_matrix_customer_restriction_approval_required",
            audit_operation: "carrier_approval_matrix_customer_restriction_decision",
        },
        CarrierApprovalMatrixRule {
            rule_key: "payment_profile_unverified",
            carrier_type: "any",
            risk_level: "any",
            compliance_state: "clear",
            insurance_state: "clear",
            customer_restriction: "none",
            payment_profile_state: "unverified",
            approver_role: "accounting owner",
            owner_queue: "carrier-accounting-approval",
            unauthorized_error: "carrier_approval_matrix_payment_profile_approval_required",
            audit_operation: "carrier_approval_matrix_payment_decision",
        },
        CarrierApprovalMatrixRule {
            rule_key: "high_risk_or_claims",
            carrier_type: "any",
            risk_level: "high",
            compliance_state: "clear",
            insurance_state: "clear",
            customer_restriction: "none",
            payment_profile_state: "verified",
            approver_role: "risk owner",
            owner_queue: "carrier-risk-approval",
            unauthorized_error: "carrier_approval_matrix_risk_approval_required",
            audit_operation: "carrier_approval_matrix_risk_decision",
        },
        CarrierApprovalMatrixRule {
            rule_key: "do_not_use_reactivation",
            carrier_type: "any",
            risk_level: "critical",
            compliance_state: "review",
            insurance_state: "review",
            customer_restriction: "restricted",
            payment_profile_state: "review",
            approver_role: "executive approver",
            owner_queue: "carrier-executive-approval",
            unauthorized_error: "carrier_approval_matrix_executive_approval_required",
            audit_operation: "carrier_approval_matrix_executive_decision",
        },
    ]
}

fn carrier_master_data_governance_rules() -> &'static [CarrierMasterDataGovernanceRule] {
    &[
        CarrierMasterDataGovernanceRule {
            data_domain: "identity_profile",
            source_of_truth: "carrier profile record",
            data_steward: "carrier operations steward",
            accountable_owner: "carrier operations owner",
            governed_fields: "legal_name; dba_name; carrier_type; mc_number; dot_number; scac; tax_identifier",
            approval_route: "PATCH /api/carriers/:id",
            approval_required_for: "legal identity, identifier, and carrier classification changes after onboarding approval",
            stable_error: "carrier_master_data_governance_missing_approval",
            audit_operation: "carrier_master_data_governance_decision",
        },
        CarrierMasterDataGovernanceRule {
            data_domain: "authority_credentials",
            source_of_truth: "FMCSA authority evidence and carrier authority record",
            data_steward: "compliance steward",
            accountable_owner: "compliance owner",
            governed_fields: "authority_status; mc_number; dot_number; operating_authority; safety_rating; authority_evidence",
            approval_route: "PUT /api/carriers/:id/authority",
            approval_required_for: "authority, safety rating, or regulated identifier changes",
            stable_error: "carrier_master_data_governance_source_of_truth_conflict",
            audit_operation: "carrier_master_data_governance_decision",
        },
        CarrierMasterDataGovernanceRule {
            data_domain: "insurance_profile",
            source_of_truth: "verified certificate of insurance and carrier insurance record",
            data_steward: "insurance steward",
            accountable_owner: "insurance owner",
            governed_fields: "policy_number; insurer; coverage_limits; expiration_date; certificate_status; insurance_hold",
            approval_route: "PUT /api/carriers/:id/insurance",
            approval_required_for: "coverage, expiration, certificate, or insurance hold changes",
            stable_error: "carrier_master_data_governance_missing_approval",
            audit_operation: "carrier_master_data_governance_decision",
        },
        CarrierMasterDataGovernanceRule {
            data_domain: "payment_profile",
            source_of_truth: "accounting vendor profile",
            data_steward: "accounting steward",
            accountable_owner: "accounting owner",
            governed_fields: "remittance_address; payment_terms; banking_status; tax_document_status; factor_status",
            approval_route: "GET /api/carriers/:id/rates",
            approval_required_for: "payment, remittance, tax, factor, or settlement-affecting changes",
            stable_error: "carrier_master_data_governance_unauthorized_change",
            audit_operation: "carrier_master_data_governance_decision",
        },
        CarrierMasterDataGovernanceRule {
            data_domain: "operating_profile",
            source_of_truth: "carrier operations profile",
            data_steward: "carrier operations steward",
            accountable_owner: "carrier operations owner",
            governed_fields: "operating_regions; equipment_offered; tracking_capability; after_hours_coverage; dispatch_preferences",
            approval_route: "PATCH /api/carriers/:id",
            approval_required_for: "operating capability changes used for assignment eligibility",
            stable_error: "carrier_master_data_governance_steward_required",
            audit_operation: "carrier_master_data_governance_decision",
        },
        CarrierMasterDataGovernanceRule {
            data_domain: "lane_and_rate_profile",
            source_of_truth: "approved lane and rate agreements",
            data_steward: "pricing steward",
            accountable_owner: "finance owner",
            governed_fields: "lane_origin; lane_destination; equipment_code; linehaul_rate; fuel_terms; accessorial_terms",
            approval_route: "PUT /api/carriers/:id/rates",
            approval_required_for: "rate, accessorial, or preferred lane changes",
            stable_error: "carrier_master_data_governance_unauthorized_change",
            audit_operation: "carrier_master_data_governance_decision",
        },
        CarrierMasterDataGovernanceRule {
            data_domain: "lifecycle_status",
            source_of_truth: "carrier lifecycle state machine",
            data_steward: "carrier operations steward",
            accountable_owner: "carrier operations owner",
            governed_fields: "status; onboarding_state; approval_state; block_state; restore_reason; archive_reason",
            approval_route: "POST /api/carriers/:id/approval",
            approval_required_for: "status, onboarding, approval, block, restore, or archive state changes",
            stable_error: "carrier_master_data_governance_missing_approval",
            audit_operation: "carrier_master_data_governance_decision",
        },
        CarrierMasterDataGovernanceRule {
            data_domain: "customer_restrictions",
            source_of_truth: "customer-specific carrier restriction record",
            data_steward: "customer operations steward",
            accountable_owner: "customer operations owner",
            governed_fields: "restricted_customer; blocked_customer; customer_approval_required; restriction_reason; expiration_date",
            approval_route: "POST /api/carriers/:id/block",
            approval_required_for: "customer-specific blocked, restricted, preferred, or override changes",
            stable_error: "carrier_master_data_governance_missing_approval",
            audit_operation: "carrier_master_data_governance_decision",
        },
        CarrierMasterDataGovernanceRule {
            data_domain: "contact_directory",
            source_of_truth: "carrier contact directory",
            data_steward: "carrier operations steward",
            accountable_owner: "carrier operations owner",
            governed_fields: "primary_contact; dispatch_contact; after_hours_contact; billing_contact; inactive_contact; routing_flags",
            approval_route: "PATCH /api/carriers/:id/contacts/:contact_id",
            approval_required_for: "primary, after-hours, billing, or routing contact changes",
            stable_error: "carrier_master_data_governance_steward_required",
            audit_operation: "carrier_master_data_governance_decision",
        },
        CarrierMasterDataGovernanceRule {
            data_domain: "risk_and_claims_profile",
            source_of_truth: "risk review and claims incident record",
            data_steward: "risk steward",
            accountable_owner: "risk owner",
            governed_fields: "risk_level; fraud_flag; claims_status; incident_severity; do_not_use_reason; review_outcome",
            approval_route: "PUT /api/carriers/:id/claims-incidents",
            approval_required_for: "risk, fraud, claims, incident, or do-not-use decision changes",
            stable_error: "carrier_master_data_governance_unauthorized_change",
            audit_operation: "carrier_master_data_governance_decision",
        },
    ]
}

fn carrier_canonical_status_glossary() -> &'static [CarrierCanonicalStatus] {
    &[
        CarrierCanonicalStatus {
            machine_status: "onboarding",
            operator_label: "Onboarding",
            status_category: "lifecycle",
            allowed_transitions: "active; inactive",
        },
        CarrierCanonicalStatus {
            machine_status: "active",
            operator_label: "Active",
            status_category: "lifecycle",
            allowed_transitions: "inactive; blocked; compliance_hold; insurance_hold; do_not_use",
        },
        CarrierCanonicalStatus {
            machine_status: "inactive",
            operator_label: "Inactive",
            status_category: "lifecycle",
            allowed_transitions: "active; archived",
        },
        CarrierCanonicalStatus {
            machine_status: "blocked",
            operator_label: "Blocked",
            status_category: "lifecycle",
            allowed_transitions: "restored",
        },
        CarrierCanonicalStatus {
            machine_status: "compliance_hold",
            operator_label: "Compliance Hold",
            status_category: "lifecycle",
            allowed_transitions: "active",
        },
        CarrierCanonicalStatus {
            machine_status: "insurance_hold",
            operator_label: "Insurance Hold",
            status_category: "lifecycle",
            allowed_transitions: "active",
        },
        CarrierCanonicalStatus {
            machine_status: "do_not_use",
            operator_label: "Do Not Use",
            status_category: "lifecycle",
            allowed_transitions: "restored",
        },
        CarrierCanonicalStatus {
            machine_status: "archived",
            operator_label: "Archived",
            status_category: "lifecycle",
            allowed_transitions: "restored",
        },
        CarrierCanonicalStatus {
            machine_status: "restored",
            operator_label: "Restored",
            status_category: "lifecycle",
            allowed_transitions: "active",
        },
        CarrierCanonicalStatus {
            machine_status: "compliance_clear",
            operator_label: "Compliance Clear",
            status_category: "compliance",
            allowed_transitions: "compliance_review; compliance_hold",
        },
        CarrierCanonicalStatus {
            machine_status: "compliance_review",
            operator_label: "Compliance Review",
            status_category: "compliance",
            allowed_transitions: "compliance_clear; compliance_hold",
        },
        CarrierCanonicalStatus {
            machine_status: "insurance_clear",
            operator_label: "Insurance Clear",
            status_category: "insurance",
            allowed_transitions: "insurance_review; insurance_hold",
        },
        CarrierCanonicalStatus {
            machine_status: "insurance_review",
            operator_label: "Insurance Review",
            status_category: "insurance",
            allowed_transitions: "insurance_clear; insurance_hold",
        },
        CarrierCanonicalStatus {
            machine_status: "packet_not_started",
            operator_label: "Packet Not Started",
            status_category: "onboarding",
            allowed_transitions: "packet_in_progress",
        },
        CarrierCanonicalStatus {
            machine_status: "packet_in_progress",
            operator_label: "Packet In Progress",
            status_category: "onboarding",
            allowed_transitions: "packet_ready",
        },
        CarrierCanonicalStatus {
            machine_status: "packet_ready",
            operator_label: "Packet Ready",
            status_category: "onboarding",
            allowed_transitions: "packet_approved",
        },
        CarrierCanonicalStatus {
            machine_status: "packet_approved",
            operator_label: "Packet Approved",
            status_category: "onboarding",
            allowed_transitions: "active",
        },
        CarrierCanonicalStatus {
            machine_status: "payment_unverified",
            operator_label: "Payment Unverified",
            status_category: "payment",
            allowed_transitions: "payment_review; payment_verified",
        },
        CarrierCanonicalStatus {
            machine_status: "payment_review",
            operator_label: "Payment Review",
            status_category: "payment",
            allowed_transitions: "payment_verified; payment_unverified",
        },
        CarrierCanonicalStatus {
            machine_status: "payment_verified",
            operator_label: "Payment Verified",
            status_category: "payment",
            allowed_transitions: "payment_review",
        },
        CarrierCanonicalStatus {
            machine_status: "fraud_clear",
            operator_label: "Fraud Clear",
            status_category: "fraud",
            allowed_transitions: "fraud_review; fraud_blocked",
        },
        CarrierCanonicalStatus {
            machine_status: "fraud_review",
            operator_label: "Fraud Review",
            status_category: "fraud",
            allowed_transitions: "fraud_clear; fraud_blocked",
        },
        CarrierCanonicalStatus {
            machine_status: "fraud_blocked",
            operator_label: "Fraud Blocked",
            status_category: "fraud",
            allowed_transitions: "fraud_review",
        },
        CarrierCanonicalStatus {
            machine_status: "assignment_eligible",
            operator_label: "Assignment Eligible",
            status_category: "assignment eligibility",
            allowed_transitions: "assignment_blocked; assignment_override_available",
        },
        CarrierCanonicalStatus {
            machine_status: "assignment_blocked",
            operator_label: "Assignment Blocked",
            status_category: "assignment eligibility",
            allowed_transitions: "assignment_eligible; assignment_override_available",
        },
        CarrierCanonicalStatus {
            machine_status: "assignment_override_available",
            operator_label: "Assignment Override Available",
            status_category: "assignment eligibility",
            allowed_transitions: "assignment_eligible; assignment_blocked",
        },
    ]
}

fn carrier_canonical_status_label(machine_status: &str) -> Option<&'static str> {
    carrier_canonical_status_glossary()
        .iter()
        .find(|status| status.machine_status == machine_status)
        .map(|status| status.operator_label)
}

fn carrier_seed_reference_data_policies() -> &'static [CarrierReferenceDataPolicy] {
    &[
        CarrierReferenceDataPolicy {
            reference_category: "carrier_types",
            allowed_values: "asset; brokerage; owner_operator; drayage; intermodal; ltl; expedited",
            production_source: "carrier reference data registry",
            fixture_boundary: "local fixtures may use only values listed here and must set fixture_scope=local_test",
            demo_data_guard: "reject demo carrier type seeds in production import, create, and update workflows",
            data_owner: "carrier operations owner",
            stable_error: "carrier_reference_data_invalid_value",
        },
        CarrierReferenceDataPolicy {
            reference_category: "equipment_codes",
            allowed_values: "dry_van; reefer; flatbed; step_deck; power_only; tanker; hazmat_van; intermodal_container",
            production_source: "equipment reference data registry",
            fixture_boundary: "test equipment fixtures stay under local seed files and cannot hydrate production directories",
            demo_data_guard: "reject demo equipment codes and free-text equipment aliases in production",
            data_owner: "carrier operations owner",
            stable_error: "carrier_reference_data_invalid_value",
        },
        CarrierReferenceDataPolicy {
            reference_category: "compliance_codes",
            allowed_values: "authority_active; authority_inactive; safety_satisfactory; safety_conditional; safety_unsatisfactory; document_missing; document_expired",
            production_source: "compliance reference data registry",
            fixture_boundary: "compliance fixtures must not create production compliance states or document evidence",
            demo_data_guard: "reject demo compliance codes in carrier compliance, authority, import, and onboarding workflows",
            data_owner: "compliance owner",
            stable_error: "carrier_reference_data_invalid_value",
        },
        CarrierReferenceDataPolicy {
            reference_category: "insurance_codes",
            allowed_values: "auto_liability; cargo; general_liability; workers_comp; umbrella; certificate_pending; certificate_verified; certificate_expired",
            production_source: "insurance reference data registry",
            fixture_boundary: "insurance fixtures may use synthetic certificates only when fixture_scope=local_test",
            demo_data_guard: "reject demo insurance policies, fake certificates, and placeholder limits in production",
            data_owner: "insurance owner",
            stable_error: "carrier_reference_data_demo_seed_forbidden",
        },
        CarrierReferenceDataPolicy {
            reference_category: "hold_codes",
            allowed_values: "compliance_hold; insurance_hold; payment_hold; fraud_hold; customer_restriction_hold; do_not_use_hold; legal_hold",
            production_source: "carrier hold reference data registry",
            fixture_boundary: "hold fixtures must not create active production blockers or assignment restrictions",
            demo_data_guard: "reject demo hold codes that would block or unblock production assignment",
            data_owner: "risk owner",
            stable_error: "carrier_reference_data_invalid_value",
        },
        CarrierReferenceDataPolicy {
            reference_category: "onboarding_steps",
            allowed_values: "collect_profile; verify_authority; verify_insurance; collect_packet; approve_packet; setup_payment; setup_tracking; activate_carrier",
            production_source: "carrier onboarding reference data registry",
            fixture_boundary: "onboarding fixtures are local-only and cannot satisfy production activation prerequisites",
            demo_data_guard: "reject demo onboarding steps, fake packet completion, and placeholder approval evidence in production",
            data_owner: "carrier onboarding owner",
            stable_error: "carrier_reference_data_demo_seed_forbidden",
        },
        CarrierReferenceDataPolicy {
            reference_category: "risk_codes",
            allowed_values: "low; medium; high; critical; fraud_clear; fraud_review; fraud_blocked; claims_watch; do_not_use",
            production_source: "carrier risk reference data registry",
            fixture_boundary: "risk fixtures must not alter production fraud, claims, or do-not-use evaluation",
            demo_data_guard: "reject demo risk codes, fake fraud clearances, and placeholder claims outcomes in production",
            data_owner: "risk owner",
            stable_error: "carrier_reference_data_demo_seed_forbidden",
        },
    ]
}

fn carrier_role_matrix_entries() -> &'static [CarrierRoleMatrixEntry] {
    &[
        CarrierRoleMatrixEntry {
            role_key: "dispatcher",
            operator_role: "dispatcher",
            default_permissions: "carriers.read; carriers.contact; carriers.lane; carriers.performance",
            restricted_fields: "tax_id; banking_profile; remittance_address; risk_notes; claim_amount; linehaul_rate; accessorial_terms",
            allowed_actions: "read directory, view assignment blockers, view safe contacts, view lanes, view performance, create tasks",
            denied_actions: "create carrier, export restricted fields, edit compliance, edit insurance, edit rates, merge, block, restore, admin",
            stable_error: "carrier_role_matrix_permission_denied",
        },
        CarrierRoleMatrixEntry {
            role_key: "carrier_sales",
            operator_role: "carrier sales",
            default_permissions: "carriers.read; carriers.create; carriers.update; carriers.contact; carriers.onboarding; carriers.approve",
            restricted_fields: "tax_id; banking_profile; claim_amount; risk_notes",
            allowed_actions: "create carrier, update profile, manage contacts, run onboarding, request approval",
            denied_actions: "edit compliance hold, edit insurance, edit rates, claims financials, merge, admin",
            stable_error: "carrier_role_matrix_permission_denied",
        },
        CarrierRoleMatrixEntry {
            role_key: "compliance",
            operator_role: "compliance",
            default_permissions: "carriers.read; carriers.compliance; carriers.insurance; carriers.document; carriers.approve",
            restricted_fields: "banking_profile; linehaul_rate; accessorial_terms; claim_amount",
            allowed_actions: "view carrier, update compliance, update authority, verify insurance, upload compliance documents, approve compliance holds",
            denied_actions: "edit rates, export financial fields, merge carriers, admin",
            stable_error: "carrier_role_matrix_permission_denied",
        },
        CarrierRoleMatrixEntry {
            role_key: "accounting",
            operator_role: "accounting",
            default_permissions: "carriers.read; carriers.rate; carriers.export; carriers.sensitive",
            restricted_fields: "risk_notes; sensitive_contact; claim_amount",
            allowed_actions: "view payment profile, view tax_id, view banking_profile, view remittance_address, view rates, export permitted finance fields",
            denied_actions: "edit compliance, edit insurance, approve carrier, block carrier, merge, admin",
            stable_error: "carrier_role_matrix_permission_denied",
        },
        CarrierRoleMatrixEntry {
            role_key: "claims",
            operator_role: "claims",
            default_permissions: "carriers.read; carriers.claims; carriers.document",
            restricted_fields: "tax_id; banking_profile; remittance_address; linehaul_rate; accessorial_terms",
            allowed_actions: "view claims, update claims incidents, view claim_amount, view claims documents, view risk notes",
            denied_actions: "create carrier, edit rates, edit insurance, approve carrier, export finance fields, admin",
            stable_error: "carrier_role_matrix_permission_denied",
        },
        CarrierRoleMatrixEntry {
            role_key: "admin",
            operator_role: "admin",
            default_permissions: "carriers.admin; carriers.read; carriers.create; carriers.update; carriers.contact; carriers.compliance; carriers.insurance; carriers.document; carriers.lane; carriers.rate; carriers.performance; carriers.onboarding; carriers.approve; carriers.block; carriers.export; carriers.merge; carriers.claims; carriers.sensitive",
            restricted_fields: "none",
            allowed_actions: "all carrier read, create, update, import, export, compliance, insurance, rate, claims, merge, block, restore, and admin actions",
            denied_actions: "none",
            stable_error: "carrier_role_matrix_permission_denied",
        },
        CarrierRoleMatrixEntry {
            role_key: "read_only",
            operator_role: "read-only",
            default_permissions: "carriers.read",
            restricted_fields: "tax_id; banking_profile; remittance_address; risk_notes; claim_amount; linehaul_rate; accessorial_terms; sensitive_contact",
            allowed_actions: "read directory, read safe profile fields, read safe status and assignment state",
            denied_actions: "create, update, contact mutation, compliance mutation, insurance mutation, rate mutation, export, claims mutation, merge, block, restore, admin",
            stable_error: "carrier_role_matrix_permission_denied",
        },
    ]
}

fn carrier_data_retention_policies() -> &'static [CarrierDataRetentionPolicy] {
    &[
        CarrierDataRetentionPolicy {
            data_domain: "profile",
            retention_period: "7 years after carrier inactive or archived",
            retention_trigger: "carrier lifecycle reaches inactive or archived and no open load, claim, settlement, dispute, or review remains",
            legal_hold_override: "retain while legal hold, regulatory hold, billing dispute, claim, insurance review, or customer dispute is active",
            purge_eligibility: "eligible after retention period expires, no legal hold exists, and no active operational references remain",
            data_owner: "carrier operations owner",
            stable_error: "carrier_retention_not_satisfied",
        },
        CarrierDataRetentionPolicy {
            data_domain: "contacts",
            retention_period: "7 years after carrier inactive or contact removal",
            retention_trigger: "contact is removed, inactivated, or carrier lifecycle closes",
            legal_hold_override: "retain while legal hold, claim, dispute, or communication evidence requires contact custody",
            purge_eligibility: "eligible after retention period expires and no communication, claim, or audit evidence depends on the contact",
            data_owner: "carrier operations owner",
            stable_error: "carrier_retention_not_satisfied",
        },
        CarrierDataRetentionPolicy {
            data_domain: "compliance",
            retention_period: "7 years after compliance evidence superseded or carrier archived",
            retention_trigger: "authority, safety, document, or compliance state is superseded or carrier is archived",
            legal_hold_override: "retain while legal hold, regulatory retention hold, safety review, audit, or claim is active",
            purge_eligibility: "eligible after retention period expires and no regulatory, claim, audit, or assignment review remains",
            data_owner: "compliance owner",
            stable_error: "carrier_retention_legal_hold_active",
        },
        CarrierDataRetentionPolicy {
            data_domain: "insurance",
            retention_period: "7 years after policy expiration or carrier archived",
            retention_trigger: "policy expires, certificate is superseded, or carrier lifecycle closes",
            legal_hold_override: "retain while legal hold, insurance review, claim, customer dispute, or litigation matter is active",
            purge_eligibility: "eligible after retention period expires and all claims, insurance reviews, and disputes are closed",
            data_owner: "insurance owner",
            stable_error: "carrier_retention_legal_hold_active",
        },
        CarrierDataRetentionPolicy {
            data_domain: "documents",
            retention_period: "7 years after document superseded or linked record closes",
            retention_trigger: "document is superseded, expired, deleted, or linked carrier lifecycle closes",
            legal_hold_override: "retain while legal hold, document hold, claim, audit, billing dispute, or regulatory review is active",
            purge_eligibility: "eligible after linked document retention is satisfied, no legal hold exists, and storage references are safe to purge",
            data_owner: "document owner",
            stable_error: "carrier_retention_purge_not_eligible",
        },
        CarrierDataRetentionPolicy {
            data_domain: "lanes",
            retention_period: "5 years after lane inactive or superseded",
            retention_trigger: "lane coverage, equipment, preference, or assignment rule is retired",
            legal_hold_override: "retain while legal hold, customer dispute, carrier dispute, or rate review references the lane",
            purge_eligibility: "eligible after retention period expires and no open load, tender, dispute, or pricing review references the lane",
            data_owner: "carrier operations owner",
            stable_error: "carrier_retention_not_satisfied",
        },
        CarrierDataRetentionPolicy {
            data_domain: "rates",
            retention_period: "7 years after rate agreement expiration",
            retention_trigger: "rate agreement, accessorial, fuel, or settlement term expires or is superseded",
            legal_hold_override: "retain while legal hold, billing dispute, settlement dispute, audit, or tax review is active",
            purge_eligibility: "eligible after retention period expires and no invoice, settlement, audit, dispute, or tax review remains",
            data_owner: "finance owner",
            stable_error: "carrier_retention_legal_hold_active",
        },
        CarrierDataRetentionPolicy {
            data_domain: "onboarding",
            retention_period: "7 years after onboarding completion, rejection, or carrier archived",
            retention_trigger: "onboarding packet is approved, rejected, superseded, or carrier lifecycle closes",
            legal_hold_override: "retain while legal hold, compliance review, insurance review, fraud review, or audit is active",
            purge_eligibility: "eligible after retention period expires and no active approval, packet, compliance, or audit dependency remains",
            data_owner: "carrier onboarding owner",
            stable_error: "carrier_retention_not_satisfied",
        },
        CarrierDataRetentionPolicy {
            data_domain: "performance",
            retention_period: "5 years after scorecard period closes",
            retention_trigger: "performance period closes or source load evidence reaches retention closure",
            legal_hold_override: "retain while legal hold, customer dispute, carrier dispute, claim, or service review references performance",
            purge_eligibility: "eligible after retention period expires and source load, tender, claim, and dispute evidence is closed",
            data_owner: "operations owner",
            stable_error: "carrier_retention_not_satisfied",
        },
        CarrierDataRetentionPolicy {
            data_domain: "payment",
            retention_period: "7 years after final settlement or tax year close",
            retention_trigger: "payment profile, remittance, tax, banking, factor, or settlement evidence is superseded or closed",
            legal_hold_override: "retain while legal hold, tax hold, billing dispute, settlement dispute, audit, or fraud review is active",
            purge_eligibility: "eligible after retention period expires and no payment run, invoice, settlement, tax review, or dispute remains",
            data_owner: "accounting owner",
            stable_error: "carrier_retention_legal_hold_active",
        },
        CarrierDataRetentionPolicy {
            data_domain: "fraud_screening",
            retention_period: "7 years after risk review closes",
            retention_trigger: "fraud, risk, claims-watch, or do-not-use review is closed or superseded",
            legal_hold_override: "retain while legal hold, security investigation, claim, dispute, or executive review is active",
            purge_eligibility: "eligible after retention period expires and no security, claims, dispute, or do-not-use review remains",
            data_owner: "risk owner",
            stable_error: "carrier_retention_legal_hold_active",
        },
        CarrierDataRetentionPolicy {
            data_domain: "communications",
            retention_period: "7 years after communication thread closes",
            retention_trigger: "carrier communication thread, notification, or contact attempt closes",
            legal_hold_override: "retain while legal hold, claim, customer dispute, carrier dispute, audit, or compliance review references communication",
            purge_eligibility: "eligible after retention period expires and no open dispute, claim, compliance review, or audit dependency remains",
            data_owner: "carrier operations owner",
            stable_error: "carrier_retention_not_satisfied",
        },
        CarrierDataRetentionPolicy {
            data_domain: "audit",
            retention_period: "10 years after audit event creation",
            retention_trigger: "carrier audit, import, export, mutation, approval, block, merge, purge, or retention event is written",
            legal_hold_override: "retain while any legal hold, regulatory retention hold, audit hold, security investigation, dispute, claim, or litigation matter is active",
            purge_eligibility: "eligible only through reviewed audit retention cleanup after hold checks and compliance approval",
            data_owner: "compliance owner",
            stable_error: "carrier_retention_purge_not_eligible",
        },
    ]
}

fn carrier_purge_workflow_steps() -> &'static [CarrierPurgeWorkflowStep] {
    &[
        CarrierPurgeWorkflowStep {
            step_key: "admin_permission_gate",
            required_permission: "carriers.admin",
            required_evidence: "authenticated company-scoped admin session, purge reason, CSRF token, idempotency key, and correlation id",
            blocked_when: "actor lacks carriers.admin or company scope",
            stable_error: "carrier_purge_permission_denied",
            audit_operation: "carrier_purge_denied",
        },
        CarrierPurgeWorkflowStep {
            step_key: "retention_eligibility_check",
            required_permission: "carriers.admin",
            required_evidence: "expired carrier_data_retention_policies classification, closed lifecycle, no retained documents, and no retained audit dependency",
            blocked_when: "retention period is not satisfied or required retention classification is missing",
            stable_error: "carrier_purge_retention_not_eligible",
            audit_operation: "carrier_purge_eligibility_checked",
        },
        CarrierPurgeWorkflowStep {
            step_key: "affected_records_preview",
            required_permission: "carriers.admin",
            required_evidence: "preview counts for profile, contacts, documents, compliance, insurance, authority, lanes, rates, onboarding, approval, block, restore, tasks, claims, communications, and audit",
            blocked_when: "preview is stale, missing, unacknowledged, or no longer matches the carrier purge candidate",
            stable_error: "carrier_purge_preview_required",
            audit_operation: "carrier_purge_previewed",
        },
        CarrierPurgeWorkflowStep {
            step_key: "legal_hold_block",
            required_permission: "carriers.admin",
            required_evidence: "legal hold, regulatory hold, audit hold, claim hold, billing hold, insurance hold, and dispute hold check",
            blocked_when: "any legal hold or regulatory retention hold is active",
            stable_error: "carrier_purge_legal_hold_active",
            audit_operation: "carrier_purge_blocked",
        },
        CarrierPurgeWorkflowStep {
            step_key: "active_operational_reference_block",
            required_permission: "carriers.admin",
            required_evidence: "open loads, active tenders, invoices, settlements, tasks, claims, documents, customer restrictions, assignments, and STLoads reconciliation check",
            blocked_when: "active operational references exist",
            stable_error: "carrier_purge_active_reference_exists",
            audit_operation: "carrier_purge_blocked",
        },
        CarrierPurgeWorkflowStep {
            step_key: "purge_confirmation",
            required_permission: "carriers.admin",
            required_evidence: "confirm=true, approved preview id, final reason, retention decision, legal hold clear result, and active reference clear result",
            blocked_when: "confirmation, reason, preview acknowledgement, or final eligibility evidence is missing",
            stable_error: "carrier_purge_confirmation_required",
            audit_operation: "carrier_purge_confirmed",
        },
        CarrierPurgeWorkflowStep {
            step_key: "audit_decision",
            required_permission: "carriers.admin",
            required_evidence: "actor, company, carrier id, affected record counts, before purge state, after purge state, reason, route, operation, idempotency key, and correlation id",
            blocked_when: "purge decision audit cannot be written",
            stable_error: "carrier_purge_audit_failed",
            audit_operation: "carrier_purge_decision",
        },
    ]
}

fn carrier_api_version_contracts() -> &'static [CarrierApiVersionContract] {
    &[
        CarrierApiVersionContract {
            contract_key: "carrier_list_response_v1",
            route_family: "GET /api/carriers",
            contract_version: CARRIER_API_CONTRACT_VERSION,
            supported_fields: "contract_version, carriers, limit, cursor, next_cursor, sort, filters, and additive carrier row fields",
            deprecated_fields: "none; legacy payloads may omit contract_version and contract metadata while carriers.v1 remains active",
            backward_compatibility: "missing contract_version defaults to carriers.v1; unknown additive fields are ignored by supported clients",
            stable_error: "carrier_contract_version_unsupported",
        },
        CarrierApiVersionContract {
            contract_key: "carrier_detail_response_v1",
            route_family: "GET /api/carriers/:id",
            contract_version: CARRIER_API_CONTRACT_VERSION,
            supported_fields: "contract_version, carrier profile fields, sections, section_limits, and additive inspector section fields",
            deprecated_fields: "top-level profile fields remain supported for legacy detail clients while nested carrier is preferred",
            backward_compatibility: "legacy detail payloads without contract_version or nested carrier continue to hydrate through flattened profile fields",
            stable_error: "carrier_contract_version_unsupported",
        },
        CarrierApiVersionContract {
            contract_key: "carrier_export_response_v1",
            route_family: "GET /api/carriers/export",
            contract_version: CARRIER_API_CONTRACT_VERSION,
            supported_fields: "x-sabertms-contract-version, export column allowlist, filters, selected ids, redaction state, and generated timestamp",
            deprecated_fields: "unversioned export metadata is deprecated but accepted while carriers.v1 is the only active carrier contract",
            backward_compatibility: "CSV exports keep existing columns additive-only, preserve active integrations, and surface carriers.v1 through response metadata",
            stable_error: "carrier_contract_version_missing",
        },
        CarrierApiVersionContract {
            contract_key: "carrier_section_response_v1",
            route_family: "carrier section GET routes",
            contract_version: CARRIER_API_CONTRACT_VERSION,
            supported_fields: "contract_version plus contacts, documents, compliance, insurance, authority, lanes, rates, packet, onboarding, approval, block, load history, tender history, communication history, tasks, duplicate candidates, claims incidents, legal hold, and audit fields",
            deprecated_fields: "none; omitted optional section arrays default to empty collections",
            backward_compatibility: "older section clients may omit optional arrays and contract_version metadata; frontend defaults preserve empty sections",
            stable_error: "carrier_contract_version_unsupported",
        },
        CarrierApiVersionContract {
            contract_key: "carrier_mutation_response_v1",
            route_family: "carrier POST, PATCH, PUT, restore, approval, block, duplicate review, merge, and onboarding action routes",
            contract_version: CARRIER_API_CONTRACT_VERSION,
            supported_fields: "contract_version, carrier id, mutation state, updated_at, stable error, correlation id, idempotency key, and route-owned audit operation",
            deprecated_fields: "unversioned mutation success envelopes are deprecated for new integrations",
            backward_compatibility: "active integrations may keep reading existing top-level mutation fields while ignoring contract_version",
            stable_error: "carrier_contract_version_missing",
        },
        CarrierApiVersionContract {
            contract_key: "carrier_legacy_compatibility_v1",
            route_family: "all carrier API routes",
            contract_version: CARRIER_API_CONTRACT_VERSION,
            supported_fields: "contract_version is additive and never removes existing v1 fields without a new documented carrier contract",
            deprecated_fields: "removed fields are not allowed inside carriers.v1; deprecated fields must remain readable until a new contract version ships",
            backward_compatibility: "missing contract_version is treated as carriers.v1 for active integrations",
            stable_error: "carrier_contract_version_unsupported",
        },
    ]
}

fn carrier_sandbox_record_policies() -> &'static [CarrierSandboxRecordPolicy] {
    &[
        CarrierSandboxRecordPolicy {
            control_key: "carrier_sandbox_mark_record",
            route_family: "POST /api/carriers and PATCH /api/carriers/:id",
            marker_fields: "sandbox_record, test_record, sandbox_reason, sandbox_owner, sandbox_created_at, sandbox_created_by",
            production_blocked_actions: "record marking is allowed only with company scope, reason, actor, CSRF token, idempotency key, and correlation id",
            default_view_behavior: "sandbox and test carrier records must show an explicit inspector marker when opened from non-default views",
            stable_error: "carrier_sandbox_reason_required",
            audit_operation: "carrier_sandbox_record_policy_update",
        },
        CarrierSandboxRecordPolicy {
            control_key: "carrier_sandbox_default_production_view",
            route_family: "GET /api/carriers",
            marker_fields: "sandbox_record and test_record",
            production_blocked_actions: "default production list, dashboard, assignment search, export preview, and notification recipient views exclude sandbox carriers",
            default_view_behavior: "carrier_default_production_view_allows_row returns false when sandbox_record or test_record is true",
            stable_error: "carrier_sandbox_default_excludes_record",
            audit_operation: "carrier_sandbox_default_view_filtered",
        },
        CarrierSandboxRecordPolicy {
            control_key: "carrier_sandbox_production_load_block",
            route_family: "load assignment and tender acceptance carrier reads",
            marker_fields: "sandbox_record, test_record, production_blocked_actions",
            production_blocked_actions: "prevent sandbox carriers from production loads, load assignment, tender assignment, dispatch, and STLoads handoff",
            default_view_behavior: "sandbox carriers stay hidden from default production load assignment searches",
            stable_error: "carrier_sandbox_record_blocked",
            audit_operation: "carrier_sandbox_production_load_blocked",
        },
        CarrierSandboxRecordPolicy {
            control_key: "carrier_sandbox_export_block",
            route_family: "GET /api/carriers/export",
            marker_fields: "sandbox_record, test_record, sandbox_reason",
            production_blocked_actions: "prevent sandbox carriers from production exports unless an explicit sandbox export scope is requested and audited",
            default_view_behavior: "default production exports exclude sandbox and test carrier rows",
            stable_error: "carrier_sandbox_record_blocked",
            audit_operation: "carrier_sandbox_export_blocked",
        },
        CarrierSandboxRecordPolicy {
            control_key: "carrier_sandbox_assignment_block",
            route_family: "carrier assignment workflows",
            marker_fields: "sandbox_record, test_record, assignment_state, assignment_blockers",
            production_blocked_actions: "prevent sandbox carriers from customer, load, lane, capacity, and tender assignment workflows",
            default_view_behavior: "assignment pickers hide sandbox carriers unless a sandbox-only context is active",
            stable_error: "carrier_sandbox_record_blocked",
            audit_operation: "carrier_sandbox_assignment_blocked",
        },
        CarrierSandboxRecordPolicy {
            control_key: "carrier_sandbox_compliance_automation_block",
            route_family: "carrier compliance automation workflows",
            marker_fields: "sandbox_record, test_record, compliance_state, authority_state, insurance_state",
            production_blocked_actions: "prevent sandbox carriers from FMCSA refresh, insurance automation, document automation, compliance escalation, and approval automation",
            default_view_behavior: "compliance automation queues exclude sandbox carriers by default",
            stable_error: "carrier_sandbox_record_blocked",
            audit_operation: "carrier_sandbox_compliance_automation_blocked",
        },
        CarrierSandboxRecordPolicy {
            control_key: "carrier_sandbox_payment_workflow_block",
            route_family: "carrier payment workflows",
            marker_fields: "sandbox_record, test_record, banking_profile, tax_id, packet_state",
            production_blocked_actions: "prevent sandbox carriers from settlements, carrier payment runs, remittance, factoring handoff, and payment notifications",
            default_view_behavior: "payment and settlement queues exclude sandbox carriers by default",
            stable_error: "carrier_sandbox_record_blocked",
            audit_operation: "carrier_sandbox_payment_workflow_blocked",
        },
        CarrierSandboxRecordPolicy {
            control_key: "carrier_sandbox_customer_notification_block",
            route_family: "customer notification workflows",
            marker_fields: "sandbox_record, test_record, communication history, notification recipients",
            production_blocked_actions: "prevent sandbox carriers from customer-facing notifications, shipment status emails, tracking notifications, and service alerts",
            default_view_behavior: "customer notification recipient selection excludes sandbox carriers by default",
            stable_error: "carrier_sandbox_record_blocked",
            audit_operation: "carrier_sandbox_customer_notification_blocked",
        },
        CarrierSandboxRecordPolicy {
            control_key: "carrier_sandbox_audit",
            route_family: "all carrier sandbox policy reads and writes",
            marker_fields: "sandbox_record, test_record, sandbox_reason, sandbox_owner, sandbox_created_at, sandbox_created_by, production_blocked_actions",
            production_blocked_actions: "write audit evidence before allowing sandbox marker changes or blocked production-use decisions to complete",
            default_view_behavior: "audit rows remain company-scoped and visible in the carrier inspector audit context",
            stable_error: "carrier_sandbox_audit_failed",
            audit_operation: "carrier_sandbox_record_policy_update",
        },
    ]
}

fn carrier_customer_specific_restriction_policies(
) -> &'static [CarrierCustomerSpecificRestrictionPolicy] {
    &[
        CarrierCustomerSpecificRestrictionPolicy {
            control_key: "carrier_customer_restriction_store",
            route_family: "GET /api/carriers/:id, PATCH /api/carriers/:id, and customer-carrier assignment reads",
            stored_fields: "customer_id, customer_name, restriction_state, restriction_reason, approval_requirement, compliance_requirement, service_rules, effective_at, expiration_at, assignment_blockers, override_allowed, and audit_state",
            assignment_evaluation: "load customer id and carrier id must resolve customer-specific restrictions before assignment eligibility is accepted",
            loads_surface: "Loads and New Load receive customer-specific blocker details with stable customer and carrier identifiers",
            stable_error: "carrier_customer_restriction_blocked",
            audit_operation: "carrier_customer_restriction_update",
        },
        CarrierCustomerSpecificRestrictionPolicy {
            control_key: "carrier_customer_restriction_assignment_evaluation",
            route_family: "carrier assignment, tender acceptance, dispatch, lane matching, and capacity search",
            stored_fields: "customer_id, carrier_id, restriction_state, approval_requirement, compliance_requirement, service_rules, assignment_blockers",
            assignment_evaluation: "blocked restrictions deny assignment; approval_required and compliance_required restrictions require satisfied evidence or approved override before assignment",
            loads_surface: "assignment evaluation returns actionable blocker copy for Loads and New Load instead of silently hiding the carrier",
            stable_error: "carrier_customer_restriction_blocked",
            audit_operation: "carrier_customer_restriction_assignment_evaluated",
        },
        CarrierCustomerSpecificRestrictionPolicy {
            control_key: "carrier_customer_restriction_loads_blocker",
            route_family: "Loads carrier assignment and existing load carrier edits",
            stored_fields: "customer_id, load_id, carrier_id, assignment_blockers, override_allowed",
            assignment_evaluation: "loads assignment cannot assign a carrier to a restricted customer until blockers, approval requirements, and compliance requirements are cleared",
            loads_surface: "Loads shows blocker source, customer name, restriction state, required approval, compliance requirement, service rules, and override availability",
            stable_error: "carrier_customer_restriction_approval_required",
            audit_operation: "carrier_customer_restriction_load_blocked",
        },
        CarrierCustomerSpecificRestrictionPolicy {
            control_key: "carrier_customer_restriction_new_load_blocker",
            route_family: "New Load carrier search, quote, tender, and save workflows",
            stored_fields: "customer_id, carrier_id, restriction_state, service_rules, assignment_blockers",
            assignment_evaluation: "New Load assignment must evaluate customer-specific carrier restrictions before quote, tender, save, or dispatch actions can use the carrier",
            loads_surface: "New Load shows customer-specific restriction blockers before carrier selection is committed",
            stable_error: "carrier_customer_restriction_compliance_required",
            audit_operation: "carrier_customer_restriction_new_load_blocked",
        },
        CarrierCustomerSpecificRestrictionPolicy {
            control_key: "carrier_customer_restriction_audit",
            route_family: "all customer-specific carrier restriction reads, writes, evaluations, overrides, and blocked assignment attempts",
            stored_fields: "customer_id, carrier_id, before state, after state, actor, route, reason, idempotency key, correlation id, and affected load when present",
            assignment_evaluation: "assignment restriction decisions must write audit evidence before a block, warning, override, approval, or compliance-gated assignment result is final",
            loads_surface: "Loads and New Load blocker decisions link to route-owned audit evidence for supervisor review",
            stable_error: "carrier_customer_restriction_audit_failed",
            audit_operation: "carrier_customer_restriction_audit",
        },
    ]
}

fn carrier_blocked_customer_policies() -> &'static [CarrierBlockedCustomerPolicy] {
    &[
        CarrierBlockedCustomerPolicy {
            control_key: "carrier_blocked_customer_store",
            route_family: "GET /api/carriers/:id, PATCH /api/carriers/:id, assignment reads, and customer-carrier governance reads",
            stored_fields: "customer_id, customer_name, block_reason, effective_at, expiration_at, approver, override_allowed, override_reason_required, override_policy, assignment_blockers, and audit_state",
            assignment_policy: "blocked customer rows are effective by date window and prevent assignment unless an authorized override policy permits it",
            override_policy: "override policy must declare role, allowed route, reason requirement, expiration handling, and audit operation",
            stable_error: "carrier_blocked_customer_assignment_blocked",
            audit_operation: "carrier_blocked_customer_update",
        },
        CarrierBlockedCustomerPolicy {
            control_key: "carrier_blocked_customer_assignment_block",
            route_family: "carrier assignment, load assignment, tender acceptance, dispatch, lane matching, and capacity search",
            stored_fields: "customer_id, carrier_id, block_reason, effective_at, expiration_at, assignment_blockers",
            assignment_policy: "carrier assignment to blocked customers is denied while the block is effective and no approved override is present",
            override_policy: "assignment remains blocked when override_allowed is false or actor lacks customer-carrier override permission",
            stable_error: "carrier_blocked_customer_assignment_blocked",
            audit_operation: "carrier_blocked_customer_assignment_blocked",
        },
        CarrierBlockedCustomerPolicy {
            control_key: "carrier_blocked_customer_override_policy",
            route_family: "authorized assignment override and supervisor approval workflows",
            stored_fields: "customer_id, carrier_id, override_allowed, override_policy, approver, expiration_at",
            assignment_policy: "authorized override can clear the assignment blocker only for the scoped customer, carrier, route, and reason",
            override_policy: "override requires permitted role, active override window, supervisor approval when configured, and route-owned audit evidence",
            stable_error: "carrier_blocked_customer_override_forbidden",
            audit_operation: "carrier_blocked_customer_override_decision",
        },
        CarrierBlockedCustomerPolicy {
            control_key: "carrier_blocked_customer_override_reason",
            route_family: "authorized assignment override workflows",
            stored_fields: "customer_id, carrier_id, block_reason, override_reason_required, override_policy",
            assignment_policy: "override attempts without a required reason keep assignment blocked",
            override_policy: "when override_reason_required is true, the operator reason must be non-empty, redaction-safe, and audited",
            stable_error: "carrier_blocked_customer_override_reason_required",
            audit_operation: "carrier_blocked_customer_override_reason_recorded",
        },
        CarrierBlockedCustomerPolicy {
            control_key: "carrier_blocked_customer_audit",
            route_family: "blocked customer create, update, expire, override, assignment block, and restore decisions",
            stored_fields: "customer_id, carrier_id, before state, after state, actor, route, reason, approver, idempotency key, correlation id, and affected load when present",
            assignment_policy: "block and override decisions must write audit evidence before assignment state is final",
            override_policy: "override audit keeps original block reason, override reason, approver, route, and expiration context",
            stable_error: "carrier_blocked_customer_audit_failed",
            audit_operation: "carrier_blocked_customer_audit",
        },
    ]
}

fn carrier_preferred_customer_policies() -> &'static [CarrierPreferredCustomerPolicy] {
    &[
        CarrierPreferredCustomerPolicy {
            control_key: "carrier_preferred_customer_store",
            route_family: "GET /api/carriers/:id, PATCH /api/carriers/:id, and customer-carrier preference reads",
            stored_fields: "customer_id, customer_name, preference_state, customer_specific_notes, lane_planning_notes, capacity_planning_notes, effective_at, expiration_at, assignment_priority, and audit_state",
            assignment_surface: "preferred customer context remains attached to the carrier assignment candidate when the load customer matches",
            planning_linkage: "preferred customer records link to lane planning, recurring capacity, seasonal capacity, preferred regions, and capacity notes",
            stable_error: "carrier_preferred_customer_update_failed",
            audit_operation: "carrier_preferred_customer_update",
        },
        CarrierPreferredCustomerPolicy {
            control_key: "carrier_preferred_customer_assignment_surface",
            route_family: "carrier assignment, load assignment, tender acceptance, dispatch, lane matching, and capacity search",
            stored_fields: "customer_id, carrier_id, preference_state, customer_specific_notes, assignment_priority",
            assignment_surface: "carrier assignment shows customer-specific notes, preference state, priority, and assignment guidance before selection",
            planning_linkage: "assignment preference uses lane and capacity context when matching a preferred customer to a carrier",
            stable_error: "carrier_preferred_customer_assignment_context_missing",
            audit_operation: "carrier_preferred_customer_assignment_viewed",
        },
        CarrierPreferredCustomerPolicy {
            control_key: "carrier_preferred_customer_lane_planning",
            route_family: "GET /api/carriers/:id/lanes, POST /api/carriers/:id/lanes, and PATCH /api/carriers/:id/lanes/:lane_id",
            stored_fields: "customer_id, carrier_id, lane_planning_notes, preferred_regions, preferred_lanes, service rules",
            assignment_surface: "assignment lane matching includes preferred customer notes when the customer, lane, equipment, and region align",
            planning_linkage: "lane planners can compare customer preference, carrier lanes, preferred regions, seasonal notes, and service restrictions",
            stable_error: "carrier_preferred_customer_lane_capacity_context_missing",
            audit_operation: "carrier_preferred_customer_lane_planning_linked",
        },
        CarrierPreferredCustomerPolicy {
            control_key: "carrier_preferred_customer_capacity_planning",
            route_family: "carrier capacity planning, recurring capacity, seasonal capacity, and New Load capacity search",
            stored_fields: "customer_id, carrier_id, capacity_planning_notes, recurring_capacity, seasonal_capacity, available_capacity, assignment_priority",
            assignment_surface: "assignment capacity search elevates preferred customer context without bypassing compliance, block, sandbox, or assignment blockers",
            planning_linkage: "capacity planners can tie preferred customers to recurring capacity, seasonal capacity, and preferred regions",
            stable_error: "carrier_preferred_customer_lane_capacity_context_missing",
            audit_operation: "carrier_preferred_customer_capacity_planning_linked",
        },
        CarrierPreferredCustomerPolicy {
            control_key: "carrier_preferred_customer_audit",
            route_family: "preferred customer create, update, expire, assignment view, lane planning, and capacity planning decisions",
            stored_fields: "customer_id, carrier_id, before state, after state, actor, route, reason, idempotency key, correlation id, and affected load when present",
            assignment_surface: "assignment preference changes and viewed preference context write route-owned audit evidence",
            planning_linkage: "lane and capacity preference changes preserve planning notes and before/after evidence",
            stable_error: "carrier_preferred_customer_audit_failed",
            audit_operation: "carrier_preferred_customer_audit",
        },
    ]
}

fn carrier_legal_hold_workflow_steps() -> &'static [CarrierLegalHoldWorkflowStep] {
    &[
        CarrierLegalHoldWorkflowStep {
            step_key: "legal_hold_read_state",
            required_permission: "carriers.read",
            required_evidence: "current legal_hold_state, hold_reason, hold_owner, effective_at, release_approval, release_reason, released_at, blocked_actions, and audit_state",
            blocked_actions: "read-only; no destructive carrier mutation is performed",
            stable_error: "carrier_legal_hold_query_failed",
            audit_operation: "carrier_legal_hold_read",
        },
        CarrierLegalHoldWorkflowStep {
            step_key: "legal_hold_place",
            required_permission: "carriers.compliance",
            required_evidence: "legal_hold_state=active, hold_reason, hold_owner, effective_at, CSRF token, idempotency key, and correlation id",
            blocked_actions: "place hold is rejected when reason, owner, effective date, or company-scoped permission is missing",
            stable_error: "carrier_legal_hold_reason_required",
            audit_operation: "carrier_legal_hold_placed",
        },
        CarrierLegalHoldWorkflowStep {
            step_key: "legal_hold_active_blockers",
            required_permission: "route owner",
            required_evidence: "active legal hold state and blocked_actions list evaluated before purge, merge, archive, block restore, destructive profile edits, document deletion, compliance deletion, insurance deletion, lane removal, rate removal, and claims or incident deletion",
            blocked_actions: "purge, merge, archive, block restore, destructive profile edits, document deletion, compliance deletion, insurance deletion, lane removal, rate removal, and claims or incident deletion",
            stable_error: "carrier_legal_hold_active",
            audit_operation: "carrier_legal_hold_blocked_action",
        },
        CarrierLegalHoldWorkflowStep {
            step_key: "legal_hold_release_approval",
            required_permission: "carriers.admin",
            required_evidence: "release_approval, release_reason, released_by, released_at, CSRF token, idempotency key, and correlation id",
            blocked_actions: "release is rejected until legal approval and release reason are present",
            stable_error: "carrier_legal_hold_release_approval_required",
            audit_operation: "carrier_legal_hold_released",
        },
        CarrierLegalHoldWorkflowStep {
            step_key: "legal_hold_audit",
            required_permission: "carriers.admin",
            required_evidence: "before and after state, actor, route, operation, idempotency key, correlation id, and stable error when blocked",
            blocked_actions: "legal hold mutation is rejected if the audit event cannot be written",
            stable_error: "carrier_legal_hold_audit_failed",
            audit_operation: "carrier_legal_hold_update",
        },
    ]
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize)]
struct CarrierDetail {
    id: String,
    name: String,
    status: String,
    mc_number: Option<String>,
    dot_number: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    created_at: String,
    updated_at: String,
    legal_name: Option<String>,
    dba_name: Option<String>,
    scac: Option<String>,
    carrier_type: Option<String>,
    owner: Option<String>,
    dispatch_contact: Option<String>,
    after_hours_contact: Option<String>,
    billing_contact: Option<String>,
    remittance_address: Option<String>,
    operating_regions: Option<String>,
    equipment_offered: Option<String>,
    #[serde(default)]
    equipment_profile: Vec<String>,
    #[serde(default)]
    assignment_eligible: bool,
    assignment_state: Option<String>,
    #[serde(default)]
    assignment_blockers: Vec<String>,
    #[serde(default)]
    assignment_override_allowed: bool,
    equipment_count: Option<i64>,
    available_capacity: Option<i64>,
    recurring_capacity: Option<String>,
    seasonal_capacity: Option<String>,
    preferred_regions: Option<String>,
    capacity_notes: Option<String>,
    notes: Option<String>,
    risk_notes: Option<String>,
    audit_summary: Option<String>,
    tax_id: Option<String>,
    banking_profile: Option<String>,
    packet_state: Option<String>,
    onboarding_progress_percent: Option<i32>,
    setup_state: Option<String>,
    #[serde(default)]
    setup_completion_percent: i32,
    #[serde(default)]
    setup_blockers: Vec<String>,
    #[serde(default)]
    setup_correction_routes: Vec<String>,
    #[serde(default)]
    sandbox_record: bool,
    #[serde(default)]
    test_record: bool,
    sandbox_reason: Option<String>,
    sandbox_owner: Option<String>,
    sandbox_created_at: Option<String>,
    sandbox_created_by: Option<String>,
    #[serde(default)]
    production_blocked_actions: Vec<String>,
    sandbox_audit_state: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize)]
struct CarrierSessionResponse {
    user: Option<CarrierSessionUser>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize)]
struct CarrierSessionUser {
    #[serde(default)]
    permissions: Vec<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierApiError {
    error: Option<String>,
    code: Option<String>,
    message: Option<String>,
    correlation_id: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize)]
struct CarrierListResponse {
    #[serde(default = "carrier_default_contract_version")]
    contract_version: String,
    #[serde(default)]
    carriers: Vec<CarrierRow>,
    #[serde(default = "carrier_default_page_limit")]
    limit: usize,
    #[serde(default)]
    cursor: usize,
    next_cursor: Option<usize>,
    #[serde(default)]
    sort: String,
    #[serde(default)]
    filters: Vec<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize)]
struct CarrierDetailResponse {
    #[serde(default = "carrier_default_contract_version")]
    contract_version: String,
    #[serde(flatten)]
    profile: CarrierDetail,
    carrier: Option<CarrierDetail>,
    #[serde(default)]
    sections: CarrierDetailSections,
    #[serde(default)]
    section_limits: CarrierDetailSectionLimits,
}

impl CarrierDetailResponse {
    fn into_profile(self) -> CarrierDetail {
        self.carrier.unwrap_or(self.profile)
    }

    fn profile_ref(&self) -> &CarrierDetail {
        self.carrier.as_ref().unwrap_or(&self.profile)
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize)]
struct CarrierDetailSections {
    #[serde(default)]
    contacts: Vec<CarrierContact>,
    #[serde(default)]
    documents: Vec<CarrierDocument>,
    compliance: Option<CarrierComplianceSummary>,
    insurance: Option<CarrierInsuranceSummary>,
    authority: Option<CarrierAuthoritySummary>,
    #[serde(default)]
    lanes: Vec<CarrierLane>,
    #[serde(default)]
    equipment_profile: Vec<String>,
    onboarding: Option<CarrierOnboardingSummary>,
    performance: Option<CarrierPerformanceSummary>,
    #[serde(default)]
    rates: Vec<CarrierRateAgreement>,
    #[serde(default)]
    tasks: Vec<CarrierTask>,
    #[serde(default)]
    claims_incidents: Vec<CarrierClaimIncident>,
    approval: Option<CarrierApprovalSummary>,
    block: Option<CarrierBlockSummary>,
    legal_hold: Option<CarrierLegalHoldSummary>,
    sandbox: Option<CarrierSandboxSummary>,
    #[serde(default)]
    customer_specific_restrictions: Vec<CarrierCustomerSpecificRestriction>,
    #[serde(default)]
    blocked_customers: Vec<CarrierBlockedCustomer>,
    #[serde(default)]
    preferred_customers: Vec<CarrierPreferredCustomer>,
    #[serde(default)]
    load_history: Vec<CarrierLoadHistory>,
    #[serde(default)]
    tender_history: Vec<CarrierTenderHistory>,
    #[serde(default)]
    communication_history: Vec<CarrierActivityRecord>,
    #[serde(default)]
    field_change_history: Vec<CarrierFieldChangeHistoryRecord>,
    audit_summary: Option<String>,
    risk_summary: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CarrierDetailSectionLimits {
    contacts: usize,
    documents: usize,
    lanes: usize,
    rates: usize,
    tasks: usize,
    claims_incidents: usize,
    load_history: usize,
    tender_history: usize,
    communication_history: usize,
}

impl Default for CarrierDetailSectionLimits {
    fn default() -> Self {
        Self {
            contacts: 25,
            documents: 25,
            lanes: 25,
            rates: 25,
            tasks: 25,
            claims_incidents: 25,
            load_history: 10,
            tender_history: 10,
            communication_history: 10,
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierContact {
    id: String,
    carrier_id: Option<String>,
    name: String,
    email: Option<String>,
    phone: Option<String>,
    role: Option<String>,
    preferred_communication_method: Option<String>,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    do_not_contact: bool,
    created_at: Option<String>,
    updated_at: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierComplianceSummary {
    carrier_id: String,
    authority_status: Option<String>,
    safety_rating: Option<String>,
    fmcsa_snapshot_date: Option<String>,
    insurance_expiration: Option<String>,
    cargo_insurance: Option<String>,
    auto_liability: Option<String>,
    general_liability: Option<String>,
    #[serde(default)]
    w9_on_file: bool,
    #[serde(default)]
    carrier_agreement_on_file: bool,
    hazmat_certification: Option<String>,
    customer_specific_requirements: Option<String>,
    compliance_hold_reason: Option<String>,
    authority_document_id: Option<String>,
    insurance_certificate_document_id: Option<String>,
    w9_document_id: Option<String>,
    carrier_agreement_document_id: Option<String>,
    hazmat_certification_document_id: Option<String>,
    compliance_state: String,
    #[serde(default)]
    assignment_eligible: bool,
    #[serde(default)]
    blockers: Vec<String>,
    #[serde(default)]
    missing: Vec<String>,
    #[serde(default)]
    expired: Vec<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierInsurancePolicy {
    policy_type: String,
    insurer: Option<String>,
    policy_number: Option<String>,
    effective_date: Option<String>,
    expiration_date: Option<String>,
    coverage_amount_cents: Option<i64>,
    certificate_document_id: Option<String>,
    verification_state: String,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    expired: bool,
    #[serde(default)]
    expiring: bool,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierInsuranceSummary {
    carrier_id: String,
    insurance_state: String,
    #[serde(default)]
    assignment_eligible: bool,
    #[serde(default)]
    hold_required: bool,
    hold_reason: Option<String>,
    #[serde(default)]
    policies: Vec<CarrierInsurancePolicy>,
    #[serde(default)]
    missing: Vec<String>,
    #[serde(default)]
    expired: Vec<String>,
    #[serde(default)]
    expiring: Vec<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierAuthoritySummary {
    carrier_id: String,
    authority_status: Option<String>,
    operating_status: Option<String>,
    safety_rating: Option<String>,
    #[serde(default)]
    out_of_service: bool,
    out_of_service_reason: Option<String>,
    verification_source: Option<String>,
    snapshot_date: Option<String>,
    #[serde(default)]
    manual_override: bool,
    manual_override_reason: Option<String>,
    authority_state: String,
    #[serde(default)]
    assignment_eligible: bool,
    #[serde(default)]
    failures: Vec<String>,
    #[serde(default)]
    missing: Vec<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierDocument {
    id: Option<String>,
    carrier_id: String,
    file_name: Option<String>,
    document_type: String,
    document_label: String,
    status: String,
    virus_scan_status: String,
    uploaded_at: String,
    updated_at: String,
    document_url: Option<String>,
    #[serde(default)]
    sensitive: bool,
    #[serde(default)]
    restricted: bool,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierLane {
    id: String,
    carrier_id: String,
    lane_type: String,
    lane_label: String,
    origin: Option<String>,
    destination: Option<String>,
    lane: Option<String>,
    region: Option<String>,
    terminal_location_id: Option<String>,
    pricing_notes: Option<String>,
    service_restrictions: Option<String>,
    seasonal_notes: Option<String>,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    linked_load_count: i64,
    load_search_url: String,
    #[serde(default)]
    assignment_eligible: bool,
    #[serde(default)]
    assignment_override: bool,
    assignment_override_reason: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierRateAgreement {
    id: String,
    carrier_id: String,
    agreement_type: String,
    title: String,
    lane: Option<String>,
    effective_date: Option<String>,
    expiration_date: Option<String>,
    rate_cents: Option<i64>,
    accessorial_terms: Option<String>,
    fuel_expectation: Option<String>,
    detention_terms: Option<String>,
    layover_terms: Option<String>,
    minimum_charge_cents: Option<i64>,
    document_id: Option<String>,
    last_quote_load_id: Option<String>,
    notes: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    document_route: Option<String>,
    last_quote_load_route: Option<String>,
    #[serde(default)]
    rate_restricted: bool,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierOnboardingSummary {
    carrier_id: String,
    carrier_name: String,
    owner: Option<String>,
    readiness_state: String,
    #[serde(default)]
    onboarding_progress_percent: i32,
    #[serde(default)]
    checklist: Vec<CarrierOnboardingChecklistItem>,
    #[serde(default)]
    blockers: Vec<CarrierOnboardingBlocker>,
    #[serde(default)]
    documents: Vec<CarrierOnboardingDocument>,
    #[serde(default)]
    approvals: Vec<CarrierOnboardingApproval>,
    #[serde(default)]
    tasks: Vec<CarrierOnboardingTaskLink>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierOnboardingChecklistItem {
    key: String,
    label: String,
    state: String,
    owner: Option<String>,
    due_at: Option<String>,
    #[serde(default)]
    blocker_keys: Vec<String>,
    #[serde(default)]
    document_routes: Vec<String>,
    #[serde(default)]
    task_routes: Vec<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierOnboardingBlocker {
    key: String,
    label: String,
    owner: Option<String>,
    due_at: Option<String>,
    #[serde(default)]
    document_routes: Vec<String>,
    #[serde(default)]
    task_routes: Vec<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierOnboardingDocument {
    document_type: String,
    document_id: String,
    route: String,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierOnboardingApproval {
    key: String,
    label: String,
    state: String,
    owner: Option<String>,
    due_at: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierOnboardingTaskLink {
    task_id: String,
    title: String,
    status: String,
    queue: Option<String>,
    due_at: Option<String>,
    route: String,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierTask {
    task_id: String,
    title: String,
    status: String,
    task_type: Option<String>,
    priority: Option<String>,
    queue: Option<String>,
    assigned_user_id: Option<String>,
    assigned_user_email: Option<String>,
    due_at: Option<String>,
    condition: String,
    route: String,
    created_at: Option<String>,
    updated_at: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierClaimIncident {
    id: String,
    carrier_id: String,
    record_type: String,
    claim_number: Option<String>,
    title: String,
    severity: String,
    status: String,
    owner: Option<String>,
    load_id: Option<String>,
    document_id: Option<String>,
    task_id: Option<String>,
    amount_cents: Option<i64>,
    description: Option<String>,
    resolution: Option<String>,
    occurred_on: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    load_route: Option<String>,
    document_route: Option<String>,
    task_route: Option<String>,
    #[serde(default)]
    sensitive_restricted: bool,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierApprovalSummary {
    carrier_id: String,
    approval_state: String,
    approver_user_id: Option<String>,
    approver_email: Option<String>,
    approval_reason: Option<String>,
    rejection_reason: Option<String>,
    approved_at: Option<String>,
    rejected_at: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierBlockSummary {
    carrier_id: String,
    block_state: String,
    reason: String,
    owner: Option<String>,
    effective_at: String,
    expires_at: Option<String>,
    created_by_user_id: Option<String>,
    created_by_email: Option<String>,
    restored_at: Option<String>,
    restored_by_user_id: Option<String>,
    restored_by_email: Option<String>,
    restore_reason: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierLoadHistory {
    load_id: String,
    load_number: String,
    load_route: String,
    customer_id: Option<String>,
    customer_name: Option<String>,
    lane: Option<String>,
    origin: Option<String>,
    destination: Option<String>,
    pickup_at: Option<String>,
    delivery_at: Option<String>,
    status: String,
    rate_cents: Option<i64>,
    revenue_cents: Option<i64>,
    cost_cents: Option<i64>,
    #[serde(default)]
    rate_restricted: bool,
    assigned_at: Option<String>,
    unassigned_at: Option<String>,
    updated_at: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierTenderHistory {
    tender_id: Option<String>,
    tender_route: Option<String>,
    tender_events_route: Option<String>,
    browser_edi_route: String,
    load_id: String,
    load_number: Option<String>,
    load_route: Option<String>,
    customer_name: Option<String>,
    trading_partner: Option<String>,
    source: Option<String>,
    lane: Option<String>,
    origin: Option<String>,
    destination: Option<String>,
    pickup_at: Option<String>,
    delivery_at: Option<String>,
    state: String,
    response_deadline_at: Option<String>,
    sent_at: Option<String>,
    responded_at: Option<String>,
    #[serde(default)]
    tender_sla_missed: bool,
    failure_reason: Option<String>,
    updated_at: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierActivityRecord {
    communication_id: String,
    source: String,
    communication_type: String,
    channel: String,
    status: String,
    direction: String,
    subject: Option<String>,
    body_snippet: Option<String>,
    #[serde(default)]
    content_redacted: bool,
    linked_load_id: Option<String>,
    linked_load_number: Option<String>,
    linked_load_route: Option<String>,
    linked_task_id: Option<String>,
    linked_task_route: Option<String>,
    #[serde(default)]
    task_routes: Vec<String>,
    audit_route: Option<String>,
    occurred_at: Option<String>,
    updated_at: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize)]
struct CarrierPerformanceResponse {
    performance: CarrierPerformanceSummary,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierPerformanceSummary {
    carrier_id: String,
    carrier_name: String,
    loads_completed: i64,
    on_time_pickup_rate: Option<f64>,
    on_time_delivery_rate: Option<f64>,
    tender_acceptance_rate: Option<f64>,
    fall_off_rate: Option<f64>,
    tracking_responsiveness_rate: Option<f64>,
    tracking_responsiveness_score: Option<i32>,
    tracking_responsiveness_state: String,
    tracking_responsiveness_tasks_route: Option<String>,
    tracking_responsiveness_inputs: CarrierTrackingResponsivenessInputs,
    claims_count: i64,
    damage_count: i64,
    late_paperwork_count: i64,
    billing_disputes_count: i64,
    customer_complaints_count: i64,
    #[serde(default)]
    lane_performance: Vec<CarrierLanePerformanceSummary>,
    last_used_date: Option<String>,
    #[serde(default)]
    financial_restricted: bool,
    revenue_cents: Option<i64>,
    cost_cents: Option<i64>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierTrackingResponsivenessInputs {
    #[serde(default)]
    check_calls_due: i64,
    #[serde(default)]
    check_calls_on_time: i64,
    #[serde(default)]
    gps_updates_due: i64,
    #[serde(default)]
    gps_updates_on_time: i64,
    #[serde(default)]
    eta_updates_due: i64,
    #[serde(default)]
    eta_updates_on_time: i64,
    #[serde(default)]
    customer_updates_due: i64,
    #[serde(default)]
    customer_updates_ready: i64,
    #[serde(default)]
    late_responses: i64,
    #[serde(default)]
    failed_contact_attempts: i64,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct CarrierLanePerformanceSummary {
    lane: String,
    loads_completed: i64,
    on_time_delivery_rate: f64,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize)]
struct CarrierRow {
    id: String,
    name: String,
    status: String,
    mc_number: Option<String>,
    dot_number: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    updated_at: String,
    insurance_state: Option<String>,
    authority_state: Option<String>,
    safety_state: Option<String>,
    compliance_state: Option<String>,
    preferred_lanes: Option<String>,
    equipment_types: Option<String>,
    #[serde(default)]
    equipment_profile: Vec<String>,
    #[serde(default)]
    assignment_eligible: bool,
    assignment_state: Option<String>,
    #[serde(default)]
    assignment_blockers: Vec<String>,
    #[serde(default)]
    assignment_override_allowed: bool,
    capacity_label: Option<String>,
    equipment_count: Option<i64>,
    available_capacity: Option<i64>,
    recurring_capacity: Option<String>,
    seasonal_capacity: Option<String>,
    preferred_regions: Option<String>,
    capacity_notes: Option<String>,
    open_loads: Option<i64>,
    last_load: Option<String>,
    on_time_score: Option<String>,
    claims_flag: Option<String>,
    tracking_responsiveness: Option<String>,
    assigned_owner: Option<String>,
    risk_flags: Option<String>,
    #[serde(default)]
    sandbox_record: bool,
    #[serde(default)]
    test_record: bool,
    sandbox_reason: Option<String>,
    sandbox_owner: Option<String>,
    sandbox_created_at: Option<String>,
    sandbox_created_by: Option<String>,
    #[serde(default)]
    production_blocked_actions: Vec<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct CarrierFilters {
    q: String,
    status: String,
    equipment: String,
    lane: String,
    region: String,
    safety: String,
    compliance: String,
    insurance: String,
    owner: String,
    flag: String,
    risk: String,
    sort: String,
    limit: usize,
    cursor: usize,
    selected_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum CarrierShellState {
    Loading,
    PermissionDenied,
    Error(String),
    Empty,
    Ready,
}

#[component]
pub fn CarriersPage() -> impl IntoView {
    let navigate = use_navigate();
    let query_map = use_query_map();
    let carriers = create_rw_signal(Vec::<CarrierRow>::new());
    let next_cursor = create_rw_signal(None::<usize>);
    let refresh_tick = create_rw_signal(0usize);
    let loading = create_rw_signal(true);
    let permission_denied = create_rw_signal(false);
    let error = create_rw_signal(None::<String>);
    let permissions = create_rw_signal(Vec::<String>::new());
    let query_map_for_filters = query_map.clone();
    let filters = create_memo(move |_| {
        carrier_filters_from_query_string(&query_map_for_filters.get().to_query_string())
    });

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get(CARRIER_SESSION_ROUTE).send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<CarrierSessionResponse>().await {
                        let _ = permissions.try_set(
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
        let _ = refresh_tick.get();
        let _ = loading.try_set(true);
        let _ = permission_denied.try_set(false);
        let _ = error.try_set(None);
        let _ = carriers.try_set(Vec::new());
        let _ = next_cursor.try_set(None);

        let route = carrier_list_route_for_filters(&filters.get());

        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.ok() => match response.json::<CarrierListResponse>().await
                {
                    Ok(body) => {
                        let _ = next_cursor.try_set(body.next_cursor);
                        let _ = carriers.try_set(body.carriers);
                    }
                    Err(_) => {
                        let _ = error.try_set(Some("Carriers unavailable".to_string()));
                    }
                },
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    let _ = error.try_set(Some(
                        carrier_response_error_message(response, "Carriers").await,
                    ));
                    let _ = permission_denied.try_set(true);
                }
                Ok(response) => {
                    let _ = error.try_set(Some(
                        carrier_response_error_message(response, "Carriers").await,
                    ));
                }
                Err(_) => {
                    let _ = error.try_set(Some("Carriers unavailable".to_string()));
                }
            }

            let _ = loading.try_set(false);
        });
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>"Carriers"</h1>
                </div>
                <button
                    class="primary-action"
                    type="button"
                    disabled=move || !carrier_can_create(&permissions.get())
                    aria-disabled=move || (!carrier_can_create(&permissions.get())).to_string()
                >
                    "New Carrier"
                </button>
            </header>

            <section class="feature-layout">
                <section class="work-area">
                    <nav class="queue-tabs" aria-label="Carrier sections">
                        {TABS.iter().enumerate().map(|(index, tab)| view! {
                            <button
                                type="button"
                                class:active=move || index == 0
                                disabled=move || !carrier_tab_allowed(*tab, &permissions.get())
                            >
                                {*tab}
                            </button>
                        }).collect_view()}
                    </nav>
                    <div class="grid-header">
                        <h2>"Carrier Directory"</h2>
                        <div class="grid-tools">
                            <button
                                type="button"
                                disabled=move || !carrier_can_read(&permissions.get())
                                aria-disabled=move || (!carrier_can_read(&permissions.get())).to_string()
                            >
                                "Columns"
                            </button>
                            <button
                                type="button"
                                disabled=move || !carrier_can_read(&permissions.get())
                                aria-disabled=move || (!carrier_can_read(&permissions.get())).to_string()
                                on:click=move |_| {
                                    refresh_tick.update(|value| *value = value.saturating_add(1));
                                }
                            >
                                "Refresh"
                            </button>
                            <button
                                type="button"
                                disabled=move || !carrier_can_export(&permissions.get())
                                aria-disabled=move || (!carrier_can_export(&permissions.get())).to_string()
                                on:click=move |_| {
                                    if let Some(window) = web_sys::window() {
                                        let route = carrier_export_route_for_filters(&filters.get_untracked());
                                        let _ = window.location().set_href(&route);
                                    }
                                }
                            >
                                "Export"
                            </button>
                        </div>
                    </div>
                    <div class="filter-bar carrier-filter-bar" aria-label="Carrier filters">
                        <label>
                            <span>"Search"</span>
                            <input
                                type="search"
                                placeholder="Carrier, MC, DOT"
                                prop:value=move || filters.get().q
                                disabled=move || !carrier_can_read(&permissions.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    let query_map = query_map.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = carrier_filter_url_with(&query_map.get_untracked().to_query_string(), "q", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            />
                        </label>
                        <label>
                            <span>"Status"</span>
                            <select
                                prop:value=move || filters.get().status
                                disabled=move || !carrier_can_read(&permissions.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    let query_map = query_map.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = carrier_filter_url_with(&query_map.get_untracked().to_query_string(), "status", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {CARRIER_STATUS_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Safety"</span>
                            <select
                                prop:value=move || filters.get().safety
                                disabled=move || !carrier_can_read(&permissions.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    let query_map = query_map.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = carrier_filter_url_with(&query_map.get_untracked().to_query_string(), "safety", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {CARRIER_SAFETY_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Compliance"</span>
                            <select
                                prop:value=move || filters.get().compliance
                                disabled=move || !carrier_can_read(&permissions.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    let query_map = query_map.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = carrier_filter_url_with(&query_map.get_untracked().to_query_string(), "compliance", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {CARRIER_COMPLIANCE_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Insurance"</span>
                            <select
                                prop:value=move || filters.get().insurance
                                disabled=move || !carrier_can_read(&permissions.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    let query_map = query_map.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = carrier_filter_url_with(&query_map.get_untracked().to_query_string(), "insurance", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {CARRIER_INSURANCE_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Flag"</span>
                            <select
                                prop:value=move || filters.get().flag
                                disabled=move || !carrier_can_read(&permissions.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    let query_map = query_map.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = carrier_filter_url_with(&query_map.get_untracked().to_query_string(), "flag", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {CARRIER_FLAG_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Risk"</span>
                            <select
                                prop:value=move || filters.get().risk
                                disabled=move || !carrier_can_read(&permissions.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    let query_map = query_map.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = carrier_filter_url_with(&query_map.get_untracked().to_query_string(), "risk", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {CARRIER_RISK_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Equipment"</span>
                            <input
                                type="search"
                                placeholder="Equipment"
                                prop:value=move || filters.get().equipment
                                disabled=move || !carrier_can_read(&permissions.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    let query_map = query_map.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = carrier_filter_url_with(&query_map.get_untracked().to_query_string(), "equipment", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            />
                        </label>
                        <label>
                            <span>"Lane"</span>
                            <input
                                type="search"
                                placeholder="Lane"
                                prop:value=move || filters.get().lane
                                disabled=move || !carrier_can_read(&permissions.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    let query_map = query_map.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = carrier_filter_url_with(&query_map.get_untracked().to_query_string(), "lane", &value);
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
                                disabled=move || !carrier_can_read(&permissions.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    let query_map = query_map.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = carrier_filter_url_with(&query_map.get_untracked().to_query_string(), "region", &value);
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
                                disabled=move || !carrier_can_read(&permissions.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    let query_map = query_map.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = carrier_filter_url_with(&query_map.get_untracked().to_query_string(), "owner", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            />
                        </label>
                        <button
                            type="button"
                            disabled=move || !carrier_can_read(&permissions.get())
                            on:click={
                                let navigate = navigate.clone();
                                let query_map = query_map.clone();
                                move |_| {
                                    let url = carrier_filters_clear_url(&query_map.get_untracked().to_query_string());
                                    navigate(&url, Default::default());
                                }
                            }
                        >
                            "Clear"
                        </button>
                    </div>
                    <div class="carrier-pagination-bar" aria-label="Carrier sorting and pagination">
                        <label>
                            <span>"Sort"</span>
                            <select
                                prop:value=move || filters.get().sort
                                disabled=move || !carrier_can_read(&permissions.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    let query_map = query_map.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = carrier_filter_url_with(&query_map.get_untracked().to_query_string(), "sort", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {CARRIER_SORT_OPTIONS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Rows"</span>
                            <select
                                prop:value=move || filters.get().limit.to_string()
                                disabled=move || !carrier_can_read(&permissions.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    let query_map = query_map.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = carrier_filter_url_with(&query_map.get_untracked().to_query_string(), "limit", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {CARRIER_PAGE_LIMITS.iter().map(|limit| view! { <option value=limit.to_string()>{limit.to_string()}</option> }).collect_view()}
                            </select>
                        </label>
                        <div class="carrier-page-actions">
                            <button
                                type="button"
                                disabled=move || filters.get().cursor == 0 || !carrier_can_read(&permissions.get())
                                on:click={
                                    let navigate = navigate.clone();
                                    move |_| {
                                        let current = filters.get_untracked();
                                        navigate(&carrier_pagination_url(&current, carrier_previous_cursor(&current)), Default::default());
                                    }
                                }
                            >
                                "Previous"
                            </button>
                            <span>{move || format!("{}-{}", filters.get().cursor + 1, filters.get().cursor + filters.get().limit)}</span>
                            <button
                                type="button"
                                disabled=move || next_cursor.get().is_none() || !carrier_can_read(&permissions.get())
                                on:click={
                                    let navigate = navigate.clone();
                                    move |_| {
                                        let current = filters.get_untracked();
                                        let cursor = next_cursor
                                            .get_untracked()
                                            .unwrap_or_else(|| carrier_next_cursor(&current));
                                        navigate(&carrier_pagination_url(&current, cursor), Default::default());
                                    }
                                }
                            >
                                "Next"
                            </button>
                        </div>
                    </div>
                    <div class="table-wrap">
                        <table aria-label="Carriers directory" role="grid">
                            <thead>
                                <tr>
                                    {COLUMNS.iter().map(|column| view! { <th scope="col">{*column}</th> }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {move || carrier_table_body(
                                    carrier_shell_state(
                                        loading.get(),
                                        permission_denied.get(),
                                        error.get(),
                                        carrier_visible_rows(&carriers.get(), &filters.get()).len(),
                                    ),
                                    carrier_visible_rows(&carriers.get(), &filters.get()),
                                )}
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
                </aside>
            </section>
        </section>
    }
}

#[component]
pub fn CarrierDetailPage() -> impl IntoView {
    let navigate = use_navigate();
    let params = use_params_map();
    let carrier_id = create_memo(move |_| {
        params
            .get()
            .get("carrier_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });
    let detail = create_rw_signal(None::<CarrierDetailResponse>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let permissions = create_rw_signal(Vec::<String>::new());
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get(CARRIER_SESSION_ROUTE).send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<CarrierSessionResponse>().await {
                        let _ = permissions.try_set(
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
        let id = carrier_id.get();
        loading.set(true);
        error.set(None);
        detail.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(&format!("/api/carriers/{id}")).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<CarrierDetailResponse>().await {
                        Ok(record) => detail.set(Some(record)),
                        Err(_) => error.set(Some("Carrier unavailable".to_string())),
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some(
                            carrier_response_error_message(response, "Carrier").await,
                        ));
                    }
                }
                Err(_) => error.set(Some("Carrier unavailable".to_string())),
            }

            loading.set(false);
        });
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>{move || {
                        detail
                            .get()
                            .map(|record| record.profile_ref().name.clone())
                            .unwrap_or_else(|| "Carrier".to_string())
                    }}</h1>
                </div>
                <button
                    class="primary-action"
                    type="button"
                    disabled=move || !carrier_can_update(&permissions.get())
                    aria-disabled=move || (!carrier_can_update(&permissions.get())).to_string()
                >
                    "Assign"
                </button>
            </header>
            <nav class="detail-subnav" aria-label="Carrier sections">
                <a class="active" href="#">"Overview"</a>
                <a href=move || format!("/loads?carrier={}", carrier_id.get())>"Loads"</a>
                <a
                    href=move || carrier_permissioned_href(
                        &format!("/carriers/{}/compliance", carrier_id.get()),
                        carrier_can_compliance(&permissions.get()),
                    )
                    aria-disabled=move || (!carrier_can_compliance(&permissions.get())).to_string()
                >
                    "Compliance"
                </a>
                <a
                    href=move || carrier_permissioned_href(
                        &format!("/carriers/{}/contacts", carrier_id.get()),
                        carrier_can_contact(&permissions.get()),
                    )
                    aria-disabled=move || (!carrier_can_contact(&permissions.get())).to_string()
                >
                    "Contacts"
                </a>
                <a
                    href=move || carrier_permissioned_href(
                        &format!("/carriers/{}/documents", carrier_id.get()),
                        carrier_can_document(&permissions.get()),
                    )
                    aria-disabled=move || (!carrier_can_document(&permissions.get())).to_string()
                >
                    "Documents"
                </a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Carrier Inspector"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                {move || carrier_inspector_panel(
                    loading.get(),
                    error.get(),
                    detail.get(),
                    permissions.get(),
                )}
            </section>
        </section>
    }
}

#[component]
pub fn CarrierPerformancePage() -> impl IntoView {
    let navigate = use_navigate();
    let params = use_params_map();
    let carrier_id = create_memo(move |_| {
        params
            .get()
            .get("carrier_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });
    let performance = create_rw_signal(None::<CarrierPerformanceSummary>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        let id = carrier_id.get();
        loading.set(true);
        error.set(None);
        performance.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(&carrier_performance_route(&id)).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<CarrierPerformanceResponse>().await {
                        Ok(record) => performance.set(Some(record.performance)),
                        Err(_) => error.set(Some("Carrier performance unavailable".to_string())),
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some(
                            carrier_response_error_message(response, "Carrier performance").await,
                        ));
                    }
                }
                Err(_) => error.set(Some("Carrier performance unavailable".to_string())),
            }

            loading.set(false);
        });
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>{move || performance.get().map(|record| record.carrier_name).unwrap_or_else(|| "Carrier Performance".to_string())}</h1>
                </div>
                <a class="primary-action" href=move || format!("/carriers/{}", carrier_id.get())>"Overview"</a>
            </header>
            <nav class="detail-subnav" aria-label="Carrier sections">
                <a href=move || format!("/carriers/{}", carrier_id.get())>"Overview"</a>
                <a class="active" href="#">"Performance"</a>
                <a href=move || format!("/carriers/{}/lanes", carrier_id.get())>"Lanes"</a>
                <a href=move || format!("/carriers/{}/compliance", carrier_id.get())>"Compliance"</a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Performance Summary"</h2>
                    <div class="grid-tools">
                        <a href=move || format!("/loads?carrier={}", carrier_id.get())>"Loads"</a>
                    </div>
                </div>
                {move || carrier_performance_panel(loading.get(), error.get(), performance.get())}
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

async fn carrier_response_error_message(response: Response, label: &str) -> String {
    let status = response.status();
    match response.json::<CarrierApiError>().await {
        Ok(error) => carrier_api_error_message(status, label, Some(error)),
        Err(_) => detail_error_message(status, label),
    }
}

fn carrier_api_error_message(status: u16, label: &str, error: Option<CarrierApiError>) -> String {
    let Some(error) = error else {
        return detail_error_message(status, label);
    };

    let code = error
        .code
        .as_deref()
        .or(error.error.as_deref())
        .unwrap_or_default();
    let mut message = match code {
        "not_found" => format!("{label} not found"),
        "forbidden" | "missing_company_scope" => "Not permitted".to_string(),
        "authentication_required" | "invalid_session" => "Sign in again".to_string(),
        "database_unconfigured" => "Service unavailable".to_string(),
        code if carrier_validation_error_copy(code).is_some() => {
            carrier_validation_error_copy(code).unwrap().to_string()
        }
        _ => error
            .message
            .filter(|message| carrier_error_message_is_safe(message))
            .unwrap_or_else(|| detail_error_message(status, label)),
    };

    if let Some(correlation_id) = error
        .correlation_id
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    {
        message = format!("{}. Ref: {correlation_id}", message.trim_end_matches('.'));
    }

    message
}

fn carrier_validation_error_copy(code: &str) -> Option<&'static str> {
    match code {
        "missing_carrier_legal_name" => Some("Carrier name is required."),
        "invalid_carrier_status" => Some("Choose a valid carrier status."),
        "duplicate_carrier_mc_number" | "carrier_update_duplicate_mc_number" => {
            Some("MC number already belongs to another carrier.")
        }
        "duplicate_carrier_dot_number" | "carrier_update_duplicate_dot_number" => {
            Some("DOT number already belongs to another carrier.")
        }
        "carrier_contact_name_required" => Some("Contact name is required."),
        "invalid_carrier_contact_email" => Some("Enter a valid contact email."),
        "invalid_carrier_contact_role" => Some("Choose a valid contact role."),
        "invalid_carrier_compliance_state" => Some("Choose a valid compliance state."),
        "invalid_carrier_insurance_state" | "invalid_carrier_insurance_policy_type" => {
            Some("Enter valid carrier insurance details.")
        }
        "invalid_carrier_lane_type" => Some("Choose a valid lane type."),
        "invalid_carrier_equipment_profile" => Some("Choose valid carrier equipment."),
        "carrier_status_blocked" => Some("Carrier is blocked for assignment."),
        "forbidden" | "missing_company_scope" => Some("Not permitted."),
        "not_found" => Some("Carrier not found."),
        _ => None,
    }
}

fn carrier_error_message_is_safe(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    ![
        "select ",
        "insert ",
        "update ",
        "delete ",
        "panic",
        "stack",
        "trace",
        "password",
        "secret",
        "token",
        "bearer",
        "database_url",
        "authorization",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn carrier_shell_state(
    loading: bool,
    permission_denied: bool,
    error: Option<String>,
    record_count: usize,
) -> CarrierShellState {
    if loading {
        CarrierShellState::Loading
    } else if permission_denied {
        CarrierShellState::PermissionDenied
    } else if let Some(message) = error {
        CarrierShellState::Error(message)
    } else if record_count == 0 {
        CarrierShellState::Empty
    } else {
        CarrierShellState::Ready
    }
}

fn carrier_empty_message() -> &'static str {
    "No carriers returned."
}

fn carrier_list_route() -> &'static str {
    CARRIER_LIST_ROUTE
}

fn carrier_default_page_limit() -> usize {
    25
}

fn carrier_default_contract_version() -> String {
    CARRIER_API_CONTRACT_VERSION.to_string()
}

fn carrier_table_body(state: CarrierShellState, rows: Vec<CarrierRow>) -> impl IntoView {
    match state {
        CarrierShellState::Loading => view! {
            <tr><td colspan=COLUMNS.len().to_string() class="empty-row">"Loading"</td></tr>
        }
        .into_view(),
        CarrierShellState::PermissionDenied => view! {
            <tr><td colspan=COLUMNS.len().to_string() class="empty-row">"Permission denied"</td></tr>
        }
        .into_view(),
        CarrierShellState::Error(message) => view! {
            <tr><td colspan=COLUMNS.len().to_string() class="empty-row">{message}</td></tr>
        }
        .into_view(),
        CarrierShellState::Empty => view! {
            <tr><td colspan=COLUMNS.len().to_string() class="empty-row">{carrier_empty_message()}</td></tr>
        }
        .into_view(),
        CarrierShellState::Ready => rows
            .into_iter()
            .map(|row| {
                let href = carrier_detail_href(&row);
                let mut cells = carrier_directory_cells(&row).into_iter();
                let carrier_name = cells.next().unwrap_or_else(|| "-".to_string());
                view! {
                    <tr tabindex="0" aria-selected="false">
                        <td><a href=href>{carrier_name}</a></td>
                        {cells.map(|cell| view! { <td>{cell}</td> }).collect_view()}
                    </tr>
                }
            })
            .collect_view()
            .into_view(),
    }
}

fn carrier_directory_cells(row: &CarrierRow) -> Vec<String> {
    vec![
        row.name.clone(),
        row.status.clone(),
        optional_value(row.mc_number.clone()),
        optional_value(row.dot_number.clone()),
        carrier_primary_dispatch_contact(row),
        optional_value(row.safety_state.clone()),
        optional_value(row.insurance_state.clone()),
        optional_value(row.compliance_state.clone()),
        optional_value(row.preferred_lanes.clone()),
        carrier_equipment_display(row),
        carrier_assignment_label(row),
        carrier_capacity_label(row),
        row.open_loads
            .map(|value| value.to_string())
            .unwrap_or_else(|| "-".to_string()),
        optional_value(row.last_load.clone()),
        optional_value(row.on_time_score.clone()),
        optional_value(row.claims_flag.clone()),
        optional_value(row.tracking_responsiveness.clone()),
        optional_value(row.assigned_owner.clone()),
        optional_value(row.risk_flags.clone()),
        compact_date(&row.updated_at),
    ]
}

fn carrier_primary_dispatch_contact(row: &CarrierRow) -> String {
    optional_value(row.email.clone().or_else(|| row.phone.clone()))
}

fn carrier_equipment_display(row: &CarrierRow) -> String {
    let tags = carrier_equipment_tags(&row.equipment_profile);
    if tags.is_empty() {
        optional_value(row.equipment_types.clone())
    } else {
        tags.join(", ")
    }
}

fn carrier_detail_equipment_display(record: &CarrierDetail) -> String {
    let tags = carrier_equipment_tags(&record.equipment_profile);
    if tags.is_empty() {
        optional_value(record.equipment_offered.clone())
    } else {
        tags.join(", ")
    }
}

fn carrier_equipment_tags(profile: &[String]) -> Vec<&'static str> {
    profile
        .iter()
        .filter_map(|code| carrier_equipment_label(code))
        .collect()
}

fn carrier_equipment_label(code: &str) -> Option<&'static str> {
    match code {
        "dry_van" => Some("Dry Van"),
        "reefer" => Some("Reefer"),
        "flatbed" => Some("Flatbed"),
        "step_deck" => Some("Step Deck"),
        "power_only" => Some("Power Only"),
        "box_truck" => Some("Box Truck"),
        "sprinter" => Some("Sprinter"),
        "container_chassis" => Some("Container/Chassis"),
        "hazmat_capable" => Some("Hazmat"),
        "team_capable" => Some("Team"),
        "liftgate" => Some("Liftgate"),
        "pallet_jack" => Some("Pallet Jack"),
        "temperature_controlled" => Some("Temp Controlled"),
        "high_value_capable" => Some("High Value"),
        _ => None,
    }
}

fn carrier_equipment_profile_contains(profile: &[String], needle: &str) -> bool {
    let needle = normalized_carrier_equipment_token(needle);
    needle.is_empty()
        || profile.iter().any(|code| {
            normalized_carrier_equipment_token(code).contains(&needle)
                || carrier_equipment_label(code)
                    .map(|label| normalized_carrier_equipment_token(label).contains(&needle))
                    .unwrap_or(false)
        })
}

fn carrier_equipment_profile_matches_requirement(profile: &[String], requirement: &str) -> bool {
    normalize_carrier_equipment_code(requirement)
        .map(|required| profile.iter().any(|code| code == required))
        .unwrap_or(false)
}

fn carrier_assignment_label(row: &CarrierRow) -> String {
    if row.assignment_eligible {
        "Eligible".to_string()
    } else {
        carrier_label(row.assignment_state.as_deref().unwrap_or("blocked"))
    }
}

fn carrier_detail_assignment_label(record: &CarrierDetail) -> String {
    if record.assignment_eligible {
        "Eligible".to_string()
    } else if record.assignment_override_allowed {
        format!(
            "{} - Override available",
            carrier_label(record.assignment_state.as_deref().unwrap_or("blocked"))
        )
    } else {
        carrier_label(record.assignment_state.as_deref().unwrap_or("blocked"))
    }
}

fn carrier_assignment_blockers_label(blockers: &[String]) -> String {
    if blockers.is_empty() {
        "-".to_string()
    } else {
        blockers
            .iter()
            .map(|blocker| carrier_label(blocker))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn normalize_carrier_equipment_code(value: &str) -> Option<&'static str> {
    match normalized_carrier_equipment_token(value).as_str() {
        "dry_van" | "van" | "dryvan" => Some("dry_van"),
        "reefer" | "refrigerated" => Some("reefer"),
        "flatbed" | "flat_bed" => Some("flatbed"),
        "step_deck" | "stepdeck" => Some("step_deck"),
        "power_only" | "poweronly" => Some("power_only"),
        "box_truck" | "boxtruck" => Some("box_truck"),
        "sprinter" | "sprinter_van" => Some("sprinter"),
        "container_chassis" | "container" | "chassis" => Some("container_chassis"),
        "hazmat" | "hazmat_capable" => Some("hazmat_capable"),
        "team" | "team_capable" => Some("team_capable"),
        "liftgate" | "lift_gate" => Some("liftgate"),
        "pallet_jack" | "palletjack" => Some("pallet_jack"),
        "temperature_controlled" | "temperature_control" | "temp_controlled" => {
            Some("temperature_controlled")
        }
        "high_value" | "high_value_capable" => Some("high_value_capable"),
        _ => None,
    }
}

fn normalized_carrier_equipment_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace(['/', '-'], "_")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("_")
}

fn carrier_capacity_label(row: &CarrierRow) -> String {
    row.capacity_label
        .clone()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            row.available_capacity.map(|available| {
                if available == 1 {
                    "1 available".to_string()
                } else {
                    format!("{available} available")
                }
            })
        })
        .unwrap_or_else(|| "-".to_string())
}

fn carrier_assignment_href(row: &CarrierRow) -> String {
    format!(
        "/loads?carrier={}&capacity=available",
        carrier_query_encode(&row.id)
    )
}

fn carrier_detail_href(row: &CarrierRow) -> String {
    format!("/carriers/{}", row.id)
}

fn carrier_filters_from_query_string(query: &str) -> CarrierFilters {
    CarrierFilters {
        q: carrier_filter_text(&carrier_query_value(query, "q")),
        status: carrier_query_value(query, "status"),
        equipment: carrier_query_value(query, "equipment"),
        lane: carrier_query_value(query, "lane"),
        region: carrier_query_value(query, "region"),
        safety: carrier_query_value(query, "safety"),
        compliance: carrier_filter_token(&carrier_query_value(query, "compliance")),
        insurance: carrier_filter_token(&carrier_query_value(query, "insurance")),
        owner: carrier_query_value(query, "owner"),
        flag: carrier_query_value(query, "flag"),
        risk: carrier_filter_token(&carrier_query_value(query, "risk")),
        sort: carrier_sort_token(&carrier_query_value(query, "sort")),
        limit: carrier_page_limit(&carrier_query_value(query, "limit")),
        cursor: carrier_cursor(&carrier_query_value(query, "cursor")),
        selected_id: carrier_filter_text(&carrier_query_value(query, "selected_id")),
    }
}

fn carrier_filter_url_with(query: &str, key: &str, value: &str) -> String {
    let mut filters = carrier_filters_from_query_string(query);
    match key {
        "q" => filters.q = carrier_filter_text(value),
        "status" => filters.status = carrier_filter_token(value),
        "equipment" => filters.equipment = carrier_filter_text(value),
        "lane" => filters.lane = carrier_filter_text(value),
        "region" => filters.region = carrier_filter_text(value),
        "safety" => filters.safety = carrier_filter_token(value),
        "compliance" => filters.compliance = carrier_filter_token(value),
        "insurance" => filters.insurance = carrier_filter_token(value),
        "owner" => filters.owner = carrier_filter_text(value),
        "flag" => filters.flag = carrier_filter_token(value),
        "risk" => filters.risk = carrier_filter_token(value),
        "sort" => filters.sort = carrier_sort_token(value),
        "limit" => {
            filters.limit = carrier_page_limit(value);
            filters.cursor = 0;
        }
        "cursor" => filters.cursor = carrier_cursor(value),
        "selected_id" => filters.selected_id = carrier_filter_text(value),
        _ => {}
    }
    if matches!(
        key,
        "q" | "status"
            | "equipment"
            | "lane"
            | "region"
            | "safety"
            | "compliance"
            | "insurance"
            | "owner"
            | "flag"
            | "risk"
            | "sort"
    ) {
        filters.cursor = 0;
    }
    carrier_filters_url(&filters)
}

fn carrier_filters_clear_url(query: &str) -> String {
    let mut filters = carrier_filters_from_query_string(query);
    filters.q.clear();
    filters.status.clear();
    filters.equipment.clear();
    filters.lane.clear();
    filters.region.clear();
    filters.safety.clear();
    filters.compliance.clear();
    filters.insurance.clear();
    filters.owner.clear();
    filters.flag.clear();
    filters.risk.clear();
    filters.sort = carrier_default_sort().to_string();
    filters.limit = 25;
    filters.cursor = 0;
    filters.selected_id.clear();
    carrier_filters_url(&filters)
}

fn carrier_filters_url(filters: &CarrierFilters) -> String {
    let mut params = Vec::new();
    carrier_push_query_param(&mut params, "q", &filters.q);
    carrier_push_query_param(&mut params, "status", &filters.status);
    carrier_push_query_param(&mut params, "equipment", &filters.equipment);
    carrier_push_query_param(&mut params, "lane", &filters.lane);
    carrier_push_query_param(&mut params, "region", &filters.region);
    carrier_push_query_param(&mut params, "safety", &filters.safety);
    carrier_push_query_param(&mut params, "compliance", &filters.compliance);
    carrier_push_query_param(&mut params, "insurance", &filters.insurance);
    carrier_push_query_param(&mut params, "owner", &filters.owner);
    carrier_push_query_param(&mut params, "flag", &filters.flag);
    carrier_push_query_param(&mut params, "risk", &filters.risk);
    if filters.sort != carrier_default_sort() {
        carrier_push_query_param(&mut params, "sort", &filters.sort);
    }
    if filters.limit != 25 {
        carrier_push_query_param(&mut params, "limit", &filters.limit.to_string());
    }
    if filters.cursor > 0 {
        carrier_push_query_param(&mut params, "cursor", &filters.cursor.to_string());
    }
    carrier_push_query_param(&mut params, "selected_id", &filters.selected_id);

    if params.is_empty() {
        "/carriers".to_string()
    } else {
        format!("/carriers?{}", params.join("&"))
    }
}

fn carrier_push_query_param(params: &mut Vec<String>, key: &str, value: &str) {
    if !value.trim().is_empty() {
        params.push(format!("{key}={}", carrier_query_encode(value)));
    }
}

fn carrier_query_value(query: &str, key: &str) -> String {
    query
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find_map(|(candidate, value)| {
            if candidate == key {
                Some(carrier_query_decode(value))
            } else {
                None
            }
        })
        .unwrap_or_default()
}

fn carrier_query_encode(value: &str) -> String {
    value.trim().replace(' ', "+")
}

fn carrier_query_decode(value: &str) -> String {
    value.replace('+', " ").trim().to_string()
}

fn carrier_filter_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-')
        .collect()
}

fn carrier_filter_text(value: &str) -> String {
    value.trim().chars().take(80).collect()
}

fn carrier_default_sort() -> &'static str {
    "name_asc"
}

fn carrier_sort_token(value: &str) -> String {
    let token = carrier_filter_token(value);
    if CARRIER_SORT_OPTIONS
        .iter()
        .any(|(candidate, _)| *candidate == token)
    {
        token
    } else {
        carrier_default_sort().to_string()
    }
}

fn carrier_page_limit(value: &str) -> usize {
    value
        .trim()
        .parse::<usize>()
        .ok()
        .map(|value| value.clamp(1, 100))
        .unwrap_or(25)
}

fn carrier_cursor(value: &str) -> usize {
    value
        .trim()
        .parse::<usize>()
        .ok()
        .map(|value| value.min(10_000))
        .unwrap_or(0)
}

fn carrier_next_cursor(filters: &CarrierFilters) -> usize {
    filters.cursor.saturating_add(filters.limit)
}

fn carrier_previous_cursor(filters: &CarrierFilters) -> usize {
    filters.cursor.saturating_sub(filters.limit)
}

fn carrier_pagination_url(filters: &CarrierFilters, cursor: usize) -> String {
    let mut next = filters.clone();
    next.cursor = cursor;
    carrier_filters_url(&next)
}

fn carrier_list_route_for_filters(filters: &CarrierFilters) -> String {
    let mut params = Vec::new();
    carrier_push_query_param(&mut params, "q", &filters.q);
    carrier_push_query_param(&mut params, "status", &filters.status);
    carrier_push_query_param(&mut params, "equipment", &filters.equipment);
    carrier_push_query_param(&mut params, "lane", &filters.lane);
    carrier_push_query_param(&mut params, "region", &filters.region);
    carrier_push_query_param(&mut params, "safety", &filters.safety);
    carrier_push_query_param(&mut params, "owner", &filters.owner);
    carrier_push_query_param(&mut params, "flag", &filters.flag);
    carrier_push_query_param(&mut params, "limit", &filters.limit.to_string());
    if filters.cursor > 0 {
        carrier_push_query_param(&mut params, "cursor", &filters.cursor.to_string());
    }
    carrier_push_query_param(&mut params, "sort", &filters.sort);
    format!("/api/carriers?{}", params.join("&"))
}

fn carrier_export_route_for_filters(filters: &CarrierFilters) -> String {
    carrier_list_route_for_filters(filters).replacen("/api/carriers?", "/api/carriers/export?", 1)
}

fn carrier_visible_rows(rows: &[CarrierRow], filters: &CarrierFilters) -> Vec<CarrierRow> {
    let mut rows = filtered_carrier_rows(rows, filters);
    carrier_sort_rows(&mut rows, &filters.sort);
    rows
}

fn filtered_carrier_rows(rows: &[CarrierRow], filters: &CarrierFilters) -> Vec<CarrierRow> {
    rows.iter()
        .filter(|row| carrier_row_matches_filters(row, filters))
        .cloned()
        .collect()
}

fn carrier_row_matches_filters(row: &CarrierRow, filters: &CarrierFilters) -> bool {
    carrier_default_production_view_allows_row(row)
        && carrier_matches_search(row, &filters.q)
        && carrier_matches_status(row, &filters.status)
        && (carrier_contains(row.equipment_types.as_deref(), &filters.equipment)
            || carrier_equipment_profile_contains(&row.equipment_profile, &filters.equipment)
            || carrier_contains(row.capacity_notes.as_deref(), &filters.equipment))
        && (carrier_contains(row.preferred_lanes.as_deref(), &filters.lane)
            || carrier_contains(row.recurring_capacity.as_deref(), &filters.lane)
            || carrier_contains(row.seasonal_capacity.as_deref(), &filters.lane))
        && (carrier_contains(row.preferred_lanes.as_deref(), &filters.region)
            || carrier_contains(row.preferred_regions.as_deref(), &filters.region))
        && carrier_contains(row.safety_state.as_deref(), &filters.safety)
        && carrier_contains(row.compliance_state.as_deref(), &filters.compliance)
        && carrier_contains(row.insurance_state.as_deref(), &filters.insurance)
        && carrier_contains(row.assigned_owner.as_deref(), &filters.owner)
        && carrier_matches_flag(row, &filters.flag)
        && carrier_matches_flag(row, &filters.risk)
}

fn carrier_is_sandbox_record(sandbox_record: bool, test_record: bool) -> bool {
    sandbox_record || test_record
}

fn carrier_default_production_view_allows_row(row: &CarrierRow) -> bool {
    !carrier_is_sandbox_record(row.sandbox_record, row.test_record)
}

fn carrier_matches_search(row: &CarrierRow, query: &str) -> bool {
    let query = query.trim();
    query.is_empty()
        || carrier_contains(Some(row.name.as_str()), query)
        || carrier_contains(row.mc_number.as_deref(), query)
        || carrier_contains(row.dot_number.as_deref(), query)
        || carrier_contains(row.email.as_deref(), query)
        || carrier_contains(row.phone.as_deref(), query)
        || carrier_contains(row.assigned_owner.as_deref(), query)
        || carrier_contains(row.risk_flags.as_deref(), query)
}

fn carrier_matches_status(row: &CarrierRow, status: &str) -> bool {
    let status = status.trim();
    if status.is_empty() {
        true
    } else {
        normalized_carrier_value(&row.status) == normalized_carrier_value(status)
            || carrier_contains(row.risk_flags.as_deref(), status)
            || carrier_contains(row.compliance_state.as_deref(), status)
            || carrier_contains(row.insurance_state.as_deref(), status)
    }
}

fn carrier_matches_flag(row: &CarrierRow, flag: &str) -> bool {
    let flag = flag.trim();
    if flag.is_empty() {
        true
    } else {
        carrier_contains(row.risk_flags.as_deref(), flag)
            || carrier_contains(Some(row.status.as_str()), flag)
            || carrier_contains(row.tracking_responsiveness.as_deref(), flag)
    }
}

fn carrier_contains(value: Option<&str>, needle: &str) -> bool {
    let needle = normalized_carrier_value(needle);
    needle.is_empty()
        || value
            .map(|value| normalized_carrier_value(value).contains(&needle))
            .unwrap_or(false)
}

fn normalized_carrier_value(value: &str) -> String {
    value.trim().to_ascii_lowercase().replace([' ', '-'], "_")
}

fn carrier_sort_rows(rows: &mut [CarrierRow], sort: &str) {
    let descending = sort.ends_with("_desc");
    rows.sort_by(|left, right| {
        let ordering = carrier_sort_value(left, sort).cmp(&carrier_sort_value(right, sort));
        if descending {
            ordering.reverse()
        } else {
            ordering
        }
        .then_with(|| left.id.cmp(&right.id))
    });
}

fn carrier_sort_value(row: &CarrierRow, sort: &str) -> String {
    match sort.trim_end_matches("_asc").trim_end_matches("_desc") {
        "status" => row.status.clone(),
        "mc" => optional_value(row.mc_number.clone()),
        "safety" => optional_value(row.safety_state.clone()),
        "insurance" => optional_value(row.insurance_state.clone()),
        "compliance" => optional_value(row.compliance_state.clone()),
        "last_load" => optional_value(row.last_load.clone()),
        "on_time" => optional_value(row.on_time_score.clone()),
        "tracking" => optional_value(row.tracking_responsiveness.clone()),
        "owner" => optional_value(row.assigned_owner.clone()),
        "updated" => row.updated_at.clone(),
        _ => row.name.clone(),
    }
    .to_ascii_lowercase()
}

fn optional_value(value: Option<String>) -> String {
    value
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn optional_or(value: Option<String>, fallback: &str) -> String {
    value
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

fn compact_parts<const N: usize>(parts: [Option<String>; N]) -> String {
    let value = parts
        .into_iter()
        .filter_map(|part| part.map(|value| value.trim().to_string()))
        .filter(|value| !value.is_empty() && value != "-")
        .collect::<Vec<_>>()
        .join(" / ");

    if value.is_empty() {
        "-".to_string()
    } else {
        value
    }
}

fn bool_label(value: bool) -> String {
    if value {
        "Yes".to_string()
    } else {
        "No".to_string()
    }
}

fn carrier_token_list(values: &[String]) -> String {
    if values.is_empty() {
        "-".to_string()
    } else {
        values
            .iter()
            .map(|value| carrier_label(value))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

trait BlankStringExt {
    fn if_empty(self, fallback: &str) -> String;
}

impl BlankStringExt for String {
    fn if_empty(self, fallback: &str) -> String {
        if self.trim().is_empty() {
            fallback.to_string()
        } else {
            self
        }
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

fn carrier_inspector_panel(
    loading: bool,
    error: Option<String>,
    detail: Option<CarrierDetailResponse>,
    permissions: Vec<String>,
) -> View {
    if loading {
        view! { <div class="preview-message">"Loading"</div> }.into_view()
    } else if let Some(message) = error {
        view! { <div class="search-alert">{message}</div> }.into_view()
    } else if let Some(response) = detail {
        let profile = response.profile_ref().clone();
        let sections = response.sections;
        let section_rows = carrier_inspector_section_rows(&profile, &sections, &permissions);
        let links = carrier_profile_links(&profile);
        view! {
            <div class="carrier-profile-inspector">
                <div class="carrier-inspector-sections">
                    {section_rows.into_iter().map(|section| view! {
                        <section class="carrier-inspector-section">
                            <h3>{section.title}</h3>
                            <dl class="inspector-list">
                                {section.rows.into_iter().map(|(label, value)| view! {
                                    <div>
                                        <dt>{label}</dt>
                                        <dd>{value}</dd>
                                    </div>
                                }).collect_view()}
                            </dl>
                        </section>
                    }).collect_view()}
                </div>
                <nav class="carrier-profile-links" aria-label="Carrier profile links">
                    {links.into_iter().map(|(label, href)| view! { <a href=href>{label}</a> }).collect_view()}
                </nav>
            </div>
        }
        .into_view()
    } else {
        view! { <div class="preview-message">"No record"</div> }.into_view()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CarrierInspectorSection {
    title: &'static str,
    rows: Vec<(String, String)>,
}

fn carrier_inspector_section_rows(
    profile: &CarrierDetail,
    sections: &CarrierDetailSections,
    permissions: &[String],
) -> Vec<CarrierInspectorSection> {
    vec![
        CarrierInspectorSection {
            title: "Profile",
            rows: carrier_profile_rows(profile, permissions),
        },
        CarrierInspectorSection {
            title: "Contacts",
            rows: carrier_contact_rows(&sections.contacts),
        },
        CarrierInspectorSection {
            title: "Compliance",
            rows: carrier_compliance_rows(sections.compliance.as_ref()),
        },
        CarrierInspectorSection {
            title: "Insurance",
            rows: carrier_insurance_rows(sections.insurance.as_ref()),
        },
        CarrierInspectorSection {
            title: "Documents",
            rows: carrier_document_rows(&sections.documents),
        },
        CarrierInspectorSection {
            title: "Lanes",
            rows: carrier_lane_rows(&sections.lanes),
        },
        CarrierInspectorSection {
            title: "Equipment",
            rows: carrier_equipment_rows(profile, &sections.equipment_profile),
        },
        CarrierInspectorSection {
            title: "Performance",
            rows: sections
                .performance
                .as_ref()
                .map(carrier_performance_rows)
                .unwrap_or_else(|| {
                    vec![(
                        "Performance".to_string(),
                        "No performance records".to_string(),
                    )]
                }),
        },
        CarrierInspectorSection {
            title: "Rates",
            rows: carrier_rate_rows(&sections.rates),
        },
        CarrierInspectorSection {
            title: "Onboarding",
            rows: carrier_onboarding_rows(sections.onboarding.as_ref()),
        },
        CarrierInspectorSection {
            title: "Loads",
            rows: carrier_load_rows(&sections.load_history, &sections.tender_history),
        },
        CarrierInspectorSection {
            title: "Communications",
            rows: carrier_communication_rows(&sections.communication_history),
        },
        CarrierInspectorSection {
            title: "Activity",
            rows: carrier_activity_rows(
                &sections.tasks,
                &sections.claims_incidents,
                sections.approval.as_ref(),
                sections.block.as_ref(),
            ),
        },
        CarrierInspectorSection {
            title: "Legal Hold",
            rows: carrier_legal_hold_rows(sections.legal_hold.as_ref()),
        },
        CarrierInspectorSection {
            title: "Sandbox",
            rows: carrier_sandbox_rows(profile, sections.sandbox.as_ref()),
        },
        CarrierInspectorSection {
            title: "Customer Restrictions",
            rows: carrier_customer_specific_restriction_rows(
                &sections.customer_specific_restrictions,
            ),
        },
        CarrierInspectorSection {
            title: "Blocked Customers",
            rows: carrier_blocked_customer_rows(&sections.blocked_customers),
        },
        CarrierInspectorSection {
            title: "Preferred Customers",
            rows: carrier_preferred_customer_rows(&sections.preferred_customers),
        },
        CarrierInspectorSection {
            title: "Change History",
            rows: carrier_field_change_history_rows(&sections.field_change_history),
        },
        CarrierInspectorSection {
            title: "Audit",
            rows: carrier_audit_rows(profile, sections),
        },
    ]
}

fn carrier_contact_rows(contacts: &[CarrierContact]) -> Vec<(String, String)> {
    if contacts.is_empty() {
        return vec![("Contacts".to_string(), "No contacts".to_string())];
    }

    contacts
        .iter()
        .take(6)
        .map(|contact| {
            let status = if contact.do_not_contact {
                "Do not contact"
            } else if contact.active {
                "Active"
            } else {
                "Inactive"
            };
            (
                contact.name.clone(),
                compact_parts([
                    contact.role.clone(),
                    contact.email.clone(),
                    contact.phone.clone(),
                    Some(status.to_string()),
                ]),
            )
        })
        .collect()
}

fn carrier_compliance_rows(summary: Option<&CarrierComplianceSummary>) -> Vec<(String, String)> {
    let Some(summary) = summary else {
        return vec![(
            "Compliance".to_string(),
            "No compliance summary".to_string(),
        )];
    };

    vec![
        (
            "State".to_string(),
            carrier_label(&summary.compliance_state),
        ),
        (
            "Authority".to_string(),
            optional_value(summary.authority_status.clone()),
        ),
        (
            "Safety".to_string(),
            optional_value(summary.safety_rating.clone()),
        ),
        (
            "FMCSA".to_string(),
            optional_value(summary.fmcsa_snapshot_date.clone()),
        ),
        (
            "Insurance expiration".to_string(),
            optional_value(summary.insurance_expiration.clone()),
        ),
        ("W-9".to_string(), bool_label(summary.w9_on_file)),
        (
            "Agreement".to_string(),
            bool_label(summary.carrier_agreement_on_file),
        ),
        (
            "Assignment".to_string(),
            bool_label(summary.assignment_eligible),
        ),
        (
            "Blockers".to_string(),
            carrier_token_list(&summary.blockers),
        ),
        ("Missing".to_string(), carrier_token_list(&summary.missing)),
        ("Expired".to_string(), carrier_token_list(&summary.expired)),
    ]
}

fn carrier_insurance_rows(summary: Option<&CarrierInsuranceSummary>) -> Vec<(String, String)> {
    let Some(summary) = summary else {
        return vec![("Insurance".to_string(), "No insurance summary".to_string())];
    };

    let mut rows = vec![
        ("State".to_string(), carrier_label(&summary.insurance_state)),
        (
            "Assignment".to_string(),
            bool_label(summary.assignment_eligible),
        ),
        ("Hold".to_string(), bool_label(summary.hold_required)),
        (
            "Hold reason".to_string(),
            optional_value(summary.hold_reason.clone()),
        ),
        ("Missing".to_string(), carrier_token_list(&summary.missing)),
        ("Expired".to_string(), carrier_token_list(&summary.expired)),
        (
            "Expiring".to_string(),
            carrier_token_list(&summary.expiring),
        ),
    ];

    for policy in summary.policies.iter().take(4) {
        rows.push((
            carrier_label(&policy.policy_type),
            compact_parts([
                policy.insurer.clone(),
                policy.expiration_date.clone(),
                Some(carrier_label(&policy.verification_state)),
                Some(if policy.expired { "Expired" } else { "Current" }.to_string()),
            ]),
        ));
    }

    rows
}

fn carrier_document_rows(documents: &[CarrierDocument]) -> Vec<(String, String)> {
    if documents.is_empty() {
        return vec![("Documents".to_string(), "No documents".to_string())];
    }

    documents
        .iter()
        .take(6)
        .map(|document| {
            (
                document.document_label.clone(),
                compact_parts([
                    document.file_name.clone(),
                    Some(carrier_label(&document.status)),
                    Some(carrier_label(&document.virus_scan_status)),
                    Some(compact_date(&document.updated_at)),
                    Some(
                        if document.restricted {
                            "Restricted"
                        } else {
                            "Visible"
                        }
                        .to_string(),
                    ),
                ]),
            )
        })
        .collect()
}

fn carrier_lane_rows(lanes: &[CarrierLane]) -> Vec<(String, String)> {
    if lanes.is_empty() {
        return vec![("Lanes".to_string(), "No lanes".to_string())];
    }

    lanes
        .iter()
        .take(6)
        .map(|lane| {
            (
                lane.lane_label.clone(),
                compact_parts([
                    lane.lane.clone().or_else(|| lane.region.clone()),
                    Some(carrier_label(&lane.lane_type)),
                    Some(if lane.active { "Active" } else { "Inactive" }.to_string()),
                    Some(format!("{} loads", lane.linked_load_count)),
                    Some(
                        if lane.assignment_eligible {
                            "Eligible"
                        } else {
                            "Blocked"
                        }
                        .to_string(),
                    ),
                ]),
            )
        })
        .collect()
}

fn carrier_equipment_rows(
    profile: &CarrierDetail,
    equipment_profile: &[String],
) -> Vec<(String, String)> {
    let tags = if equipment_profile.is_empty() {
        carrier_equipment_tags(&profile.equipment_profile)
    } else {
        carrier_equipment_tags(equipment_profile)
    };

    vec![
        (
            "Equipment".to_string(),
            if tags.is_empty() {
                optional_value(profile.equipment_offered.clone())
            } else {
                tags.join(", ")
            },
        ),
        (
            "Count".to_string(),
            profile
                .equipment_count
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_string()),
        ),
        (
            "Available".to_string(),
            profile
                .available_capacity
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_string()),
        ),
        (
            "Recurring".to_string(),
            optional_value(profile.recurring_capacity.clone()),
        ),
        (
            "Seasonal".to_string(),
            optional_value(profile.seasonal_capacity.clone()),
        ),
        (
            "Notes".to_string(),
            optional_value(profile.capacity_notes.clone()),
        ),
    ]
}

fn carrier_rate_rows(rates: &[CarrierRateAgreement]) -> Vec<(String, String)> {
    if rates.is_empty() {
        return vec![("Rates".to_string(), "No rates".to_string())];
    }

    rates
        .iter()
        .take(6)
        .map(|rate| {
            (
                rate.title.clone(),
                compact_parts([
                    Some(carrier_label(&rate.agreement_type)),
                    rate.lane.clone(),
                    Some(carrier_money_value(rate.rate_cents)),
                    Some(
                        if rate.rate_restricted {
                            "Restricted"
                        } else {
                            "Visible"
                        }
                        .to_string(),
                    ),
                ]),
            )
        })
        .collect()
}

fn carrier_onboarding_rows(summary: Option<&CarrierOnboardingSummary>) -> Vec<(String, String)> {
    let Some(summary) = summary else {
        return vec![(
            "Onboarding".to_string(),
            "No onboarding summary".to_string(),
        )];
    };

    vec![
        (
            "Readiness".to_string(),
            carrier_label(&summary.readiness_state),
        ),
        (
            "Progress".to_string(),
            format!("{}%", summary.onboarding_progress_percent.clamp(0, 100)),
        ),
        (
            "Checklist".to_string(),
            summary
                .checklist
                .iter()
                .take(5)
                .map(|item| format!("{} {}", item.label, carrier_label(&item.state)))
                .collect::<Vec<_>>()
                .join(", ")
                .if_empty("No checklist items"),
        ),
        (
            "Blockers".to_string(),
            summary
                .blockers
                .iter()
                .take(5)
                .map(|item| item.label.clone())
                .collect::<Vec<_>>()
                .join(", ")
                .if_empty("No blockers"),
        ),
        (
            "Documents".to_string(),
            summary
                .documents
                .iter()
                .take(5)
                .map(|item| carrier_label(&item.document_type))
                .collect::<Vec<_>>()
                .join(", ")
                .if_empty("No documents"),
        ),
        (
            "Tasks".to_string(),
            summary
                .tasks
                .iter()
                .take(5)
                .map(|task| format!("{} {}", task.title, carrier_label(&task.status)))
                .collect::<Vec<_>>()
                .join(", ")
                .if_empty("No tasks"),
        ),
    ]
}

fn carrier_load_rows(
    loads: &[CarrierLoadHistory],
    tenders: &[CarrierTenderHistory],
) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = loads
        .iter()
        .take(5)
        .map(|load| {
            (
                load.load_number.clone(),
                compact_parts([
                    load.customer_name.clone(),
                    load.lane.clone(),
                    Some(carrier_label(&load.status)),
                    load.pickup_at.clone().map(|value| compact_date(&value)),
                    Some(
                        if load.rate_restricted {
                            "Rate restricted"
                        } else {
                            "Rate visible"
                        }
                        .to_string(),
                    ),
                ]),
            )
        })
        .collect();

    if rows.is_empty() {
        rows.push(("Loads".to_string(), "No load history".to_string()));
    }

    rows.push((
        "Tenders".to_string(),
        if tenders.is_empty() {
            "No tender history".to_string()
        } else {
            format!("{} tender records", tenders.len())
        },
    ));
    rows
}

fn carrier_communication_rows(records: &[CarrierActivityRecord]) -> Vec<(String, String)> {
    if records.is_empty() {
        return vec![(
            "Communications".to_string(),
            "No communications".to_string(),
        )];
    }

    records
        .iter()
        .take(6)
        .map(|record| {
            (
                carrier_label(&record.communication_type),
                compact_parts([
                    Some(carrier_label(&record.channel)),
                    Some(carrier_label(&record.direction)),
                    Some(carrier_label(&record.status)),
                    record.subject.clone(),
                    Some(
                        if record.content_redacted {
                            "Redacted"
                        } else {
                            "Visible"
                        }
                        .to_string(),
                    ),
                ]),
            )
        })
        .collect()
}

fn carrier_activity_rows(
    tasks: &[CarrierTask],
    claims: &[CarrierClaimIncident],
    approval: Option<&CarrierApprovalSummary>,
    block: Option<&CarrierBlockSummary>,
) -> Vec<(String, String)> {
    let mut rows = vec![
        (
            "Tasks".to_string(),
            if tasks.is_empty() {
                "No tasks".to_string()
            } else {
                format!("{} active task records", tasks.len())
            },
        ),
        (
            "Claims".to_string(),
            if claims.is_empty() {
                "No claims or incidents".to_string()
            } else {
                format!("{} claim or incident records", claims.len())
            },
        ),
    ];

    if let Some(approval) = approval {
        rows.push((
            "Approval".to_string(),
            carrier_label(&approval.approval_state),
        ));
    }
    if let Some(block) = block {
        rows.push((
            "Block".to_string(),
            compact_parts([
                Some(carrier_label(&block.block_state)),
                Some(block.reason.clone()),
                block.owner.clone(),
                Some(compact_date(&block.effective_at)),
            ]),
        ));
    }
    rows
}

fn carrier_legal_hold_rows(summary: Option<&CarrierLegalHoldSummary>) -> Vec<(String, String)> {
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
            .map(|action| carrier_label(action))
            .collect::<Vec<_>>()
            .join(", ")
    };

    vec![
        (
            "State".to_string(),
            carrier_label(&summary.legal_hold_state),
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

fn carrier_sandbox_rows(
    profile: &CarrierDetail,
    summary: Option<&CarrierSandboxSummary>,
) -> Vec<(String, String)> {
    let fallback;
    let summary = if let Some(summary) = summary {
        summary
    } else {
        fallback = CarrierSandboxSummary {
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

    if !carrier_is_sandbox_record(summary.sandbox_record, summary.test_record) {
        return vec![("Sandbox".to_string(), "Production record".to_string())];
    }

    let blocked_actions = if summary.production_blocked_actions.is_empty() {
        "Production loads, exports, assignments, compliance automations, payment workflows, and customer notifications".to_string()
    } else {
        summary
            .production_blocked_actions
            .iter()
            .take(8)
            .map(|action| carrier_label(action))
            .collect::<Vec<_>>()
            .join(", ")
    };

    vec![
        (
            "Record type".to_string(),
            if summary.test_record {
                "Test carrier".to_string()
            } else {
                "Sandbox carrier".to_string()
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

fn carrier_customer_restrictions_block_assignment(
    restrictions: &[CarrierCustomerSpecificRestriction],
    customer_id: &str,
) -> bool {
    restrictions.iter().any(|restriction| {
        restriction.customer_id == customer_id
            && matches!(
                normalized_carrier_value(&restriction.restriction_state).as_str(),
                "blocked" | "restricted" | "approval_required" | "compliance_required"
            )
            && (!restriction.override_allowed || !restriction.assignment_blockers.is_empty())
    })
}

fn carrier_customer_specific_restriction_rows(
    restrictions: &[CarrierCustomerSpecificRestriction],
) -> Vec<(String, String)> {
    if restrictions.is_empty() {
        return vec![(
            "Customer Restrictions".to_string(),
            "No customer-specific restrictions".to_string(),
        )];
    }

    restrictions
        .iter()
        .take(6)
        .map(|restriction| {
            let blockers = if restriction.assignment_blockers.is_empty() {
                "No assignment blockers".to_string()
            } else {
                restriction
                    .assignment_blockers
                    .iter()
                    .take(4)
                    .map(|blocker| carrier_label(blocker))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            (
                restriction
                    .customer_name
                    .clone()
                    .unwrap_or_else(|| restriction.customer_id.clone()),
                compact_parts([
                    Some(carrier_label(&restriction.restriction_state)),
                    restriction.approval_requirement.clone(),
                    restriction.compliance_requirement.clone(),
                    restriction.service_rules.clone(),
                    Some(blockers),
                    Some(if restriction.override_allowed {
                        "Override allowed".to_string()
                    } else {
                        "No override".to_string()
                    }),
                    restriction.audit_state.clone(),
                ]),
            )
        })
        .collect()
}

fn carrier_blocked_customers_block_assignment(
    blocked_customers: &[CarrierBlockedCustomer],
    customer_id: &str,
) -> bool {
    blocked_customers.iter().any(|blocked| {
        blocked.customer_id == customer_id
            && (!blocked.override_allowed
                || blocked.override_reason_required
                || !blocked.assignment_blockers.is_empty())
    })
}

fn carrier_blocked_customer_rows(
    blocked_customers: &[CarrierBlockedCustomer],
) -> Vec<(String, String)> {
    if blocked_customers.is_empty() {
        return vec![(
            "Blocked Customers".to_string(),
            "No blocked customers".to_string(),
        )];
    }

    blocked_customers
        .iter()
        .take(6)
        .map(|blocked| {
            let blockers = if blocked.assignment_blockers.is_empty() {
                "Assignment blocked".to_string()
            } else {
                blocked
                    .assignment_blockers
                    .iter()
                    .take(4)
                    .map(|blocker| carrier_label(blocker))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            (
                blocked
                    .customer_name
                    .clone()
                    .unwrap_or_else(|| blocked.customer_id.clone()),
                compact_parts([
                    Some(blocked.block_reason.clone()),
                    blocked.effective_at.as_deref().map(compact_date),
                    blocked.expiration_at.as_deref().map(compact_date),
                    blocked.approver.clone(),
                    Some(if blocked.override_allowed {
                        "Override allowed".to_string()
                    } else {
                        "Override forbidden".to_string()
                    }),
                    Some(if blocked.override_reason_required {
                        "Override reason required".to_string()
                    } else {
                        "Override reason optional".to_string()
                    }),
                    blocked.override_policy.clone(),
                    Some(blockers),
                    blocked.audit_state.clone(),
                ]),
            )
        })
        .collect()
}

fn carrier_preferred_customer_assignment_notes(
    preferred_customers: &[CarrierPreferredCustomer],
    customer_id: &str,
) -> Option<String> {
    preferred_customers
        .iter()
        .find(|preferred| preferred.customer_id == customer_id)
        .map(|preferred| {
            compact_parts([
                Some(carrier_label(&preferred.preference_state)),
                preferred.assignment_priority.clone(),
                preferred.customer_specific_notes.clone(),
                preferred.lane_planning_notes.clone(),
                preferred.capacity_planning_notes.clone(),
            ])
        })
        .filter(|value| !value.trim().is_empty())
}

fn carrier_preferred_customer_rows(
    preferred_customers: &[CarrierPreferredCustomer],
) -> Vec<(String, String)> {
    if preferred_customers.is_empty() {
        return vec![(
            "Preferred Customers".to_string(),
            "No preferred customers".to_string(),
        )];
    }

    preferred_customers
        .iter()
        .take(6)
        .map(|preferred| {
            (
                preferred
                    .customer_name
                    .clone()
                    .unwrap_or_else(|| preferred.customer_id.clone()),
                compact_parts([
                    Some(carrier_label(&preferred.preference_state)),
                    preferred.assignment_priority.clone(),
                    preferred.customer_specific_notes.clone(),
                    preferred.lane_planning_notes.clone(),
                    preferred.capacity_planning_notes.clone(),
                    preferred.effective_at.as_deref().map(compact_date),
                    preferred.expiration_at.as_deref().map(compact_date),
                    preferred.audit_state.clone(),
                ]),
            )
        })
        .collect()
}

fn carrier_field_change_history_rows(
    records: &[CarrierFieldChangeHistoryRecord],
) -> Vec<(String, String)> {
    if records.is_empty() {
        return vec![(
            "Change History".to_string(),
            "No field-level carrier change history".to_string(),
        )];
    }

    records
        .iter()
        .take(8)
        .map(|record| {
            (
                carrier_label(&record.field_name),
                compact_parts([
                    Some(format!(
                        "{} -> {}",
                        carrier_change_history_value(
                            record.previous_value.as_deref(),
                            record.value_redacted
                        ),
                        carrier_change_history_value(
                            record.new_value.as_deref(),
                            record.value_redacted
                        )
                    )),
                    record.actor.clone(),
                    record.timestamp.clone().map(|value| compact_date(&value)),
                    record.route.clone(),
                    record.reason.clone(),
                ]),
            )
        })
        .collect()
}

fn carrier_change_history_value(value: Option<&str>, value_redacted: bool) -> String {
    if value_redacted {
        "Restricted".to_string()
    } else {
        value
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("Empty")
            .to_string()
    }
}

fn carrier_audit_rows(
    profile: &CarrierDetail,
    sections: &CarrierDetailSections,
) -> Vec<(String, String)> {
    vec![
        (
            "Audit summary".to_string(),
            optional_or(
                sections
                    .audit_summary
                    .clone()
                    .or(profile.audit_summary.clone()),
                "No audit summary",
            ),
        ),
        (
            "Risk summary".to_string(),
            optional_or(sections.risk_summary.clone(), "No risk summary"),
        ),
        ("Updated".to_string(), compact_date(&profile.updated_at)),
        (
            "Activity count".to_string(),
            format!(
                "{} tasks / {} communications",
                sections.tasks.len(),
                sections.communication_history.len()
            ),
        ),
    ]
}

fn carrier_profile_rows(record: &CarrierDetail, permissions: &[String]) -> Vec<(String, String)> {
    vec![
        (
            "Legal name".to_string(),
            optional_or(record.legal_name.clone(), &record.name),
        ),
        ("DBA".to_string(), optional_value(record.dba_name.clone())),
        ("MC".to_string(), optional_value(record.mc_number.clone())),
        ("DOT".to_string(), optional_value(record.dot_number.clone())),
        ("SCAC".to_string(), optional_value(record.scac.clone())),
        (
            "Carrier type".to_string(),
            optional_value(record.carrier_type.clone()),
        ),
        ("Status".to_string(), record.status.clone()),
        ("Owner".to_string(), optional_value(record.owner.clone())),
        (
            "Dispatch".to_string(),
            optional_value(
                record
                    .dispatch_contact
                    .clone()
                    .or(record.email.clone())
                    .or(record.phone.clone()),
            ),
        ),
        (
            "After hours".to_string(),
            optional_value(record.after_hours_contact.clone()),
        ),
        (
            "Billing".to_string(),
            optional_value(record.billing_contact.clone()),
        ),
        (
            "Remittance".to_string(),
            carrier_sensitive_value(record.remittance_address.clone(), permissions),
        ),
        (
            "Tax".to_string(),
            carrier_sensitive_value(record.tax_id.clone(), permissions),
        ),
        (
            "Banking".to_string(),
            carrier_sensitive_value(record.banking_profile.clone(), permissions),
        ),
        (
            "Operating regions".to_string(),
            optional_value(record.operating_regions.clone()),
        ),
        (
            "Preferred regions".to_string(),
            optional_value(record.preferred_regions.clone()),
        ),
        (
            "Onboarding".to_string(),
            carrier_onboarding_progress(record),
        ),
        ("Setup".to_string(), carrier_setup_progress(record)),
        (
            "Setup blockers".to_string(),
            carrier_assignment_blockers_label(&record.setup_blockers),
        ),
        (
            "Equipment".to_string(),
            carrier_detail_equipment_display(record),
        ),
        (
            "Assignment".to_string(),
            carrier_detail_assignment_label(record),
        ),
        (
            "Assignment blockers".to_string(),
            carrier_assignment_blockers_label(&record.assignment_blockers),
        ),
        (
            "Capacity".to_string(),
            carrier_detail_capacity_label(record),
        ),
        (
            "Recurring capacity".to_string(),
            optional_value(record.recurring_capacity.clone()),
        ),
        (
            "Seasonal capacity".to_string(),
            optional_value(record.seasonal_capacity.clone()),
        ),
        (
            "Capacity notes".to_string(),
            optional_value(record.capacity_notes.clone()),
        ),
        ("Notes".to_string(), optional_value(record.notes.clone())),
        (
            "Risk notes".to_string(),
            carrier_risk_note_value(record.risk_notes.clone(), permissions),
        ),
        (
            "Audit".to_string(),
            optional_or(
                record.audit_summary.clone(),
                &format!("Updated {}", compact_date(&record.updated_at)),
            ),
        ),
    ]
}

fn carrier_performance_panel(
    loading: bool,
    error: Option<String>,
    performance: Option<CarrierPerformanceSummary>,
) -> View {
    if loading {
        view! { <div class="preview-message">"Loading performance..."</div> }.into_view()
    } else if let Some(error) = error {
        view! { <div class="error-state">{error}</div> }.into_view()
    } else if let Some(record) = performance {
        let rows = carrier_performance_rows(&record);
        let lanes = carrier_performance_lane_rows(&record);
        view! {
            <div class="carrier-profile-inspector">
                <dl class="inspector-list">
                    {rows.into_iter().map(|(label, value)| view! {
                        <div>
                            <dt>{label}</dt>
                            <dd>{value}</dd>
                        </div>
                    }).collect_view()}
                </dl>
                <div class="table-frame compact-table">
                    <table>
                        <thead>
                            <tr><th>"Lane"</th><th>"Performance"</th></tr>
                        </thead>
                        <tbody>
                            {lanes.into_iter().map(|(lane, value)| view! {
                                <tr><td>{lane}</td><td>{value}</td></tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
            </div>
        }
        .into_view()
    } else {
        view! { <div class="preview-message">"No performance records"</div> }.into_view()
    }
}

fn carrier_performance_rows(record: &CarrierPerformanceSummary) -> Vec<(String, String)> {
    let mut rows = vec![
        (
            "Loads completed".to_string(),
            record.loads_completed.to_string(),
        ),
        (
            "On-time pickup".to_string(),
            carrier_percent_value(record.on_time_pickup_rate),
        ),
        (
            "On-time delivery".to_string(),
            carrier_percent_value(record.on_time_delivery_rate),
        ),
        (
            "Tender acceptance".to_string(),
            carrier_percent_value(record.tender_acceptance_rate),
        ),
        (
            "Fall-off rate".to_string(),
            carrier_percent_value(record.fall_off_rate),
        ),
        (
            "Tracking responsiveness".to_string(),
            carrier_percent_value(record.tracking_responsiveness_rate),
        ),
        (
            "Tracking score".to_string(),
            carrier_tracking_score_label(record),
        ),
        (
            "Tracking signals".to_string(),
            carrier_tracking_signal_label(&record.tracking_responsiveness_inputs),
        ),
        (
            "Tracking task".to_string(),
            optional_value(record.tracking_responsiveness_tasks_route.clone()),
        ),
        ("Claims".to_string(), record.claims_count.to_string()),
        ("Damage".to_string(), record.damage_count.to_string()),
        (
            "Late paperwork".to_string(),
            record.late_paperwork_count.to_string(),
        ),
        (
            "Billing disputes".to_string(),
            record.billing_disputes_count.to_string(),
        ),
        (
            "Customer complaints".to_string(),
            record.customer_complaints_count.to_string(),
        ),
        (
            "Last used".to_string(),
            optional_value(record.last_used_date.clone()),
        ),
    ];

    if record.financial_restricted {
        rows.push(("Financial".to_string(), "Restricted".to_string()));
    } else {
        rows.push((
            "Revenue".to_string(),
            carrier_money_value(record.revenue_cents),
        ));
        rows.push(("Cost".to_string(), carrier_money_value(record.cost_cents)));
    }

    rows
}

fn carrier_performance_lane_rows(record: &CarrierPerformanceSummary) -> Vec<(String, String)> {
    if record.lane_performance.is_empty() {
        return vec![("No lane history".to_string(), "-".to_string())];
    }

    record
        .lane_performance
        .iter()
        .map(|lane| {
            (
                lane.lane.clone(),
                format!(
                    "{} loads / {} OTD",
                    lane.loads_completed,
                    carrier_percent_value(Some(lane.on_time_delivery_rate))
                ),
            )
        })
        .collect()
}

fn carrier_tracking_score_label(record: &CarrierPerformanceSummary) -> String {
    let Some(score) = record.tracking_responsiveness_score else {
        return carrier_label(&record.tracking_responsiveness_state);
    };
    format!(
        "{} / 100 ({})",
        score,
        carrier_label(&record.tracking_responsiveness_state)
    )
}

fn carrier_tracking_signal_label(inputs: &CarrierTrackingResponsivenessInputs) -> String {
    format!(
        "Calls {}/{}, GPS {}/{}, ETA {}/{}, customer {}/{}, late {}, failed {}",
        inputs.check_calls_on_time,
        inputs.check_calls_due,
        inputs.gps_updates_on_time,
        inputs.gps_updates_due,
        inputs.eta_updates_on_time,
        inputs.eta_updates_due,
        inputs.customer_updates_ready,
        inputs.customer_updates_due,
        inputs.late_responses,
        inputs.failed_contact_attempts
    )
}

fn carrier_performance_route(carrier_id: &str) -> String {
    format!("/api/carriers/{carrier_id}/performance")
}

fn carrier_percent_value(value: Option<f64>) -> String {
    value
        .map(|value| {
            if value.fract() == 0.0 {
                format!("{value:.0}%")
            } else {
                format!("{value:.2}%")
            }
        })
        .unwrap_or_else(|| "-".to_string())
}

fn carrier_money_value(value: Option<i64>) -> String {
    value.map(format_cents).unwrap_or_else(|| "-".to_string())
}

fn format_cents(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents_abs = cents.abs();
    let dollars = cents_abs / 100;
    let cents_part = cents_abs % 100;
    let mut digits = dollars.to_string();
    let mut grouped = String::new();
    while digits.len() > 3 {
        let split_at = digits.len() - 3;
        let chunk = digits.split_off(split_at);
        if grouped.is_empty() {
            grouped = chunk;
        } else {
            grouped = format!("{chunk},{grouped}");
        }
    }
    if grouped.is_empty() {
        grouped = digits;
    } else if !digits.is_empty() {
        grouped = format!("{digits},{grouped}");
    }

    format!("{sign}${grouped}.{cents_part:02}")
}

fn carrier_profile_links(record: &CarrierDetail) -> Vec<(String, String)> {
    vec![
        (
            "Loads".to_string(),
            format!("/loads?carrier={}", carrier_query_encode(&record.name)),
        ),
        (
            "Documents".to_string(),
            format!("/documents?carrier={}", carrier_query_encode(&record.name)),
        ),
        (
            "Assignment".to_string(),
            format!("/loads?carrier={}&capacity=available", record.id),
        ),
        (
            "Compliance".to_string(),
            format!("/carriers/{}/compliance", record.id),
        ),
        (
            "Lanes".to_string(),
            format!("/carriers/{}/lanes", record.id),
        ),
        (
            "Rates".to_string(),
            format!("/carriers/{}/rates", record.id),
        ),
        (
            "Onboarding".to_string(),
            format!("/carriers/{}/onboarding", record.id),
        ),
        (
            "Duplicate review".to_string(),
            format!("/carriers/{}/duplicate-candidates", record.id),
        ),
        (
            "Merge review".to_string(),
            format!("/carriers/{}/merge-review", record.id),
        ),
        (
            "Performance".to_string(),
            format!("/carriers/{}/performance", record.id),
        ),
        (
            "Tasks".to_string(),
            format!("/tasks?related_type=carrier&related={}", record.id),
        ),
        (
            "Audit".to_string(),
            format!("/carriers/{}/audit", record.id),
        ),
    ]
}

fn carrier_detail_capacity_label(record: &CarrierDetail) -> String {
    match (record.equipment_count, record.available_capacity) {
        (Some(equipment), Some(available)) => {
            format!("{equipment} trucks / {available} available")
        }
        (Some(equipment), None) => format!("{equipment} trucks"),
        (None, Some(available)) => {
            if available == 1 {
                "1 available".to_string()
            } else {
                format!("{available} available")
            }
        }
        (None, None) => "-".to_string(),
    }
}

fn carrier_sensitive_value(value: Option<String>, permissions: &[String]) -> String {
    if carrier_can_view_sensitive_profile(permissions) {
        optional_value(value)
    } else {
        "Restricted".to_string()
    }
}

fn carrier_risk_note_value(value: Option<String>, permissions: &[String]) -> String {
    if carrier_can_view_risk_notes(permissions) {
        optional_value(value)
    } else {
        "Restricted".to_string()
    }
}

fn carrier_onboarding_progress(record: &CarrierDetail) -> String {
    match (
        record.packet_state.as_deref(),
        record.onboarding_progress_percent,
    ) {
        (Some(state), Some(percent)) => format!("{} {}%", carrier_label(state), percent),
        (Some(state), None) => carrier_label(state),
        (None, Some(percent)) => format!("{percent}%"),
        (None, None) => "—".to_string(),
    }
}

fn carrier_setup_progress(record: &CarrierDetail) -> String {
    match record.setup_state.as_deref() {
        Some(state) => format!(
            "{} {}%",
            carrier_label(state),
            record.setup_completion_percent.clamp(0, 100)
        ),
        None => "-".to_string(),
    }
}

fn carrier_label(value: &str) -> String {
    if let Some(label) = carrier_canonical_status_label(value) {
        return label.to_string();
    }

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

fn carrier_can_view_sensitive_profile(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "carriers.sensitive" | "carriers.admin" | "search.admin"
        )
    })
}

fn carrier_can_view_risk_notes(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "carriers.risk" | "carriers.admin" | "search.admin"
        )
    })
}

fn carrier_has_permission(permissions: &[String], permission: &str) -> bool {
    permissions.iter().any(|candidate| {
        candidate == permission || candidate == "carriers.admin" || candidate == "search.admin"
    })
}

fn carrier_can_read(permissions: &[String]) -> bool {
    carrier_has_permission(permissions, "carriers.read")
        || permissions
            .iter()
            .any(|permission| permission == "search.network")
}

fn carrier_can_create(permissions: &[String]) -> bool {
    carrier_has_permission(permissions, "carriers.create")
}

fn carrier_can_update(permissions: &[String]) -> bool {
    carrier_has_permission(permissions, "carriers.update")
}

fn carrier_can_contact(permissions: &[String]) -> bool {
    carrier_has_permission(permissions, "carriers.contact")
}

fn carrier_can_compliance(permissions: &[String]) -> bool {
    carrier_has_permission(permissions, "carriers.compliance")
}

fn carrier_can_document(permissions: &[String]) -> bool {
    carrier_has_permission(permissions, "carriers.document")
}

fn carrier_can_export(permissions: &[String]) -> bool {
    carrier_has_permission(permissions, "carriers.export")
}

fn carrier_can_onboarding(permissions: &[String]) -> bool {
    carrier_has_permission(permissions, "carriers.onboarding")
}

fn carrier_tab_allowed(tab: &str, permissions: &[String]) -> bool {
    match tab {
        "Carriers" => carrier_can_read(permissions),
        "Compliance" => carrier_can_compliance(permissions),
        "Onboarding" => carrier_can_onboarding(permissions),
        "Import" => carrier_can_create(permissions),
        _ => false,
    }
}

fn carrier_permissioned_href(href: &str, allowed: bool) -> String {
    if allowed {
        href.to_string()
    } else {
        "#".to_string()
    }
}

#[allow(dead_code)]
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
    use serde_json::json;

    #[test]
    fn carrier_detail_error_message_handles_not_found() {
        assert_eq!(detail_error_message(404, "Carrier"), "Carrier not found");
        assert_eq!(detail_error_message(500, "Carrier"), "Carrier unavailable");
    }

    #[test]
    fn carrier_api_error_message_uses_safe_copy_and_correlation_id() {
        let message = carrier_api_error_message(
            500,
            "Carrier",
            Some(CarrierApiError {
                error: Some("carrier_query_failed".to_string()),
                code: Some("carrier_query_failed".to_string()),
                message: Some("Service unavailable".to_string()),
                correlation_id: Some("corr-1".to_string()),
            }),
        );

        assert_eq!(message, "Service unavailable. Ref: corr-1");
    }

    #[test]
    fn carrier_api_error_message_blocks_stack_sql_and_secret_text() {
        let message = carrier_api_error_message(
            500,
            "Carrier",
            Some(CarrierApiError {
                error: Some("carrier_query_failed".to_string()),
                code: Some("carrier_query_failed".to_string()),
                message: Some("SELECT * FROM carriers stack token".to_string()),
                correlation_id: Some("corr-2".to_string()),
            }),
        );

        assert_eq!(message, "Carrier unavailable. Ref: corr-2");
        assert!(!carrier_error_message_is_safe("stack trace"));
        assert!(!carrier_error_message_is_safe("database_url"));
        assert!(carrier_error_message_is_safe("Service unavailable"));
    }

    #[test]
    fn carrier_validation_error_copy_uses_backend_stable_tokens() {
        for (code, copy) in [
            ("missing_carrier_legal_name", "Carrier name is required."),
            ("invalid_carrier_status", "Choose a valid carrier status."),
            (
                "duplicate_carrier_mc_number",
                "MC number already belongs to another carrier.",
            ),
            (
                "duplicate_carrier_dot_number",
                "DOT number already belongs to another carrier.",
            ),
            ("carrier_contact_name_required", "Contact name is required."),
            (
                "invalid_carrier_contact_email",
                "Enter a valid contact email.",
            ),
            (
                "invalid_carrier_contact_role",
                "Choose a valid contact role.",
            ),
            (
                "invalid_carrier_compliance_state",
                "Choose a valid compliance state.",
            ),
            (
                "invalid_carrier_insurance_policy_type",
                "Enter valid carrier insurance details.",
            ),
            ("invalid_carrier_lane_type", "Choose a valid lane type."),
            (
                "invalid_carrier_equipment_profile",
                "Choose valid carrier equipment.",
            ),
            (
                "carrier_status_blocked",
                "Carrier is blocked for assignment.",
            ),
        ] {
            assert_eq!(carrier_validation_error_copy(code), Some(copy));
            assert_eq!(
                carrier_api_error_message(
                    400,
                    "Carrier",
                    Some(CarrierApiError {
                        error: Some(code.to_string()),
                        code: Some(code.to_string()),
                        message: Some("Request could not be processed.".to_string()),
                        correlation_id: None,
                    }),
                ),
                copy
            );
        }
    }

    #[test]
    fn carriers_shell_state_covers_loading_empty_error_permission_and_ready() {
        assert_eq!(
            carrier_shell_state(true, false, None, 0),
            CarrierShellState::Loading
        );
        assert_eq!(
            carrier_shell_state(false, true, None, 0),
            CarrierShellState::PermissionDenied
        );
        assert_eq!(
            carrier_shell_state(false, false, Some("Carriers unavailable".to_string()), 0),
            CarrierShellState::Error("Carriers unavailable".to_string())
        );
        assert_eq!(
            carrier_shell_state(false, false, None, 0),
            CarrierShellState::Empty
        );
        assert_eq!(
            carrier_shell_state(false, false, None, 1),
            CarrierShellState::Ready
        );
    }

    #[test]
    fn carriers_shell_uses_real_route_and_no_demo_empty_copy() {
        assert_eq!(carrier_list_route(), "/api/carriers?q=&limit=25");
        assert_eq!(carrier_empty_message(), "No carriers returned.");
        assert!(!carrier_empty_message()
            .to_ascii_lowercase()
            .contains("demo"));
        assert!(!carrier_empty_message()
            .to_ascii_lowercase()
            .contains("placeholder"));
    }

    #[test]
    fn carrier_command_bar_exposes_required_controls_and_permission_gates() {
        let source = include_str!("carriers.rs");

        for expected in [
            "Carrier Directory",
            "New Carrier",
            "Refresh",
            "Export",
            "\"Search\"",
            "\"Status\"",
            "\"Compliance\"",
            "\"Insurance\"",
            "\"Equipment\"",
            "\"Lane\"",
            "\"Region\"",
            "\"Safety\"",
            "\"Owner\"",
            "\"Risk\"",
            "\"Sort\"",
            "CARRIER_COMPLIANCE_FILTERS",
            "CARRIER_INSURANCE_FILTERS",
            "CARRIER_RISK_FILTERS",
            "carrier_filter_url_with(&query_map.get_untracked().to_query_string(), \"q\", &value)",
            "carrier_filter_url_with(&query_map.get_untracked().to_query_string(), \"compliance\", &value)",
            "carrier_filter_url_with(&query_map.get_untracked().to_query_string(), \"insurance\", &value)",
            "carrier_filter_url_with(&query_map.get_untracked().to_query_string(), \"risk\", &value)",
            "refresh_tick.update(|value| *value = value.saturating_add(1))",
            "carrier_export_route_for_filters(&filters.get_untracked())",
            "disabled=move || !carrier_can_read(&permissions.get())",
            "disabled=move || !carrier_can_export(&permissions.get())",
            "disabled=move || !carrier_can_create(&permissions.get())",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier command bar contract {expected}"
            );
        }
    }

    #[test]
    fn carrier_browser_support_contract_covers_scroll_forms_modals_filters_exports_mobile_and_unsupported_browsers(
    ) {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let checks = carrier_browser_support_checks();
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
                "missing carrier browser support workflow {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier browser support source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier browser support route doc token {required}"
            );
        }

        for required in [
            "CarrierBrowserSupportCheck",
            "carrier_browser_support_checks",
            "CarrierBrowserSupportReleaseBlocker",
            "carrier_browser_support_release_blockers",
            "Chrome stable",
            "Edge stable",
            "Firefox ESR",
            "Safari current",
            "iOS Safari current",
            "Android Chrome stable",
            "table-wrap",
            "carrier-filter-bar",
            "inspector",
            "carrier-profile-inspector",
            "Export",
            "carrier_can_export",
            "unsupported_browser_behavior",
            "overlap_prevention",
        ] {
            assert!(
                source.contains(required),
                "missing carrier browser support contract {required}"
            );
        }

        let blockers = carrier_browser_support_release_blockers();
        for check in checks {
            assert_eq!(check.supported_browsers, CARRIER_SUPPORTED_BROWSERS);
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

        assert!(CARRIER_SUPPORTED_BROWSERS.contains(&"Chrome stable"));
        assert!(CARRIER_SUPPORTED_BROWSERS.contains(&"Edge stable"));
        assert!(CARRIER_SUPPORTED_BROWSERS.contains(&"Firefox ESR"));
        assert!(CARRIER_SUPPORTED_BROWSERS.contains(&"Safari current"));
        assert!(CARRIER_SUPPORTED_BROWSERS.contains(&"iOS Safari current"));
        assert!(CARRIER_SUPPORTED_BROWSERS.contains(&"Android Chrome stable"));
    }

    #[test]
    fn carrier_accessibility_contract_targets_wcag_aa_keyboard_focus_labels_and_screen_reader_errors(
    ) {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let checks = carrier_accessibility_checks();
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
                "missing carrier accessibility check {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier accessibility source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier accessibility route doc token {required}"
            );
        }

        for required in [
            "CarrierAccessibilityCheck",
            "carrier_accessibility_checks",
            "CarrierAccessibilityReleaseBlocker",
            "carrier_accessibility_release_blockers",
            "WCAG 2.2 AA",
            "aria-label=\"Carriers directory\"",
            "role=\"grid\"",
            "scope=\"col\"",
            "tabindex=\"0\"",
            "aria-selected",
            "aria-label=\"Carrier filters\"",
            "aria-label=\"Carrier sorting and pagination\"",
            "aria-label=\"Carrier sections\"",
            "aria-label=\"Carrier profile links\"",
            "carrier_api_error_message",
            "carrier_validation_error_copy",
            "carrier_permissioned_href",
        ] {
            assert!(
                source.contains(required),
                "missing carrier accessibility contract {required}"
            );
        }

        let blockers = carrier_accessibility_release_blockers();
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
    fn carrier_production_runbook_contract_covers_failures_diagnosis_fix_paths_and_smoke_checks() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let sections = carrier_production_runbook_sections();
        let incident_keys = sections
            .iter()
            .map(|section| section.incident_key)
            .collect::<Vec<_>>();

        for required in [
            "carrier_route_failures",
            "onboarding_failures",
            "compliance_hold_issues",
            "insurance_hold_issues",
            "assignment_eligibility_failures",
            "import_failures",
            "export_failures",
            "performance_hydration_failures",
        ] {
            assert!(
                incident_keys.contains(&required),
                "missing carrier production runbook incident {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier production runbook source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier production runbook route doc token {required}"
            );
        }

        for required in [
            "CarrierProductionRunbookSection",
            "carrier_production_runbook_sections",
            "diagnosis_steps",
            "rollback_or_forward_fix_steps",
            "smoke_checks",
            "GET /api/auth/session",
            "GET /api/carriers",
            "GET /api/carriers/:id",
            "GET /api/carriers/:id/onboarding",
            "GET /api/carriers/:id/compliance",
            "GET /api/carriers/:id/insurance",
            "GET /api/carriers/:id/performance",
            "POST /api/carriers/import/validate",
            "GET /api/carriers/export",
            "carrier_import_failures_total",
            "carrier_export_rows_total",
            "carrier_onboarding_blockers_total",
            "carrier_compliance_holds_total",
            "carrier_insurance_holds_total",
            "carrier_assignment_eligibility_failures_total",
        ] {
            assert!(
                source.contains(required),
                "missing carrier production runbook contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier production runbook doc contract {required}"
            );
        }

        for section in sections {
            assert!(!section.title.trim().is_empty());
            assert!(!section.owner.trim().is_empty());
            assert!(!section.diagnosis_steps.is_empty());
            assert!(!section.rollback_or_forward_fix_steps.is_empty());
            assert!(!section.smoke_checks.is_empty());

            for step in section.diagnosis_steps {
                assert!(!step.trim().is_empty());
            }

            for step in section.rollback_or_forward_fix_steps {
                assert!(!step.trim().is_empty());
            }

            for smoke_check in section.smoke_checks {
                assert!(!smoke_check.trim().is_empty());
            }
        }
    }

    #[test]
    fn carrier_post_deploy_smoke_contract_verifies_session_list_detail_sections_and_permissioned_fields(
    ) {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let checks = carrier_post_deploy_smoke_checks();
        let check_keys = checks
            .iter()
            .map(|check| check.check_key)
            .collect::<Vec<_>>();

        for required in [
            "authenticated_session",
            "carrier_list",
            "carrier_detail",
            "carrier_operational_sections",
            "permission_gated_rate_tax_banking_and_risk_note_fields",
        ] {
            assert!(
                check_keys.contains(&required),
                "missing carrier post-deploy smoke check {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier post-deploy smoke source token {required}"
            );
        }

        for required in [
            "CarrierPostDeploySmokeCheck",
            "carrier_post_deploy_smoke_checks",
            "GET /api/auth/session",
            "GET /api/carriers",
            "GET /api/carriers/:id",
            "GET /api/carriers/:id/contacts",
            "GET /api/carriers/:id/compliance",
            "GET /api/carriers/:id/insurance",
            "GET /api/carriers/:id/documents",
            "GET /api/carriers/:id/lanes",
            "GET /api/carriers/:id/onboarding",
            "GET /api/carriers/:id/performance",
            "GET /api/carriers/:id/rates",
            "GET /api/carriers/export",
            "contacts",
            "compliance",
            "insurance",
            "documents",
            "lanes",
            "onboarding",
            "performance",
            "rate",
            "tax",
            "banking",
            "risk-note",
            "redacted",
            "release_blocker",
            "docs/carriers-post-deploy-smoke.md",
            "scripts/carriers-post-deploy-smoke.ps1",
        ] {
            assert!(
                source.contains(required),
                "missing carrier post-deploy smoke contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier post-deploy smoke route doc {required}"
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
    fn carrier_release_blocker_contract_covers_required_blockers_checklist_and_signoff() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let blockers = carrier_release_blockers();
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
            "broken_assignment_eligibility",
            "failed_smoke_checks",
        ] {
            assert!(
                blocker_keys.contains(&required),
                "missing carrier release blocker {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier release blocker source token {required}"
            );
        }

        for required in [
            "CarrierReleaseBlocker",
            "carrier_release_blockers",
            "docs/carriers-release-blockers.md",
            "scripts/carriers-release-blockers-check.ps1",
            "apiroutes.md",
            "GET /api/auth/session",
            "scripts/carriers-post-deploy-smoke.ps1",
            "CSRF",
            "idempotency",
            "tenant",
            "redaction",
            "audit",
            "assignment",
            "signoff_role",
            "engineering owner",
            "security owner",
            "database owner",
            "compliance owner",
            "finance owner",
            "dispatch owner",
            "qa owner",
        ] {
            assert!(
                source.contains(required),
                "missing carrier release blocker contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier release blocker route doc {required}"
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
    fn carrier_route_documentation_contract_covers_browser_and_api_routes() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let entries = carrier_route_documentation_entries();
        let routes = entries.iter().map(|entry| entry.route).collect::<Vec<_>>();

        for required in [
            "/carriers",
            "/carriers/:carrier_id",
            "/carriers/:carrier_id/performance",
            "GET /api/carriers",
            "GET /api/carriers/export",
            "POST /api/carriers",
            "POST /api/carriers/import",
            "POST /api/carriers/import/validate",
            "GET /api/carriers/:id",
            "PATCH /api/carriers/:id",
            "GET /api/carriers/:id/contacts",
            "POST /api/carriers/:id/contacts",
            "PATCH /api/carriers/:id/contacts/:contact_id",
            "GET /api/carriers/:id/documents",
            "POST /api/carriers/:id/documents",
            "GET /api/carriers/:id/compliance",
            "PUT /api/carriers/:id/compliance",
            "GET /api/carriers/:id/insurance",
            "PUT /api/carriers/:id/insurance",
            "GET /api/carriers/:id/authority",
            "PUT /api/carriers/:id/authority",
            "GET /api/carriers/:id/lanes",
            "POST /api/carriers/:id/lanes",
            "PATCH /api/carriers/:id/lanes/:lane_id",
            "GET /api/carriers/:id/performance",
            "GET /api/carriers/:id/rates",
            "PUT /api/carriers/:id/rates",
            "GET /api/carriers/:id/packet",
            "PUT /api/carriers/:id/packet",
            "GET /api/carriers/:id/onboarding",
            "POST /api/carriers/:id/onboarding/actions",
            "GET /api/carriers/:id/approval",
            "POST /api/carriers/:id/approval",
            "GET /api/carriers/:id/block",
            "POST /api/carriers/:id/block",
            "POST /api/carriers/:id/block/restore",
            "POST /api/carriers/:id/restore",
            "GET /api/carriers/:id/load-history",
            "GET /api/carriers/:id/tender-history",
            "GET /api/carriers/:id/communication-history",
            "GET /api/carriers/:id/tasks",
            "POST /api/carriers/:id/tasks",
            "GET /api/carriers/:id/duplicate-candidates",
            "POST /api/carriers/:id/duplicate-review",
            "POST /api/carriers/:id/merge",
            "GET /api/carriers/:id/claims-incidents",
            "PUT /api/carriers/:id/claims-incidents",
        ] {
            assert!(
                routes.contains(&required),
                "missing carrier route documentation entry {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier route documentation source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier route documentation apiroutes token {required}"
            );
        }

        for required in [
            "CarrierRouteDocumentationEntry",
            "carrier_route_documentation_entries",
            "request_fields",
            "response_fields",
            "permissions",
            "stable_errors",
            "audit_requirement",
            "dependencies",
            "docs/carriers-route-documentation.md",
            "scripts/carriers-route-documentation-check.ps1",
            "docs/carriers-release-blockers.md",
            "missing route documentation",
            "production blocker",
            "CSRF",
            "idempotency",
            "company scope",
            "redaction",
            "audit",
        ] {
            assert!(
                source.contains(required),
                "missing carrier route documentation source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier route documentation route contract {required}"
            );
        }

        assert_eq!(entries.len(), 47);
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.route_kind == "browser")
                .count(),
            3
        );
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.route_kind == "api")
                .count(),
            44
        );

        for entry in entries {
            assert!(!entry.route.trim().is_empty());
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
    fn carrier_acceptance_criteria_contract_covers_required_done_areas() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let criteria = carrier_acceptance_criteria();
        let areas = criteria
            .iter()
            .map(|criterion| criterion.area)
            .collect::<Vec<_>>();

        for required in [
            "directory",
            "profile",
            "contacts",
            "compliance",
            "insurance",
            "documents",
            "lanes",
            "equipment",
            "performance",
            "rates",
            "onboarding",
            "permissions",
            "import",
            "export",
            "monitoring",
        ] {
            assert!(
                areas.contains(&required),
                "missing carrier acceptance criterion {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier acceptance criteria source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier acceptance criteria route doc token {required}"
            );
        }

        for required in [
            "CarrierAcceptanceCriterion",
            "carrier_acceptance_criteria",
            "done_criteria",
            "measurable_evidence",
            "linked_tests",
            "production_review",
            "docs/carriers-acceptance-criteria.md",
            "scripts/carriers-acceptance-criteria-check.ps1",
            "GET /api/carriers",
            "GET /api/carriers/:id",
            "GET /api/carriers/:id/performance",
            "POST /api/carriers/import/validate",
            "GET /api/carriers/export",
            "carrier_export",
            "carrier_import",
            "redacted_fields",
            "assignment eligibility",
            "production release",
        ] {
            assert!(
                source.contains(required),
                "missing carrier acceptance criteria contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier acceptance criteria route contract {required}"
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
    fn carrier_lifecycle_state_machine_contract_covers_allowed_blocked_transitions_and_side_effects(
    ) {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let allowed = carrier_lifecycle_allowed_transitions();
        let blocked = carrier_lifecycle_blocked_transitions();

        for required in [
            "onboarding",
            "active",
            "inactive",
            "blocked",
            "compliance hold",
            "insurance hold",
            "do-not-use",
            "archived",
            "restored",
        ] {
            assert!(
                allowed
                    .iter()
                    .any(|transition| transition.from_state == required
                        || transition.to_state == required),
                "missing carrier lifecycle state {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier lifecycle source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier lifecycle route doc token {required}"
            );
        }

        for required in [
            "CarrierLifecycleTransition",
            "CarrierLifecycleBlockedTransition",
            "carrier_lifecycle_allowed_transitions",
            "carrier_lifecycle_blocked_transitions",
            "carrier_lifecycle_state_machine_contract_covers_allowed_blocked_transitions_and_side_effects",
            "allowed transitions",
            "blocked transitions",
            "stable_error",
            "side_effects",
            "assignment eligibility",
            "carrier_lifecycle_onboarding_incomplete",
            "carrier_lifecycle_restore_review_required",
            "carrier_lifecycle_do_not_use_review_required",
            "carrier_lifecycle_archived_restore_required",
            "carrier_lifecycle_compliance_hold_unresolved",
            "carrier_lifecycle_insurance_hold_unresolved",
            "carrier_lifecycle_archive_requires_inactive",
            "carrier_lifecycle_active_prerequisites_missing",
            "docs/carriers-lifecycle-state-machine.md",
            "scripts/carriers-lifecycle-state-machine-check.ps1",
        ] {
            assert!(
                source.contains(required),
                "missing carrier lifecycle source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier lifecycle route contract {required}"
            );
        }

        for transition in allowed {
            assert!(!transition.from_state.trim().is_empty());
            assert!(!transition.to_state.trim().is_empty());
            assert!(!transition.route.trim().is_empty());
            assert!(!transition.required_permission.trim().is_empty());
            assert!(!transition.required_evidence.trim().is_empty());
            assert!(!transition.side_effects.trim().is_empty());
            assert!(
                transition.side_effects.contains("audit")
                    || transition.side_effects.contains("assignment"),
                "transition side effects must mention audit or assignment behavior"
            );
        }

        for transition in blocked {
            assert!(!transition.from_state.trim().is_empty());
            assert!(!transition.to_state.trim().is_empty());
            assert!(transition.stable_error.starts_with("carrier_lifecycle_"));
            assert!(!transition.reason.trim().is_empty());
            assert!(!transition.recovery_route.trim().is_empty());
        }
    }

    #[test]
    fn carrier_approval_matrix_contract_routes_approvals_prevents_unauthorized_and_audits_changes()
    {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let rules = carrier_approval_matrix_rules();

        for required in [
            "standard_low_risk_clear",
            "new_carrier_medium_risk",
            "compliance_review_required",
            "compliance_hold_blocked",
            "insurance_review_required",
            "insurance_hold_blocked",
            "customer_restricted_carrier",
            "payment_profile_unverified",
            "high_risk_or_claims",
            "do_not_use_reactivation",
        ] {
            assert!(
                rules.iter().any(|rule| rule.rule_key == required),
                "missing carrier approval matrix rule {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier approval matrix source token {required}"
            );
        }

        for required in [
            "CarrierApprovalMatrixRule",
            "carrier_approval_matrix_rules",
            "carrier_type",
            "risk_level",
            "compliance_state",
            "insurance_state",
            "customer_restriction",
            "payment_profile_state",
            "approver_role",
            "owner_queue",
            "unauthorized_error",
            "audit_operation",
            "carrier_approval_matrix_unauthorized_approval",
            "carrier_approval_matrix_compliance_approval_required",
            "carrier_approval_matrix_insurance_approval_required",
            "carrier_approval_matrix_customer_restriction_approval_required",
            "carrier_approval_matrix_payment_profile_approval_required",
            "carrier_approval_matrix_risk_approval_required",
            "carrier_approval_matrix_executive_approval_required",
            "carrier_approval_matrix_decision",
            "docs/carriers-approval-matrix.md",
            "scripts/carriers-approval-matrix-check.ps1",
            "GET /api/carriers/:id/approval",
            "POST /api/carriers/:id/approval",
        ] {
            assert!(
                source.contains(required),
                "missing carrier approval matrix source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier approval matrix route contract {required}"
            );
        }

        for rule in rules {
            assert!(!rule.carrier_type.trim().is_empty());
            assert!(!rule.risk_level.trim().is_empty());
            assert!(!rule.compliance_state.trim().is_empty());
            assert!(!rule.insurance_state.trim().is_empty());
            assert!(!rule.customer_restriction.trim().is_empty());
            assert!(!rule.payment_profile_state.trim().is_empty());
            assert!(!rule.approver_role.trim().is_empty());
            assert!(!rule.owner_queue.trim().is_empty());
            assert!(rule
                .unauthorized_error
                .starts_with("carrier_approval_matrix_"));
            assert!(rule.audit_operation.starts_with("carrier_approval_matrix_"));
        }
    }

    #[test]
    fn carrier_master_data_governance_contract_defines_ownership_approval_and_audit() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let rules = carrier_master_data_governance_rules();

        for required in [
            "identity_profile",
            "authority_credentials",
            "insurance_profile",
            "payment_profile",
            "operating_profile",
            "lane_and_rate_profile",
            "lifecycle_status",
            "customer_restrictions",
            "contact_directory",
            "risk_and_claims_profile",
        ] {
            assert!(
                rules.iter().any(|rule| rule.data_domain == required),
                "missing carrier master data governance domain {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier master data governance source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier master data governance route token {required}"
            );
        }

        for required in [
            "CarrierMasterDataGovernanceRule",
            "carrier_master_data_governance_rules",
            "data_domain",
            "source_of_truth",
            "data_steward",
            "accountable_owner",
            "governed_fields",
            "approval_route",
            "approval_required_for",
            "stable_error",
            "audit_operation",
            "carrier_master_data_governance_unauthorized_change",
            "carrier_master_data_governance_missing_approval",
            "carrier_master_data_governance_source_of_truth_conflict",
            "carrier_master_data_governance_steward_required",
            "carrier_master_data_governance_decision",
            "carrier_master_data_governance_update",
            "docs/carriers-master-data-governance.md",
            "scripts/carriers-master-data-governance-check.ps1",
            "GET /api/carriers",
            "PATCH /api/carriers/:id",
            "PUT /api/carriers/:id/authority",
            "PUT /api/carriers/:id/insurance",
            "POST /api/carriers/:id/approval",
            "PUT /api/carriers/:id/claims-incidents",
        ] {
            assert!(
                source.contains(required),
                "missing carrier master data governance source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier master data governance route contract {required}"
            );
        }

        for rule in rules {
            assert!(!rule.source_of_truth.trim().is_empty());
            assert!(!rule.data_steward.trim().is_empty());
            assert!(!rule.accountable_owner.trim().is_empty());
            assert!(!rule.governed_fields.trim().is_empty());
            assert!(!rule.approval_route.trim().is_empty());
            assert!(!rule.approval_required_for.trim().is_empty());
            assert!(rule
                .stable_error
                .starts_with("carrier_master_data_governance_"));
            assert!(rule
                .audit_operation
                .starts_with("carrier_master_data_governance_"));
        }
    }

    #[test]
    fn carrier_field_change_history_contract_stores_route_actor_reason_and_redacts_values() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "CarrierFieldChangeHistoryRecord",
            "field_change_history: Vec<CarrierFieldChangeHistoryRecord>",
            "title: \"Change History\"",
            "carrier_field_change_history_rows",
            "carrier_change_history_value",
            "field_name",
            "previous_value",
            "new_value",
            "actor",
            "timestamp",
            "route",
            "reason",
            "value_redacted",
            "correlation_id",
            "idempotency_key",
            "docs/carriers-field-change-history.md",
            "scripts/carriers-field-change-history-check.ps1",
            "carrier_change_history_query_failed",
            "GET /api/carriers/:id",
            "PATCH /api/carriers/:id",
            "PATCH /api/carriers/:id/contacts/:contact_id",
            "PUT /api/carriers/:id/compliance",
            "PUT /api/carriers/:id/insurance",
            "PUT /api/carriers/:id/authority",
            "PUT /api/carriers/:id/rates",
            "PUT /api/carriers/:id/claims-incidents",
        ] {
            assert!(
                source.contains(required),
                "missing carrier field change history source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier field change history route contract {required}"
            );
        }

        let redacted = CarrierFieldChangeHistoryRecord {
            field_name: "banking_profile".to_string(),
            previous_value: Some("old account".to_string()),
            new_value: Some("new account".to_string()),
            actor: Some("accounting@saber.test".to_string()),
            timestamp: Some("2026-06-08T12:00:00Z".to_string()),
            route: Some("PUT /api/carriers/:id/rates".to_string()),
            reason: Some("banking update".to_string()),
            value_redacted: true,
            correlation_id: Some("corr-change-1".to_string()),
            idempotency_key: Some("idem-change-1".to_string()),
        };
        let rows = carrier_field_change_history_rows(&[redacted]);
        assert_eq!(rows[0].0, "Banking Profile");
        assert!(rows[0].1.contains("Restricted -> Restricted"));
        assert!(!rows[0].1.contains("old account"));
        assert!(!rows[0].1.contains("new account"));

        assert_eq!(
            carrier_change_history_value(Some("visible"), false),
            "visible"
        );
        assert_eq!(carrier_change_history_value(None, false), "Empty");
        assert_eq!(
            carrier_change_history_value(Some("secret"), true),
            "Restricted"
        );
    }

    #[test]
    fn carrier_canonical_status_glossary_contract_maps_labels_categories_and_transitions() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let glossary = carrier_canonical_status_glossary();

        for required in [
            "onboarding",
            "active",
            "inactive",
            "blocked",
            "compliance_hold",
            "insurance_hold",
            "do_not_use",
            "archived",
            "restored",
            "compliance_clear",
            "compliance_review",
            "insurance_clear",
            "insurance_review",
            "packet_not_started",
            "packet_in_progress",
            "packet_ready",
            "packet_approved",
            "payment_unverified",
            "payment_review",
            "payment_verified",
            "fraud_clear",
            "fraud_review",
            "fraud_blocked",
            "assignment_eligible",
            "assignment_blocked",
            "assignment_override_available",
        ] {
            assert!(
                glossary
                    .iter()
                    .any(|status| status.machine_status == required),
                "missing carrier canonical status {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier canonical status source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier canonical status route token {required}"
            );
        }

        for category in [
            "lifecycle",
            "compliance",
            "insurance",
            "onboarding",
            "payment",
            "fraud",
            "assignment eligibility",
        ] {
            assert!(
                glossary
                    .iter()
                    .any(|status| status.status_category == category),
                "missing carrier canonical status category {category}"
            );
        }

        for required in [
            "CarrierCanonicalStatus",
            "carrier_canonical_status_glossary",
            "carrier_canonical_status_label",
            "machine_status",
            "operator_label",
            "status_category",
            "allowed_transitions",
            "docs/carriers-canonical-status-glossary.md",
            "scripts/carriers-canonical-status-glossary-check.ps1",
            "invalid_carrier_status",
            "carrier_status_blocked",
            "GET /api/carriers",
            "PATCH /api/carriers/:id",
            "PUT /api/carriers/:id/compliance",
            "PUT /api/carriers/:id/insurance",
            "GET /api/carriers/:id/onboarding",
            "POST /api/carriers/:id/onboarding/actions",
            "GET /api/carriers/:id/approval",
            "POST /api/carriers/:id/approval",
        ] {
            assert!(
                source.contains(required),
                "missing carrier canonical status source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier canonical status route contract {required}"
            );
        }

        assert_eq!(carrier_label("do_not_use"), "Do Not Use");
        assert_eq!(carrier_label("payment_unverified"), "Payment Unverified");
        assert_eq!(
            carrier_label("assignment_override_available"),
            "Assignment Override Available"
        );
        assert_eq!(
            carrier_label("custom_future_status"),
            "Custom Future Status"
        );

        for status in glossary {
            assert!(!status.machine_status.trim().is_empty());
            assert!(!status.operator_label.trim().is_empty());
            assert!(!status.status_category.trim().is_empty());
            assert!(!status.allowed_transitions.trim().is_empty());
        }
    }

    #[test]
    fn carrier_seed_reference_data_policy_contract_defines_allowed_values_ownership_and_demo_guards(
    ) {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let policies = carrier_seed_reference_data_policies();

        for required in [
            "carrier_types",
            "equipment_codes",
            "compliance_codes",
            "insurance_codes",
            "hold_codes",
            "onboarding_steps",
            "risk_codes",
        ] {
            assert!(
                policies
                    .iter()
                    .any(|policy| policy.reference_category == required),
                "missing carrier reference data policy {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier reference data source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier reference data route token {required}"
            );
        }

        for required in [
            "asset",
            "brokerage",
            "owner_operator",
            "dry_van",
            "reefer",
            "flatbed",
            "authority_active",
            "safety_satisfactory",
            "auto_liability",
            "cargo",
            "compliance_hold",
            "insurance_hold",
            "collect_profile",
            "verify_authority",
            "approve_packet",
            "low",
            "medium",
            "high",
            "critical",
        ] {
            assert!(
                source.contains(required),
                "missing carrier reference data allowed value {required}"
            );
        }

        for required in [
            "CarrierReferenceDataPolicy",
            "carrier_seed_reference_data_policies",
            "reference_category",
            "allowed_values",
            "production_source",
            "fixture_boundary",
            "demo_data_guard",
            "data_owner",
            "stable_error",
            "carrier_reference_data_invalid_value",
            "carrier_reference_data_demo_seed_forbidden",
            "docs/carriers-seed-reference-data-policy.md",
            "scripts/carriers-seed-reference-data-policy-check.ps1",
            "GET /api/carriers",
            "POST /api/carriers",
            "POST /api/carriers/import",
            "POST /api/carriers/import/validate",
            "PATCH /api/carriers/:id",
            "PUT /api/carriers/:id/compliance",
            "PUT /api/carriers/:id/insurance",
            "PUT /api/carriers/:id/authority",
            "GET /api/carriers/:id/onboarding",
            "POST /api/carriers/:id/onboarding/actions",
        ] {
            assert!(
                source.contains(required),
                "missing carrier reference data source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier reference data route contract {required}"
            );
        }

        for policy in policies {
            assert!(!policy.allowed_values.trim().is_empty());
            assert!(policy.production_source.contains("reference data registry"));
            assert!(policy.fixture_boundary.contains("fixture"));
            assert!(policy.demo_data_guard.contains("demo"));
            assert!(!policy.data_owner.trim().is_empty());
            assert!(policy.stable_error.starts_with("carrier_reference_data_"));
        }
    }

    #[test]
    fn carrier_role_matrix_contract_maps_roles_permissions_restricted_fields_and_routes() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let entries = carrier_role_matrix_entries();

        for required in [
            "dispatcher",
            "carrier_sales",
            "compliance",
            "accounting",
            "claims",
            "admin",
            "read_only",
        ] {
            assert!(
                entries.iter().any(|entry| entry.role_key == required),
                "missing carrier role matrix entry {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier role matrix source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier role matrix route token {required}"
            );
        }

        for required in [
            "carriers.read",
            "carriers.create",
            "carriers.update",
            "carriers.contact",
            "carriers.compliance",
            "carriers.insurance",
            "carriers.rate",
            "carriers.export",
            "carriers.claims",
            "carriers.admin",
        ] {
            assert!(
                source.contains(required),
                "missing carrier role matrix permission {required}"
            );
        }

        for required in [
            "tax_id",
            "banking_profile",
            "remittance_address",
            "risk_notes",
            "claim_amount",
            "linehaul_rate",
            "accessorial_terms",
            "sensitive_contact",
        ] {
            assert!(
                source.contains(required),
                "missing carrier role matrix restricted field {required}"
            );
        }

        for required in [
            "CarrierRoleMatrixEntry",
            "carrier_role_matrix_entries",
            "role_key",
            "operator_role",
            "default_permissions",
            "restricted_fields",
            "allowed_actions",
            "denied_actions",
            "stable_error",
            "carrier_role_matrix_permission_denied",
            "docs/carriers-role-matrix.md",
            "scripts/carriers-role-matrix-check.ps1",
            "GET /api/carriers",
            "POST /api/carriers",
            "PATCH /api/carriers/:id",
            "GET /api/carriers/export",
            "PUT /api/carriers/:id/compliance",
            "PUT /api/carriers/:id/insurance",
            "PUT /api/carriers/:id/rates",
            "PUT /api/carriers/:id/claims-incidents",
        ] {
            assert!(
                source.contains(required),
                "missing carrier role matrix source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier role matrix route contract {required}"
            );
        }

        for entry in entries {
            assert!(!entry.operator_role.trim().is_empty());
            assert!(!entry.default_permissions.trim().is_empty());
            assert!(!entry.restricted_fields.trim().is_empty());
            assert!(!entry.allowed_actions.trim().is_empty());
            assert!(!entry.denied_actions.trim().is_empty());
            assert_eq!(entry.stable_error, "carrier_role_matrix_permission_denied");
        }
    }

    #[test]
    fn carrier_data_retention_policy_contract_classifies_retention_holds_and_purge_eligibility() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let policies = carrier_data_retention_policies();

        for required in [
            "profile",
            "contacts",
            "compliance",
            "insurance",
            "documents",
            "lanes",
            "rates",
            "onboarding",
            "performance",
            "payment",
            "fraud_screening",
            "communications",
            "audit",
        ] {
            assert!(
                policies.iter().any(|policy| policy.data_domain == required),
                "missing carrier data retention policy {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier retention source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier retention route token {required}"
            );
        }

        for required in [
            "CarrierDataRetentionPolicy",
            "carrier_data_retention_policies",
            "data_domain",
            "retention_period",
            "retention_trigger",
            "legal_hold_override",
            "purge_eligibility",
            "data_owner",
            "stable_error",
            "carrier_retention_legal_hold_active",
            "carrier_retention_not_satisfied",
            "carrier_retention_purge_not_eligible",
            "docs/carriers-data-retention-policy.md",
            "scripts/carriers-data-retention-policy-check.ps1",
            "GET /api/carriers",
            "PATCH /api/carriers/:id",
            "GET /api/carriers/:id/documents",
            "GET /api/carriers/:id/compliance",
            "GET /api/carriers/:id/insurance",
            "GET /api/carriers/:id/rates",
            "GET /api/carriers/:id/claims-incidents",
            "GET /api/carriers/:id/communication-history",
        ] {
            assert!(
                source.contains(required),
                "missing carrier retention source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier retention route contract {required}"
            );
        }

        for policy in policies {
            assert!(!policy.retention_period.trim().is_empty());
            assert!(!policy.retention_trigger.trim().is_empty());
            assert!(
                policy.legal_hold_override.contains("legal hold"),
                "legal hold override must be explicit for {}",
                policy.data_domain
            );
            assert!(
                policy.purge_eligibility.contains("eligible")
                    || policy.purge_eligibility.contains("Eligible"),
                "purge eligibility must be explicit for {}",
                policy.data_domain
            );
            assert!(!policy.data_owner.trim().is_empty());
            assert!(policy.stable_error.starts_with("carrier_retention_"));
        }
    }

    #[test]
    fn carrier_purge_workflow_contract_requires_admin_preview_blockers_and_audit() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let steps = carrier_purge_workflow_steps();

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
                "missing carrier purge workflow step {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier purge source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier purge route token {required}"
            );
        }

        for required in [
            "CarrierPurgeWorkflowStep",
            "carrier_purge_workflow_steps",
            "step_key",
            "required_permission",
            "required_evidence",
            "blocked_when",
            "stable_error",
            "audit_operation",
            "carrier_purge_permission_denied",
            "carrier_purge_retention_not_eligible",
            "carrier_purge_preview_required",
            "carrier_purge_legal_hold_active",
            "carrier_purge_active_reference_exists",
            "carrier_purge_confirmation_required",
            "carrier_purge_audit_failed",
            "carrier_purge_decision",
            "docs/carriers-purge-workflow.md",
            "scripts/carriers-purge-workflow-check.ps1",
            "GET /api/carriers/:id",
            "PATCH /api/carriers/:id",
            "GET /api/carriers/:id/documents",
            "GET /api/carriers/:id/load-history",
            "GET /api/carriers/:id/tender-history",
            "GET /api/carriers/:id/tasks",
            "GET /api/carriers/:id/claims-incidents",
            "GET /api/carriers/:id/communication-history",
        ] {
            assert!(
                source.contains(required),
                "missing carrier purge source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier purge route contract {required}"
            );
        }

        for step in steps {
            assert_eq!(step.required_permission, "carriers.admin");
            assert!(!step.required_evidence.trim().is_empty());
            assert!(!step.blocked_when.trim().is_empty());
            assert!(step.stable_error.starts_with("carrier_purge_"));
            assert!(step.audit_operation.starts_with("carrier_purge_"));
        }
    }

    #[test]
    fn carrier_legal_hold_contract_tracks_state_blocks_destructive_actions_and_audits() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let steps = carrier_legal_hold_workflow_steps();

        for required in [
            "legal_hold_read_state",
            "legal_hold_place",
            "legal_hold_active_blockers",
            "legal_hold_release_approval",
            "legal_hold_audit",
        ] {
            assert!(
                steps.iter().any(|step| step.step_key == required),
                "missing carrier legal hold workflow step {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier legal hold source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier legal hold route token {required}"
            );
        }

        for required in [
            "CarrierLegalHoldWorkflowStep",
            "CarrierLegalHoldSummary",
            "carrier_legal_hold_workflow_steps",
            "carrier_legal_hold_rows",
            "legal_hold_state",
            "hold_reason",
            "hold_owner",
            "effective_at",
            "release_approval",
            "blocked_actions",
            "stable_error",
            "audit_operation",
            "carrier_legal_hold_query_failed",
            "carrier_legal_hold_reason_required",
            "carrier_legal_hold_active",
            "carrier_legal_hold_release_approval_required",
            "carrier_legal_hold_audit_failed",
            "carrier_legal_hold_placed",
            "carrier_legal_hold_released",
            "carrier_legal_hold_blocked_action",
            "carrier_legal_hold_update",
            "docs/carriers-legal-hold.md",
            "scripts/carriers-legal-hold-check.ps1",
            "GET /api/carriers/:id",
            "PATCH /api/carriers/:id",
            "POST /api/carriers/:id/merge",
            "POST /api/carriers/:id/block/restore",
            "GET /api/carriers/:id/documents",
            "PUT /api/carriers/:id/claims-incidents",
        ] {
            assert!(
                source.contains(required),
                "missing carrier legal hold source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier legal hold route contract {required}"
            );
        }

        for step in steps {
            assert!(!step.required_permission.trim().is_empty());
            assert!(!step.required_evidence.trim().is_empty());
            assert!(!step.blocked_actions.trim().is_empty());
            assert!(step.stable_error.starts_with("carrier_legal_hold_"));
            assert!(step.audit_operation.starts_with("carrier_legal_hold_"));
        }

        let summary = CarrierLegalHoldSummary {
            legal_hold_state: "active".to_string(),
            hold_reason: Some("Litigation hold".to_string()),
            hold_owner: Some("legal@saber.test".to_string()),
            effective_at: Some("2026-06-08T12:00:00Z".to_string()),
            release_approval: Some("Pending legal approval".to_string()),
            release_reason: None,
            released_at: None,
            blocked_actions: vec![
                "purge".to_string(),
                "merge".to_string(),
                "destructive_edit".to_string(),
            ],
            audit_state: Some("carrier_legal_hold_placed".to_string()),
        };
        let rows = carrier_legal_hold_rows(Some(&summary));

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
            carrier_legal_hold_rows(None)[0],
            ("Legal Hold".to_string(), "No legal hold".to_string())
        );
    }

    #[test]
    fn carrier_inspector_exposes_required_flat_sections_and_routes() {
        let source = include_str!("carriers.rs");

        for expected in [
            "Carrier Inspector",
            "carrier_inspector_panel(",
            "carrier_inspector_section_rows(",
            "class=\"carrier-inspector-sections\"",
            "class=\"carrier-inspector-section\"",
            "title: \"Profile\"",
            "title: \"Contacts\"",
            "title: \"Compliance\"",
            "title: \"Insurance\"",
            "title: \"Documents\"",
            "title: \"Lanes\"",
            "title: \"Equipment\"",
            "title: \"Performance\"",
            "title: \"Rates\"",
            "title: \"Onboarding\"",
            "title: \"Loads\"",
            "title: \"Communications\"",
            "title: \"Activity\"",
            "title: \"Legal Hold\"",
            "title: \"Sandbox\"",
            "title: \"Customer Restrictions\"",
            "title: \"Blocked Customers\"",
            "title: \"Preferred Customers\"",
            "title: \"Change History\"",
            "title: \"Audit\"",
            "/api/carriers/{id}",
            "/carriers/{}/contacts",
            "/carriers/{}/documents",
            "/carriers/{}/compliance",
            "/carriers/{}/rates",
            "/carriers/{}/onboarding",
            "/carriers/{}/performance",
            "/carriers/{}/audit",
            "detail.set(Some(record))",
            "profile_ref()",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier inspector contract {expected}"
            );
        }
    }

    #[test]
    fn carrier_inspector_section_rows_are_complete_and_ordered() {
        let profile = CarrierDetail {
            id: "carrier-1".to_string(),
            name: "Saber Carrier".to_string(),
            status: "active".to_string(),
            updated_at: "2026-06-06T10:05:00Z".to_string(),
            ..Default::default()
        };
        let sections = CarrierDetailSections::default();
        let rows = carrier_inspector_section_rows(&profile, &sections, &[]);

        assert_eq!(
            rows.iter().map(|section| section.title).collect::<Vec<_>>(),
            vec![
                "Profile",
                "Contacts",
                "Compliance",
                "Insurance",
                "Documents",
                "Lanes",
                "Equipment",
                "Performance",
                "Rates",
                "Onboarding",
                "Loads",
                "Communications",
                "Activity",
                "Legal Hold",
                "Sandbox",
                "Customer Restrictions",
                "Blocked Customers",
                "Preferred Customers",
                "Change History",
                "Audit",
            ]
        );
        assert!(rows.iter().all(|section| !section.rows.is_empty()));
    }

    #[test]
    fn carrier_list_response_deserializes_envelope_and_defaults() {
        let response: CarrierListResponse = serde_json::from_value(json!({
            "contract_version": "carriers.v1",
            "carriers": [],
            "limit": 50,
            "cursor": 100,
            "next_cursor": 150,
            "sort": "updated_desc",
            "filters": ["q", "status"]
        }))
        .expect("carrier list envelope should deserialize");

        assert_eq!(response.contract_version, CARRIER_API_CONTRACT_VERSION);
        assert_eq!(response.carriers.len(), 0);
        assert_eq!(response.limit, 50);
        assert_eq!(response.cursor, 100);
        assert_eq!(response.next_cursor, Some(150));
        assert_eq!(response.sort, "updated_desc");
        assert_eq!(response.filters, vec!["q", "status"]);

        let legacy: CarrierListResponse =
            serde_json::from_value(json!({ "carriers": [] })).expect("defaults");
        assert_eq!(legacy.contract_version, CARRIER_API_CONTRACT_VERSION);
        assert_eq!(legacy.limit, 25);
        assert_eq!(legacy.cursor, 0);
        assert_eq!(legacy.next_cursor, None);
        assert!(legacy.filters.is_empty());
    }

    #[test]
    fn carrier_detail_response_deserializes_profile_envelope_and_default_sections() {
        let response: CarrierDetailResponse = serde_json::from_value(json!({
            "contract_version": "carriers.v1",
            "id": "carrier-root",
            "name": "Root Carrier",
            "status": "active",
            "created_at": "2026-06-06T10:00:00Z",
            "updated_at": "2026-06-06T10:05:00Z",
            "carrier": {
                "id": "carrier-nested",
                "name": "Nested Carrier",
                "status": "active",
                "created_at": "2026-06-06T10:00:00Z",
                "updated_at": "2026-06-06T10:05:00Z"
            },
            "sections": {}
        }))
        .expect("carrier detail envelope should deserialize");

        assert_eq!(response.contract_version, CARRIER_API_CONTRACT_VERSION);
        assert!(response.sections.contacts.is_empty());
        assert!(response.sections.documents.is_empty());
        assert!(response.sections.lanes.is_empty());
        assert!(response.sections.rates.is_empty());
        assert_eq!(
            response.section_limits,
            CarrierDetailSectionLimits::default()
        );
        assert_eq!(response.into_profile().id, "carrier-nested");
    }

    #[test]
    fn carrier_api_versioning_contract_preserves_v1_and_legacy_payloads() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let contracts = carrier_api_version_contracts();

        for required in [
            "carrier_list_response_v1",
            "carrier_detail_response_v1",
            "carrier_export_response_v1",
            "carrier_section_response_v1",
            "carrier_mutation_response_v1",
            "carrier_legacy_compatibility_v1",
        ] {
            assert!(
                contracts
                    .iter()
                    .any(|contract| contract.contract_key == required),
                "missing carrier API version contract {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier API version source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier API version route token {required}"
            );
        }

        for required in [
            "CARRIER_API_CONTRACT_VERSION",
            "carriers.v1",
            "CarrierApiVersionContract",
            "carrier_api_version_contracts",
            "carrier_default_contract_version",
            "contract_version",
            "supported_fields",
            "deprecated_fields",
            "backward_compatibility",
            "stable_error",
            "carrier_contract_version_missing",
            "carrier_contract_version_unsupported",
            "docs/carriers-api-versioning.md",
            "scripts/carriers-api-versioning-check.ps1",
            "GET /api/carriers",
            "GET /api/carriers/export",
            "POST /api/carriers",
            "GET /api/carriers/:id",
            "PATCH /api/carriers/:id",
            "POST /api/carriers/:id/merge",
            "PUT /api/carriers/:id/claims-incidents",
        ] {
            assert!(
                source.contains(required),
                "missing carrier API version source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier API version route contract {required}"
            );
        }

        for contract in contracts {
            assert_eq!(contract.contract_version, CARRIER_API_CONTRACT_VERSION);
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
                .starts_with("carrier_contract_version_"));
        }

        let explicit: CarrierListResponse = serde_json::from_value(json!({
            "contract_version": "carriers.v1",
            "carriers": [],
            "limit": 25
        }))
        .expect("explicit carriers.v1 list response should deserialize");
        assert_eq!(explicit.contract_version, CARRIER_API_CONTRACT_VERSION);

        let legacy_list: CarrierListResponse = serde_json::from_value(json!({ "carriers": [] }))
            .expect("legacy carrier list response should deserialize");
        assert_eq!(legacy_list.contract_version, CARRIER_API_CONTRACT_VERSION);

        let legacy_detail: CarrierDetailResponse = serde_json::from_value(json!({
            "id": "carrier-legacy",
            "name": "Legacy Carrier",
            "status": "active",
            "created_at": "2026-06-08T12:00:00Z",
            "updated_at": "2026-06-08T12:00:00Z"
        }))
        .expect("legacy carrier detail response should deserialize");
        assert_eq!(legacy_detail.contract_version, CARRIER_API_CONTRACT_VERSION);
        assert_eq!(legacy_detail.profile_ref().id, "carrier-legacy");
    }

    #[test]
    fn carrier_sandbox_record_policy_contract_marks_blocks_hides_and_audits() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let policies = carrier_sandbox_record_policies();

        for required in [
            "carrier_sandbox_mark_record",
            "carrier_sandbox_default_production_view",
            "carrier_sandbox_production_load_block",
            "carrier_sandbox_export_block",
            "carrier_sandbox_assignment_block",
            "carrier_sandbox_compliance_automation_block",
            "carrier_sandbox_payment_workflow_block",
            "carrier_sandbox_customer_notification_block",
            "carrier_sandbox_audit",
        ] {
            assert!(
                policies.iter().any(|policy| policy.control_key == required),
                "missing carrier sandbox policy control {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier sandbox policy source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier sandbox policy route token {required}"
            );
        }

        for required in [
            "CarrierSandboxRecordPolicy",
            "CarrierSandboxSummary",
            "carrier_sandbox_record_policies",
            "carrier_is_sandbox_record",
            "carrier_default_production_view_allows_row",
            "carrier_sandbox_rows",
            "sandbox_record",
            "test_record",
            "sandbox_reason",
            "sandbox_owner",
            "sandbox_created_at",
            "sandbox_created_by",
            "production_blocked_actions",
            "stable_error",
            "audit_operation",
            "carrier_sandbox_reason_required",
            "carrier_sandbox_record_blocked",
            "carrier_sandbox_default_excludes_record",
            "carrier_sandbox_audit_failed",
            "carrier_sandbox_record_policy_update",
            "docs/carriers-sandbox-record-policy.md",
            "scripts/carriers-sandbox-record-policy-check.ps1",
            "GET /api/carriers",
            "GET /api/carriers/export",
            "POST /api/carriers",
            "PATCH /api/carriers/:id",
            "POST /api/carriers/:id/approval",
            "POST /api/carriers/:id/merge",
            "PUT /api/carriers/:id/claims-incidents",
        ] {
            assert!(
                source.contains(required),
                "missing carrier sandbox source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier sandbox route contract {required}"
            );
        }

        for policy in policies {
            assert!(!policy.route_family.trim().is_empty());
            assert!(policy.marker_fields.contains("sandbox_record"));
            assert!(!policy.production_blocked_actions.trim().is_empty());
            assert!(!policy.default_view_behavior.trim().is_empty());
            assert!(policy.stable_error.starts_with("carrier_sandbox_"));
            assert!(policy.audit_operation.starts_with("carrier_sandbox_"));
        }

        let production_row = CarrierRow {
            id: "carrier-production".to_string(),
            name: "Production Carrier".to_string(),
            status: "active".to_string(),
            updated_at: "2026-06-08T12:00:00Z".to_string(),
            ..Default::default()
        };
        let sandbox_row = CarrierRow {
            id: "carrier-sandbox".to_string(),
            name: "Sandbox Carrier".to_string(),
            status: "active".to_string(),
            updated_at: "2026-06-08T12:00:00Z".to_string(),
            sandbox_record: true,
            sandbox_reason: Some("Integration certification".to_string()),
            production_blocked_actions: vec!["production_loads".to_string()],
            ..Default::default()
        };

        assert!(carrier_default_production_view_allows_row(&production_row));
        assert!(!carrier_default_production_view_allows_row(&sandbox_row));
        assert_eq!(
            filtered_carrier_rows(
                &[production_row.clone(), sandbox_row],
                &CarrierFilters::default()
            )
            .len(),
            1
        );

        let profile = CarrierDetail {
            id: "carrier-sandbox".to_string(),
            name: "Sandbox Carrier".to_string(),
            status: "active".to_string(),
            created_at: "2026-06-08T12:00:00Z".to_string(),
            updated_at: "2026-06-08T12:00:00Z".to_string(),
            sandbox_record: true,
            sandbox_reason: Some("Integration certification".to_string()),
            sandbox_owner: Some("carrier-ops@saber.test".to_string()),
            sandbox_created_at: Some("2026-06-08T12:00:00Z".to_string()),
            sandbox_created_by: Some("ops-admin@saber.test".to_string()),
            production_blocked_actions: vec![
                "production_loads".to_string(),
                "exports".to_string(),
                "payment_workflows".to_string(),
            ],
            sandbox_audit_state: Some("carrier_sandbox_record_policy_update".to_string()),
            ..Default::default()
        };
        let rows = carrier_sandbox_rows(&profile, None);

        assert!(rows
            .iter()
            .any(|(key, value)| key == "Record type" && value == "Sandbox carrier"));
        assert!(rows.iter().any(|(key, value)| key == "Blocked actions"
            && value.contains("Production Loads")
            && value.contains("Payment Workflows")));
        assert!(rows
            .iter()
            .any(|(key, value)| key == "Audit" && value == "carrier_sandbox_record_policy_update"));
    }

    #[test]
    fn carrier_customer_specific_restrictions_contract_stores_evaluates_surfaces_and_audits() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let policies = carrier_customer_specific_restriction_policies();

        for required in [
            "carrier_customer_restriction_store",
            "carrier_customer_restriction_assignment_evaluation",
            "carrier_customer_restriction_loads_blocker",
            "carrier_customer_restriction_new_load_blocker",
            "carrier_customer_restriction_audit",
        ] {
            assert!(
                policies.iter().any(|policy| policy.control_key == required),
                "missing carrier customer restriction policy control {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier customer restriction source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier customer restriction route token {required}"
            );
        }

        for required in [
            "CarrierCustomerSpecificRestrictionPolicy",
            "CarrierCustomerSpecificRestriction",
            "carrier_customer_specific_restriction_policies",
            "carrier_customer_restrictions_block_assignment",
            "carrier_customer_specific_restriction_rows",
            "customer_id",
            "customer_name",
            "restriction_state",
            "approval_requirement",
            "compliance_requirement",
            "service_rules",
            "assignment_blockers",
            "override_allowed",
            "stable_error",
            "audit_operation",
            "carrier_customer_restriction_blocked",
            "carrier_customer_restriction_approval_required",
            "carrier_customer_restriction_compliance_required",
            "carrier_customer_restriction_audit_failed",
            "carrier_customer_restriction_update",
            "docs/carriers-customer-specific-restrictions.md",
            "scripts/carriers-customer-specific-restrictions-check.ps1",
            "GET /api/carriers/:id",
            "PATCH /api/carriers/:id",
            "GET /api/carriers/:id/load-history",
            "GET /api/carriers/:id/tender-history",
            "POST /api/carriers/:id/approval",
            "POST /api/carriers/:id/merge",
        ] {
            assert!(
                source.contains(required),
                "missing carrier customer restriction source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier customer restriction route contract {required}"
            );
        }

        for policy in policies {
            assert!(!policy.route_family.trim().is_empty());
            assert!(policy.stored_fields.contains("customer_id"));
            assert!(policy.assignment_evaluation.contains("assignment"));
            assert!(
                policy.loads_surface.contains("Loads") || policy.loads_surface.contains("New Load")
            );
            assert!(policy
                .stable_error
                .starts_with("carrier_customer_restriction_"));
            assert!(policy
                .audit_operation
                .starts_with("carrier_customer_restriction_"));
        }

        let restrictions = vec![CarrierCustomerSpecificRestriction {
            customer_id: "customer-1".to_string(),
            customer_name: Some("Acme Foods".to_string()),
            restriction_state: "approval_required".to_string(),
            restriction_reason: Some("Customer requires lane approval".to_string()),
            approval_requirement: Some("Customer operations approval".to_string()),
            compliance_requirement: Some("Temperature-control certificate".to_string()),
            service_rules: Some("No team service without written approval".to_string()),
            effective_at: Some("2026-06-08T12:00:00Z".to_string()),
            expiration_at: None,
            assignment_blockers: vec![
                "approval_required".to_string(),
                "compliance_required".to_string(),
            ],
            override_allowed: false,
            audit_state: Some("carrier_customer_restriction_update".to_string()),
        }];

        assert!(carrier_customer_restrictions_block_assignment(
            &restrictions,
            "customer-1"
        ));
        assert!(!carrier_customer_restrictions_block_assignment(
            &restrictions,
            "customer-2"
        ));

        let rows = carrier_customer_specific_restriction_rows(&restrictions);
        assert!(rows.iter().any(|(key, value)| key == "Acme Foods"
            && value.contains("Approval Required")
            && value.contains("Customer operations approval")
            && value.contains("Temperature-control certificate")
            && value.contains("No override")
            && value.contains("carrier_customer_restriction_update")));
        assert_eq!(
            carrier_customer_specific_restriction_rows(&[])[0],
            (
                "Customer Restrictions".to_string(),
                "No customer-specific restrictions".to_string()
            )
        );
    }

    #[test]
    fn carrier_blocked_customers_contract_stores_blocks_overrides_and_audits() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let policies = carrier_blocked_customer_policies();

        for required in [
            "carrier_blocked_customer_store",
            "carrier_blocked_customer_assignment_block",
            "carrier_blocked_customer_override_policy",
            "carrier_blocked_customer_override_reason",
            "carrier_blocked_customer_audit",
        ] {
            assert!(
                policies.iter().any(|policy| policy.control_key == required),
                "missing carrier blocked customer policy control {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier blocked customer source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier blocked customer route token {required}"
            );
        }

        for required in [
            "CarrierBlockedCustomerPolicy",
            "CarrierBlockedCustomer",
            "carrier_blocked_customer_policies",
            "carrier_blocked_customers_block_assignment",
            "carrier_blocked_customer_rows",
            "customer_id",
            "customer_name",
            "block_reason",
            "effective_at",
            "expiration_at",
            "approver",
            "override_allowed",
            "override_reason_required",
            "assignment_blockers",
            "stable_error",
            "audit_operation",
            "carrier_blocked_customer_assignment_blocked",
            "carrier_blocked_customer_override_reason_required",
            "carrier_blocked_customer_override_forbidden",
            "carrier_blocked_customer_audit_failed",
            "carrier_blocked_customer_update",
            "docs/carriers-blocked-customers.md",
            "scripts/carriers-blocked-customers-check.ps1",
            "GET /api/carriers/:id",
            "PATCH /api/carriers/:id",
            "GET /api/carriers/:id/load-history",
            "GET /api/carriers/:id/tender-history",
            "POST /api/carriers/:id/approval",
            "POST /api/carriers/:id/block",
        ] {
            assert!(
                source.contains(required),
                "missing carrier blocked customer source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier blocked customer route contract {required}"
            );
        }

        for policy in policies {
            assert!(!policy.route_family.trim().is_empty());
            assert!(policy.stored_fields.contains("customer_id"));
            assert!(policy.assignment_policy.contains("assignment"));
            assert!(policy.override_policy.contains("override"));
            assert!(policy.stable_error.starts_with("carrier_blocked_customer_"));
            assert!(policy
                .audit_operation
                .starts_with("carrier_blocked_customer_"));
        }

        let blocked_customers = vec![CarrierBlockedCustomer {
            customer_id: "customer-1".to_string(),
            customer_name: Some("Acme Foods".to_string()),
            block_reason: "Customer removed carrier from routing guide".to_string(),
            effective_at: Some("2026-06-08T12:00:00Z".to_string()),
            expiration_at: Some("2026-12-31T23:59:59Z".to_string()),
            approver: Some("customer-ops@saber.test".to_string()),
            override_allowed: true,
            override_reason_required: true,
            override_policy: Some("Supervisor override for emergency recovery only".to_string()),
            assignment_blockers: vec!["blocked_customer".to_string()],
            audit_state: Some("carrier_blocked_customer_update".to_string()),
        }];

        assert!(carrier_blocked_customers_block_assignment(
            &blocked_customers,
            "customer-1"
        ));
        assert!(!carrier_blocked_customers_block_assignment(
            &blocked_customers,
            "customer-2"
        ));

        let rows = carrier_blocked_customer_rows(&blocked_customers);
        assert!(rows.iter().any(|(key, value)| key == "Acme Foods"
            && value.contains("Customer removed carrier from routing guide")
            && value.contains("customer-ops@saber.test")
            && value.contains("Override allowed")
            && value.contains("Override reason required")
            && value.contains("carrier_blocked_customer_update")));
        assert_eq!(
            carrier_blocked_customer_rows(&[])[0],
            (
                "Blocked Customers".to_string(),
                "No blocked customers".to_string()
            )
        );
    }

    #[test]
    fn carrier_preferred_customers_contract_stores_surfaces_links_and_audits() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let policies = carrier_preferred_customer_policies();

        for required in [
            "carrier_preferred_customer_store",
            "carrier_preferred_customer_assignment_surface",
            "carrier_preferred_customer_lane_planning",
            "carrier_preferred_customer_capacity_planning",
            "carrier_preferred_customer_audit",
        ] {
            assert!(
                policies.iter().any(|policy| policy.control_key == required),
                "missing carrier preferred customer policy control {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier preferred customer source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier preferred customer route token {required}"
            );
        }

        for required in [
            "CarrierPreferredCustomerPolicy",
            "CarrierPreferredCustomer",
            "carrier_preferred_customer_policies",
            "carrier_preferred_customer_assignment_notes",
            "carrier_preferred_customer_rows",
            "customer_id",
            "customer_name",
            "preference_state",
            "customer_specific_notes",
            "lane_planning_notes",
            "capacity_planning_notes",
            "effective_at",
            "expiration_at",
            "assignment_priority",
            "stable_error",
            "audit_operation",
            "carrier_preferred_customer_update_failed",
            "carrier_preferred_customer_assignment_context_missing",
            "carrier_preferred_customer_lane_capacity_context_missing",
            "carrier_preferred_customer_audit_failed",
            "carrier_preferred_customer_update",
            "docs/carriers-preferred-customers.md",
            "scripts/carriers-preferred-customers-check.ps1",
            "GET /api/carriers/:id",
            "PATCH /api/carriers/:id",
            "GET /api/carriers/:id/lanes",
            "POST /api/carriers/:id/lanes",
            "PATCH /api/carriers/:id/lanes/:lane_id",
            "GET /api/carriers/:id/load-history",
        ] {
            assert!(
                source.contains(required),
                "missing carrier preferred customer source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier preferred customer route contract {required}"
            );
        }

        for policy in policies {
            assert!(!policy.route_family.trim().is_empty());
            assert!(policy.stored_fields.contains("customer_id"));
            assert!(policy.assignment_surface.contains("assignment"));
            assert!(
                policy.planning_linkage.contains("capacity")
                    || policy.planning_linkage.contains("lane")
            );
            assert!(policy
                .stable_error
                .starts_with("carrier_preferred_customer_"));
            assert!(policy
                .audit_operation
                .starts_with("carrier_preferred_customer_"));
        }

        let preferred_customers = vec![CarrierPreferredCustomer {
            customer_id: "customer-1".to_string(),
            customer_name: Some("Acme Foods".to_string()),
            preference_state: "preferred".to_string(),
            customer_specific_notes: Some("Primary refrigerated carrier".to_string()),
            lane_planning_notes: Some("Best on Midwest lanes".to_string()),
            capacity_planning_notes: Some("Reserve two weekly reefer slots".to_string()),
            effective_at: Some("2026-06-08T12:00:00Z".to_string()),
            expiration_at: None,
            assignment_priority: Some("priority_1".to_string()),
            audit_state: Some("carrier_preferred_customer_update".to_string()),
        }];

        let notes = carrier_preferred_customer_assignment_notes(&preferred_customers, "customer-1")
            .expect("preferred customer assignment notes");
        assert!(notes.contains("Preferred"));
        assert!(notes.contains("Primary refrigerated carrier"));
        assert!(notes.contains("Reserve two weekly reefer slots"));
        assert!(
            carrier_preferred_customer_assignment_notes(&preferred_customers, "customer-2")
                .is_none()
        );

        let rows = carrier_preferred_customer_rows(&preferred_customers);
        assert!(rows.iter().any(|(key, value)| key == "Acme Foods"
            && value.contains("Preferred")
            && value.contains("Primary refrigerated carrier")
            && value.contains("Best on Midwest lanes")
            && value.contains("Reserve two weekly reefer slots")
            && value.contains("carrier_preferred_customer_update")));
        assert_eq!(
            carrier_preferred_customer_rows(&[])[0],
            (
                "Preferred Customers".to_string(),
                "No preferred customers".to_string()
            )
        );
    }

    #[test]
    fn carrier_section_api_types_deserialize_with_empty_array_defaults() {
        let response: CarrierDetailResponse = serde_json::from_value(json!({
            "id": "carrier-1",
            "name": "Saber Carrier",
            "status": "active",
            "created_at": "2026-06-06T10:00:00Z",
            "updated_at": "2026-06-06T10:05:00Z",
            "sections": {
                "contacts": [{
                    "id": "contact-1",
                    "carrier_id": "carrier-1",
                    "name": "Dispatch",
                    "active": true,
                    "do_not_contact": false
                }],
                "documents": [{
                    "id": "document-1",
                    "carrier_id": "carrier-1",
                    "file_name": "w9.pdf",
                    "document_type": "w_9",
                    "document_label": "W-9",
                    "status": "uploaded",
                    "virus_scan_status": "clean",
                    "uploaded_at": "2026-06-06T10:00:00Z",
                    "updated_at": "2026-06-06T10:00:00Z",
                    "sensitive": true,
                    "restricted": false
                }],
                "compliance": {
                    "carrier_id": "carrier-1",
                    "w9_on_file": true,
                    "carrier_agreement_on_file": true,
                    "compliance_state": "eligible",
                    "assignment_eligible": true
                },
                "insurance": {
                    "carrier_id": "carrier-1",
                    "insurance_state": "clear",
                    "assignment_eligible": true,
                    "policies": [{
                        "policy_type": "auto_liability",
                        "verification_state": "verified",
                        "required": true,
                        "expired": false,
                        "expiring": false
                    }]
                },
                "authority": {
                    "carrier_id": "carrier-1",
                    "out_of_service": false,
                    "manual_override": false,
                    "authority_state": "active",
                    "assignment_eligible": true
                },
                "lanes": [{
                    "id": "lane-1",
                    "carrier_id": "carrier-1",
                    "lane_type": "preferred",
                    "lane_label": "Preferred Lane",
                    "lane": "Atlanta -> Dallas",
                    "active": true,
                    "linked_load_count": 2,
                    "load_search_url": "/loads?carrier=carrier-1",
                    "assignment_eligible": true
                }],
                "equipment_profile": ["dry_van"],
                "onboarding": {
                    "carrier_id": "carrier-1",
                    "carrier_name": "Saber Carrier",
                    "readiness_state": "ready",
                    "onboarding_progress_percent": 100,
                    "checklist": [{
                        "key": "profile",
                        "label": "Profile",
                        "state": "complete"
                    }],
                    "blockers": [{
                        "key": "insurance",
                        "label": "Insurance"
                    }],
                    "documents": [{
                        "document_type": "w_9",
                        "document_id": "document-1",
                        "route": "/documents/document-1"
                    }],
                    "approvals": [{
                        "key": "approval",
                        "label": "Approval",
                        "state": "approved"
                    }],
                    "tasks": [{
                        "task_id": "task-1",
                        "title": "Review",
                        "status": "open",
                        "route": "/tasks/task-1"
                    }]
                },
                "performance": {
                    "carrier_id": "carrier-1",
                    "carrier_name": "Saber Carrier",
                    "loads_completed": 10,
                    "tracking_responsiveness_state": "responsive",
                    "tracking_responsiveness_inputs": {},
                    "claims_count": 0,
                    "damage_count": 0,
                    "late_paperwork_count": 0,
                    "billing_disputes_count": 0,
                    "customer_complaints_count": 0
                },
                "rates": [{
                    "id": "rate-1",
                    "carrier_id": "carrier-1",
                    "agreement_type": "lane",
                    "title": "ATL-DAL",
                    "rate_restricted": true
                }],
                "tasks": [{
                    "task_id": "task-1",
                    "title": "Review",
                    "status": "open",
                    "condition": "onboarding",
                    "route": "/tasks/task-1"
                }],
                "claims_incidents": [{
                    "id": "claim-1",
                    "carrier_id": "carrier-1",
                    "record_type": "claim",
                    "title": "Claim",
                    "severity": "low",
                    "status": "open"
                }],
                "approval": {
                    "carrier_id": "carrier-1",
                    "approval_state": "approved"
                },
                "block": {
                    "carrier_id": "carrier-1",
                    "block_state": "blocked",
                    "reason": "Review",
                    "effective_at": "2026-06-06T10:00:00Z"
                },
                "load_history": [{
                    "load_id": "load-1",
                    "load_number": "SL-1",
                    "load_route": "/loads/load-1",
                    "status": "delivered",
                    "rate_restricted": true
                }],
                "tender_history": [{
                    "browser_edi_route": "/edi",
                    "load_id": "load-1",
                    "state": "accepted"
                }],
                "communication_history": [{
                    "communication_id": "activity-1",
                    "source": "message",
                    "communication_type": "email",
                    "channel": "email",
                    "status": "sent",
                    "direction": "outbound",
                    "content_redacted": true
                }],
                "audit_summary": "Updated by Ops",
                "risk_summary": "Clear"
            }
        }))
        .expect("carrier section API types should deserialize");

        let sections = response.sections;
        assert_eq!(sections.contacts[0].name, "Dispatch");
        assert_eq!(sections.documents[0].document_label, "W-9");
        assert_eq!(sections.compliance.unwrap().missing, Vec::<String>::new());
        assert_eq!(
            sections.insurance.unwrap().policies[0].policy_type,
            "auto_liability"
        );
        assert_eq!(sections.authority.unwrap().failures, Vec::<String>::new());
        assert_eq!(sections.lanes[0].lane.as_deref(), Some("Atlanta -> Dallas"));
        assert_eq!(sections.equipment_profile, vec!["dry_van"]);
        assert_eq!(sections.onboarding.unwrap().checklist[0].key, "profile");
        assert_eq!(
            sections.performance.unwrap().tracking_responsiveness_inputs,
            CarrierTrackingResponsivenessInputs::default()
        );
        assert!(sections.rates[0].rate_restricted);
        assert_eq!(sections.tasks[0].condition, "onboarding");
        assert_eq!(sections.claims_incidents[0].title, "Claim");
        assert_eq!(sections.approval.unwrap().approval_state, "approved");
        assert_eq!(sections.block.unwrap().block_state, "blocked");
        assert!(sections.load_history[0].rate_restricted);
        assert_eq!(sections.tender_history[0].state, "accepted");
        assert!(sections.communication_history[0].content_redacted);
    }

    #[test]
    fn carrier_api_error_deserializes_machine_fields() {
        let error: CarrierApiError = serde_json::from_value(json!({
            "error": "not_found",
            "code": "not_found",
            "message": "Carrier not found",
            "correlation_id": "corr-1"
        }))
        .expect("carrier api error should deserialize");

        assert_eq!(error.code.as_deref(), Some("not_found"));
        assert_eq!(error.correlation_id.as_deref(), Some("corr-1"));
    }

    #[test]
    fn carrier_directory_row_mapping_uses_real_fields_and_stable_blanks() {
        let row = CarrierRow {
            id: "carrier-123".to_string(),
            name: "Saber Carrier".to_string(),
            status: "active".to_string(),
            mc_number: Some("MC123".to_string()),
            dot_number: Some("DOT456".to_string()),
            email: Some("dispatch@saber.test".to_string()),
            phone: Some("555-0100".to_string()),
            updated_at: "2026-05-28T10:15:00Z".to_string(),
            insurance_state: Some("clear".to_string()),
            authority_state: Some("active".to_string()),
            safety_state: Some("satisfactory".to_string()),
            compliance_state: Some("eligible".to_string()),
            preferred_lanes: Some("Southeast".to_string()),
            equipment_types: Some("Van".to_string()),
            equipment_profile: vec!["dry_van".to_string()],
            assignment_eligible: true,
            assignment_state: Some("eligible".to_string()),
            assignment_blockers: Vec::new(),
            assignment_override_allowed: false,
            capacity_label: Some("12 trucks / 8 available".to_string()),
            equipment_count: Some(12),
            available_capacity: Some(8),
            recurring_capacity: Some("Tue-Fri Atlanta outbound".to_string()),
            seasonal_capacity: Some("Produce season +4 reefers".to_string()),
            preferred_regions: Some("Southeast".to_string()),
            capacity_notes: Some("Call before tender".to_string()),
            open_loads: Some(3),
            last_load: Some("SL-1001".to_string()),
            on_time_score: Some("98%".to_string()),
            claims_flag: None,
            tracking_responsiveness: Some("High".to_string()),
            assigned_owner: Some("Operations".to_string()),
            risk_flags: None,
            ..Default::default()
        };

        assert_eq!(
            carrier_directory_cells(&row),
            vec![
                "Saber Carrier",
                "active",
                "MC123",
                "DOT456",
                "dispatch@saber.test",
                "satisfactory",
                "clear",
                "eligible",
                "Southeast",
                "Dry Van",
                "Eligible",
                "12 trucks / 8 available",
                "3",
                "SL-1001",
                "98%",
                "-",
                "High",
                "Operations",
                "-",
                "2026-05-28 10:15:00",
            ]
        );
        assert_eq!(carrier_detail_href(&row), "/carriers/carrier-123");
        assert_eq!(COLUMNS.len(), carrier_directory_cells(&row).len());
    }

    #[test]
    fn carrier_capacity_labels_are_stable_for_directory_and_assignment_links() {
        let row = CarrierRow {
            id: "capacity-carrier".to_string(),
            name: "Capacity Carrier".to_string(),
            status: "active".to_string(),
            mc_number: None,
            dot_number: None,
            email: None,
            phone: None,
            updated_at: "2026-06-05T10:15:00Z".to_string(),
            insurance_state: Some("clear".to_string()),
            authority_state: Some("active".to_string()),
            safety_state: Some("satisfactory".to_string()),
            compliance_state: Some("eligible".to_string()),
            preferred_lanes: Some("Dallas TX".to_string()),
            equipment_types: Some("Reefer".to_string()),
            equipment_profile: vec!["reefer".to_string()],
            assignment_eligible: true,
            assignment_state: Some("eligible".to_string()),
            assignment_blockers: Vec::new(),
            assignment_override_allowed: false,
            capacity_label: None,
            equipment_count: None,
            available_capacity: Some(3),
            recurring_capacity: Some("Weekday Dallas outbound".to_string()),
            seasonal_capacity: None,
            preferred_regions: Some("Texas".to_string()),
            capacity_notes: None,
            open_loads: None,
            last_load: None,
            on_time_score: None,
            claims_flag: None,
            tracking_responsiveness: None,
            assigned_owner: None,
            risk_flags: None,
            ..Default::default()
        };

        assert_eq!(carrier_capacity_label(&row), "3 available");
        assert_eq!(
            carrier_assignment_href(&row),
            "/loads?carrier=capacity-carrier&capacity=available"
        );
        assert!(carrier_row_matches_filters(
            &row,
            &CarrierFilters {
                region: "texas".to_string(),
                lane: "weekday".to_string(),
                equipment: "reefer".to_string(),
                ..Default::default()
            }
        ));
    }

    #[test]
    fn carrier_equipment_profile_renders_compact_tags_and_filters_assignment_capabilities() {
        let row = CarrierRow {
            id: "equipment-carrier".to_string(),
            name: "Equipment Carrier".to_string(),
            status: "active".to_string(),
            mc_number: None,
            dot_number: None,
            email: None,
            phone: None,
            updated_at: "2026-06-05T10:15:00Z".to_string(),
            insurance_state: Some("clear".to_string()),
            authority_state: Some("active".to_string()),
            safety_state: Some("satisfactory".to_string()),
            compliance_state: Some("eligible".to_string()),
            preferred_lanes: None,
            equipment_types: None,
            equipment_profile: vec![
                "dry_van".to_string(),
                "reefer".to_string(),
                "hazmat_capable".to_string(),
                "temperature_controlled".to_string(),
                "high_value_capable".to_string(),
            ],
            assignment_eligible: true,
            assignment_state: Some("eligible".to_string()),
            assignment_blockers: Vec::new(),
            assignment_override_allowed: false,
            capacity_label: None,
            equipment_count: None,
            available_capacity: None,
            recurring_capacity: None,
            seasonal_capacity: None,
            preferred_regions: None,
            capacity_notes: None,
            open_loads: None,
            last_load: None,
            on_time_score: None,
            claims_flag: None,
            tracking_responsiveness: None,
            assigned_owner: None,
            risk_flags: None,
            ..Default::default()
        };

        assert_eq!(
            carrier_equipment_tags(&row.equipment_profile).join(", "),
            "Dry Van, Reefer, Hazmat, Temp Controlled, High Value"
        );
        assert_eq!(
            carrier_equipment_display(&row),
            "Dry Van, Reefer, Hazmat, Temp Controlled, High Value"
        );
        assert!(carrier_row_matches_filters(
            &row,
            &CarrierFilters {
                equipment: "hazmat".to_string(),
                ..Default::default()
            }
        ));
        assert!(carrier_equipment_profile_matches_requirement(
            &row.equipment_profile,
            "temperature-controlled"
        ));
        assert!(!carrier_equipment_profile_matches_requirement(
            &row.equipment_profile,
            "flatbed"
        ));
    }

    #[test]
    fn carrier_assignment_eligibility_labels_are_visible_in_directory_and_inspector() {
        let row = CarrierRow {
            id: "blocked-carrier".to_string(),
            name: "Blocked Carrier".to_string(),
            status: "blocked".to_string(),
            mc_number: None,
            dot_number: None,
            email: None,
            phone: None,
            updated_at: "2026-06-05T10:15:00Z".to_string(),
            insurance_state: Some("expired".to_string()),
            authority_state: Some("inactive".to_string()),
            safety_state: Some("review".to_string()),
            compliance_state: Some("blocked".to_string()),
            preferred_lanes: None,
            equipment_types: None,
            equipment_profile: Vec::new(),
            assignment_eligible: false,
            assignment_state: Some("blocked".to_string()),
            assignment_blockers: vec![
                "carrier_status_blocked".to_string(),
                "insurance_not_eligible".to_string(),
            ],
            assignment_override_allowed: true,
            capacity_label: None,
            equipment_count: None,
            available_capacity: None,
            recurring_capacity: None,
            seasonal_capacity: None,
            preferred_regions: None,
            capacity_notes: None,
            open_loads: None,
            last_load: None,
            on_time_score: None,
            claims_flag: None,
            tracking_responsiveness: None,
            assigned_owner: None,
            risk_flags: None,
            ..Default::default()
        };

        assert_eq!(carrier_assignment_label(&row), "Blocked");
        assert_eq!(
            carrier_assignment_blockers_label(&row.assignment_blockers),
            "Carrier Status Blocked, Insurance Not Eligible"
        );
        assert!(carrier_directory_cells(&row).contains(&"Blocked".to_string()));
    }

    #[test]
    fn carrier_performance_rows_show_scorecard_and_gate_financials() {
        let restricted = CarrierPerformanceSummary {
            carrier_id: "carrier-1".to_string(),
            carrier_name: "Roadline Logistics".to_string(),
            loads_completed: 40,
            on_time_pickup_rate: Some(90.0),
            on_time_delivery_rate: Some(85.0),
            tender_acceptance_rate: Some(75.0),
            fall_off_rate: Some(5.0),
            tracking_responsiveness_rate: Some(90.0),
            tracking_responsiveness_score: Some(85),
            tracking_responsiveness_state: "responsive".to_string(),
            tracking_responsiveness_tasks_route: None,
            tracking_responsiveness_inputs: CarrierTrackingResponsivenessInputs {
                check_calls_due: 20,
                check_calls_on_time: 18,
                gps_updates_due: 20,
                gps_updates_on_time: 18,
                eta_updates_due: 10,
                eta_updates_on_time: 9,
                customer_updates_due: 10,
                customer_updates_ready: 9,
                late_responses: 2,
                failed_contact_attempts: 1,
            },
            claims_count: 3,
            damage_count: 1,
            late_paperwork_count: 5,
            billing_disputes_count: 4,
            customer_complaints_count: 2,
            lane_performance: vec![CarrierLanePerformanceSummary {
                lane: "TX-GA".to_string(),
                loads_completed: 12,
                on_time_delivery_rate: 83.33,
            }],
            last_used_date: Some("2026-06-01".to_string()),
            financial_restricted: true,
            revenue_cents: None,
            cost_cents: None,
        };

        let rows = carrier_performance_rows(&restricted);

        assert!(rows.contains(&("Loads completed".to_string(), "40".to_string())));
        assert!(rows.contains(&("On-time pickup".to_string(), "90%".to_string())));
        assert!(rows.contains(&("On-time delivery".to_string(), "85%".to_string())));
        assert!(rows.contains(&("Tender acceptance".to_string(), "75%".to_string())));
        assert!(rows.contains(&("Fall-off rate".to_string(), "5%".to_string())));
        assert!(rows.contains(&("Tracking responsiveness".to_string(), "90%".to_string())));
        assert!(rows.contains(&(
            "Tracking score".to_string(),
            "85 / 100 (Responsive)".to_string()
        )));
        assert!(rows.contains(&(
            "Tracking signals".to_string(),
            "Calls 18/20, GPS 18/20, ETA 9/10, customer 9/10, late 2, failed 1".to_string()
        )));
        assert!(rows.contains(&("Claims".to_string(), "3".to_string())));
        assert!(rows.contains(&("Damage".to_string(), "1".to_string())));
        assert!(rows.contains(&("Late paperwork".to_string(), "5".to_string())));
        assert!(rows.contains(&("Billing disputes".to_string(), "4".to_string())));
        assert!(rows.contains(&("Customer complaints".to_string(), "2".to_string())));
        assert!(rows.contains(&("Financial".to_string(), "Restricted".to_string())));
        assert_eq!(
            carrier_performance_lane_rows(&restricted),
            vec![("TX-GA".to_string(), "12 loads / 83.33% OTD".to_string())]
        );

        let permitted = CarrierPerformanceSummary {
            financial_restricted: false,
            revenue_cents: Some(250_000),
            cost_cents: Some(190_000),
            ..restricted
        };
        let rows = carrier_performance_rows(&permitted);
        assert!(rows.contains(&("Revenue".to_string(), "$2,500.00".to_string())));
        assert!(rows.contains(&("Cost".to_string(), "$1,900.00".to_string())));
        assert_eq!(
            carrier_performance_route("carrier-1"),
            "/api/carriers/carrier-1/performance"
        );

        let poor = CarrierPerformanceSummary {
            tracking_responsiveness_score: Some(12),
            tracking_responsiveness_state: "poor_tracking".to_string(),
            tracking_responsiveness_tasks_route: Some(
                "/tasks?related_type=carrier&related=carrier-1&condition=poor_tracking".to_string(),
            ),
            financial_restricted: true,
            revenue_cents: None,
            cost_cents: None,
            ..permitted
        };
        let rows = carrier_performance_rows(&poor);
        assert!(rows.contains(&(
            "Tracking score".to_string(),
            "12 / 100 (Poor Tracking)".to_string()
        )));
        assert!(rows.contains(&(
            "Tracking task".to_string(),
            "/tasks?related_type=carrier&related=carrier-1&condition=poor_tracking".to_string()
        )));
    }

    #[test]
    fn carrier_filters_round_trip_url_state_and_clear_individual_values() {
        let filters = carrier_filters_from_query_string(
            "q=road&status=active&equipment=Reefer&lane=Atlanta+GA&region=Southeast&safety=satisfactory&compliance=eligible&insurance=clear&owner=Ops&flag=preferred&risk=claims",
        );

        assert_eq!(filters.q, "road");
        assert_eq!(filters.status, "active");
        assert_eq!(filters.equipment, "Reefer");
        assert_eq!(filters.lane, "Atlanta GA");
        assert_eq!(filters.region, "Southeast");
        assert_eq!(filters.safety, "satisfactory");
        assert_eq!(filters.compliance, "eligible");
        assert_eq!(filters.insurance, "clear");
        assert_eq!(filters.owner, "Ops");
        assert_eq!(filters.flag, "preferred");
        assert_eq!(filters.risk, "claims");
        assert_eq!(
            carrier_filter_url_with(
                "q=road&status=active&equipment=Reefer&lane=Atlanta+GA&region=Southeast&safety=satisfactory&compliance=eligible&insurance=clear&owner=Ops&flag=preferred&risk=claims",
                "lane",
                "",
            ),
            "/carriers?q=road&status=active&equipment=Reefer&region=Southeast&safety=satisfactory&compliance=eligible&insurance=clear&owner=Ops&flag=preferred&risk=claims"
        );
        assert_eq!(
            carrier_filters_clear_url(
                "q=road&status=blocked&equipment=Flatbed&compliance=failed&insurance=expired&owner=Ops&risk=claims&cursor=50",
            ),
            "/carriers"
        );
    }

    #[test]
    fn carrier_filters_match_status_lane_equipment_safety_owner_and_flags() {
        let rows = vec![
            CarrierRow {
                id: "preferred".to_string(),
                name: "Preferred Carrier".to_string(),
                status: "active".to_string(),
                mc_number: None,
                dot_number: None,
                email: None,
                phone: None,
                updated_at: "2026-05-28T10:15:00Z".to_string(),
                insurance_state: Some("clear".to_string()),
                authority_state: Some("active".to_string()),
                safety_state: Some("satisfactory".to_string()),
                compliance_state: Some("eligible".to_string()),
                preferred_lanes: Some("Southeast Atlanta GA".to_string()),
                equipment_types: Some("Reefer Van".to_string()),
                equipment_profile: vec!["reefer".to_string(), "dry_van".to_string()],
                assignment_eligible: true,
                assignment_state: Some("eligible".to_string()),
                assignment_blockers: Vec::new(),
                assignment_override_allowed: false,
                capacity_label: Some("12 trucks / 8 available".to_string()),
                equipment_count: Some(12),
                available_capacity: Some(8),
                recurring_capacity: Some("Weekday Atlanta outbound".to_string()),
                seasonal_capacity: Some("Produce season".to_string()),
                preferred_regions: Some("Southeast".to_string()),
                capacity_notes: Some("Prefers morning tenders".to_string()),
                open_loads: None,
                last_load: None,
                on_time_score: None,
                claims_flag: None,
                tracking_responsiveness: Some("High".to_string()),
                assigned_owner: Some("Ops".to_string()),
                risk_flags: Some("preferred".to_string()),
                ..Default::default()
            },
            CarrierRow {
                id: "blocked".to_string(),
                name: "Blocked Carrier".to_string(),
                status: "blocked".to_string(),
                mc_number: None,
                dot_number: None,
                email: None,
                phone: None,
                updated_at: "2026-05-28T10:15:00Z".to_string(),
                insurance_state: Some("expired".to_string()),
                authority_state: Some("inactive".to_string()),
                safety_state: Some("review".to_string()),
                compliance_state: Some("failed".to_string()),
                preferred_lanes: Some("Midwest".to_string()),
                equipment_types: Some("Flatbed".to_string()),
                equipment_profile: vec!["flatbed".to_string()],
                assignment_eligible: false,
                assignment_state: Some("blocked".to_string()),
                assignment_blockers: vec!["carrier_status_blocked".to_string()],
                assignment_override_allowed: true,
                capacity_label: Some("No available capacity".to_string()),
                equipment_count: Some(0),
                available_capacity: Some(0),
                recurring_capacity: None,
                seasonal_capacity: None,
                preferred_regions: Some("Midwest".to_string()),
                capacity_notes: None,
                open_loads: None,
                last_load: None,
                on_time_score: None,
                claims_flag: None,
                tracking_responsiveness: Some("Poor tracking".to_string()),
                assigned_owner: Some("Risk".to_string()),
                risk_flags: Some("do_not_use missing_documents".to_string()),
                ..Default::default()
            },
        ];
        let filters = CarrierFilters {
            q: "preferred".to_string(),
            status: "active".to_string(),
            equipment: "reefer".to_string(),
            lane: "atlanta".to_string(),
            region: "southeast".to_string(),
            safety: "satisfactory".to_string(),
            compliance: "eligible".to_string(),
            insurance: "clear".to_string(),
            owner: "ops".to_string(),
            flag: "preferred".to_string(),
            risk: "preferred".to_string(),
            sort: carrier_default_sort().to_string(),
            limit: 25,
            cursor: 0,
            selected_id: String::new(),
        };

        let filtered = filtered_carrier_rows(&rows, &filters);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, "preferred");
    }

    #[test]
    fn carrier_sort_and_pagination_route_state_is_bounded_and_stable() {
        let filters = carrier_filters_from_query_string(
            "q=road&sort=updated_desc&limit=999&cursor=75&selected_id=carrier-1",
        );

        assert_eq!(filters.q, "road");
        assert_eq!(filters.sort, "updated_desc");
        assert_eq!(filters.limit, 100);
        assert_eq!(filters.cursor, 75);
        assert_eq!(filters.selected_id, "carrier-1");
        assert_eq!(
            carrier_list_route_for_filters(&filters),
            "/api/carriers?q=road&limit=100&cursor=75&sort=updated_desc"
        );
        assert_eq!(
            carrier_export_route_for_filters(&filters),
            "/api/carriers/export?q=road&limit=100&cursor=75&sort=updated_desc"
        );
        assert_eq!(
            carrier_pagination_url(&filters, 175),
            "/carriers?q=road&sort=updated_desc&limit=100&cursor=175&selected_id=carrier-1"
        );
    }

    #[test]
    fn carrier_sort_rows_supports_directory_sort_keys() {
        let mut rows = vec![
            CarrierRow {
                id: "b".to_string(),
                name: "Beta".to_string(),
                status: "blocked".to_string(),
                mc_number: Some("MC200".to_string()),
                dot_number: None,
                email: None,
                phone: None,
                updated_at: "2026-05-27T10:15:00Z".to_string(),
                insurance_state: Some("review".to_string()),
                authority_state: None,
                safety_state: Some("review".to_string()),
                compliance_state: Some("failed".to_string()),
                preferred_lanes: None,
                equipment_types: None,
                equipment_profile: Vec::new(),
                assignment_eligible: false,
                assignment_state: Some("blocked".to_string()),
                assignment_blockers: vec!["carrier_status_blocked".to_string()],
                assignment_override_allowed: true,
                capacity_label: None,
                equipment_count: None,
                available_capacity: None,
                recurring_capacity: None,
                seasonal_capacity: None,
                preferred_regions: None,
                capacity_notes: None,
                open_loads: None,
                last_load: Some("SL-2".to_string()),
                on_time_score: Some("91%".to_string()),
                claims_flag: None,
                tracking_responsiveness: Some("Low".to_string()),
                assigned_owner: Some("Risk".to_string()),
                risk_flags: None,
                ..Default::default()
            },
            CarrierRow {
                id: "a".to_string(),
                name: "Alpha".to_string(),
                status: "active".to_string(),
                mc_number: Some("MC100".to_string()),
                dot_number: None,
                email: None,
                phone: None,
                updated_at: "2026-05-28T10:15:00Z".to_string(),
                insurance_state: Some("clear".to_string()),
                authority_state: None,
                safety_state: Some("satisfactory".to_string()),
                compliance_state: Some("eligible".to_string()),
                preferred_lanes: None,
                equipment_types: None,
                equipment_profile: Vec::new(),
                assignment_eligible: true,
                assignment_state: Some("eligible".to_string()),
                assignment_blockers: Vec::new(),
                assignment_override_allowed: false,
                capacity_label: None,
                equipment_count: None,
                available_capacity: None,
                recurring_capacity: None,
                seasonal_capacity: None,
                preferred_regions: None,
                capacity_notes: None,
                open_loads: None,
                last_load: Some("SL-1".to_string()),
                on_time_score: Some("98%".to_string()),
                claims_flag: None,
                tracking_responsiveness: Some("High".to_string()),
                assigned_owner: Some("Ops".to_string()),
                risk_flags: None,
                ..Default::default()
            },
        ];

        carrier_sort_rows(&mut rows, "name_asc");
        assert_eq!(rows[0].id, "a");
        carrier_sort_rows(&mut rows, "updated_desc");
        assert_eq!(rows[0].id, "a");
        carrier_sort_rows(&mut rows, "owner_desc");
        assert_eq!(rows[0].id, "b");
    }

    #[test]
    fn carrier_profile_rows_gate_sensitive_fields_and_include_links() {
        let record = CarrierDetail {
            id: "carrier-123".to_string(),
            name: "Saber Carrier".to_string(),
            status: "active".to_string(),
            mc_number: Some("MC123".to_string()),
            dot_number: Some("DOT456".to_string()),
            email: Some("dispatch@saber.test".to_string()),
            phone: Some("555-0100".to_string()),
            created_at: "2026-05-28T10:00:00Z".to_string(),
            updated_at: "2026-05-28T10:15:00Z".to_string(),
            legal_name: Some("Saber Carrier LLC".to_string()),
            dba_name: Some("Saber Carrier".to_string()),
            scac: Some("SABR".to_string()),
            carrier_type: Some("motor carrier".to_string()),
            owner: Some("Ops".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            after_hours_contact: Some("afterhours@saber.test".to_string()),
            billing_contact: Some("billing@saber.test".to_string()),
            remittance_address: Some("Restricted address".to_string()),
            operating_regions: Some("Southeast".to_string()),
            equipment_offered: Some("Van".to_string()),
            equipment_profile: vec!["dry_van".to_string(), "reefer".to_string()],
            assignment_eligible: true,
            assignment_state: Some("eligible".to_string()),
            assignment_blockers: Vec::new(),
            assignment_override_allowed: false,
            equipment_count: Some(12),
            available_capacity: Some(8),
            recurring_capacity: Some("Weekday Atlanta outbound".to_string()),
            seasonal_capacity: Some("Produce season +4 reefers".to_string()),
            preferred_regions: Some("Southeast".to_string()),
            capacity_notes: Some("Call before tender".to_string()),
            notes: Some("Reviewed".to_string()),
            risk_notes: Some("Risk note".to_string()),
            audit_summary: Some("Updated by Ops".to_string()),
            tax_id: Some("12-3456789".to_string()),
            banking_profile: Some("ACH configured".to_string()),
            packet_state: Some("in_progress".to_string()),
            onboarding_progress_percent: Some(60),
            setup_state: Some("incomplete".to_string()),
            setup_completion_percent: 80,
            setup_blockers: vec!["setup_payment_missing".to_string()],
            setup_correction_routes: vec!["/carriers/carrier-123/packet#payment".to_string()],
            ..Default::default()
        };

        let restricted = carrier_profile_rows(&record, &[]);
        assert!(restricted.contains(&("Legal name".to_string(), "Saber Carrier LLC".to_string())));
        assert!(restricted.contains(&("Remittance".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Tax".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Banking".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Risk notes".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Onboarding".to_string(), "In Progress 60%".to_string())));
        assert!(restricted.contains(&("Setup".to_string(), "Incomplete 80%".to_string())));
        assert!(restricted.contains(&(
            "Setup blockers".to_string(),
            "Setup Payment Missing".to_string()
        )));
        assert!(restricted.contains(&(
            "Capacity".to_string(),
            "12 trucks / 8 available".to_string()
        )));
        assert!(restricted.contains(&(
            "Recurring capacity".to_string(),
            "Weekday Atlanta outbound".to_string()
        )));

        let permitted = carrier_profile_rows(
            &record,
            &[
                "carriers.sensitive".to_string(),
                "carriers.risk".to_string(),
            ],
        );
        assert!(permitted.contains(&("Tax".to_string(), "12-3456789".to_string())));
        assert!(permitted.contains(&("Risk notes".to_string(), "Risk note".to_string())));

        let links = carrier_profile_links(&record);
        assert!(links.contains(&(
            "Loads".to_string(),
            "/loads?carrier=Saber+Carrier".to_string()
        )));
        assert!(links.contains(&(
            "Assignment".to_string(),
            "/loads?carrier=carrier-123&capacity=available".to_string()
        )));
        assert!(links.contains(&(
            "Tasks".to_string(),
            "/tasks?related_type=carrier&related=carrier-123".to_string()
        )));
        assert!(links.contains(&(
            "Duplicate review".to_string(),
            "/carriers/carrier-123/duplicate-candidates".to_string()
        )));
        assert!(links.contains(&(
            "Merge review".to_string(),
            "/carriers/carrier-123/merge-review".to_string()
        )));
        assert!(links.contains(&(
            "Audit".to_string(),
            "/carriers/carrier-123/audit".to_string()
        )));
    }

    #[test]
    fn carrier_permissions_gate_frontend_controls_by_action() {
        let read_only = vec!["search.network".to_string()];
        assert!(carrier_can_read(&read_only));
        assert!(!carrier_can_create(&read_only));
        assert!(!carrier_can_export(&read_only));
        assert!(carrier_tab_allowed("Carriers", &read_only));
        assert!(!carrier_tab_allowed("Import", &read_only));

        let creator = vec!["carriers.create".to_string()];
        assert!(carrier_can_create(&creator));
        assert!(carrier_tab_allowed("Import", &creator));

        let exporter = vec!["carriers.export".to_string()];
        assert!(carrier_can_export(&exporter));

        let admin = vec!["carriers.admin".to_string()];
        assert!(carrier_can_create(&admin));
        assert!(carrier_can_update(&admin));
        assert!(carrier_can_contact(&admin));
        assert!(carrier_can_compliance(&admin));
        assert!(carrier_can_document(&admin));
        assert!(carrier_can_export(&admin));
        assert!(carrier_can_onboarding(&admin));
        assert!(carrier_tab_allowed("Compliance", &admin));
        assert_eq!(
            carrier_permissioned_href("/carriers/1/documents", true),
            "/carriers/1/documents"
        );
        assert_eq!(
            carrier_permissioned_href("/carriers/1/documents", false),
            "#"
        );
    }
}
