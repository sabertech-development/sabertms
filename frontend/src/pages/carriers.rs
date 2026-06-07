use gloo_net::http::{Request, Response};
use leptos::*;
use leptos_router::{use_navigate, use_params_map, use_query_map};
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

const CARRIER_LIST_ROUTE: &str = "/api/carriers?q=&limit=25";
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
    #[serde(default)]
    load_history: Vec<CarrierLoadHistory>,
    #[serde(default)]
    tender_history: Vec<CarrierTenderHistory>,
    #[serde(default)]
    communication_history: Vec<CarrierActivityRecord>,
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
                        <table>
                            <thead>
                                <tr>
                                    {COLUMNS.iter().map(|column| view! { <th>{*column}</th> }).collect_view()}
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
                    <tr>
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
    carrier_matches_search(row, &filters.q)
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
                "Audit",
            ]
        );
        assert!(rows.iter().all(|section| !section.rows.is_empty()));
    }

    #[test]
    fn carrier_list_response_deserializes_envelope_and_defaults() {
        let response: CarrierListResponse = serde_json::from_value(json!({
            "carriers": [],
            "limit": 50,
            "cursor": 100,
            "next_cursor": 150,
            "sort": "updated_desc",
            "filters": ["q", "status"]
        }))
        .expect("carrier list envelope should deserialize");

        assert_eq!(response.carriers.len(), 0);
        assert_eq!(response.limit, 50);
        assert_eq!(response.cursor, 100);
        assert_eq!(response.next_cursor, Some(150));
        assert_eq!(response.sort, "updated_desc");
        assert_eq!(response.filters, vec!["q", "status"]);

        let legacy: CarrierListResponse =
            serde_json::from_value(json!({ "carriers": [] })).expect("defaults");
        assert_eq!(legacy.limit, 25);
        assert_eq!(legacy.cursor, 0);
        assert_eq!(legacy.next_cursor, None);
        assert!(legacy.filters.is_empty());
    }

    #[test]
    fn carrier_detail_response_deserializes_profile_envelope_and_default_sections() {
        let response: CarrierDetailResponse = serde_json::from_value(json!({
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
